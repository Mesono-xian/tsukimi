<div align="center">

# Tsukimi — Windows x64 Mod

**A personal fork of [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi) tuned for daily Emby & Jellyfin viewing on Windows.**

<p>
  <a href="./README.md"><strong>English</strong></a> ·
  <a href="./README_ZH.md">简体中文</a>
</p>

<p>
  <a href="https://github.com/Mesono-xian/tsukimi/releases/latest"><img alt="Download Windows x64" src="https://img.shields.io/badge/Download-Windows%20x64%20(EXE%20%2F%20ZIP)-2563eb?style=for-the-badge&logo=windows&logoColor=white"></a>
</p>

<p>
  <a href="https://github.com/Mesono-xian/tsukimi/releases/latest"><img alt="Latest Release" src="https://img.shields.io/github/v/release/Mesono-xian/tsukimi?style=flat-square&label=Release&color=16a34a"></a>
  <a href="https://github.com/tsukinaha/tsukimi"><img alt="Upstream" src="https://img.shields.io/badge/Upstream-tsukinaha%2Ftsukimi-5b7cfa?style=flat-square&logo=github&logoColor=white"></a>
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/badge/License-GPL--3.0-e05d75?style=flat-square&logo=gnu&logoColor=white"></a>
</p>

</div>

---

## Screenshots

<p align="center">
  <img src="./docs/preview-home.jpg" alt="Home Hero Carousel" width="100%" />
  <br />
  <sub>Home — full-bleed hero banner with centered Emby ClearLogo</sub>
</p>

<p align="center">
  <img src="./docs/preview-detail.jpg" alt="Series Detail Page" width="100%" />
  <br />
  <sub>Detail page — full-width backdrop, ClearLogo, ratings, media specs, and horizontal 16:9 episode strip</sub>
</p>

<p align="center">
  <img src="./docs/preview-player.jpg" alt="Player OSD" width="100%" />
  <br />
  <sub>Player OSD — borderless top bar with ClearLogo and centered smoked-glass bottom dock</sub>
</p>

<p align="center">
  <img src="./docs/preview-playback.jpg" alt="Fullscreen Playback" width="100%" />
  <br />
  <sub>Fullscreen playback — mpv gpu-next rendering with external subtitle support</sub>
</p>

---

## Download (Windows x64)

