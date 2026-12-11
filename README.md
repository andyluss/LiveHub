# LiveHub

LiveHub 是一个 local-first、可审计、可组合的个人与小团队“信息操作系统”。

当前仓库是 **P1.95**（P1 功能面覆盖较广，但尚未达到 MVP 退出标准）：Rust daemon + SQLite 事件日志/投影 + JSON-RPC + React Web 壳 + Tauri 桌面壳；已加入本地认证/生命周期、审计/checkpoint、Tantivy 检索、标签/集合/关系、集合 CRUD、tag/collection 搜索、块编辑器、结构化 block 持久化、附件资产、协同选型 spike 与发布流水线脚手架。

![LiveHub P1.9 反链与集合](docs/assets/livehub-p1.9.png)

- 总体方案：[docs/00-LiveHub-总体方案.md](docs/00-LiveHub-总体方案.md)
- 任务文档索引：[docs/tasks/README.md](docs/tasks/README.md)
- API 参考：[docs/api.md](docs/api.md)
- 演示文档：[使用指南](brief/GUIDE.html) · [项目概览](brief/PROJECT.html)
- 发布文档：[docs/release.md](docs/release.md) · [更新/签名脚手架](docs/release-updater.md)
- 规则中心：[rules/README.md](rules/README.md)
- 架构决策：[docs/adr/README.md](docs/adr/README.md)
- UI 组件库选型：[docs/02-UI组件库选型方案.md](docs/02-UI组件库选型方案.md)
- 移动端 Phase 0：[apps/mobile/README.md](apps/mobile/README.md)

## 当前可用

