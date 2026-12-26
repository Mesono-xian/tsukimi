<div align="center">

# Tsukimi（Windows 修复与界面魔改版）

**基于 [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi) 的个人修改版本，重点修复 Windows + Emby 日常观影痛点，并重做更克制、偏影院感的界面。**

<p>
  <a href="./README.md">English</a> ·
  <a href="./README_ZH.md"><strong>简体中文</strong></a>
</p>

<p>
  <a href="https://github.com/tsukinaha/tsukimi"><img alt="Upstream" src="https://img.shields.io/badge/上游项目-tsukinaha%2Ftsukimi-5b7cfa?style=flat-square&logo=github&logoColor=white"></a>
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/badge/协议-GPL--3.0-e05d75?style=flat-square&logo=gnu&logoColor=white"></a>
  <img alt="Platform" src="https://img.shields.io/badge/平台-Windows%20(MSYS2%20UCRT64)%20%7C%20Linux-2ea44f?style=flat-square">
</p>

</div>

---

## 实机截图

<p align="center">
  <img src="./docs/preview-home.jpg" alt="首页轮播" width="100%" />
  <br />
  <sub>首页 — 全幅剧照轮播与居中放大的 Emby ClearLogo 艺术字</sub>
</p>

<p align="center">
  <img src="./docs/preview-detail.jpg" alt="剧集详情页" width="100%" />
  <br />
  <sub>详情页 — 全宽剧照、官方 ClearLogo、评分与规格微章，以及横向 16:9 分集卡片栏</sub>
</p>

<p align="center">
  <img src="./docs/preview-player.jpg" alt="播放器控制层" width="100%" />
  <br />
  <sub>播放器界面 — 清爽无框顶栏（自动展示 ClearLogo）与居中悬浮烟熏玻璃控制坞</sub>
</p>

<p align="center">
  <img src="./docs/preview-playback.jpg" alt="全屏观影效果" width="100%" />
  <br />
  <sub>全屏播放 — 原生 mpv gpu-next 渲染与外挂字幕呈现</sub>
</p>

---

## 为什么会有这个魔改版

