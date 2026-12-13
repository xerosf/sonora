# Sonora for YouTube Music and local files

This unofficial fork of [Sonora](https://github.com/sonorahq/sonora) plays YouTube Music and local audio files. Guest mode supports browsing, but YouTube may require sign-in for playback. You can also open a file directly or add music folders in Settings.

## What changed

On December 13, 2026, [xerosf](https://github.com/xerosf) modified [Sonora 0.53.0](https://github.com/sonorahq/sonora/tree/17f89243016a5de3fe2b9241c39ca1f4f11e2103) to keep only YouTube Music and local playback. The fork removes the other streaming providers, internet radio and external lyrics services. It retains Sonora’s name and icon, and checks this fork for releases. The upstream project does not publish or support these builds.

## Install on Linux

Download `sonora-linux-x86_64.tar.gz` and `SHA256SUMS` from [this fork’s latest release](https://github.com/xerosf/sonora/releases/latest). The build was tested on Fedora 45 x86-64. It uses system libraries and needs a Vulkan driver. Browser sign-in uses WebKitGTK.

Quit Sonora and run these commands in the download folder.

```sh
sha256sum -c SHA256SUMS &&
tar -xzf sonora-linux-x86_64.tar.gz &&
./sonora-linux-x86_64/install.sh
```

The installer replaces `~/.local/bin/sonora` and installs the desktop entry and icons for your user. It shares settings and account data with upstream Sonora. Open **Sonora** from the application menu or run `~/.local/bin/sonora`.

## Build from source

Run [Build Sonora for Linux x86-64](https://github.com/xerosf/sonora/actions/workflows/linux-fork.yml) from the Actions tab to build the archive and checksum on GitHub. The workflow checks the installer and uploads the files as a run artifact. Publishing a release is a separate step.

Use the pinned Rust toolchain and the [Linux build dependencies](.github/CONTRIBUTING.md#building).

```sh
cargo build --release --locked --package sonora
./target/release/sonora
```

With Sonora running, use `./target/release/sonora providers` to list streaming accounts and `./target/release/sonora current` to check playback.

> [!IMPORTANT]
> **Sonora is not a piracy tool.**
>
> Sonora is not a platform for obtaining or sharing copyrighted material. We will not implement any functions that can be used to export decrypted streams, DRM licenses, content keys, or to convert protected streams into media files.
>
> Sonora is not designed to circumvent subscriptions or other restrictions put in place by music streaming platforms. If the service demands that you have a valid subscription in order to play back their tracks, so will Sonora.
>
> Features aimed at ripping, downloading, distributing, or gaining access to protected streaming content are out of scope for the project.

### Optimize for this Linux machine

Quit Sonora, then run `rustup component add llvm-tools-preview` and `./scripts/build-pgo.sh` in the build environment. The script builds twice. When the training window opens, play music and browse your library as usual, then press Ctrl+Q. The session uses your normal Sonora profile.

The second build uses the collected execution counts and targets this CPU. Run it with `./target/pgo/sonora`. The script leaves your installed app and the portable release build unchanged. Use the portable build when distributing Sonora to other machines.

## Translations

<!-- i18n:start -->

| Language | Translated | Coverage |
| --- | --- | --- |
| English (`en-US`) | 1685/1685 | 100% |
| Deutsch (`de`) | 1440/1685 | 85% |
| Español (`es`) | 1685/1685 | 100% |
| Català (`ca`) | 1447/1685 | 86% |
| Français (`fr`) | 1414/1685 | 84% |
| Italiano (`it`) | 1414/1685 | 84% |
| Bahasa Indonesia (`id`) | 1599/1685 | 95% |
| 日本語 (`ja`) | 1414/1685 | 84% |
| 한국어 (`ko`) | 1685/1685 | 100% |
| Русский (`ru`) | 1485/1685 | 88% |
| Українська (`uk`) | 1433/1685 | 85% |
| Polski (`pl`) | 1414/1685 | 84% |
| Čeština (`cs`) | 1515/1685 | 90% |
| Português (Brasil) (`pt-BR`) | 1414/1685 | 84% |
| Português (Portugal) (`pt-PT`) | 1414/1685 | 84% |
| 简体中文 (`zh-CN`) | 1414/1685 | 84% |
| 繁體中文 (`zh-TW`) | 1684/1685 | 100% |
| Türkçe (`tr`) | 1664/1685 | 99% |
| Shqip (`sq`) | 1414/1685 | 84% |
| Tiếng Việt (`vi`) | 1414/1685 | 84% |
| فارسی (`fa`) | 1511/1685 | 90% |

<!-- i18n:end -->

## Credits

Sonora is built with the help of some incredible open-source projects, including:

- [Zed](https://github.com/zed-industries/zed) — a wonderful editor (~~ab~~)used by all core team members. Conveniently provides `gpui` — their native Rust rendering stack.
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) — certain YouTube ideas implemented in [ytmusic-rs](https://github.com/sonorahq/ytmusic-rs) :)

## License

Copyright (C) 2026 Sonora Contributors.

Sonora is free software, released under the [GNU General Public License version
3 or later](COPYING).

Sonora is an unofficial client.

The binary also embeds the [Inter](https://github.com/rsms/inter) typeface (SIL
Open Font License 1.1) and four interchangeable icon sets:
[Lucide](https://lucide.dev) (ISC), [Iconoir](https://iconoir.com) (MIT),
[Remix Icon](https://remixicon.com) 4.8.0 (Apache 2.0) and the
[Solar](https://www.figma.com/community/file/1166831539721848736) Linear set
(CC BY 4.0, by 480 Design). Each pack keeps its licence beside its files in
`assets/icons`. [`docs/THIRD-PARTY.md`](docs/THIRD-PARTY.md) lists every bundled dependency.