Prebuilt Windows 64-bit packages are available on the [Releases](https://github.com/Mesono-xian/tsukimi/releases/latest) page:

| Package | Best for | Notes |
| --- | --- | --- |
| **`tsukimi-*-win64-setup.exe`** | Standard installation | Bilingual (English / 简体中文) installer with Start Menu & Desktop shortcuts and uninstaller |
| **`tsukimi-*-win64-portable.zip`** | Portable / no install | Extract anywhere and run `tsukimi-win64\bin\tsukimi.exe` |

> Both packages ship with the upstream D3D12 + DirectComposition patched `libgtk-4-1.dll` and nightly `libmpv-2.dll` (`gpu-next`).

---

## Why I made this fork

I picked up [Tsukimi](https://github.com/tsukinaha/tsukimi) right after upstream restored Windows support because `libmpv` (`gpu-next` + DirectComposition) handles dark scenes and HDR tone mapping noticeably better than most Windows players I tried—shadow detail stays intact instead of crushing to flat black.

When using it daily with an Emby server on Windows, a few rough spots got in the way: WebP posters wouldn't load, only one external subtitle showed up in the player menu, and parts of the UI felt a bit cramped. This fork keeps upstream's `mpv` rendering pipeline as-is while fixing those Windows/Emby issues and reworking the layout with a cleaner, Apple TV+ / iOS Rex–inspired feel.

---

## Changes from upstream

### Windows & Emby Fixes
- **WebP image fallback on non-Linux**: Added a pure-Rust `image` fallback across posters, backdrops, ClearLogos, avatars, trickplay thumbnails, and the music bar cover so Emby/CDN WebP images load reliably on Windows.
- **Full external subtitle list & stream index fix**: Matched subtitle streams by `MediaStream.index` instead of slice position, and exposed every server-side external subtitle directly in the player's subtitle menu with on-demand loading and readable title/language labels.
- **More Emby metadata on screen**: Added parsing for `CriticRating` (Rotten Tomatoes) along with `VideoRange`, `VideoRangeType`, `ColorTransfer`, and `Profile` so `4K`, `Dolby Vision`, `HDR10`, `HEVC`, `Dolby Atmos`, and `5.1/7.1` badges show up automatically from your server's existing metadata.

### Interface & Layout
- **Home**: Replaced the diagonal slice header with a full-bleed hero carousel sized to keep **Continue Watching** sitting cleanly at the bottom of the first screen. ClearLogos are enlarged and centered, slides advance every 5 seconds (pausing on hover), and refreshing the home page rotates in a fresh batch. **Continue Watching** now lives in its own horizontal 16:9 shelf below the hero.
- **Detail page**: Dropped the extra side poster on movies and shows that already have a full backdrop, and moved the episode list out of the 30% right sidebar into a horizontal 16:9 strip directly under the video/subtitle selectors and above the cast row.
- **Player**: Removed the boxy pills from the top bar so controls sit directly over a soft top fade, with the show/movie's **Emby ClearLogo** next to the back button. The bottom controls now sit in a centered floating smoked-glass dock with a quicker 260ms reveal and matching popovers for subtitles, audio, volume, and danmaku.
- **Theme & polish**: Follows Windows light/dark mode automatically while keeping glass effects limited to floating overlays. Also fixed the faint horizontal line that the hidden bottom music bar used to leave at the bottom of pages.

---

## Optional Font Setup (Windows)

No proprietary font files are included in this repository or its Releases. Because Windows builds use bundled FreeType/Fontconfig (`etc/fonts/`), you can match the screenshot typography in a minute:

1. Download **MiSans** from Xiaomi's official font page (or any static-weight sans-serif font you like).
2. Copy `MiSans-Regular.ttf`, `MiSans-Medium.ttf`, `MiSans-Semibold.ttf`, and `MiSans-Bold.ttf` into `<app-root>/share/fonts/`.
3. Drop a `<app-root>/etc/fonts/local.conf` that loads `../../share/fonts` and prefers `MiSans` for `sans-serif`.

Without custom fonts, the app falls back to `Microsoft YaHei UI` / your default system font.

---

## Building from Source (Windows · MSYS2 UCRT64)

The build follows upstream's [.github/workflows/build_windows.yml](./.github/workflows/build_windows.yml):

1. Prepare an MSYS2 `UCRT64` environment with GTK4, libadwaita, GStreamer, `blueprint-compiler`, `meson`, `ninja`, Rust (`x86_64-pc-windows-gnu`), and nightly `libmpv`.
2. Build the patched `libgtk-4-1.dll`:
   ```bash
   bash windows/scripts/build-patched-gtk4.sh \
     windows/.gtk4-cache \
     windows/patches/gtk4-win32-dcomp-dxgi-perf.patch \
     windows/patches/gtk4-win32-d3d12-renderer.patch
   ```
3. Compile the release binary:
   ```bash
   cargo build --bin tsukimi --release
   ```

For Linux packages, `mpv.conf` tuning, and community links, please visit the upstream repository at [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi).

---

## Notes & Credits

- **AI Assistance**: Code edits, layout changes, and README wording in this fork were done with the help of **Gemini Neon**, then compiled and tested locally on Windows.
- **Upstream**: All core engineering, GTK4/libadwaita architecture, Windows D3D12/DirectComposition patches, and `mutsumi` mpv integration belong to [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi) and its contributors.
- **Built with**: [GTK4-RS](https://github.com/gtk-rs/gtk4-rs), [libadwaita](https://gitlab.gnome.org/GNOME/libadwaita/), [mpv](https://github.com/mpv-player/mpv).

## Disclaimer

This application is a media player client only—it does not host, provide, or distribute any media content, and has no affiliation with any content providers. All film/TV stills, artwork, logos, and trademarks shown in the screenshots remain the property of their respective copyright holders and are used solely to illustrate the player interface.

## License

Licensed under the **GNU General Public License v3.0 (GPLv3)** — see [LICENSE](./LICENSE).
