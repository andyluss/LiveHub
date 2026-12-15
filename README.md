# LiveHub

LiveHub 是一个 local-first、可审计、可组合的个人与小团队“信息操作系统”。

当前仓库是 **P1.95**（P1 功能面覆盖较广，但尚未达到 MVP 退出标准）：Rust daemon + SQLite 事件日志/投影 + JSON-RPC + React Web 壳 + Tauri 桌面壳；已加入本地认证/生命周期、审计/checkpoint、Tantivy 检索、标签/集合/关系、集合 CRUD、tag/collection 搜索、块编辑器、结构化 block 持久化、附件资产、协同选型 spike 与发布流水线脚手架。

![LiveHub P1.9 反链与集合](docs/assets/livehub-p1.9.png)

- 总体方案：[docs/00-LiveHub-总体方案.md](docs/00-LiveHub-总体方案.md)
- 任务文档索引：[docs/tasks/README.md](docs/tasks/README.md)
- API 参考：[docs/api.md](docs/api.md)
- 当前可用：[docs/01-当前可用.md](docs/01-当前可用.md)
- 理论文章：[docs/theory/README.md](docs/theory/README.md)
- 未来提案：[docs/proposals/README.md](docs/proposals/README.md)
- 演示文档：[使用指南](brief/GUIDE.html) · [项目概览](brief/PROJECT.html) · [API 测试](brief/API.html)
- 发布文档：[docs/release.md](docs/release.md) · [更新/签名脚手架](docs/release-updater.md)
- 规则中心：[rules/README.md](rules/README.md)
- 架构决策：[docs/adr/README.md](docs/adr/README.md)
- UI 组件库选型：[docs/02-UI组件库选型方案.md](docs/02-UI组件库选型方案.md)
- 设计系统：[design/README.md](design/README.md) · [方案](design/00-设计系统方案.md)
- 移动端 Phase 0：[apps/mobile/README.md](apps/mobile/README.md)

## 当前可用

完整能力清单见 [当前可用](docs/01-当前可用.md)。

## 快速开始

要求：Rust 1.85+、Node.js 20+、pnpm。

```bash
# 1. 安装并构建 Web
pnpm install
pnpm --filter livehub-web build

# 2. 启动 daemon
cargo run -p lh-server --bin livehubd

# 3. 打开
open http://127.0.0.1:8787
```

默认数据目录是 `./vault`，session token 写在 `./vault/session-token`（`0600`）。可通过环境变量覆盖：

```bash
LIVEHUB_VAULT=~/LiveHubData \
LIVEHUB_WEB_DIR=./apps/web/dist \
LIVEHUB_ADDR=127.0.0.1:8787 \
cargo run -p lh-server --bin livehubd
```

开发模式：

```bash
cargo run -p lh-server --bin livehubd
pnpm --filter livehub-web dev
# http://127.0.0.1:5173，Vite 代理 /rpc /api /health 到 8787
```

## CLI 客户端

无需 Web UI，可直接通过 `livehub` 调用 daemon：

```bash
cargo build -p lh-cli --release

./target/release/livehub health
./target/release/livehub create '标题' --body '正文' --tag rust
./target/release/livehub list --lifecycle active --limit 20
./target/release/livehub search 'tag:rust' --json
./target/release/livehub request data.stats '{}'
```

默认从 `vault/session-token` 读取 token；也支持 `--url` / `--vault` / `--token` 和环境变量 `LIVEHUB_URL` / `LIVEHUB_VAULT` / `LIVEHUB_TOKEN`。完整用法见 [CLI 文档](crates/lh-cli/README.md)。

## 插件

当前提供声明式插件入口：插件目录位于 `extensions/`（可用 `LIVEHUB_PLUGINS_DIR` 覆盖），清单声明能力、动作和视图；宿主只执行已实现的动作，不执行任意插件代码。

内置「Chrome 书签」插件可只读扫描本机所有 Chrome profile 的 `Bookmarks` JSON，输出 profile、文件夹、重复 URL 与协议报告。Web 右栏有插件入口，也可用 CLI：

```bash
livehub plugins list
livehub bookmarks scan
livehub bookmarks scan --root "/path/to/Chrome/User Data"
livehub bookmarks import
livehub bookmarks runs
livehub bookmarks list
```

