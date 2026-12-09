# LiveHub Desktop（Tauri 2）

这是 P1.11 的桌面壳：

- 使用 Tauri 2 + 系统 WebView；
- 默认加载 `http://127.0.0.1:8787`；
- 可通过 `LIVEHUB_URL` 指向其他本地/自托管地址；
- 启动时尝试自动拉起 `livehubd`（优先 `LIVEHUB_DAEMON`、可执行文件同目录、dev `target/debug`）；
- 关闭窗口隐藏到托盘，托盘菜单可显示/退出。

## 运行

先启动 daemon：

```bash
cargo run -p lh-server --bin livehubd
```

再启动桌面壳：

```bash
cd apps/desktop/src-tauri
cargo run
```

如果 daemon 使用其他地址：

```bash
LIVEHUB_URL=http://127.0.0.1:9000 cargo run
```

## 构建

```bash
pnpm --dir apps/web build
cd apps/desktop/src-tauri
cargo build --release
```

## 打包辅助

```bash
./scripts/bundle-desktop.sh
```

把 release daemon 与 `apps/web/dist` 放到：

- `apps/desktop/src-tauri/resources/binaries/livehubd`
- `apps/desktop/src-tauri/resources/web/`

Tauri `bundle.resources` 会把这些资源带进安装包；运行时优先从
`resource_dir()/resources` 查找 daemon/web。

## 边界

- 已有自动拉起与托盘；尚无签名安装包、公证、自动更新。
- 打包脚本是开发辅助，不是完整 `.app`/`.dmg` 流水线。
- 非 WebView 的原生渲染器仍是独立路线，不在本阶段承诺。
