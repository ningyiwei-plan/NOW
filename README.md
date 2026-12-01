<div align="center">

<img src="docs/assets/logo.png" width="104" alt="Now" />

<h1>NOW</h1>

<p><strong>专注当下，让时间看得见。</strong></p>

<p>一款为 Windows 打造的本地优先专注工作台。<br />从整理目标、开始专注，到记录每一轮投入、回看时间去向，帮你把注意力真正留给重要的事。</p>

<p>
  <a href="#下载与安装"><img src="https://img.shields.io/badge/立即体验-Windows%2010%20%2F%2011-0078D4?style=flat-square&amp;logo=windows11&amp;logoColor=white" alt="Windows 10 / 11"></a>
  <img src="https://img.shields.io/badge/Tauri-2-24C8D8?style=flat-square&amp;logo=tauri&amp;logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Svelte-5-FF3E00?style=flat-square&amp;logo=svelte&amp;logoColor=white" alt="Svelte 5">
  <img src="https://img.shields.io/badge/Rust-stable-B7410E?style=flat-square&amp;logo=rust&amp;logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/SQLite-local%20first-003B57?style=flat-square&amp;logo=sqlite&amp;logoColor=white" alt="SQLite">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3DA639?style=flat-square" alt="MIT License"></a>
</p>

<p>
  <a href="#为什么选择-now">为什么选择 NOW</a> ·
  <a href="#功能一览">功能一览</a> ·
  <a href="#界面预览">界面预览</a> ·
  <a href="#下载与安装">下载安装</a> ·
  <a href="#数据与隐私">数据与隐私</a> ·
  <a href="#开发与构建">开发</a>
</p>

</div>

<img src="docs/screenshots/workspace-dark.jpg" width="100%" alt="NOW 深色主题工作台" />

<p align="center"><sub>你的专注工作台：专栏与会话、实时计时、专注时间线，一屏掌握</sub></p>

## 不只是一个倒计时器

很多番茄钟只能告诉你「还剩几分钟」，却很难回答更重要的问题：

- **我现在到底要专注什么？** 课程、项目、书籍和任务混在一起，开始前还要花时间整理。
- **计时器能不能别挡住我的工作？** 不想为了看时间反复切换窗口，也不想让一个大计时器占据桌面。
- **今天的时间究竟花到哪里了？** 结束一天后，只记得自己很忙，却说不清哪些事情真正投入了时间。
- **专注记录一定要上传云端吗？** 学习计划、工作内容和习惯记录，本来就可以只留在自己的电脑里。

**NOW 把这几个环节连在一起：先整理要做的事，再轻松开始专注，让计时留在视线边缘，最后用真实记录看见自己的投入。**

它不替你安排人生，也不把专注变成 KPI。NOW 想做的是一个安静、可靠、随时可用的工具，让你更容易开始，也更容易坚持。

## 为什么选择 NOW

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>01 · 有条理地专注</h3>
      <p>用最多三层的专栏树组织课程、项目、书籍和主题；再用独立命名的会话细分到章节或具体任务。</p>
    </td>
    <td width="33%" valign="top">
      <h3>02 · 不打断当前工作</h3>
      <p>悬浮计时条置顶显示剩余时间，贴边自动收起。无需切回主窗口，也能掌握当前这一轮。</p>
    </td>
    <td width="33%" valign="top">
      <h3>03 · 看见真实投入</h3>
      <p>从每日统计到年度热力图，从专栏占比到会话明细，让每一轮专注都成为可回顾的数据。</p>
    </td>
  </tr>
  <tr>
    <td width="33%" valign="top">
      <h3>04 · 数据留在本机</h3>
      <p>无需账号、无需云同步、无需联网使用。专注记录保存在本地 SQLite 数据库中。</p>
    </td>
    <td width="33%" valign="top">
      <h3>05 · 按自己的习惯使用</h3>
      <p>38 套内置主题、壁纸、字体、计时样式、提示音和多语言界面，让工作台适应你的桌面。</p>
    </td>
    <td width="33%" valign="top">
      <h3>06 · 轻量但完整</h3>
      <p>主窗口、悬浮窗、系统托盘共享同一套计时引擎。最小化或关闭到托盘后，计时仍在后台继续；再次启动会唤回已隐藏的窗口。</p>
    </td>
  </tr>
</table>

## 功能一览

### 1. 把要做的事整理清楚

- **三层专栏树**：按课程、项目、主题或书籍组织内容，支持折叠 / 展开、重命名、移动、归档和级联删除。
- **独立命名会话**：例如「第 3 章 · 矩阵的秩」，归在「学习 → 线性代数」专栏下。每个会话都有自己的专注历史与累计时长。
- **整理不丢历史**：专栏和会话支持改名、移动与归档；历史专注记录仍可追溯。
- **未分类入口**：暂时不想整理的专注，也可以先开始，之后再归类。

