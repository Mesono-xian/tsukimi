<div align="center">

# Tsukimi — Windows x64 魔改版

**基于 [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi) 的个人日用分支，修补了 Windows + Emby 的几个常见坑，并按更耐看的影院风格重做了界面。**

<p>
  <a href="./README.md">English</a> ·
  <a href="./README_ZH.md"><strong>简体中文</strong></a>
</p>

<p>
  <a href="https://github.com/Mesono-xian/tsukimi/releases/latest"><img alt="下载 Windows x64" src="https://img.shields.io/badge/下载-Windows%20x64%20(安装版%20%2F%20免安装版)-2563eb?style=for-the-badge&logo=windows&logoColor=white"></a>
</p>

<p>
  <a href="https://github.com/Mesono-xian/tsukimi/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/Mesono-xian/tsukimi?style=flat-square&label=Release&color=16a34a"></a>
  <a href="https://github.com/tsukinaha/tsukimi"><img alt="上游项目" src="https://img.shields.io/badge/上游-tsukinaha%2Ftsukimi-5b7cfa?style=flat-square&logo=github&logoColor=white"></a>
  <a href="./LICENSE"><img alt="开源协议" src="https://img.shields.io/badge/协议-GPL--3.0-e05d75?style=flat-square&logo=gnu&logoColor=white"></a>
</p>

</div>

---

## 实机截图

<p align="center">
  <img src="./docs/preview-home.jpg" alt="首页轮播" width="100%" />
  <br />
  <sub>首页 — 全幅剧照轮播，居中放大展示 Emby 官方 ClearLogo</sub>
</p>

<p align="center">
  <img src="./docs/preview-detail.jpg" alt="剧集详情页" width="100%" />
  <br />
  <sub>详情页 — 全宽剧照、ClearLogo、评分与视频规格徽章，以及横向 16:9 分集栏</sub>
</p>

<p align="center">
  <img src="./docs/preview-player.jpg" alt="播放器控制层" width="100%" />
  <br />
  <sub>播放器界面 — 无框顶栏自动显示 ClearLogo，底部为居中悬浮烟熏玻璃控制坞</sub>
</p>

<p align="center">
  <img src="./docs/preview-playback.jpg" alt="全屏观影效果" width="100%" />
  <br />
  <sub>全屏播放 — 原生 mpv gpu-next 渲染，支持服务器外挂字幕实时切换</sub>
</p>

---

## 直接下载（仅 Windows 64 位）

