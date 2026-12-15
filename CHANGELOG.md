# 变更记录

本文件记录 LiveHub 的重要变更。

格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，
版本号遵循 [Semantic Versioning](https://semver.org/lang/zh-CN/)。

## [未发布]

### 新增

- 集合管理列表移到右栏；捕获中的集合输入改为可搜索的大尺寸多选弹层。
- Chrome 书签扫描支持 `AccountBookmarks`（登录账号书签），并在存在时与 `Bookmarks` 合并根与同名文件夹。
- 书签扫描报告增加 `profile_inventory`：列出 Local State / 目录发现但没有 `Bookmarks` 的 profile、只存在 `.bak`、目录缺失或不可读的情况。
- macOS 书签扫描权限提示：明确引导完全磁盘访问权限，并支持 `LIVEHUB_CHROME_ROOT` 可读副本。
- 书签审阅与提升：Web 暂存库支持 profile/文件夹/域名/状态/重复筛选、目标标签/集合分类、忽略与提升为条目；条目响应带 `bookmark_source` 来源徽标。
- 书签暂存导入：`chrome-bookmarks/import` 幂等写入暂存库，支持 `bookmarks.runs` / `bookmarks.list`、CLI `bookmarks import|runs|list`，快照 v6 包含暂存数据；尚不创建条目。
- 新增声明式插件机制与 Chrome 书签插件：只读扫描所有 Chrome profile，输出 profile/文件夹/重复 URL/协议报告；插件入口位于 Web 右栏，提供 `plugins.list` / `plugins.run`。
- 新增「详细捕获」弹窗：标题、块编辑器、媒体、标签、集合、关系；创建时也可直接填写元数据。
- 配色新增 10 套复古未来风格：蒸汽朋克、柴油朋克、原子朋克、赛博朋克、磁带未来主义、太空未来主义、合成器浪潮、蒸汽波、Y2K、Frutiger Aero。
- `lh-cli` / `livehub` CLI 客户端：JSON-RPC 条目、搜索、生命周期、集合、视图、资产、审计、备份、导入导出与通用 request。
- `brief/API.html`：无前端 API 参考与在线 JSON-RPC 测试器；配套 `brief/api-gateway.mjs` 本地网关。
- 本地 session 认证：仅 loopback 的 Bearer token + HttpOnly/SameSite cookie，
  CSRF 自定义请求头校验，token 以 `0600` 权限持久化。
- 条目生命周期：更新、归档、移入回收站、恢复；列表/搜索支持 lifecycle 筛选。
- React UI：编辑、按活跃/归档/回收站筛选、生命周期操作、认证引导。
- 审计链校验：`audit.verify` RPC + `GET /api/audit/verify`，返回
  `prev_hash_mismatch` / `hash_mismatch` 与 head hash。
- Tantivy 中文全文检索：单字 + 重叠二元组、英文小写词、标题加权、
  lifecycle 过滤；索引可从 SQLite 重建。
- 新增 `lh-index-tantivy` crate 与 `SearchIndex` 端口；搜索错误码 `-32003`。
- 搜索高亮与分页：`items.search_page` 返回 total/offset/has_more、
  标题/正文命中片段与字符范围；Web 支持高亮和“加载更多”。
- 短语查询：引号查询要求相邻，如 `"本地优先"`；新增 phrase 字段与索引版本 2。
- 游标分页：`next_cursor` 带索引代际；索引变化后旧 cursor 返回 `-32008`。
- 真正的 keyset 搜索：v2 cursor 使用 `(score, segment, doc)` search-after，稳定排序，兼容 v1 offset cursor。
- 搜索查询语法：AND/OR/NOT、隐式 OR、括号、`title:`/`body:`、引号短语与转义；中文多字查询改为 bigram 精度。
- 审计 checkpoint：持久化 head_seq/head_hash/checkpoint_hash，支持列表与锚点复核；Web 可下载 JSON 锚点。
- 标签/集合/关系基础版：条目 metadata、出边关系、快照 v3、Web 编辑与 chip 展示。
- 集合登记与反链：collections 表、collections.create/list、派生 item_relations 与 backlinks 查询。
- tag:/collection: 搜索：Tantivy tags/collections 字段、精确过滤与组合查询，Web chip 可点击。
- Tauri 2 桌面壳：加载本地 daemon Web UI，可配置 `LIVEHUB_URL`；桌面 target 独立于 root workspace。
- 块编辑器基础版：Markdown-backed 段落/标题/引用/列表/代码块，增删/排序，body 仍可搜索与导出。
- 集合 ID/CRUD：collections 增加 id，支持 rename/delete；条目名称引用随 CRUD 更新。
- 结构化 block schema：新增 lh-blocks crate，稳定 ULID、嵌套 bullet、inline marks、校验与 Markdown 渲染。
- Tauri sidecar/托盘：自动拉起 livehubd、托盘显示/退出、关闭隐藏、退出清理。
- 富内容块/协同 spike：table/image/attachment/callout 与顺序 BlockOp 操作日志。
- block 持久化：Item.blocks、blocks_json、快照 v4、API/编辑器提交结构化块。
- 附件资产：vault/assets 内容哈希去重、assets API、受保护下载、Web 上传。
- 协同选型 spike：ADR-0008 暂不引入 CRDT/OT，记录 last-writer-wins 实验。
- 发布流水线脚手架：CI、桌面 draft release、签名/公证/自动更新清单。
- P1 盘点：明确已完成/部分完成/剩余项与 MVP 退出差距。
- 保存视图：saved_views CRUD、列表 tag/collection 筛选、updated/created/title 排序，Web 视图栏。
- 命令面板/检查器/撤销：Cmd/Ctrl+K、条目历史重放、撤销到上一版（新事件）。
- 备份/恢复/诊断：备份轮转、空 vault 恢复、诊断计数/大小。
- 100k 基准/10k 导入：lh-bench、批量索引、items.import_bulk、Web 多文件导入。
- 安装包 sidecar：Tauri resources 打包 daemon/web，签名脚本与 CI secrets 占位。
- 表格视图/资产 GC/定时备份：列表/表格切换、assets.gc、LIVEHUB_BACKUP_INTERVAL_SECS。
- 任意版本恢复/前端测试：items.restore_version、历史恢复按钮、Vitest + CI。
- 非空 vault 覆盖恢复：pre-restore 备份、clear_data、搜索重建、UI 覆盖确认。
- 备份合并恢复：merge 只添加缺失条目，跳过已存在 ID，自动 pre-restore。
- 资产随快照：快照 v5 内嵌 base64 资产，导入校验哈希/大小。
- 恢复 manifest：backups.inspect 预览新增/已存在条目与资产，UI 检查弹窗。
- 看板视图/组件测试：lifecycle 三列看板，Testing Library + jsdom。
- 资产 bundle：GET /api/assets/bundle 导出 tar（manifest + assets）。
- 合并冲突：overwrite_conflicts 支持同 ID 覆盖，报告 added/updated/skipped。
- 内容 diff/plan token：字段级变化预览，stale manifest 返回 -32009。
- 资产包导入/gzip：POST tar 导入，GET ?gzip=1，UI 导入/导出。
- 看板拖拽/group_by：状态/标签/集合分组，拖拽 lifecycle。
- 事件同步检查：sync.plan 缺失/重复/冲突事件与条目。
- 行级 diff/删除预览：manifest 增加 removed 列表与正文 LCS diff。
- 看板列/拖拽测试、流式 bundle、sync.apply 新 stream 事件重链。
- 已有 stream 前缀合并、Block diff、删除详情。
- age 加密资产包导出/导入。
- 磁盘级 bundle、Playwright 拖拽 E2E、sync 发散冲突 skip/theirs/fields。
- 会话密钥轮换、真实 daemon Playwright E2E、多端同步现状记录。
- 设备 ID/sync.status、远程 sync.apply_snapshot、LWW 策略。
- sync.pack 游标、sync.apply_pack、tag/collection G-Set。
- 字段级 LWW（field_lww）。
- 同步 UI：设备/head、同步包导入导出、同步报告。
- loopback sync.pull（自动同步基础）。
- 结构化富块编辑器：table/image/attachment/callout、marks、nested bullet、undo/redo。
- 检索/视图：facets、搜索排序、保存视图 layout/columns。
- 集合 ID 关系、资产缩略图、上传转块、索引重建报告。
- 同步 tag/collection observed-remove dot 集合。
- 事件 HLC（ms-counter-device），field_lww 优先 HLC。
- 密度/快捷键/文件拖入、Tauri 全局快捷键、Peer 自动拉取、RSS、Linux CI、第二实例脚本。
- 异步索引重建状态、进度与取消。
- 诊断增加 vault/index 磁盘指标。
- 同步 peer 表（cursor/last_sync）。
- 同步冲突 stream 列表。
- peer 推送（sync.push_peer）。
- 桌面 CI 编译门。
- 自动同步失败指数退避。
- 自动推送（每 60s，失败退避）。
- SSE 实时刷新（15s tick）。
- 冲突逐字段 ours/theirs 合并。
- 服务端后台同步调度（LIVEHUB_SYNC_INTERVAL_SECS，pull+push，jitter，ack）。
- items.list 支持 collection_id。
- 搜索支持 collection_id:。
- item 读/写/搜索响应返回 collection_ids。
- SyncPack/SyncStatus 暴露观测向量时钟。
- 集合筛选 UI 支持 ID 下拉。
- 更新/签名脚手架文档与示例配置。
- 快照 schema v2，保留 lifecycle；v1 快照仍可导入。
- ADR-0007、P1/P1.1 任务拆解与 UI 截图。

### 改进

- 新增 ADR-0012：图片/附件的输入与展示（记录 P-011 的决策与实现取舍）。
- 修复集合筛选：`items.list` 的 `collection` 按名称过滤，`collection_id` 仍按 ID 解析。
- 正在编辑提示条与底部都使用「保存修改」；下方增加大号 danger 取消按钮，宽度更窄；确认框取消按钮改为「继续编辑」。
- 错误提示条改为固定浮层，页面滚动后仍可见，并支持关闭。
- 左侧集合列表显示每个集合的条目总数（跨生命周期）。
- 修复编辑旧条目时图片/附件被当作文本块：加载时识别并修复扁平化媒体段落。
- 编辑条目时图片预览直接使用原图，避免缩略图失败导致不显示。
- 修复大附件上传：`/rpc` body limit 提升到 16MB；GIF 等不可生成缩略图的图片回退原图，不再显示破图。
- 图片/附件输入与展示升级：多选/拖入上传、内联预览、列表/看板/表格媒体、lightbox 与附件卡。
- 布局切换按钮增加间距；看板分组改用与标签/集合一致的 UiSelect，并收敛为原下拉宽度。
- 集合筛选只列出计数大于 0 的集合，避免空集合占位。
- 创建/重命名集合名称重复时返回冲突，并在集合表单内提示，不再静默复用旧集合。
- 看板分组选择前置，标签/集合分组的列选择动态对应实际列。
- 信息流筛选改为两层工具条：视图/布局/排序 + 标签/集合/当前筛选摘要；生命周期 tabs 显示计数，移除重复 facet 行。
- 新增 `docs/proposals/` 未来开发提案：事件 upcast、硬删除、同步 v2、CRDT、插件、本地 AI、导入连接器、移动端、外部锚定、工作区权限。
- 新增 `docs/theory/` 理论文章：事件溯源、本地优先、时间与因果、审计链、检索、信息架构、交互恢复、安全边界、耐久性、UI as Data。
- 保存条目/修改后焦点自动回到标题输入框，方便连续捕获。
- 顶栏「密度」升级为「体验」：整合主题、配色、密度与活跃度（安静/活泼）；活泼增加轻量环境色、点阵、hover 浮起与选中光晕，尊重减少动态。
- 快捷键弹层支持点击外部、Escape 关闭。
- 体验弹层移除顶部「Experience / 体验」标题行，进一步简化。
- 体验弹层移除多余的「关闭/完成」，改为外部点击、Escape 或再次点击触发器关闭。
- 顶栏明确配色/密度/主题标签与快捷键入口；活动/审计区分事件总数与最近显示范围。
- 顶栏移除条目/事件统计，改为带标签的配色/密度/主题选择和快捷键入口；活动/审计显示事件总数与最近显示范围。
- 按 Quiet Instrument 完成一次 Web UI 审视：移除页面径向光晕、品牌渐变、面板/卡片阴影，改为平面表面 + 边框；调整页面间距与版本文案。
- 设计语言独立成文：`design/languages/`，Quiet Instrument 详细规范、四种参考语言（含 Lattice 网格卡片）与未来融合规则。
- Quiet Instrument 组件文档扩展：覆盖现有 primitives/compound、计划组件、状态矩阵、API 原则与测试要求。
- Quiet Instrument 文档目录化：保留入口页，拆分为身份、基础、组件、页面骨架、页面区域、状态、语气/无障碍、平台/实现、融合/评审 9 个章节。
- Quiet Instrument 页面模式细化：页面层级、应用骨架、6 类页面模板、布局选择、覆盖层尺寸、状态、响应式与开发者验收清单。
- “活动 / 审计”改为入口按钮与弹窗，事件、校验、锚点集中展示，不再占用右侧常驻面板。
- “数据主权、同步与维护”改为活动/审计面板上方的入口，点击打开分组维护弹窗；不再占用捕获列，避免滚动遮挡。
- 快速捕获面板改版：Capture 标题、文件拖入式附件入口、全宽主按钮、可折叠的数据主权/同步工具。
- 设计系统 CSS 迁移到 `--lh-*` 语义变量，新增设计 token CI 检查与 Playwright 视觉回归基线。
- 新增 `design/` 设计系统：Quiet Instrument 方向、semantic tokens、foundations、组件/模式规格与静态样张。
- 删除集合/视图/peer/条目改用统一确认对话框，替代系统 `window.confirm`；包含危险操作样式、取消与处理中状态。
- 所有系统 `prompt`/`confirm` 已替换为共享自定义对话框：集合改名、保存视图、链接、RSS、资产包口令、peer、版本恢复、备份恢复、密钥轮换。

### 修复

- 信息流“全部”只显示活跃条目：前端现在显式传 `lifecycle: "all"`，同时修正全部视图的 tag/collection facets。
- 空条目首次打开时，块编辑器必须先点“添加块”才能输入；已初始化并归一化首个段落块。
- 生命周期 facet 计数错误：选中 active 时 archived/trashed 显示为 0；改为按全 vault 计数，标签/集合仍按当前生命周期。
- 保存条目后页面空白：Tamagui 未配置动画驱动，Toast 触发 `Error 011`；补上 CSS animations driver，并增加 UI 保存回归 E2E。

### 变更

- JSON-RPC 生命周期方法与条目 payload 增加 `lifecycle`。
- `/rpc` 与 `/api/*` 需要认证；`/health` 保持公开。

## [0.1.0] - 2026-12-09

### 新增

- Rust workspace：domain / ports / app / SQLite 适配器 / API / server。
- 纯 `decide/evolve` 领域函数，含校验与重放测试。
- SQLite 追加式事件日志、item 投影、BLAKE3 哈希链。
- JSON-RPC：创建/列表/搜索/读取、事件、统计、导出、导入。
- React + TypeScript P0 Web 壳：创建/搜索/活动/导入导出/主题。
- 快速快照导出与空 vault 恢复；非空 vault 返回 409。
- 总体方案 v0.3、ADR-0001~0006、P0 任务拆解、UI 截图。
- 仓库规范：CI、贡献指南、安全策略、变更记录、editorconfig。
- Tamagui Phase 0：pnpm workspace、shared tokens/UI、Expo 原生骨架。
- Tamagui Phase 1a：Web Provider、主题/状态/布局导航按钮迁移。
- Tamagui Phase 1b：搜索提交按钮与共享空态。
- Tamagui Phase 1c：共享 SearchBar 与 ref focus。
- Tamagui Phase 1d：品牌、统计 pill、ghost 主题按钮。
- Tamagui Phase 1e：共享 Modal，命令面板/同步报告/备份预览迁移。
- Tamagui Phase 1f：UiSelect，密度/保存视图/排序/集合选择迁移。
- Tamagui Phase 1g：Badge/Banner、按钮基础色与搜索布局修复。
- Tamagui Phase 1h：看板列配置 Checkbox 迁移。
- Tamagui Phase 1i：ToastHost 与表格 Badge。
- 主题三态：自动/浅色/深色，跟随系统并支持快捷键。
- Web 代码分割：Tamagui vendor chunk，消除大 chunk 警告。
- P1.93：apps/web 并入 workspace，CommandPalette 懒加载，Toast 覆盖主要动作。
- P1.94：浅/深主题视觉核对，Modal 使用面板背景，E2E 串行稳定。
- P1.95：6 套主题调色板（CSS + Tamagui）、主题选择器、响应式与选中按钮对比度修复。
