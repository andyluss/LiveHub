# 发布与签名

> 状态：脚手架（P1.20）。本文描述目标流程；签名/公证/自动更新尚未在真实证书上验证。

## 1. CI

`.github/workflows/ci.yml`：

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `pnpm install --frozen-lockfile`
- `pnpm --dir apps/web build`

## 2. 桌面构建

`.github/workflows/desktop.yml`：

- 手动触发或 `v*` tag；
- macOS `aarch64-apple-darwin`；
- Windows `x86_64-pc-windows-msvc`；
- 调用 `tauri-apps/tauri-action@v0`，生成 draft release。

当前边界：

- 已配置 Tauri `resources` 与 `scripts/bundle-desktop.sh` 把 daemon/web 放进 resources；
- 未在真实安装包里验证资源路径/首次启动；
- 未配置 Tauri updater 插件；
- 未在真实 Apple/Windows 证书上跑过。

## 3. 签名/公证

### macOS

需要：

- Apple Developer ID Application 证书；
- `APPLE_CERTIFICATE`、`APPLE_CERTIFICATE_PASSWORD`；
- `APPLE_SIGNING_IDENTITY`；
- `APPLE_ID`、`APPLE_PASSWORD`（app-specific password）、`APPLE_TEAM_ID`；
- `xcrun notarytool` 或 Tauri 的公证集成。

### Windows

需要：

- Authenticode 代码签名证书；
- `WINDOWS_CERTIFICATE`、`WINDOWS_CERTIFICATE_PASSWORD`；
- 时间戳服务。

> 不要把证书/密码提交到仓库；只放 CI secrets。

## 4. 自动更新（未接线）

计划：

1. 生成 Tauri updater keypair；
2. 配置 `tauri-plugin-updater`；
3. 在 `tauri.conf.json` 设置 `plugins.updater` 与 pubkey；
4. CI 上传签名后的 updater artifact；
5. 客户端检查/下载/安装。

当前仓库**没有**引入 updater 插件，`TAURI_SIGNING_PRIVATE_KEY` 只是给未来 action 预留。

## 5. 发布前检查

- [ ] `cargo test --workspace` 通过
- [ ] `pnpm --dir apps/web build` 通过
- [ ] Tauri `cargo check` 通过
- [ ] `livehubd` 与 `web/` 已随安装包提供
- [ ] 版本号/CHANGELOG 更新
- [ ] 快照/索引迁移说明
- [ ] macOS 公证/Windows 签名
- [ ] updater 签名与回滚策略
- [ ] 隐私/安全说明

## 6. 已知风险

| 风险 | 说明 |
|---|---|
| 安装包缺 daemon | 启动后窗口空白/连接失败 |
| 无公证 | macOS Gatekeeper 拦截 |
| 无签名 | Windows SmartScreen 警告 |
| 无 updater | 用户需手动升级 |
| 无跨平台验证 | Linux 未纳入 |
| 无回滚 | 升级失败需手动恢复 vault |