前往 [Releases 页面](https://github.com/Mesono-xian/tsukimi/releases/latest) 即可获取打包好的成品，无需自己折腾编译：

| 文件 | 适用场景 | 说明 |
| --- | --- | --- |
| **`tsukimi-*-win64-setup.exe`** | 常规安装 | 支持简体中文 / 英文安装向导，自动创建开始菜单、桌面快捷方式与卸载程序 |
| **`tsukimi-*-win64-portable.zip`** | 绿色免安装 | 解压到任意目录，直接运行 `tsukimi-win64\bin\tsukimi.exe` |

> 两个包均已内置上游带 D3D12 与 DirectComposition 补丁的 `libgtk-4-1.dll` 以及最新版 `libmpv-2.dll`（`gpu-next`）。

---

## 折腾这个分支的初衷

上游恢复 Windows 支持后试了一圈，Tsukimi 底层这套 `libmpv`（`gpu-next` + DirectComposition）的画面表现确实很扎实——看古装剧或暗场多的电影时，暗部灰阶不会糊成一坨死黑，HDR 色调映射也很克制。

但真拿它连 Emby 当主力播放器用，刚上手还是撞上了几个挺影响体验的问题：WebP 海报大片破图、播放界面选不到服务器上挂载的全部外挂字幕、部分页面排版也偏拥挤。这个分支**没有动原版的 mpv 渲染管线**，主要把这几处 Windows / Emby 的坑填平，再顺手参考 Apple TV+ 和 iOS 端 Rex 播放器的克制风格，把首页、详情页和播放器界面重新理顺了一遍。

---

## 相比原版改了哪些地方

### Windows 与 Emby 问题修复
- **补齐 WebP 图片解码**：在非 Linux 平台加入纯 Rust `image` 解码兜底，覆盖海报、背景剧照、ClearLogo、头像、进度条缩略图和底部音乐封面，不再因为 Emby 或反代 CDN 返回 WebP 而破图。
- **播放页完整列出外挂字幕**：修正流查找逻辑，改为按 `MediaStream.index` 精确匹配而不是拿它当数组下标；服务器上的全部外挂字幕现在都会直接出现在播放页字幕菜单里，点哪条就实时加载哪条，标题和语言也能正常显示。
- **把 Emby 已有元数据用足**：补上 `CriticRating`（烂番茄新鲜度）和音视频流字段（`VideoRange`、`VideoRangeType`、`ColorTransfer`、`Profile`）解析，直接生成 `4K`、`Dolby Vision`、`HDR10`、`HEVC`、`Dolby Atmos`、`5.1/7.1` 等规格微章，无需额外请求第三方接口。

### 界面与交互调整
- **首页**：把原来的斜切手风琴轮播换成了全幅单图影院轮播，按当前窗口高度自动算尺寸，让「继续观看」正好停在默认首屏最下面；去掉多余简介文字，居中放大 ClearLogo，每 5 秒平滑切换（鼠标放上去会暂停），刷新首页时自动换一批剧目；「继续观看」单独成一行 16:9 横版进度条卡片放在轮播下方。
- **详情页**：有高清剧照的影视剧不再在左侧硬塞一张小竖版海报，把视觉焦点还给整幅剧照和 ClearLogo；取消占掉右侧三成宽度的分集侧边栏，改成横向滚动的 16:9 分集卡片栏，直接摆在视频/字幕选择栏下面、演员栏上面（选季、搜索、进度条和快捷播放都保留）。
- **播放器**：去掉顶栏左右多余的玻璃框，让控件直接清爽地浮在柔和暗色渐变上，左上角自动拉取并展示剧集/电影的 ClearLogo；底部改为居中悬浮的烟熏玻璃控制坞，显隐动画提速到 `260ms`，字幕、音轨、音量和弹幕弹窗也统一收口成圆角玻璃浮层。
- **深浅模式与细节**：毛玻璃只克制地用在悬浮控件上，深色与浅色模式随 Windows 系统自动切换；顺手修掉了不放音乐时页面最底端多出一条突兀白线的小 bug。

---

## 可选字体配置（Windows）

出于字体授权合规考虑，仓库源码和 Release 安装包里**不附带**专有字体文件。Windows 版默认启用自带的 FreeType / Fontconfig（`etc/fonts/`），如果你想换成和截图里一样的字体效果：

1. 去小米官网下载 **MiSans**（或任意你喜欢的静态多字重无衬线字体）。
2. 把 `MiSans-Regular.ttf`、`MiSans-Medium.ttf`、`MiSans-Semibold.ttf`、`MiSans-Bold.ttf` 放进 `<程序目录>/share/fonts/`（建议别放 `Normal` 和 `Thin`，避免正文显得太细）。
3. 在 `<程序目录>/etc/fonts/local.conf` 里加上 `../../share/fonts` 目录，并把 `MiSans` 设为 `sans-serif` 首选字体即可。

不折腾字体也完全不影响使用，会自动回落到 `Microsoft YaHei UI` 或系统默认字体。

---

## Windows 本地编译（MSYS2 UCRT64）

编译步骤与上游 [.github/workflows/build_windows.yml](./.github/workflows/build_windows.yml) 基本一致：

1. 在 MSYS2 `UCRT64` 中安装 GTK4、libadwaita、GStreamer、`blueprint-compiler`、`meson`、`ninja`、Rust（`x86_64-pc-windows-gnu`）与最新版 `libmpv`。
2. 编译带 D3D12 与 DirectComposition 补丁的 `libgtk-4-1.dll`：
   ```bash
   bash windows/scripts/build-patched-gtk4.sh \
     windows/.gtk4-cache \
     windows/patches/gtk4-win32-dcomp-dxgi-perf.patch \
     windows/patches/gtk4-win32-d3d12-renderer.patch
   ```
3. 编译 Release 版本：
   ```bash
   cargo build --bin tsukimi --release
   ```

Linux 发行版安装、`mpv.conf` 配置以及上游交流群，请移步原项目 [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi)。

---

## 说明与致谢

- **AI 辅助说明**：本分支的代码修改、页面排版调整与 README 文字润色均借助 **Gemini Neon** 完成，并在 Windows 实机环境自行编译和验证。
- **感谢上游**：项目核心架构、GTK4/libadwaita 实现、Windows D3D12/DirectComposition 补丁及 `mutsumi` 播放集成全部归功于 [tsukinaha/tsukimi](https://github.com/tsukinaha/tsukimi) 及其贡献者。
- **主要依赖**：[GTK4-RS](https://github.com/gtk-rs/gtk4-rs)、[libadwaita](https://gitlab.gnome.org/GNOME/libadwaita/)、[mpv](https://github.com/mpv-player/mpv)。

## 免责声明

本软件仅为第三方媒体播放器客户端，不存储、不提供也不分发任何影视或媒体资源，与任何内容提供方均无关联。页面截图中出现的影视剧照、海报、艺术字 Logo 及相关商标版权均归各自权利人所有，仅用于展示播放器界面效果。

## 开源协议

继续沿用原仓库的 **GNU General Public License v3.0（GPLv3）** 协议，详见 [LICENSE](./LICENSE)。