原版 [Tsukimi](https://github.com/tsukinaha/tsukimi) 底层使用 `libmpv`（`gpu-next` + DirectComposition），在 Windows 上看夜景和 HDR 片源时的暗部细节与色调映射非常出色。但在上游刚恢复 Windows 支持后，配合 Emby 日常使用还存在几个比较影响体验的小毛病，例如 WebP 海报整页破图、播放页看不到全部外挂字幕、以及部分页面信息排布不够舒展。

这个分支在**完全保留原版 mpv 渲染管线与画质表现**的前提下，修补了 Windows / Emby 兼容性问题，并参考 Apple TV+ 与 iOS 端 Rex 播放器的克制审美，重构了首页、详情页与播放器控制层。

---

## 相对上游的主要改动

### Windows 与 Emby 问题修复
- **全站 WebP 图片解码兜底**：在非 Linux 平台引入纯 Rust `image` 解码兜底，覆盖首页海报、背景剧照、详情页 ClearLogo 艺术字、账号头像、进度条缩略图与底部音乐封面，解决 Emby / 反代 CDN 下发 WebP 导致的破图或空白问题。
- **播放页外挂字幕完整列表与索引修复**：修正流查找逻辑，改为按 `MediaStream.index` 精确匹配而非误用数组下标；将服务器挂载的全部外挂字幕直接展示在播放页字幕菜单中，支持点击按需加载并保留可读标题与语言标识。
- **更充分利用 Emby 原生元数据**：补全 `CriticRating`（烂番茄新鲜度）与视频/音频技术字段（`VideoRange`、`VideoRangeType`、`ColorTransfer`、`Profile`）解析，直接渲染 `4K`、`Dolby Vision`、`HDR10`、`HEVC`、`Dolby Atmos`、`5.1/7.1` 等规格微章。

### 界面与交互重构
- **首页全幅轮播与继续观看**：
  - 将原有的斜切手风琴轮播重做为全幅单画面影院 Hero 轮播，按当前窗口高度动态撑满，让「继续观看」一行正好停在默认首屏最下方。
  - 去掉轮播区冗长简介，居中放大展示 **Emby 官方 ClearLogo 艺术字**，支持每 5 秒平滑自动轮播（鼠标悬停暂停），并在刷新首页时自动换一批轮播剧目。
  - 在轮播下方独立增设一行 16:9 横版「继续观看」进度条卡片。
- **影视详情页**：
  - 有高清剧照（Backdrop）的剧集和电影不再在左侧叠加突兀的小竖版海报，让整幅剧照与 ClearLogo 艺术字成为首屏主角。
  - 取消原先占掉右侧 30% 宽度的分集侧边栏，改为横向滚动的 **16:9 分集卡片栏**，直接放在「视频/字幕规格栏」下方、「演员」栏上方（完整保留选季、搜集数、观看进度与快捷播放）。
- **播放器界面**：
  - 顶部栏保持清爽无框悬浮在柔和暗色渐变上，不再套多余玻璃框；左上角自动拉取并展示当前剧集/电影的 **Emby ClearLogo**（无 Logo 时自动回落文字标题）。
  - 底部重做为居中悬浮的烟熏玻璃控制坞，显隐动画提速至 `260ms`，并统一了字幕、音轨、音量与弹幕弹窗的圆角玻璃视觉。
- **深浅模式与细节打磨**：
  - 严格克制毛玻璃的使用范围，深色与浅色模式随 Windows 系统自动切换。
  - 修复未播放音乐时底部折叠音乐栏在页面最底端残留一条突兀白线的问题。
  - 针对 `MiSans` 静态字重（正文默认 Medium 500）调校排版，未安装时自动回落系统无衬线字体。

---

## 可选字体配置（Windows 便携版）

出于字体授权合规考虑，本仓库**不包含**任何专有字体文件。Windows 便携版默认启用自带的 FreeType / Fontconfig（`etc/fonts/`），如果你希望获得与本地构建一致的字体效果：

1. 前往小米官方字体页面下载 **MiSans**（或任意你喜欢的静态多字重无衬线字体）。
2. 将 `MiSans-Regular.ttf`、`MiSans-Medium.ttf`、`MiSans-Semibold.ttf`、`MiSans-Bold.ttf` 放进 `<程序目录>/share/fonts/`（建议不要放入 `Normal` 或 `Thin`，以免正文字重偏细）。
3. 在 `<程序目录>/etc/fonts/local.conf` 中引入相对目录 `../../share/fonts` 并将 `MiSans` 设为 `sans-serif` 首选字体。

不配置字体也能正常运行，会自动回落至 `Microsoft YaHei UI` 或系统默认字体。

---

## Windows 本地构建（MSYS2 UCRT64）

构建流程与上游 [.github/workflows/build_windows.yml](./.github/workflows/build_windows.yml) 保持一致：

1. 在 MSYS2 `UCRT64` 环境中安装 GTK4、libadwaita、GStreamer、`blueprint-compiler`、`meson`、`ninja`、Rust（`x86_64-pc-windows-gnu`）以及最新版 `libmpv`。
2. 编译带 D3D12 与 DirectComposition 补丁的 `libgtk-4-1.dll`：
   ```bash
   bash windows/scripts/build-patched-gtk4.sh \
     windows/.gtk4-cache \
     windows/patches/gtk4-win32-dcomp-dxgi-perf.patch \
     windows/patches/gtk4-win32-d3d12-renderer.patch
   ```
3. 编译 Release 可执行文件：
   ```bash
   cargo build --bin tsukimi --release
   ```

Linux 发行版安装、`mpv.conf` 调优以及上游交流群请参考原项目 [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi)。

---

## 说明与致谢

- **AI 辅助声明**：本魔改版的代码修改、界面布局调整与 README 文字润色均借助 **Gemini Neon** 协作完成，并在 Windows 实机环境完成编译与测试验证。
- **感谢上游**：本项目核心架构、GTK4/libadwaita 工程基础、Windows D3D12/DirectComposition 补丁以及 `mutsumi` mpv 集成均来自 [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi) 及其贡献者。
- **核心依赖**：[GTK4-RS](https://github.com/gtk-rs/gtk4-rs)、[libadwaita](https://gitlab.gnome.org/GNOME/libadwaita/)、[mpv](https://github.com/mpv-player/mpv)。

## 开源协议

本项目遵循原仓库的 **GNU General Public License v3.0（GPLv3）** 协议开源，详见 [LICENSE](./LICENSE)。
