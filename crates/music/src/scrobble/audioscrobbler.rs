use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context as _, Result, bail};
use async_trait::async_trait;
use md5::{Digest, Md5};
use percent_encoding::percent_decode_str;
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

use super::{Account, Link, Play, Secret, Service};
use crate::escape;

/// The loopback address the browser hands the token back on.
const PORT: u16 = 8990;
const PATH: &str = "/scrobble";
/// How long the user has to approve in the browser before the link is given up on.
const WAIT: Duration = Duration::from_secs(300);
/// How many listens last.fm's `track.scrobble` takes in one call.
const LASTFM_BATCH: usize = 50;

const PAGE: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n\
    <html><body>YTM Hybrid is connected. You can close this window.</body></html>";

/// Libre.fm issues no API accounts, so the key and secret its protocol still asks for are ours
/// and constant.
const ANONYMOUS: &str = "sonora";

const LASTFM_API_KEY_ENV: &str = "LASTFM_API_KEY";
const LASTFM_API_SECRET_ENV: &str = "LASTFM_API_SECRET";
const CREDENTIALS_FILE: &str = "credentials.json";

#[derive(Debug, Default, Deserialize)]
struct LastFmCredentialsFile {
    lastfm_api_key: Option<String>,
    lastfm_api_secret: Option<String>,
}

fn clean_value(value: Option<String>) -> Option<String> {
    value
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

fn credential_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(config_dir) = dirs::config_dir() {
        paths.push(config_dir.join("ytm-hybrid").join(CREDENTIALS_FILE));
    }
    paths.push(PathBuf::from(CREDENTIALS_FILE));
    paths
}

fn load_credentials_file() -> LastFmCredentialsFile {
    for path in credential_paths() {
        let Ok(contents) = std::fs::read_to_string(&path) else {
            continue;
        };
        match serde_json::from_str::<LastFmCredentialsFile>(&contents) {
            Ok(parsed) => return parsed,
            Err(error) => {
                log::warn!(
                    "scrobble: cannot parse {}: {error}",
                    path.display()
                );
            }
        }
    }
    LastFmCredentialsFile::default()
}

fn resolve_from_sources(
    runtime_key: Option<String>,
    runtime_secret: Option<String>,
    file: LastFmCredentialsFile,
    compile_key: Option<&str>,
    compile_secret: Option<&str>,
) -> Result<(String, String)> {
    let key = clean_value(runtime_key)
        .or_else(|| clean_value(file.lastfm_api_key))
        .or_else(|| clean_value(compile_key.map(str::to_owned)));
    let secret = clean_value(runtime_secret)
        .or_else(|| clean_value(file.lastfm_api_secret))
        .or_else(|| clean_value(compile_secret.map(str::to_owned)));

    match (key, secret) {
        (Some(key), Some(secret)) => Ok((key, secret)),
        _ => bail!(
            "Last.fm API credentials are missing. Set LASTFM_API_KEY and LASTFM_API_SECRET \
             environment variables, or add \"lastfm_api_key\" and \"lastfm_api_secret\" to \
             credentials.json."
        ),
    }
}

/// Resolves Last.fm API credentials in priority order:
/// 1. Runtime env vars (`LASTFM_API_KEY`, `LASTFM_API_SECRET`)
/// 2. Local `credentials.json` (app config dir, then working directory)
/// 3. Compile-time env vars (`option_env!`)
pub fn resolve_lastfm_credentials() -> Result<(String, String)> {
    resolve_from_sources(
        std::env::var(LASTFM_API_KEY_ENV).ok(),
        std::env::var(LASTFM_API_SECRET_ENV).ok(),
        load_credentials_file(),
        option_env!("LASTFM_API_KEY"),
        option_env!("LASTFM_API_SECRET"),
    )
}

/// The last.fm 2.0 API. Libre.fm runs GNU FM, which answers the same methods at its own urls, so
/// the two services are one type with different addresses.
pub struct AudioScrobbler {
    id: &'static str,
    endpoint: &'static str,
    authorize: &'static str,
    signup: Option<&'static str>,
    link: Link,
    /// How many listens one `track.scrobble` carries. One means the server only implements the
    /// single unindexed form, which is what GNU FM does.
    batch: usize,
}

pub const LASTFM: AudioScrobbler = AudioScrobbler {
    id: "lastfm",
    endpoint: "https://ws.audioscrobbler.com/2.0/",
    authorize: "https://www.last.fm/api/auth/",
    signup: Some("https://www.last.fm/api/account/create"),
    link: Link::Keys,
    batch: LASTFM_BATCH,
};

