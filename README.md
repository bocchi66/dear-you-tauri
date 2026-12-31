# Dear You · 冬日来信（Tauri Windows 桌面版）

[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)](https://v2.tauri.app/) [![Platform](https://img.shields.io/badge/Platform-Windows%20x64-0078D6?logo=windows&logoColor=white)](https://github.com/bocchi66/dear-you-tauri/releases) [![Upstream](https://img.shields.io/badge/Upstream-SteinaGate%2Fdear--you-181717?logo=github)](https://github.com/SteinaGate/dear-you)

给想一起过圣诞的人，做一份属于你们的冬日来信。

把可以编辑的纸雕贺卡和粒子圣诞树放进同一个桌面应用：写下祝福，调整树的颜色、光带和树顶，选择落雪或光点，再把这份心意保存下来。

A Tauri v2 Windows desktop edition of **Dear You · 冬日来信** — customizable Christmas cards and a WebGL particle tree, made to keep and share.

> **项目来源与修改说明**  
> 本项目基于 **Dear You · 冬日来信 — SteinaGate**（原仓库：<https://github.com/SteinaGate/dear-you>）制作，在其纯静态网页版基础上使用 **Tauri v2** 封装为 Windows 桌面应用，并新增了原生「另存为」文件导出对话框与 NSIS 中文安装包构建支持。

![银蓝落雪场景](docs/images/cover.png)

## 核心功能

- **写一张贺卡**：四套纸雕封面，编辑收件人、标题、正文、落款和日期。
- **装饰一棵树**：调整大小、颜色、光点、螺旋光带，以及星星、爱心或留空的树顶。
- **调整场景**：银蓝落雪、粉金光点两套预设；空中与地面效果、背景、薄雾、速度和风向均可修改。
- **挂上照片**：最多六张照片，可以配小字、排序和移除。
- **保存与赠送**：支持导出赠送版 HTML、可编辑 HTML、高清 PNG 图片和树样式 JSON 参数。
- **沉浸欣赏**：背景音乐、暂停、重播与清屏；桌面端按 `Esc` 可退出清屏。

赠送流程从火漆信封开始：拆封、取出贺卡、展开阅读，再由合上的贺卡化成光点，接到圣诞树从零展开的动画。

## 桌面版新增特性

相较于原网页版，本仓库新增了以下桌面端适配与改动：

- **Tauri v2 桌面容器**：默认以 `1280×800` 居中可缩放窗口启动完整版界面（`dist/index.html`），无多余顶部菜单栏，保留完整沉浸体验。
- **Windows 原生「另存为」导出**：通过 `src-tauri/src/lib.rs` 中的 `save_file` 命令与 `tauri-plugin-dialog` 接入系统原生保存弹窗，并在 `file-save.js` 中对 HTML / PNG / JSON 导出自动使用原生路径选择与保存结果提示；在普通网页浏览器中运行仍自动回退为原有的浏览器下载逻辑。
- **NSIS 简体中文安装包**：配置当前用户免管理员权限安装，默认内置 Windows WebView2 运行时检测。
- **应用图标**：从 `docs/images/cover.png` 居中裁剪并生成桌面端全套 `.ico` / `.png` 图标。
- **「关于」弹窗与外链跳转**：在底部 Dock 栏新增「关于」入口（预览与赠送版中自动隐藏），通过 `open_external_url` 命令调用系统默认浏览器打开本项目与原项目 GitHub 仓库。

## 下载与安装（Windows）

1. 前往本仓库的 [**Releases**](https://github.com/bocchi66/dear-you-tauri/releases) 页面下载最新安装包 `Dear You_0.4.0_x64-setup.exe`。
2. 双击运行安装向导（简体中文界面，默认安装到当前用户目录，无需管理员权限）。
3. 安装完成后，从桌面快捷方式或开始菜单启动 **Dear You** 即可离线使用。

> **系统要求**：Windows 10 / Windows 11（64 位），系统通常已自带 Microsoft Edge WebView2 运行时；若缺失，安装程序会自动引导补全。

## 从源码构建

### 环境依赖

- **Node.js** >= 22
- **Rust 工具链**（`rustc` / `cargo`，需安装 `x86_64-pc-windows-msvc` 目标）
- **Microsoft Visual Studio C++ Build Tools**（MSVC 链接器与 Windows SDK）
- **WebView2 Runtime**（Windows 10/11 通常已预装）

### 常用命令

```sh
# 1. 安装前端与 Tauri CLI 依赖
npm ci

# 2. 启动桌面端开发预览
npm run tauri:dev

# 3. 构建正式版与 Windows NSIS EXE 安装包
npm run tauri:build
```

打包完成后，输出文件位于：

- EXE 安装包：`src-tauri/target/release/bundle/nsis/Dear You_0.4.0_x64-setup.exe`
- 独立可执行文件：`src-tauri/target/release/dear-you.exe`

> **提示**：原项目静态网页构建与本地预览命令依然完整保留，可执行 `npm run build`、`npm start`（访问 `http://127.0.0.1:8789`）或 `npm run package:web`。  
> 若构建时遇到 Cargo 无法连接 `crates.io`（例如本机存在未开启的系统代理），可在 PowerShell 中先执行 `$env:NO_PROXY="*"` 后再运行 `npm run tauri:build`。

## 保存与隐私

桌面应用内置全部渲染代码、字体与图像资源，普通使用完全离线运行，不需要外部接口。照片、信件内容与导出的文件均保存在本机，不会上传到任何服务器。

## 许可与署名

- **本项目原创部分仅限非商业使用。** 出售源码或部署包、付费访问、收费定制、以广告变现的部署，须先获得书面授权。第三方组件和素材继续遵循各自的许可。
- **原项目署名**：**Dear You · 冬日来信 — SteinaGate**（<https://github.com/SteinaGate/dear-you>）。复制、修改或再分发时须保留版权声明、许可文件和适用的第三方声明，并在可见位置注明出处与修改说明。

完整条款见 [LICENSE](LICENSE)，第三方声明见 [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt)。
