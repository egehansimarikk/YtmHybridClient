# Changelog

All notable changes to YTM Hybrid will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.4] - 2026-12-19

### Added

- Prioritized Last.fm API credential resolution (`LASTFM_API_KEY`/`LASTFM_API_SECRET` runtime env vars, local `credentials.json`, and compile-time `option_env!` secrets for CI releases)
- `credentials.example.json` template and `.gitignore` protection for `credentials.json` and `.env`
- Missing Turkish (`tr`) localization keys including `wake-reason`, `runtime-hours`, tray, profile, and scrobbling strings
- Diagnostic logging for early/failed decoder endings in `crates/music/src/engine.rs` and `crates/music/src/youtube/playback.rs`

### Fixed

- Silent stream error fallthrough in `crates/music/src/engine.rs`: failed streams now emit `PlaybackEvent::Unavailable` instead of being misreported as `PlaybackEvent::Ended`
- Last.fm `Connect` flow in Settings now skips the manual API key modal when credentials are already resolved
- Smooth six-mode weighted crossfades in `crates/music/src/spatial.rs` preventing mid-fade mode switch discontinuities
- Invalid Fluent translation keys (`get-YTM Hybrid`, `settings-discord-name-YTM Hybrid`, `zh-CN` `mode_detail`, and misprefixed `settings-spatial-audio-*` mode keys)
- Rebranded leftover user-facing `Sonora` strings (scrobble callback HTML, macOS app menu, ListenBrainz client name, HTTP `User-Agent`, Linux install link) to `YTM Hybrid`
- Silenced pre-existing `dead_code` warnings in `crates/music/src/sink.rs` and `crates/music/src/stream.rs`

### Changed

- Wired `LASTFM_API_KEY` and `LASTFM_API_SECRET` repository secrets into GitHub Actions build steps
- Bumped workspace, packaging scripts, installer, and release workflow versions to `0.4.4`

## [0.2.0] - 2026-10-23

### Changed

- Spatial Audio simplified to BitChord-style BS2B Binaural Crossfeed
- Removed Custom HRTF and Dolby Atmos Passthrough modes
- Removed SpatialAudioProcessor wrapper from audio pipeline
- rodio now receives raw PCM directly from decoder

## [0.1.0] - 2026-10-20

### Added

- Initial release of YTM Hybrid - Native YouTube Music Desktop Client
- YouTube Music streaming with WebView authentication (SAPISID/3PAPISID cookie-based)
- Native ytmusic-rs implementation for YouTube Music API integration
- Gapless playback with audio normalization
- Synced/karaoke lyrics support from YouTube Music and LRCLIB
- Scrobbling with LastFM, ListenBrainz, LibreFM, and Maloja
- Discord Rich Presence integration
- Customizable themes, fonts, icons, transparency, and blur effects
- Cross-platform support: macOS, Windows, Linux
- Native GPUI-based UI built with Rust
- Local file playback support
- Queue management with shuffle and repeat modes
- Sleep timer functionality

[Unreleased]: https://github.com/egehansimarikk/YtmHybridClient/compare/v0.4.4...HEAD
[0.4.4]: https://github.com/egehansimarikk/YtmHybridClient/releases/tag/v0.4.4
[0.2.0]: https://github.com/egehansimarikk/YtmHybridClient/releases/tag/v0.2.0
[0.1.0]: https://github.com/egehansimarikk/YtmHybridClient/releases/tag/v0.1.0