### 2. 让计时融入工作，而不是打断工作

- **灵活的专注循环**：工作、短休息、长休息三段式循环，每段 1–90 分钟可调；长休息前的专注时段数也可配置。
- **倒计时 / 正计时**：既可以设定目标时长，也可以从 0 开始累计；结束时按实际投入记录，不必为了完成倒计时硬撑。
- **自由控制每一轮**：开始、暂停、继续、重置、跳过或重新开始；已完成的专注时段会写入本地历史。
- **自定义循环节奏**：设置专注与休息的时段数，决定是否自动开始下一段；开启自动循环并完成设定数量后，会停在待开始状态。
- **时长快捷调整**：提供 15 / 25 / 30 / 45 / 60 / 90 分钟预设，也支持每次 ±5 分钟调整。
- **声音与通知**：桌面通知、提示音、工作 / 休息滴答声、音量控制，并支持导入自定义提示音。
- **关闭到托盘**：设置 → 系统可打开或关闭「关闭窗口时最小化到托盘」；开启后关闭主窗口不会退出，计时继续在托盘运行，点击托盘图标即可恢复。

### 3. 悬浮计时条：时间就在视线边缘

<div align="center">
<img src="docs/screenshots/overlay.jpg" width="100%" alt="NOW 悬浮计时条" />
</div>

<p align="center"><sub>独立透明置顶窗口 · 贴边自动吸附 · 收起为紧凑计时条 · 悬停即可操作</sub></p>

- 独立透明置顶，不必切换窗口就能看到剩余时间和进度。
- 拖到屏幕边缘 60px 内自动吸附；收起后保持紧凑形态，悬停展开开始 / 暂停、返回主界面和关闭等控件。
- 位置与吸附边自动保存，重启后恢复；双击可回到主界面，按 `Esc` 关闭。
- 支持律动、圆点、番茄、沙漏、月亮、隐藏等前置图标，也可以导入自己的图片。
- 随主题、语言和系统深浅色变化；可调整图标大小、底色厚度与窗口外框。

### 4. 用数据回看自己的专注

- **今天 / 本周**：完成时段、专注时长、完成率、24 小时分布和 7 天趋势；可在时段数与专注时长之间切换。
- **年度热力图**：回看一年中每天的专注记录，观察自己的节奏。
- **近 30 天趋势**：查看专注时长变化、四小时时段分布，以及当前 / 最长连续天数。
- **专栏分析**：通过环形图、占比条和语义化表格，逐层查看时间花在了哪些专栏。
- **会话明细**：精确到每个会话的完成时长、时段数和占比，看看哪一章、哪项任务投入最多。
- **灵活查看**：支持今天、近七天、本月和自选日期范围；主要图表带悬浮提示与空状态。

### 5. 打造适合自己的桌面

- **38 套内置主题**：包括 Now Dark / Now Light、Catppuccin、Dracula、Nord、Tokyo Night、Gruvbox、Rosé Pine、Solarized 等。
- **主题编辑器**：实时调整背景、面板、文字、强调色和专注 / 休息色等 10 个颜色 token，保存为自定义主题；主题文件的字段与手写方式见 [主题说明](THEMES.md)。
- **壁纸与玻璃面板**：使用本机图片作为背景，调整压暗程度与面板不透明度。
- **字体与字号**：支持系统默认、微软雅黑、等线、宋体、楷体、Georgia、等宽字体，以及四档全局字号。
- **两种计时呈现**：标准卡片或沉浸式大号时钟；支持系统「减少动态效果」设置。

### 6. 细节与可访问性

- 简体中文、English、Español、Français、Deutsch、日本語、Português、Türkçe，共 8 种界面语言。
- 支持键盘操作、焦点可见样式与 `aria` 标签。
- `Esc` 可关闭弹窗和抽屉；系统启用 `prefers-reduced-motion` 时会关闭入场与循环动画。
- 窄窗口下侧栏自动变为抽屉；宽屏布局自动适配「计时 + 详情」两栏。

## 界面预览

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/stats-heatmap.jpg" width="100%" alt="年度热力图"></td>
    <td width="50%"><img src="docs/screenshots/stats-collections.jpg" width="100%" alt="专栏分析"></td>
  </tr>
  <tr>
    <td><sub><b>年度热力图</b> · 回看每天的专注节奏</sub></td>
    <td><sub><b>专栏分析</b> · 逐层查看时间分配与会话明细</sub></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/stats-trend.jpg" width="100%" alt="30 天趋势"></td>
    <td><img src="docs/screenshots/settings-appearance.jpg" width="100%" alt="外观设置"></td>
  </tr>
  <tr>
    <td><sub><b>30 天趋势</b> · 专注时长、时段分布与连续天数</sub></td>
    <td><sub><b>外观设置</b> · 主题、字体、壁纸、计时样式与悬浮窗</sub></td>
  </tr>
