<div align="center">

# Tsukimi (Windows & UI Mod)

**A personal fork of [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi) focused on Windows daily-driver fixes and a cleaner, cinema-first interface.**

<p>
  <a href="./README.md"><strong>English</strong></a> ·
  <a href="./README_ZH.md">简体中文</a>
</p>

<p>
  <a href="https://github.com/tsukinaha/tsukimi"><img alt="Upstream" src="https://img.shields.io/badge/Upstream-tsukinaha%2Ftsukimi-5b7cfa?style=flat-square&logo=github&logoColor=white"></a>
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/badge/License-GPL--3.0-e05d75?style=flat-square&logo=gnu&logoColor=white"></a>
  <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20(MSYS2%20UCRT64)%20%7C%20Linux-2ea44f?style=flat-square">
</p>

</div>

---

## Screenshots

<p align="center">
  <img src="./docs/preview-home.jpg" alt="Home Hero Carousel" width="100%" />
  <br />
  <sub>Home — full-bleed hero carousel with centered Emby ClearLogo</sub>
</p>

<p align="center">
  <img src="./docs/preview-detail.jpg" alt="Series Detail Page" width="100%" />
  <br />
  <sub>Detail page — unobstructed backdrop, ClearLogo, ratings, technical specs, and horizontal 16:9 episode strip</sub>
</p>

<p align="center">
  <img src="./docs/preview-player.jpg" alt="Player OSD" width="100%" />
  <br />
  <sub>Player OSD — borderless top bar with ClearLogo and floating smoked-glass bottom dock</sub>
</p>

<p align="center">
  <img src="./docs/preview-playback.jpg" alt="Fullscreen Playback" width="100%" />
  <br />
  <sub>Fullscreen playback — mpv gpu-next rendering with external subtitle support</sub>
</p>

---

## Why this fork exists

[Tsukimi](https://github.com/tsukinaha/tsukimi) brings `libmpv` (`gpu-next` + DirectComposition) to Jellyfin and Emby with noticeably better dark-scene shadow detail and HDR tone mapping than many mainstream players on Windows. After upstream brought back Windows support, a few rough edges still got in the way of everyday Emby viewing—most notably broken WebP posters, missing external subtitles in the player menu, and a few crowded layouts.

This fork keeps upstream's `mpv` rendering pipeline untouched while fixing those Windows/Emby issues and reworking the home, detail, and player interfaces toward a calmer, Apple TV+ / iOS Rex–inspired look.

---

## What's changed compared to upstream

### Windows & Emby Fixes
- **Full WebP decoding fallback on non-Linux platforms**: Added a pure-Rust `image` decoding fallback across posters, backgrounds, avatars, trickplay thumbnails, detail backdrops, ClearLogos, and the music toolbar cover so Emby/CDN WebP artwork renders reliably on Windows.
- **Complete external subtitle list & `stream.index` fix**: Fixed stream lookup so it matches by `MediaStream.index` instead of array position, and listed all server-side external subtitles directly inside the in-player subtitle menu with on-demand loading and proper title/language labels.
- **Richer Emby metadata**: Parsed `CriticRating` (Rotten Tomatoes) and video/audio stream range & profile fields (`VideoRange`, `VideoRangeType`, `ColorTransfer`, `Profile`) to render clean `4K`, `Dolby Vision`, `HDR10`, `HEVC`, `Dolby Atmos`, and `5.1/7.1` badges.

### UI & Layout Refinements
- **Home Hero & Continue Watching**:
  - Replaced the diagonal slice banner with a full-bleed single-frame hero carousel that dynamically sizes itself to keep the **Continue Watching** shelf anchored cleanly at the bottom of the first screen.
  - Centered enlarged **Emby ClearLogo** artwork with a 5-second hover-pausing loop, and automatically rotates to a fresh batch of titles whenever the home page is refreshed.
  - Separated **Continue Watching** into its own horizontal 16:9 progress-bar shelf right below the hero.
- **Detail Page**:
  - Removed the redundant small side poster on items that already have a full-bleed backdrop, letting the artwork and Emby ClearLogo lead the page.
  - Replaced the right-hand 30% episode sidebar with a horizontal 16:9 episode strip placed directly under the video/subtitle selector row and above the cast section (keeping season switching, episode search, progress bars, and quick play).
- **Video Player**:
  - Kept the top bar clean and borderless over a subtle top vignette, displaying the show/movie's **Emby ClearLogo** next to the back button (falling back to text when no logo exists).
  - Rebuilt the bottom controls into a centered floating smoked-glass dock with a snappy 260ms reveal and unified floating glass popovers for subtitles, audio tracks, volume, and danmaku.
- **Theme & Typography**:
  - Follows Windows light/dark system appearance automatically while keeping glass effects restrained to floating overlays.
  - Fixed a visual glitch where the collapsed bottom music bar left a faint horizontal line at the bottom edge of pages.
  - Tuned CSS typography for `MiSans` (Medium body weight) with graceful fallback to system UI fonts.

---

## Optional Font Setup (Windows Portable)

This repository does **not** bundle proprietary font binaries. On Windows, Tsukimi uses its bundled FreeType/Fontconfig setup (`etc/fonts/`), so if you want the exact typography used in local builds:

1. Download **MiSans** from Xiaomi's official font page (or any static-weight sans-serif font you prefer).
2. Place `MiSans-Regular.ttf`, `MiSans-Medium.ttf`, `MiSans-Semibold.ttf`, and `MiSans-Bold.ttf` into `<app-root>/share/fonts/`.
3. Add a `<app-root>/etc/fonts/local.conf` referencing `../../share/fonts` with `MiSans` preferred for `sans-serif`.

If you skip this step, the app falls back cleanly to `Microsoft YaHei UI` / your system sans-serif font.

---

## Building on Windows (MSYS2 UCRT64)

Follow the upstream Windows workflow in [.github/workflows/build_windows.yml](./.github/workflows/build_windows.yml):

1. Set up an MSYS2 `UCRT64` environment with GTK4, libadwaita, GStreamer, `blueprint-compiler`, `meson`, `ninja`, Rust (`x86_64-pc-windows-gnu`), and nightly `libmpv`.
2. Build the patched `libgtk-4-1.dll` (D3D12 + DirectComposition underlay):
   ```bash
   bash windows/scripts/build-patched-gtk4.sh \
     windows/.gtk4-cache \
     windows/patches/gtk4-win32-dcomp-dxgi-perf.patch \
     windows/patches/gtk4-win32-d3d12-renderer.patch
   ```
3. Build the release binary:
   ```bash
   cargo build --bin tsukimi --release
   ```

For Linux installation, `mpv.conf` configuration, and upstream community channels, please see the upstream project at [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi).

---

## Disclosure & Credits

- **AI Assistance**: Code modifications, layout refactoring, and documentation wording in this fork were developed with the assistance of **Gemini Neon**, then built and verified locally on Windows.
- **Upstream**: All core architecture, GTK4/libadwaita engineering, Windows D3D12/DirectComposition patches, and `mutsumi` mpv integration belong to [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi) and its contributors.
- **Core Dependencies**: [GTK4-RS](https://github.com/gtk-rs/gtk4-rs), [libadwaita](https://gitlab.gnome.org/GNOME/libadwaita/), [mpv](https://github.com/mpv-player/mpv).

## License

This project remains licensed under the **GNU General Public License v3.0** — see [LICENSE](./LICENSE) for details.
