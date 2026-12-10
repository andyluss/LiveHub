# P1 盘点：当前剩余与收口批次

> 日期：2026-12-10  
> 基线：P1.57（含同步/资产/恢复/Playwright 收口）  
> 对照：[总体方案 v0.54](../00-LiveHub-总体方案.md) · [任务索引](README.md)

## 0. 说明

旧盘点停留在 P1.24 前后，已有多项过时。本文按当前代码重新盘点，并把剩余需求按**功能相关性**分组，每组目标是一次专注完成。

## 1. 当前已经完成

- daemon + SQLite 事件日志/投影 + JSON-RPC；
- 本地 session 认证、CSRF、会话密钥轮换；
- 条目生命周期、审计链、checkpoint；
- Tantivy 中文检索、查询语法、keyset 分页；
- 标签/集合/关系/反链；
- 基础块编辑器、结构化 block 持久化；
- 附件资产、GC、缩略图以外的资产能力；
- 快照 v5、资产随快照、恢复 manifest、内容 diff/plan token；
- 非空覆盖/合并/冲突恢复；
- 资产 bundle：tar/gzip/age/磁盘级/导入导出；
- 列表/表格/看板、group_by、拖拽、列配置；
- 命令面板、历史/版本恢复；
- 100k 基准、10k Markdown 导入（本机）；
- Tauri 壳/sidecar/托盘、签名/updater 脚手架；
- Vitest 9 个、Playwright 2 个（mock + 真实 daemon）；
- 设备 ID、sync.pack/apply、G-Set、字段级 LWW、同步 UI、loopback sync.pull。

## 2. P1 剩余需求（按功能分类）

| 分类 | 剩余需求 | 建议一次性交付 | 完成判据 |
|---|---|---|---|
| A. 检索与视图 | 搜索 facet；搜索排序；多条件筛选；视图布局/列配置随保存视图恢复 | facets + sort + view layout 持久化 | 保存含 layout/columns/filters 的视图，刷新完全恢复 |
| B. 编辑与块 | 富块 UI（table/image/attachment/callout）；嵌套/marks 不扁平化；块级反链；redo/编辑器 undo | 富块编辑器一轮：table/image/attachment/callout + marks + nested + redo | 创建/编辑/重开不丢结构；Markdown 一致；测试覆盖 |
| C. 数据模型与资产 | 条目直接引用集合 ID；资产缩略图；attachment block 转换；索引重建进度/失败恢复 | 集合 ID 迁移 + 缩略图 + 重建状态 | 重命名集合不触碰条目；缩略图可见；重建有进度 |
| D. 桌面体验 | 主题/跟随系统；密度；快捷键定制；Tauri 全局快捷键；文件拖入/快速捕获 | 桌面效率包 | 设置持久化；全局快捷键可唤起；拖入 Markdown 可建条目 |
| E1. 同步正确性 | 真正 OR-Set tombstone；HLC/向量时钟；跨设备冲突语义 | OR-Set + HLC 一轮 | 删除标签不复活；时钟偏移不误判；双设备测试 |
| E2. 同步操作/UI | peer 表；自动 pull/push；ack/重试/退避；逐 stream/字段冲突 UI；跨机器 TLS | peer + 调度 + 冲突面板 | 两 daemon 自动同步；冲突可逐字段选择 |
| F. 发布与跨平台 | 真实 macOS 签名/公证；Windows 签名；Linux 包；updater/回滚；CI 矩阵；首次启动/端口冲突 | 真实安装包 + 签名 + updater + 冒烟 | 干净机器安装可用；升级/回滚成功 |
| G. 验收与性能 | 7 天自用；100k 内存/磁盘指标；Win/Linux 基准；第二实例正式验收；测试覆盖 | 验收包 | 真实使用记录、指标表、第二实例导入 |
| H. 可选/非 MVP | RSS；事件订阅/实时刷新；PWA/移动；角色权限 UI | 不进 P1 收口 | 单独排期 |

## 3. P1 MVP 硬门槛

| 门槛 | 状态 |
|---|---|
| 连续 7 天自用 | 未达成 |
| 10k Markdown 导入 | 已达成（14.2s，本机） |
| 100k 搜索/列表 | 本机达成（16ms/108ms）；缺内存/磁盘与 Win/Linux |
| 备份恢复 | 已达成（空/覆盖/merge/冲突/资产/加密包） |
| 第二实例导入 | 机制有，正式验收未做 |
| 可分发安装包 | 未达成 |
| 日常编辑 | 部分（基础块编辑器；富块/嵌套/marks/redo 缺） |
| 前端回归 | 部分（9 Vitest + 2 Playwright） |

## 4. 建议执行顺序

1. **B 编辑与块**（当前批次）
2. **A 检索与视图**
3. **C 数据模型与资产**
4. **E1 同步正确性**
5. **E2 同步操作/UI**
6. **D 桌面体验**
7. **F 发布与跨平台**
8. **G 验收**：贯穿全程，每个批次补测试；7 天记录独立推进

## 5. 已完成批次

### B 编辑与块（P1.58）

已交付：

- BlockEditor 直接编辑 `StructuredBlock[]`，不再经过 Markdown 扁平化；
- 支持 table/image/attachment/callout；
- 支持 inline marks（bold/italic/code/link）；
- 支持 bullet 子块（至少一层）；
- 支持 undo/redo；
- 保存/重开不丢结构；
- 补组件测试。