pub const LIBREFM: AudioScrobbler = AudioScrobbler {
    id: "librefm",
    endpoint: "https://libre.fm/2.0/",
    authorize: "https://libre.fm/api/auth/",
    signup: None,
    link: Link::Browser,
    batch: 1,
};

#[async_trait]
impl Service for AudioScrobbler {
    fn id(&self) -> &'static str {
        self.id
    }

    fn link(&self) -> Link {
        self.link
    }

    fn signup(&self) -> Option<&'static str> {
        self.signup
    }

    async fn connect(&self, secret: Secret) -> Result<Account> {
        let (key, shared) = match secret {
            Secret::Keys { key, secret } => {
                let key = key.trim().to_owned();
                let secret = secret.trim().to_owned();
                if !key.is_empty() && !secret.is_empty() {
                    (key, secret)
                } else if self.id == LASTFM.id {
                    resolve_lastfm_credentials()?
                } else {
                    bail!("{} needs an api key and a secret", self.id);
                }
            }
            Secret::None if self.id == LASTFM.id => resolve_lastfm_credentials()?,
            Secret::None => (ANONYMOUS.to_owned(), ANONYMOUS.to_owned()),
            _ => bail!("{} needs an api key and a secret", self.id),
        };
        if key.is_empty() || shared.is_empty() {
            bail!("{} needs an api key and a secret", self.id);
        }

        let listener = TcpListener::bind(("127.0.0.1", PORT))
            .await
            .context("cannot listen for the scrobbling callback")?;
        open::that_in_background(authorize_url(self.authorize, &key));

        let token = token(listener).await?;
        let form = vec![
            ("method".to_owned(), "auth.getSession".to_owned()),
            ("api_key".to_owned(), key.clone()),
            ("token".to_owned(), token),
        ];
        let answer = post(self.endpoint, &shared, form).await?;
        let Some(granted) = answer.session else {
            bail!("{} returned no session", self.id);
        };

        Ok(Account {
            key,
            secret: shared,
            session: granted.key,
            name: granted.name,
            enabled: true,
            ..Account::default()
        })
    }

    async fn now_playing(&self, account: &Account, play: &Play) -> Result<()> {
        let mut form = vec![
            ("method".to_owned(), "track.updateNowPlaying".to_owned()),
            ("artist".to_owned(), play.artist.clone()),
            ("track".to_owned(), play.title.clone()),
            ("duration".to_owned(), play.duration.as_secs().to_string()),
        ];
        if let Some(album) = play.release() {
            form.push(("album".to_owned(), album.to_owned()));
        }
        self.call(account, form).await
    }

    async fn scrobble(&self, account: &Account, plays: &[Play]) -> Result<()> {
        for batch in plays.chunks(self.batch) {
            let mut form = vec![("method".to_owned(), "track.scrobble".to_owned())];
            for (index, play) in batch.iter().enumerate() {
                form.push((self.slot("artist", index), play.artist.clone()));
                form.push((self.slot("track", index), play.title.clone()));
                form.push((self.slot("timestamp", index), play.timestamp().to_string()));
                form.push((
                    self.slot("duration", index),
                    play.duration.as_secs().to_string(),
                ));
                if let Some(album) = play.release() {
                    form.push((self.slot("album", index), album.to_owned()));
                }
            }
            self.call(account, form).await?;
        }
        Ok(())
    }
}

impl AudioScrobbler {
    /// Names one listen's parameter. A batching server numbers them, a single-listen one takes
    /// the plain name and would read a numbered parameter as an array.
    fn slot(&self, name: &str, index: usize) -> String {
        match self.batch > 1 {
            true => format!("{name}[{index}]"),
            false => name.to_owned(),
        }
    }

    async fn call(&self, account: &Account, mut form: Vec<(String, String)>) -> Result<()> {
        form.push(("api_key".to_owned(), account.key.clone()));
        form.push(("sk".to_owned(), account.session.clone()));
        post(self.endpoint, &account.secret, form).await.map(|_| ())
    }
}

#[derive(Deserialize)]
struct Answer {
    error: Option<u32>,
    message: Option<String>,
    session: Option<Granted>,
}

#[derive(Deserialize)]
struct Granted {
    key: String,
    name: String,
}

fn authorize_url(authorize: &str, key: &str) -> String {
    format!(
        "{authorize}?api_key={}&cb={}",
        escape::component(key),
        escape::component(&format!("http://127.0.0.1:{PORT}{PATH}"))
    )
}

