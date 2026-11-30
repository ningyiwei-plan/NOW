# 安全说明

NOW 默认把专栏、会话和统计记录保存在 Windows 当前用户的本地 SQLite 数据库中，不监听网络端口。

- 数据库：`%APPDATA%\com.now.focus\now.db`
- 日志：`%LOCALAPPDATA%\com.now.focus\logs\Now.log`（最多 50 MB）
- 只有主动点击「设置 → 关于 → 检查更新」时才会访问更新端点。

如果发现安全问题，请通过 GitHub Issues 或维护者公开联系方式报告，并附上隔离复现步骤；不要提交真实用户数据或签名私钥。
