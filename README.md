# LiveHub

LiveHub 是一个 local-first、可审计、可组合的个人与小团队“信息操作系统”。

当前仓库是 **P0 可运行骨架**：Rust daemon + SQLite 事件日志/投影 + JSON-RPC + React Web 壳。它不是完整产品，但已经跑通“创建 → 搜索 → 审计 → 导出 → 恢复”的最小闭环。

P0 已于 2026-12-09 完成构建、Rust 测试、clippy 与端到端 smoke 验证。

![LiveHub P0 UI](docs/assets/livehub-p0.png)

- 总体方案：[docs/00-LiveHub-总体方案.md](docs/00-LiveHub-总体方案.md)
- P0 任务拆解：[docs/01-P0-任务拆解.md](docs/01-P0-任务拆解.md)
- 架构决策：[docs/adr/README.md](docs/adr/README.md)

## 当前可用

- 创建纯文本条目（标题/正文）。
- 列表、`LIKE` 搜索（P1 换 Tantivy 中文检索）。
- 事件日志 + item 投影，同一 SQLite 事务提交。
- 事件哈希链：`BLAKE3(prev_hash | event_id | recorded_at | payload)`。
- 活动/审计面板。
- 快照导出（items + events）与空 vault 恢复。
- React Web 壳：主题切换、键盘焦点、响应式布局。

## 快速开始

要求：Rust 1.85+、Node.js 20+、pnpm。

```bash
# 1. 构建 Web
pnpm --dir apps/web install
pnpm --dir apps/web build

# 2. 启动 daemon
cargo run -p lh-server --bin livehubd

# 3. 打开
open http://127.0.0.1:8787
```

默认数据目录是 `./vault`。可通过环境变量覆盖：

```bash
LIVEHUB_VAULT=~/LiveHubData \
LIVEHUB_WEB_DIR=./apps/web/dist \
LIVEHUB_ADDR=127.0.0.1:8787 \
cargo run -p lh-server --bin livehubd
```

开发模式：

```bash
cargo run -p lh-server --bin livehubd
pnpm --dir apps/web dev
# http://127.0.0.1:5173，Vite 代理 /rpc /api /health 到 8787
```

## API 速查

```bash
curl -s http://127.0.0.1:8787/health

curl -s http://127.0.0.1:8787/rpc \
  -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":"1","method":"items.create","params":{"title":"Hello","body":"LiveHub"}}'

curl -s http://127.0.0.1:8787/rpc \
  -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":"2","method":"items.search","params":{"query":"LiveHub"}}'

curl -s http://127.0.0.1:8787/api/export -o snapshot.json
```

完整方法列表见 [P0 任务拆解](docs/01-P0-任务拆解.md)。

## 目录

```text
crates/lh-domain        纯领域：Item、Command、Event、decide/evolve
crates/lh-ports         端口：ItemStore、Snapshot、StoreError
crates/lh-app           用例：创建/列表/搜索/导出/导入
crates/lh-store-sqlite  SQLite 事件日志、投影、哈希链
crates/lh-api           JSON-RPC / HTTP / 静态资源
crates/lh-server        livehubd
apps/web                React + TypeScript + Vite
docs                   方案、ADR、P0 计划
```

## 安全边界（P0）

- daemon 默认只监听 `127.0.0.1`，**没有认证**；不要绑定公网地址。
- Web 与 API 同源；P1 再加 session token、CSRF、CSP。
- 导入只允许空 vault；P1 再做合并/迁移。
- 不要用 P0 保存敏感生产数据；先把它当作可运行的架构验证。

## 开发检查

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm --dir apps/web build
```

## 许可证

核心计划采用 MPL-2.0，SDK/示例计划采用 Apache-2.0；正式发布前需法律审阅。见 [ADR-0006](docs/adr/0006-license-mpl-apache-sdk.md)。