完成后再进入 A。

风险：

| 风险 | 缓解 |
|---|---|
| 富块 UI 改动触碰保存链路 | 先改 `editingBlocks` 单一来源，再加类型 |
| 服务端 block 校验严格 | UI 只生成合法 table/image/attachment/callout |
| 嵌套/撤销引入状态复杂 | 先一层 children + 本地历史栈 |
| 旧条目 blocks 为空 | 打开时从 body 迁移为段落块 |


### A 检索与视图（P1.59）

已交付：facets、搜索排序、保存视图 layout/columns。  
未做：时间范围筛选、查询相关 facets、非 relevance 深度分页。


### C 数据模型与资产（P1.60）

已交付：集合 ID 关系表、重命名同步、缩略图、上传转 attachment/image block、search.rebuild 报告。  
未做：纯 ID 投影、缩略图不放大、后台重建进度/失败恢复、资产选择器。


### E1 同步正确性（P1.61 部分）

已交付：tag/collection 事件 id dot、observed-remove、并发 add 保留。  
未做：完整向量时钟、跨副本 causal context。


### E1 同步正确性（P1.62 完成）

已交付：墓碑集合、事件 HLC、远端时钟观察、field_lww 使用 HLC。  
未做：严格 OR-Set（observed-remove unique dots）、完整向量时钟。


### D 桌面体验（P1.63 部分）

已交付：密度、快捷键配置、文件拖入、30s 刷新。  
未做：Tauri 原生全局快捷键、快速捕获窗口。

### E2 同步操作/UI（P1.63 部分）

已交付：Peer URL/token、60s 自动拉取、立即拉取、同步报告。  
未做：peer 表/ack/退避/双向 push、逐字段冲突选择。

### F 发布（P1.63 部分）

已交付：desktop.yml Linux matrix、WebKitGTK 依赖。  
未做：真实签名/公证、Tauri updater、Windows 安装验证。

### G 验收（P1.63 部分）

已交付：`scripts/e2e-second-instance.sh` + CI。  
未做：7 天自用、Win/Linux 性能指标。

### H 可选（P1.63 部分）

已交付：RSS preview/import、30s 刷新。  
未做：SSE/WebSocket 事件订阅。


### 索引重建异步化（P1.64）

已完成：`search.rebuild_async`、`search.rebuild_status`、UI 轮询、失败记录。  
已交付：取消；未做：断点恢复；进度每 256 条更新。


### G 验收指标（P1.65 部分）

已交付：vault_bytes/index_bytes 诊断。  
未做：进程 RSS/CPU、Win/Linux 实测、7 天自用。


### E2 peer 表（P1.66 部分）

已交付：sync_peers 表、cursor/last_sync、peer API。  
未做：ack、双向 push、失败 last_error 写入。


### E2 冲突列表（P1.67）

已交付：SyncApplyReport.conflicts（stream/title/fields/current/backup），UI 可展开查看；逐字段 ours/theirs 见 P1.73。  
未做：冲突条目跳转。


### E2 peer 推送（P1.68）

已交付：sync.push_peer、UI 推送按钮；后台 pull+push 见 P1.74。  
已加 remote_head ack 与 jitter；未做：并发保护。


### F 桌面 CI（P1.69）

已交付：CI desktop job，Linux WebKitGTK 下 cargo check 桌面 crate。  
未做：真实 bundle/签名/updater。


### E2 自动同步退避（P1.70）

已交付：前端自动 pull 失败指数退避 60→300s。  
未做：jitter、后台调度、push 自动重试。


### E2 自动推送（P1.71）

已交付：选中 peer 自动 push、失败退避、pull 携带 peer_id；后台调度见 P1.74。  
未做：ack、jitter。


### H SSE 实时刷新（P1.72）

已交付：/api/events/stream 15s tick + UI EventSource。  
未做：事件级增量、last-event-id、断线补发。


### E2 逐字段 ours/theirs（P1.73）

已交付：field_choices、冲突面板逐字段选择、应用选择。  
未做：pull 冲突手工解决、base 值展示、全部选择快捷键。


### E2 后台调度（P1.74）

已交付：LIVEHUB_SYNC_INTERVAL_SECS 定时 pull + push peer。  
已加 0–25% jitter；未做：并发保护、后台任务状态。


### 集合 ID 过滤（P1.75）

已交付：items.list collection_id，内部解析 ID→名称；collection_id: 搜索见 P1.76。  
未做：Item.collections 纯 ID 投影。


### collection_id: 搜索（P1.76）

已交付：query 中 collection_id: 解析为名称。  
未做：索引字段 ID 化、UI 提示。


### collection_ids 响应（P1.77）

已交付：item 读/写/搜索响应返回 collection_ids，名称兼容。  
未做：纯 ID 投影。


### 向量时钟观测（P1.78）

已交付：SyncPack/SyncStatus vector_clock（按设备计数）。  
未做：完整 causal context、参与冲突裁决。


### 集合 ID 筛选 UI（P1.79）

已交付：集合下拉按 ID 过滤/搜索，名称入口保留。  
未做：多集合 ID、投影 ID 化。


### F 更新/签名脚手架（P1.80）

已交付：release-updater 文档、updater.example.json、CI secret 透传说明。  
未做：真实证书/公证、updater 端点、7 天自用。