</table>

## 快速开始

### 下载与安装

**NOW 当前面向 Windows 10 / 11。**

1. 打开本项目的 GitHub 页面，在右侧找到 **Releases**。
2. 下载最新版本的 Windows 安装包（NSIS，通常为 `.exe` 文件）。
3. 双击安装即可。安装默认面向当前用户，无需管理员权限。已安装旧版本时可直接覆盖安装，不会先卸载旧版本，也不会改动本地专注数据。
4. 启动 NOW，创建你的第一个专栏和会话，开始第一轮专注。

> 如果项目尚未发布 Release 安装包，可以按照下方「开发与构建」章节在本机运行或打包。

**运行环境**

- Windows 11 已内置 WebView2。
- Windows 10 如缺少 WebView2，请安装 Microsoft Edge WebView2 Evergreen Runtime。

### 第一次使用：四步开始专注

1. **创建专栏**：例如「学习 → 数学 → 线性代数」，最多支持三层。
2. **创建会话**：例如「第 3 章 · 矩阵的秩」，选中后点击开始；也可以新建后直接开始。
3. **打开悬浮计时条**：把它拖到屏幕边缘，让计时器待在视线边缘，不打断当前工作。
4. **回看专注结果**：打开统计，查看今天、本周、年度热力图和专栏分析。

几分钟就能开始使用，不需要注册账号，也不需要配置云服务。

> **版本提示**：NOW 仍处于早期版本（0.x），数据库结构与设置项仍可能调整。升级前建议退出程序，并备份整个 `%APPDATA%\com.now.focus` 目录。

## 快捷键

| 操作                         | 默认键                    |
| :--------------------------- | :------------------------ |
| 开始 / 暂停 / 继续           | `Space`                   |
| 重置本轮                     | `←`                       |
| 跳过本轮                     | `→`                       |
| 调高 / 调低音量              | `↑` / `↓`                 |
| 静音                         | `M`                       |
| 切换全屏                     | `F11`                     |
| 全局：开始 / 暂停            | `Ctrl + F1`               |
| 全局：重置 / 跳过 / 重新开始 | `Ctrl + F2` / `F3` / `F4` |

本地快捷键可在「设置 → 快捷键」中修改。全局快捷键默认关闭，需要手动开启。托盘菜单和悬浮窗也提供开始、暂停、跳过与返回入口。

## 数据与隐私

**你的专注记录属于你。NOW 默认把数据保存在自己的电脑上。**

- **无需账号**：不需要注册或登录。
- **本地存储**：专栏、会话、每轮专注记录和设置保存在本地 SQLite 数据库中。
- **离线可用**：无需连接云服务，断网时核心功能照常使用。
- **无后台遥测**：不收集使用数据；只有你主动点击「设置 → 关于 → 检查更新」时，应用才会访问更新地址。
- **自行备份**：退出程序后，复制整个 `%APPDATA%\com.now.focus` 目录即可；恢复时复制回同一位置。

| 内容                                 | 本地位置                                    |
| :----------------------------------- | :------------------------------------------ |
| 数据库（专栏、会话、专注记录、设置） | `%APPDATA%\com.now.focus\now.db`            |
| 背景图片                             | `%APPDATA%\com.now.focus\backgrounds`       |
| 自定义悬浮窗图标                     | `%APPDATA%\com.now.focus\overlay`           |
| 自定义主题                           | `%APPDATA%\com.now.focus\themes`            |
| 诊断日志                             | `%LOCALAPPDATA%\com.now.focus\logs\Now.log` |

SQLite 使用 WAL 模式；统计、热力图和连续天数均由本地专注记录派生。日志文件达到 50 MB 后自动轮转，只保留当前文件。

## 技术栈

| 层     | 技术                                                      |
| :----- | :-------------------------------------------------------- |
| 界面   | SvelteKit 2 + Svelte 5（runes）+ Vite 8                   |
| 桌面壳 | Tauri 2（Rust）+ WebView2                                 |
| 数据   | SQLite（`rusqlite`，WAL + 外键），内建版本化迁移          |
| 计时   | Rust 常驻计时线程，向主窗口、悬浮窗、托盘与快捷键广播状态 |
| 音频   | `rodio` 常驻输出流，提示音与滴答声互不阻塞                |
| 主题   | 内置 / 自定义主题 JSON + 文件监听热重载                   |
| 国际化 | inlang / Paraglide，8 个语言包                            |
| 打包   | Windows NSIS（当前用户安装），minisign 更新签名           |

