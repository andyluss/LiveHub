# Bundled desktop resources

`scripts/bundle-desktop.sh` populates:

- `binaries/livehubd`（或 `livehubd.exe`）
- `web/`（`apps/web/dist` 内容）

运行时优先从 Tauri `resource_dir()/resources` 查找 daemon 与 web 资源。
