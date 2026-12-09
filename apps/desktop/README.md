# LiveHub Desktop（Tauri 2）

这是 P1.11 的桌面壳：

- 使用 Tauri 2 + 系统 WebView；
- 默认加载 `http://127.0.0.1:8787`；
- 可通过 `LIVEHUB_URL` 指向其他本地/自托管地址；
- 不把 daemon 打包进二进制（sidecar 打包留到下一阶段）。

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

## 边界

- 当前是“桌面壳 + 本地 daemon”，不是单文件安装包。
- 下一阶段会增加 sidecar 打包、托盘、全局快捷键、自动更新。
- 非 WebView 的原生渲染器仍是独立路线，不在本阶段承诺。