Rust 端目前有 **115 个单元测试**，覆盖计时引擎、轮次序列、SQLite 迁移与统计口径、主题、悬浮窗吸附几何、托盘渲染与托盘设置级联。

## 开发与构建

### 环境要求

需要 Node.js 22+、Rust stable（MSVC 工具链）、Visual Studio C++ Build Tools、Windows SDK 和 WebView2。

### 本地运行

```powershell
npm ci
npm run tauri dev
```

### 提交前检查

```powershell
npm run check
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml -- --test-threads=1
cargo clippy --locked --manifest-path src-tauri/Cargo.toml -- -D warnings
```

### 构建 Windows 安装包

```powershell
npm run tauri build -- --bundles nsis --ci
```

更完整的开发环境、签名与发布流程见 [开发说明](CONTRIBUTING.md) 和 [发布与更新指南](发布与更新指南.md)；产品取舍与历史验证记录见 [实施交接](Now-实施交接.md)。

### 项目结构

```text
src/
  routes/                 # 主窗口、悬浮窗、统计、设置
  lib/components/         # workspace / stats / settings / 共享组件
  lib/ipc/                # 类型化的 Tauri invoke 封装
  lib/stores/             # timer / settings / theme
  lib/appearance.ts       # 主题、字体、壁纸与玻璃效果
  messages/               # 8 个语言包
src-tauri/
  src/db/                 # 迁移、会话与统计查询
  src/timer/              # 计时引擎与轮次序列
  src/focus_window.rs     # 悬浮窗尺寸、吸附与悬停
  src/tray/               # 托盘图标与菜单
  src/themes/             # 主题加载、保存与热重载
static/themes/            # 38 套内置主题
docs/screenshots/         # README 截图
```

## 路线图

以下是计划中的方向，并不代表当前版本已经支持：

- [ ] 数据导出 / 导入与一键备份
- [ ] URL Scheme、CLI 与本地 API：打开项目或 IDE 时自动开始
- [ ] 专注模板、目标与更细的回顾视图
- [ ] 可选的多设备同步（端到端加密，默认关闭）
- [ ] macOS / Linux 打包与完整验证

欢迎通过 Issues 讨论需求和优先级。

## 反馈与贡献

如果 NOW 对你的学习或工作有帮助，欢迎：

- 使用过程中遇到问题时提交 Issue。
- 分享你希望加入的功能或使用场景。
- 提交 Pull Request，或贡献新的主题。

改动旧功能前请先查看 [功能审查清单](功能审查清单.md)。提交前请运行上面的检查命令；新增中文界面文案时，请同步英文回退文本。更多约定见 [开发说明](CONTRIBUTING.md)。

## 致谢

- 早期代码与设计起点来自 [Pomotroid](https://github.com/Splode/pomotroid)（Christopher Murphy，MIT）。
- 感谢 [Tauri](https://tauri.app)、[Svelte](https://svelte.dev)、[SQLite](https://sqlite.org) 与 [rodio](https://github.com/RustAudio/rodio) 社区。
- 感谢 Catppuccin、Dracula、Nord、Rosé Pine、Tokyo Night 等主题作者与配色社区。

## 许可

[MIT](LICENSE)。MIT 许可证要求保留原作者的版权声明；NOW 的修改与新增部分版权归 Now contributors。

---

<details>
<summary><b>English</b></summary>

**NOW — Focus on what matters.**

NOW is a local-first focus workspace for Windows. It brings task organization, a flexible focus timer, an unobtrusive floating timer, and meaningful time insights into one desktop app.

- **Organize your focus** with a three-level collection tree and individually named sessions.
- **Stay in flow** with a floating, always-on-top timer that snaps to screen edges.
- **Understand your time** with daily and weekly summaries, a yearly heatmap, 30-day trends, collection breakdowns, and session details.
- **Keep your data yours**: no account, no cloud sync, no background telemetry. Your records stay in a local SQLite database.
- **Make it yours** with 38 built-in themes, custom colors, wallpapers, fonts, timer styles, sounds, and 8 interface languages.

**Download**

NOW currently targets Windows 10 / 11. On the GitHub project page, open **Releases** and download the latest Windows NSIS installer (`.exe`). If no release is available yet, see the development instructions below.

**Build**

Requires Node.js 22+, Rust stable with the MSVC toolchain, Visual Studio C++ Build Tools, the Windows SDK, and WebView2.

```powershell
npm ci
npm run tauri dev
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full development workflow.

**Privacy**

No account or cloud service is required. Focus records and settings are stored locally in SQLite. The app works offline; it only contacts the update endpoint when you manually check for updates.

Licensed under the [MIT License](LICENSE).

</details>
