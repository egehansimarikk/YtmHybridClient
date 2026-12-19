<div align="center">

  <img width="200" alt="YTM Hybrid Logo" src="https://github.com/user-attachments/assets/975498a0-677a-4ba3-b77e-3580e16b9652" />

  <h1>YTM Hybrid</h1>

  <p>
    <strong>Native YouTube Music Desktop Client, built with Rust & GPUI 🚀</strong>
  </p>

  <p>
    <a href="https://github.com/egehansimarikk/YtmHybridClient/releases"><strong>Download Releases »</strong></a>
    <br />
    <a href="https://github.com/egehansimarikk/YtmHybridClient/issues">Report Bug</a>
    ·
    <a href="https://github.com/egehansimarikk/YtmHybridClient/issues">Request Feature</a>
  </p>

  <p>
    <a href="https://github.com/egehansimarikk/YtmHybridClient/blob/main/LICENSE">
      <img src="https://img.shields.io/badge/License-GPL--3.0-blue.svg" alt="License: GPL-3.0" />
    </a>
    <a href="https://github.com/egehansimarikk/YtmHybridClient/releases">
      <img src="https://img.shields.io/badge/Version-v0.4.4-red.svg" alt="Version 0.4.4" />
    </a>
    <a href="https://rust-lang.org">
      <img src="https://img.shields.io/badge/Made%20with-Rust-orange.svg" alt="Made with Rust" />
    </a>
  </p>

</div>

> [!NOTE]
> **YTM Hybrid is back under active development!** After a break, updates, fixes, and maintenance have officially resumed.

> [!IMPORTANT]
> **YTM Hybrid is not a piracy tool.**
>
> YTM Hybrid is not a platform for obtaining or sharing copyrighted material. We will not implement any functions that can be used to export decrypted streams, DRM licenses, content keys, or to convert protected streams into media files.
>
> YTM Hybrid is not designed to circumvent subscriptions or other restrictions put in place by YouTube Music. If the service requires a valid subscription to play back tracks, so will YTM Hybrid.
>
> Features aimed at ripping, downloading, distributing, or gaining access to protected streaming content are out of scope for the project.

## Screenshots

| Home | Playlist |
| :---: | :---: |
| ![Home page](assets/screenshots/01-home-page.png) | ![Playlist view](assets/screenshots/02-playlist-view.png) |
| **Lyrics (Fullscreen)** | **Artist** |
| ![Fullscreen lyrics view](assets/screenshots/03-lyrics-view-fullscreen.png) | ![Artist page](assets/screenshots/04-artist-page.png) |

## Features

- **YouTube Music streaming** with native ytmusic-rs integration
- **WebView authentication** using SAPISID/3PAPISID cookies
- **Advanced Spatial Audio Modes**: Acoustic stage profiles including *Subtle (Meier)*, *Studio (Monitors)*, *Front Stage (HRTF)*, *3D Surround (Wide)*, and *3D Concert Hall* with smooth six-mode weighted crossfades
- **Custom Equalizer Presets**: Integrated tuning profiles for *Harman IEM*, *Phonk*, and *Hip-Hop*
- Gapless playback with audio normalization and resilient stream error handling
- Shuffle mode and sleep timer
- Synced/karaoke lyrics with romanization support
- Scrobbling with Last.fm (credentials resolved via `LASTFM_API_KEY`/`LASTFM_API_SECRET`, local `credentials.json`, or CI compile-time secrets), ListenBrainz, Libre.fm, and Maloja
- Discord Rich Presence
- **Multi-Language Support**: Localization (`.ftl`) for English, Turkish, German, Spanish, French, Italian, Indonesian, Japanese, Russian, Ukrainian, Polish, Czech, Portuguese (Brazil), Simplified Chinese, and Albanian
- Customizable themes, fonts, icons, transparency, and blur effects
- Local file playback support
- Native performance with GPUI framework
- Cross-platform: macOS, Windows, Linux

## Installation

### Windows

