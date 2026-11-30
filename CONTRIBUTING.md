# 开发说明

NOW 使用 SvelteKit、Tauri 2、Rust 和 SQLite。Windows 构建需要 Node.js 22+、Rust stable MSVC 工具链、Visual Studio C++ Build Tools、Windows SDK 和 WebView2。

## 本地检查

```powershell
npm ci
npm run check
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml -- --test-threads=1
cargo clippy --locked --manifest-path src-tauri/Cargo.toml -- -D warnings
```

开发启动：`npm run tauri dev`

## Windows 打包

普通安装包（无需签名私钥）：

```powershell
npm run tauri build -- --bundles nsis --ci
```

带自动更新签名的发布包：

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "$env:USERPROFILE\.tauri\now-updater.key" -Raw
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = Get-Content "$env:USERPROFILE\.tauri\now-updater.password" -Raw
npm run tauri build -- --bundles nsis --ci --config src-tauri/tauri.release.conf.json
```

如果构建时遇到 MSVC `D8050`（`ring` / `sqlite3` 的 C 编译失败），把构建产物和临时目录放到短路径：

```powershell
$env:TMP = 'C:\Temp'
$env:TEMP = 'C:\Temp'
$env:CARGO_TARGET_DIR = 'C:\fw-cargo-target'
```

安装包输出在 `C:\fw-cargo-target\release\bundle\nsis\`，同时会生成更新签名 `.sig`。

## 项目结构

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
  installer-hooks.nsh     # 覆盖安装前关闭正在运行的 NOW
static/themes/            # 38 套内置主题
```

## 约定

- 用隔离数据库验证迁移和计时归属；界面回归使用无界面浏览器 + 模拟 IPC 数据。
- 新增中文界面文案时同步英文回退文本，其他语言由翻译补齐。
- `LICENSE` 中的原始 MIT 版权声明必须保留；不要提交签名私钥、用户数据、日志或构建产物。
- 发布流程与常见问题见仓库维护者的本地发布流程；更新检查端点配置在 `src-tauri/tauri.conf.json` 的 `plugins.updater`。