Web 右栏插件入口包含「扫描报告」与「书签暂存库」：可筛选 profile / 文件夹 / 域名 / 状态 / 重复 URL，设置目标标签与集合，忽略或提升为 LiveHub 条目。CLI 的 `bookmarks import` 同样写入暂存库（快照 v6 包含），`bookmarks update` / `bookmarks promote` 可用于脚本化处理。macOS 首次扫描可能需要给运行 `livehubd` 的终端/应用授予“完全磁盘访问权限”（报 `Operation not permitted` 时），授权后重启 daemon。详细清单与限制见 [extensions/README.md](extensions/README.md)，架构决策见 [ADR-0013](docs/adr/0013-declarative-plugins-first.md)。

## API 速查

```bash
TOKEN=$(cat vault/session-token)

curl -s http://127.0.0.1:8787/health

curl -s http://127.0.0.1:8787/rpc \
  -H 'content-type: application/json' \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"jsonrpc":"2.0","id":"1","method":"items.create","params":{"title":"Hello","body":"LiveHub"}}'

curl -s http://127.0.0.1:8787/rpc \
  -H 'content-type: application/json' \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"jsonrpc":"2.0","id":"2","method":"items.search","params":{"query":"LiveHub","lifecycle":"active"}}'

curl -s http://127.0.0.1:8787/rpc \
  -H 'content-type: application/json' \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"jsonrpc":"2.0","id":"3","method":"items.search_page","params":{"query":"中文","limit":20}}'

curl -s http://127.0.0.1:8787/api/export \
  -H "Authorization: Bearer $TOKEN" \
  -o snapshot.json

curl -s http://127.0.0.1:8787/api/audit/verify \
  -H "Authorization: Bearer $TOKEN"
```

Web UI 通过 `/api/session` 获取 cookie，不需要手动处理 token。完整方法列表见 [API 参考](docs/api.md)。

## 目录

```text
crates/lh-domain        纯领域：Item/Lifecycle、Command、Event、decide/evolve
crates/lh-ports         端口：ItemStore、Snapshot、StoreError
crates/lh-app           用例：创建/更新/归档/回收站/恢复/导出/导入
crates/lh-store-sqlite  SQLite 事件日志、投影、生命周期迁移、哈希链
crates/lh-index-tantivy Tantivy 全文索引与中文字/二元组 tokenizer
crates/lh-api           JSON-RPC / HTTP / session auth / 静态资源
crates/lh-server        livehubd、token 生命周期
crates/lh-cli           livehub CLI 客户端（JSON-RPC / REST）
apps/web                React + TypeScript + Vite
docs                    方案、ADR、P0/P1 计划
```

## 安全边界（P1.1）

- daemon 默认只监听 `127.0.0.1`；**本地认证不是公网安全方案**。
- 没有 TLS、OIDC、多用户 ACL、速率限制；不要直接暴露公网。
- token 文件与 vault 同权限；本机其他同用户进程仍可读取，这是本地信任边界。
- Web cookie 为 HttpOnly + SameSite=Strict；写操作要求自定义 CSRF header。
- 导入只允许空 vault；合并/迁移策略在后续阶段实现。
- `audit.verify` 只证明本机链自洽，不证明外部真实性；可对比 head hash 做外部锚定。
- 仍处于 pre-1.0，不建议保存唯一副本的敏感生产数据。

## 开发检查

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm -r --if-present typecheck
pnpm --filter livehub-web test
pnpm --filter livehub-web build
pnpm --filter livehub-web test:e2e
node scripts/check-rules.mjs
```

当前测试：Rust 70 个 + 前端 12 个（Vitest）+ 4 个 Playwright E2E。

## 仓库规范

- 分支：`main`；提交：[Conventional Commits](https://www.conventionalcommits.org/)；提交需 `git commit -s`（DCO）。
- CI：Rust fmt/clippy/test（Linux/macOS/Windows）+ Web build + 本地 Markdown 链接检查。
- 贡献指南：[CONTRIBUTING.md](CONTRIBUTING.md)
- 安全策略：[SECURITY.md](SECURITY.md)
- 变更记录：[CHANGELOG.md](CHANGELOG.md)

## 许可证

核心采用 [MPL-2.0](LICENSE)。SDK、WIT 定义、示例计划采用 Apache-2.0；正式发布前仍需法律审阅。见 [ADR-0006](docs/adr/0006-license-mpl-apache-sdk.md)。
