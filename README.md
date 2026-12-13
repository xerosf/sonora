# Sonora for YouTube Music and local files

This unofficial fork of [Sonora](https://github.com/sonorahq/sonora) plays YouTube Music and local audio files. Guest mode supports browsing, but YouTube may require sign-in for playback. You can also open a file directly or add music folders in Settings.

## Build from source

Use the Rust toolchain pinned in this repository and the [Linux build dependencies](.github/CONTRIBUTING.md). Upstream downloads and package repositories contain the full multi-service app.

```sh
cargo build --locked --package sonora
./target/debug/sonora
```

With Sonora running, use `./target/debug/sonora providers` to check the available sources and `./target/debug/sonora current` to check playback.

> [!IMPORTANT]
> **Sonora is not a piracy tool.**
>
> Sonora is not a platform for obtaining or sharing copyrighted material. We will not implement any functions that can be used to export decrypted streams, DRM licenses, content keys, or to convert protected streams into media files.
>
> Sonora is not designed to circumvent subscriptions or other restrictions put in place by music streaming platforms. If the service demands that you have a valid subscription in order to play back their tracks, so will Sonora.
>
> Features aimed at ripping, downloading, distributing, or gaining access to protected streaming content are out of scope for the project.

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