- **本地认证**：Bearer token（CLI/脚本）+ HttpOnly/SameSite cookie（Web UI）；cookie 写操作要求 `X-LiveHub-Request: 1`。
- **条目生命周期**：创建、更新、归档、移入回收站、恢复；乐观版本冲突检测。
- **状态筛选**：活跃 / 已归档 / 回收站 / 全部；Web UI 支持编辑与状态操作。
- **事件日志 + item 投影**：同一 SQLite 事务提交。
- **事件哈希链**：`BLAKE3(prev_hash | event_id | recorded_at | payload)`。
- **活动/审计面板**：显示事件类型、时间、哈希；支持一键校验链。
- **审计链校验**：`audit.verify` 重算 BLAKE3 链，报告 `prev_hash_mismatch` / `hash_mismatch` 与 head hash。
- **审计锚点**：`audit.checkpoint` 导出 head_seq/head_hash/checkpoint_hash；可保存到 vault 外部并复核。
- **快照导出/恢复**：items + events；v2 保留 lifecycle/版本；兼容 v1 快照；只允许恢复到空 vault。
- **搜索**：Tantivy 全文索引；中文按单字 + 重叠二元组、英文按小写词切分；标题加权、lifecycle 过滤。
- **搜索分页/高亮**：`items.search_page` 返回 total/offset/has_more/next_cursor 与标题/正文命中片段；Web 支持“加载更多”。
- **短语查询**：引号查询要求相邻，如 `"本地优先"`。
- **查询语法**：支持 `AND` / `OR` / `NOT`、`-term`、括号、`title:` / `body:` 与转义。
- **标签/集合/关系**：条目支持标签、扁平集合、出边关系；Web 可编辑并以 chip 展示。
- **集合与反链**：集合登记、自动同步、`relations.backlinks` 入边查询，Web 可创建集合与查看反链。
- **tag:/collection: 搜索**：标签/集合进入 Tantivy 索引，支持精确过滤与组合查询；chip 可点击搜索。
- **Tauri 桌面壳**：`apps/desktop` 加载本地 daemon 的 Web UI；当前需先启动 `livehubd`，sidecar 打包后续。
- **块编辑器基础版**：内容区支持段落/标题/引用/列表/代码块，增删与上下移动，仍以 Markdown 持久化。
- **集合 ID/CRUD**：集合带稳定 ID，支持改名/删除；条目仍以名称引用（过渡）。
- **结构化 block schema**：`lh-blocks` 提供稳定 block id、嵌套 bullet、inline marks、Markdown 渲染与校验；尚未接入 Item。
- **桌面 sidecar/托盘**：Tauri 自动拉起/复用 `livehubd`，托盘显示/退出，关闭窗口隐藏。
- **富内容块/协同 spike**：`lh-blocks` 增加 table/image/attachment/callout 与 `BlockOp` 操作日志。
- **block 持久化**：Item 保存 `blocks`，快照 v4；API/编辑器可提交结构化块，body 由 blocks 渲染。
- **附件资产**：vault/assets 内容哈希存储、去重、受保护下载，Web 可上传并插入链接。
- **协同选型**：P1 不引入 CRDT/OT，保留顺序 BlockOp；ADR-0008 记录理由。
- **发布流水线**：GitHub Actions CI/桌面 draft release、签名/公证/自动更新清单；真实证书与 sidecar 打包待补。
- **保存视图**：视图 CRUD、排序、标签/集合筛选，Web 可保存/应用/删除。
- **命令面板/检查器/撤销**：Cmd/Ctrl+K 命令面板、条目历史弹窗、撤销到上一版。
- **备份/恢复/诊断**：vault/backups 轮转、备份列表/恢复、items/events/assets/db 诊断。
- **100k 基准/10k 导入**：lh-bench（100k 搜索 16ms）、items.import_bulk（10k 14.2s）、Web 多文件导入。
- **安装包 sidecar**：Tauri resources 打包 daemon/web，macOS 签名脚本与 CI secrets 占位；真实签名/公证/updater 未验证。
- **表格视图/资产 GC/定时备份**：列表/表格切换、未引用资产清理、`LIVEHUB_BACKUP_INTERVAL_SECS` 定时备份。
- **任意版本恢复/前端测试**：`items.restore_version`、历史弹窗恢复任意版本、Vitest + CI。
- **非空 vault 覆盖恢复**：`backups.restore replace=true`、自动 pre-restore 备份、搜索索引重建。
- **备份合并恢复**：`backups.restore merge=true`、只添加缺失条目、跳过已存在 ID。
- **资产随快照**：快照 v5 内嵌 base64 资产，导入校验 BLAKE3/size，备份/恢复包含附件。
- **恢复 manifest**：`backups.inspect` 预览新增/已存在条目、资产大小，UI 弹窗再执行恢复/合并/覆盖。
- **看板/组件测试**：列表/表格/看板三视图，Status 看板；Testing Library + jsdom。
- **资产 bundle**：`GET /api/assets/bundle` 导出 tar（manifest + assets），UI 导出按钮。
- **合并冲突**：`overwrite_conflicts` 支持跳过/覆盖同 ID，报告 added/updated/skipped。
- **内容 diff/plan token**：manifest 显示字段变化，恢复携带 token 防止预览过期。
- **资产包导入/gzip**：tar 导入、`?gzip=1` 导出，UI 导入/导出入口。
- **看板拖拽/group_by**：状态/标签/集合分组，状态看板可拖拽改 lifecycle。
- **事件同步检查**：`sync.plan` 比较缺失/重复/冲突事件与条目（只检查，不应用）。
- **行级 diff/删除预览**：manifest 显示移除条目与正文行级 diff。
- **看板列/拖拽测试**：列显示配置，拖拽组件测试。
- **流式 bundle**：`?stream=1` chunked 输出。
- **新 stream 事件同步**：`sync.apply` 重链缺失 stream。
- **已有 stream 前缀合并**：payload 前缀兼容时追加后缀，发散则冲突。
- **Block diff/删除详情**：blocks JSON diff，删除条目可展开正文。
- **age 加密资产包**：`?encrypt=1` + 口令导入/导出。
- **磁盘级 bundle**：`?disk=1` 临时文件流式 tar。
- **Playwright 拖拽 E2E**：mock RPC + 看板拖拽。
- **发散 stream 策略**：`conflict_policy=skip|theirs|fields`，fields 做三方字段合并。
- **会话密钥轮换**：`auth.rotate` 更新 `session-token` 并失效旧 token。
- **真实 daemon Playwright E2E**：真实 daemon + 临时 vault + 拖拽归档。
- **多端同步**：设备 ID、sync.status、远程 sync.apply_snapshot；CRDT 未实现。
- **LWW**：`conflict_policy=lww` 整条按 updated_at 选新。
- **同步游标**：`sync.pack`/`sync.apply_pack`；tags/collections 在 fields 下做 G-Set union。
- **字段级 LWW**：`conflict_policy=field_lww`，按字段事件时间选新。
- **同步 UI**：设备/head 展示、同步包导出导入、同步报告弹窗。
- **sync.pull**：服务端从 loopback peer 拉取打包并应用。
- **富块编辑器**：table/image/attachment/callout + marks + nested bullet + undo/redo。
- **检索/视图**：facets、搜索排序、保存视图 layout/columns。
- **数据模型/资产**：集合 ID 关系、缩略图、上传转 attachment/image block、索引重建报告。
- **同步墓碑**：tag/collection 由历史重建 add/remove，同时间 remove 胜出。
- **事件 HLC**：固定宽度物理时间-计数器-设备，field_lww 优先 HLC。
- **桌面/同步/RSS**：密度、快捷键、文件拖入、Tauri 全局快捷键、Peer 自动拉取、RSS、30s 刷新、Linux CI。
- **异步索引重建**：`search.rebuild_async/status/cancel`，UI 进度/取消（每 256 条）。
- **诊断指标**：vault/index 磁盘大小。
- **同步 peer 表**：URL/token/cursor/last_sync 持久化。
- **同步冲突列表**：报告返回冲突 stream id/字段，UI 展示。
- **peer 推送**：`sync.push_peer` + UI 推送按钮。
- **桌面 CI**：Linux WebKitGTK 下 `cargo check` 桌面 crate。
- **自动同步退避**：失败 60→120→240→300s。
- **自动推送**：选中 peer 后每 60s push。
- **SSE 实时刷新**：15s tick，EventSource 刷新当前视图。
- **逐字段 ours/theirs**：冲突面板选择字段并应用到 pack。
- **后台同步调度**：`LIVEHUB_SYNC_INTERVAL_SECS` 服务端自动 pull/push。
- **集合 ID 过滤**：`items.list collection_id`。
- **collection_id: 搜索**：解析 ID 后走名称索引。
- **collection_ids 响应**：item 读/写/搜索响应附带 ID 数组。
- **向量时钟观测**：SyncPack/SyncStatus 按设备统计 HLC。
- **集合 ID 筛选 UI**：下拉按 ID 筛选/搜索。
- **keyset 分页**：cursor 使用 `(score, segment, doc)` search-after，并按索引代际校验；索引变化后旧 cursor 返回 `-32008`，UI 提示重新搜索。
- **索引可重建**：索引位于 `vault/search/`，可从 SQLite 重建；`LIVEHUB_REBUILD_SEARCH=1` 可强制重建。
- **Web UI**：主题切换、键盘焦点、响应式布局。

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