/// Waits for the browser to come back with the request token. Anything else that reaches the
/// listener is answered and ignored, so a stray favicon fetch does not end the wait.
async fn token(listener: TcpListener) -> Result<String> {
    let deadline = tokio::time::Instant::now() + WAIT;

    loop {
        let accepted = tokio::time::timeout_at(deadline, listener.accept())
            .await
            .context("the browser did not come back in time")?;
        let (mut stream, _) = accepted.context("cannot accept the scrobbling callback")?;

        let mut line = String::new();
        let read = BufReader::new(&mut stream).read_line(&mut line).await;
        if let Err(error) = read {
            log::warn!("scrobble: cannot read the callback: {error}");
            continue;
        }
        let found = parameter(&line, "token");
        stream.write_all(PAGE.as_bytes()).await.ok();
        if let Some(token) = found {
            return Ok(token);
        }
    }
}

/// Signs the form the way the protocol asks, posts it and turns a refusal into an error.
async fn post(endpoint: &str, secret: &str, mut form: Vec<(String, String)>) -> Result<Answer> {
    form.sort_by(|left, right| left.0.cmp(&right.0));
    form.push(("api_sig".to_owned(), signature(&form, secret)));
    form.push(("format".to_owned(), "json".to_owned()));

    let answer: Answer = super::http()
        .post(endpoint)
        .form(&form)
        .send()
        .await
        .context("cannot reach the scrobbling service")?
        .json()
        .await
        .context("cannot read the scrobbling answer")?;

    if let Some(code) = answer.error {
        let message = answer.message.unwrap_or_default();
        bail!("the scrobbling service refused the request ({code}): {message}");
    }
    Ok(answer)
}

fn signature(form: &[(String, String)], secret: &str) -> String {
    let mut base = String::new();
    for (name, value) in form {
        base.push_str(name);
        base.push_str(value);
    }
    base.push_str(secret);
    format!("{:x}", Md5::digest(base.as_bytes()))
}

fn parameter(request: &str, name: &str) -> Option<String> {
    let (_, query) = request.split_whitespace().nth(1)?.split_once('?')?;
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == name).then(|| percent_decode_str(value).decode_utf8_lossy().into_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_env_takes_highest_priority() {
        let file = LastFmCredentialsFile {
            lastfm_api_key: Some("file-key".to_owned()),
            lastfm_api_secret: Some("file-secret".to_owned()),
        };
        let (k, s) = resolve_from_sources(
            Some("  env-key  ".to_owned()),
            Some(" env-secret ".to_owned()),
            file,
            Some("compile-key"),
            Some("compile-secret"),
        )
        .unwrap();
        assert_eq!(k, "env-key");
        assert_eq!(s, "env-secret");
    }

    #[test]
    fn credentials_file_overrides_compile_time_env() {
        let file = LastFmCredentialsFile {
            lastfm_api_key: Some("  file-key ".to_owned()),
            lastfm_api_secret: Some("file-secret".to_owned()),
        };
        let (k, s) = resolve_from_sources(
            Some("   ".to_owned()),
            None,
            file,
            Some("compile-key"),
            Some("compile-secret"),
        )
        .unwrap();
        assert_eq!(k, "file-key");
        assert_eq!(s, "file-secret");
    }

    #[test]
    fn falls_back_to_compile_time_env() {
        let (k, s) = resolve_from_sources(
            Some("".to_owned()),
            Some("  ".to_owned()),
            LastFmCredentialsFile {
                lastfm_api_key: Some("".to_owned()),
                lastfm_api_secret: None,
            },
            Some("compile-key"),
            Some(" compile-secret "),
        )
        .unwrap();
        assert_eq!(k, "compile-key");
        assert_eq!(s, "compile-secret");
    }

    #[test]
    fn missing_credentials_returns_clear_error() {
        let err = resolve_from_sources(
            None,
            Some("   ".to_owned()),
            LastFmCredentialsFile::default(),
            None,
            Some(""),
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("LASTFM_API_KEY"));
        assert!(err.contains("LASTFM_API_SECRET"));
        assert!(err.contains("credentials.json"));
    }

    #[test]
    fn api_sig_matches_lastfm_md5_spec() {
        let form = vec![
            ("api_key".to_owned(), "mykey".to_owned()),
            ("method".to_owned(), "auth.getSession".to_owned()),
            ("token".to_owned(), "mytoken".to_owned()),
        ];
        let sig = signature(&form, "mysecret");
        let expected = format!("{:x}", Md5::digest(b"api_keymykeymethodauth.getSessiontokenmytokenmysecret"));
        assert_eq!(sig, expected);
    }
}