#### Setup Installer (Recommended)
Download and run the [Inno Setup Installer](https://github.com/egehansimarikk/YtmHybridClient/releases/latest/download/YTMHybrid-v0.4.4-Setup.exe).

#### Portable Executable
Download the standalone `ytm-hybrid.exe` from [Releases](https://github.com/egehansimarikk/YtmHybridClient/releases/latest) and run it directly without installation.

#### Automated ZIP Archive
Download `ytm-hybrid-v0.4.4-windows-x64.zip`, extract it, and run with included scripts.

#### MSIX Package
Download both `ytm-hybrid-v0.4.4-windows-x64.msix` and `install-msix.bat` into the same folder, then double-click `install-msix.bat` to automatically trust the self-signed certificate and install the app. *(Note: Make sure your Windows system clock is synced if you encounter a certificate time error.)*

### Linux

#### Debian / Ubuntu / Linux Mint (.deb)

Download the `.deb` package from the [latest release](https://github.com/egehansimarikk/YtmHybridClient/releases/latest) and install it via `dpkg` or your desktop software manager:

```sh
sudo dpkg -i ytm-hybrid_0.4.4-1_amd64.deb
sudo apt-get install -f  # Fix any missing dependencies if needed
```

#### Generic Tarball (.tar.gz)
Download the portable .tar.gz archive, extract it, make the binary executable, and run:

```sh
tar -xzf ytm-hybrid-v0.4.4-linux-x64.tar.gz
cd ytm-hybrid-v0.4.4-linux-x64
chmod +x install.sh
./install.sh          # Use ./install.sh --uninstall to remove
```

### macOS

Download the .dmg installer (`YTM-Hybrid-v0.4.4-x64.dmg`) from Releases, open it, and drag YTM Hybrid into your Applications folder.

Since the application is not notarized with an Apple Developer certificate, macOS Gatekeeper may block the first launch. You can bypass this by Right-clicking → Open on the app, or by clearing the quarantine attribute in Terminal:

```sh
xattr -dr com.apple.quarantine "/Applications/YTM Hybrid.app"
```

## Building from Source

### Prerequisites

- Rust toolchain (edition 2024, resolver 3)
- C++ compiler (for Widevine support)
- Git

### Build Steps

```sh
git clone https://github.com/egehansimarikk/YtmHybridClient.git
cd YtmHybridClient
cargo build --release --package ytm-hybrid
```

The binary will be in `target/release/ytm-hybrid` (or `ytm-hybrid.exe` on Windows).

### Nix

```sh
nix develop                    # or direnv allow
cargo run --locked --package ytm-hybrid
```

## Credits

YTM Hybrid is built with the help of some incredible open-source projects, including:

- [Zed](https://github.com/zed-industries/zed) — provides `gpui`, their native Rust rendering stack
- [ytmusic-rs](https://github.com/sonorahq/ytmusic-rs) — YouTube Music API client library
- [Sonora](https://github.com/sonorahq/sonora) — the original multi-provider music client that inspired this project

## License

Copyright (C) 2026 Egehan Şımarık.

YTM Hybrid is free software, released under the [GNU General Public License version 3 or later](COPYING).

YTM Hybrid is an unofficial client and is not affiliated with, endorsed by, or sponsored by YouTube or Google LLC.

The binary also embeds the [Inter](https://github.com/rsms/inter) typeface (SIL Open Font License 1.1) and four interchangeable icon sets:
[Lucide](https://lucide.dev) (ISC), [Iconoir](https://iconoir.com) (MIT),
[Remix Icon](https://remixicon.com) 4.8.0 (Apache 2.0) and the
[Solar](https://www.figma.com/community/file/1166831539721848736) Linear set
(CC BY 4.0, by 480 Design). Each pack keeps its licence beside its files in
`assets/icons`. `THIRD-PARTY.md` lists every bundled dependency.

## Author

Created by [Egehan Şımarık](https://github.com/egehansimarikk) (Proje Lideri & Geliştirici)
