# LiveHub 总体方案

> **项目代号**：LiveHub  
> **文档版本**：v0.90（P1.93 Workspace/懒加载/Toast）
>
> **日期**：2026-12-09
>
> **状态**：P0–P1.62 已完成：本地认证/生命周期、审计/checkpoint、Tantivy 检索、查询语法、标签/集合/关系、集合/反链/CRUD、tag/collection 搜索、Tauri 桌面壳、富块编辑器、结构化 block 持久化、附件资产、协同 spike、发布脚手架、保存视图、命令面板/撤销、备份/诊断、100k 基准/10k 导入、安装包 sidecar/签名脚手架、表格/资产 GC/定时备份、任意版本恢复/前端测试、非空覆盖/合并恢复、资产随快照、恢复 manifest、看板/组件测试、资产 bundle、合并冲突、内容 diff/plan token、资产包导入/gzip、看板拖拽/group_by、事件同步检查、行级 diff/删除预览、看板列/拖拽测试、流式 bundle、新 stream 事件同步、已有 stream 前缀合并、Block diff/删除详情、age 加密资产包、磁盘级 bundle、Playwright 拖拽 E2E、发散 stream 字段合并、会话密钥轮换、真实 daemon E2E、多端同步现状、设备 ID/远程同步、LWW、同步游标/G-Set、字段级 LWW、同步 UI、sync.pull、富块编辑器、搜索 facet/视图布局、集合 ID/缩略图/附件块/索引重建、同步墓碑、事件 HLC；见 `docs/tasks/` 索引。
>
> **目标读者**：项目发起人、架构师、全栈 / Rust 工程师、扩展开发者  
> **一句话**：LiveHub 是一个 local-first、可审计、可组合、以函数式内核驱动的个人与小团队“信息操作系统”。

### 阅读地图

- **只想知道结论**：读 0、3、21、23。
- **关心架构与技术选型**：读 4–8，再看 12–14。
- **关心扩展与 GUI 定制**：读 12、14。
- **关心工程落地与排期**：读 18–20。
- **查看已确认决策**：直接看 21。

---

## 0. 摘要

LiveHub 要解决的不是“再做一个笔记软件”，而是一个更底层的问题：

> **让用户用一个可掌控的系统，统一管理自己产生的信息、外部流入的信息，以及围绕信息发生的处理、决策、创作和展示。**

系统由四层能力构成：

1. **信息底座**：统一对象模型、关系、版本、来源、权限、审计。
2. **信息处理**：采集、解析、去重、富化、索引、自动化、决策支持。
3. **信息体验**：可组合的工作台、视图、仪表盘、主题、快捷键、插件 UI。
4. **信息交换**：开放 API、导入导出、连接器、可选同步与协作。

### 0.1 六个关键架构赌注

| # | 赌注 | 说明 |
|---|---|---|
| 1 | **模块化单体 + 本地 daemon** | 不做微服务。一个 `livehubd` 进程承载核心，Web UI、桌面壳、CLI、插件都通过稳定协议访问。 |
| 2 | **函数式内核 + 命令式外壳** | 领域层是纯函数：`decide(state, command) -> events/effects`、`evolve(state, event) -> state`；IO 只在适配器和运行时。 |
| 3 | **事件日志 + 投影 + 文档 CRDT** | 所有变更可追溯、可重放、可审计；查询走投影；协作文档走 CRDT。不是“纯事件溯源原教旨主义”。 |
| 4 | **能力制 WASM 扩展 + 受信 sidecar** | 第三方扩展默认跑在 Wasmtime 沙箱里，按能力授权；需要原生能力时显式安装“受信 sidecar”。 |
| 5 | **UI as Data + 渲染器协议** | 布局、视图、查询、主题都是可版本化、可导出、可 diff 的数据；Web 与原生渲染器实现同一套协议。 |
| 6 | **开放格式与数据主权** | SQLite、JSON、Markdown、Parquet、内容寻址 blob；一键导出、离线可用、无强制云账号。 |

### 0.2 第一版（已确认）

**MVP 只做“个人知识核心”**，不做多人同步、不做 AI 的完全自治代理、不做原生渲染器：

- 本地 daemon + Web UI + 桌面壳（Tauri）。
- 笔记/文档、统一条目、标签、集合、关系。
- 全文检索（中文可用）、过滤、保存视图。
- Markdown/JSON 导入导出、备份恢复。
- 事件日志、审计、权限提示。
- P1 末尾可选：一个只读 RSS 示例连接器，用于验证扩展边界；不作为 MVP 必须项。

预计 **2 名工程师 10–14 周**可到“日常可用”的 MVP；单人开发按 1.8–2.2 倍估算。完整愿景是 9–12 个月以上的持续工程，不宜一次性铺开。

### 0.3 已确认的关键决策

2026-12-09 已确认以下六项（完整选项见 [第 21 节](#21-决策清单)）：

| 决策 | 选择 |
|---|---|
| D1 MVP 范围 | **个人知识核心**：条目/文档/关系/搜索/视图/导入导出优先；连接器、自动化后置 |
| D2 原生端策略 | **Tauri 桌面先可用，原生渲染器后置**；保留同一套 UI 协议 |
| D3 同步/多人时机 | **首版单用户本地**；同步/多人放到 P3 |
| D4 Web 框架 | **React + TypeScript** |
| D5 许可证 | **核心 MPL-2.0 + SDK Apache-2.0**（仍需法律审阅） |
| D6 AI 时机 | **可选扩展，P2/P3 接入，默认关闭** |

其余 D7–D10（UI 定制模型、桌面首发平台、团队模式、扩展分发）暂按推荐默认，进入 ADR/P0 前再确认。

---

## 1. 目标与非目标

### 1.1 目标

1. **个人信息管理优先**：收集、整理、检索、关联、回顾、创作、决策、统计、可视化，形成闭环。
2. **外部开放信息可接入**：RSS、HTTP/JSON、文件、网页剪藏、邮件、日历、代码托管等，保留来源与证据链。
3. **非开放信息可扩展**：通过连接器扩展对接需要账号/授权的 API；扩展明确声明权限，用户可审阅、撤销、审计。
4. **用户真正掌握控制权**：
   - 数据默认在本地，离线可用。
   - 全量导出，不锁定格式。
   - 每个写操作有 actor、原因、时间、来源。
   - 每个外部请求可见、可拦、可审计。
   - GUI 的布局、视图、主题、快捷键可改、可导出、可分享。
5. **工程上可持续**：
   - Rust 为核心，TypeScript 为 Web 界面。
   - 函数式范式作为领域建模与状态演进的核心方式。
   - 模块化、层次化、可组合、可扩展。
   - 小核心、稳定契约、充分测试、文档即代码。
6. **Web 优先，原生可期**：
   - 浏览器/PWA 是第一优先体验。
   - 桌面端先可用，再逐步获得非 WebView 的高性能原生渲染路径。
   - 不为“跨端”牺牲核心模型；UI 与核心解耦。

### 1.2 非目标（至少在第一阶段）

- **不做纯 SaaS**：可以有可选的托管同步/托管服务，但核心必须能离线自托管。
- **不做通用操作系统或浏览器**：LiveHub 管理信息，不取代 OS、浏览器、邮件客户端。
- **不做无限扩展的微服务平台**：单机/小团队优先，拒绝为了“未来规模”引入分布式复杂度。
- **不做任意原生代码插件市场**：默认只允许 WASM；原生 sidecar 是显式的“受信扩展”。
- **不做无审批的 AI 代理**：AI 可以建议、草拟、调用只读工具；有副作用的动作必须经过策略或人工确认。
- **不做聊天/社交产品**：评论与协作可以有，但不是即时通讯的主战场。
- **不追求百万级多租户**：个人 10 万–100 万条目、团队几十人是设计目标；更大规模走可选适配器。

### 1.3 成功标准

| 维度 | 可验证标准 |
|---|---|
| 数据主权 | 断网可用；一键导出后可导入空实例；卸载应用不删除 vault；无强制账号 |
| 可审计 | 所有写操作可追溯到 actor/命令/来源；外部网络请求有账本；审计链可校验 |
| 可控制 | 扩展权限可查看/撤销；危险动作需确认；可关闭任意扩展而不丢核心数据 |
| 可定制 | 布局/视图/主题/快捷键可保存、导出、导入；内置视图可 fork |
| 性能 | 10 万条目下搜索 p95 < 150 ms；命令 p95 < 50 ms；冷启动 < 1.5 s（桌面） |
| 可维护 | 领域层无 IO 依赖；核心 crate 依赖规则可在 CI 强制；插件 API 有 semver 与弃用策略 |
| 可恢复 | 备份/恢复演练通过；索引可重建；事件可重放；迁移可回滚到快照 |
| 可访问 | 键盘优先；屏幕阅读器可用；中文输入法/检索可用；对比度与减少动效支持 |

### 1.4 与现有工具的关系

LiveHub 不试图在单点上打败所有工具，而是把它们的“开放部分”组合起来：

| 现有工具 | 可借鉴 | LiveHub 的差异 |
|---|---|---|
| Obsidian / Logseq | 本地优先、Markdown、双链、插件 | 统一对象/关系/来源模型；非纯文件树；内建审计与能力权限 |
| Anytype | 本地优先、对象模型、加密同步 | 更开放的扩展运行时与 Web 优先；可自托管、可审计 |
| AppFlowy / Notion | 块编辑器、数据库视图、模板 | 不做 SaaS 锁定；查询/视图/布局都是可导出的数据 |
| NocoDB / Baserow | 表格视图、字段类型、协作 | 与个人知识、采集、自动化、决策记录深度整合 |
| n8n / Home Assistant | 连接器、自动化、事件驱动 | 自动化是一等公民，但默认本地、可审计、权限最小化 |
| VS Code | 扩展生态、命令面板、工作台 | 面向信息而非代码；UI 贡献以声明式原语为主，降低插件 UI 风险 |

---

## 2. 设计原则

### 2.1 用户主权（User Sovereignty）

- 数据默认落在用户选择的 vault 目录。
- 核心功能不依赖任何云服务。
- 导出不是“附加功能”，而是每个模块的验收条件。
- 删除、迁移、备份、恢复必须是一等能力。

### 2.2 玻璃盒（Glass Box）

- 每个视图都能看到它背后的查询、数据源、刷新时间。
- 每个条目都能看到来源、抓取时间、原始链接、变更历史。
- 每个扩展都能看到它请求的权限、实际网络请求、资源占用。
- 每个自动化都能 dry-run、看执行日志、看失败原因。
- 没有隐藏遥测；默认关闭。

### 2.3 函数式核心，命令式外壳（Functional Core, Imperative Shell）

- 领域决策是纯函数，不读时钟、不读环境、不发网络、不写文件。
- 命令、事件、效果都是数据，可序列化、可测试、可重放。
- 副作用集中在应用服务、适配器和运行时，通过显式的 `Effect` 解释器执行。
- 不追求“纯函数式语言”的教条；性能敏感的适配器允许局部可变状态，但边界清晰。

### 2.4 模块化单体，而非微服务

- 单进程、单数据库、单部署单元，降低个人/小团队的运维成本。
- 模块之间通过显式接口和领域事件解耦，而不是网络调用。
- 需要横向扩展时，优先替换适配器（如 Postgres、对象存储、外部搜索），而不是拆服务。
- 只有在明确的性能/隔离/部署边界出现时，才拆进程。

### 2.5 能力安全（Capability-Based Security）

- 没有“默认全权限”的扩展。
- 每个扩展安装时展示权限清单；运行时按最小权限发放短期能力令牌。
- 文件、网络、密钥、数据读写都经过 host 能力接口。
- 权限授予、使用、撤销都进入审计。

### 2.6 开放格式，反锁定

- 结构化数据：SQLite（开放、可查询）+ JSONL 导出。
- 文档：块 AST（JSON）+ Markdown 导出；不把内容锁在私有二进制里。
- 附件：内容寻址的原始文件，不转码覆盖原件。
- 分析：CSV/Parquet 导出。
- 插件：公开 WIT/JSON Schema；核心不自留私有 API。

### 2.7 小核心，大扩展

- 核心只负责：对象、关系、事件、权限、存储、查询、扩展宿主、UI 协议。
- 具体连接器、行业模板、可视化、AI 能力尽量做成扩展。
- 核心 API 的稳定性优先于功能数量。
- 扩展不能拥有数据；数据属于用户，扩展只是操作者。

### 2.8 UI as Data

- 工作台布局、面板、视图、查询、列、过滤器、主题、快捷键都是数据。
- 数据可版本化、可 diff、可导入导出、可由扩展贡献。
- 用户可以在 GUI 里改，也可以直接编辑 JSON。
- 同一套 `ViewSpec` 可被 Web 渲染器和原生渲染器消费。

### 2.9 Web 优先，原生不被堵死

- Web 是功能最完整、迭代最快的端。
- 桌面端先通过 Tauri 获得系统集成与离线能力。
- 核心与 UI 通过协议解耦，为 Rust 原生渲染器留下路径。
- 原生渲染器优先覆盖高频视图；复杂编辑器/第三方 UI 可用 WebView 岛，但不把整个应用做成套壳。

### 2.10 渐进式复杂度

- 第一版不引入 CRDT 同步、分布式事件总线、向量数据库、AI 代理。
- 但数据模型、ID、版本、事件格式从一开始就为这些能力留好位置。
- 每个阶段都交付可用的纵向切片，而不是“半年后一起可用”。

---

## 3. 关键架构决策

| 决策 | 选择 | 理由 | 主要替代方案 |
|---|---|---|---|
| 部署形态 | 模块化单体 + 本地 daemon | 个人/小团队运维成本最低；本地文件、插件、索引都在同一进程边界内 | 微服务、纯浏览器 WASM、纯 SaaS |
| 领域模型 | 统一 Item + Schema Registry + 关系图 | 既支持内置类型，又支持用户/扩展自定义类型 | 固定表结构、纯文档、纯图数据库 |
| 写入模型 | 命令 → 事件 → 投影 + outbox | 可审计、可重放、可触发自动化；读模型可重建 | 纯 CRUD、纯事件溯源 |
| 文档协作 | 块 AST + CRDT（Loro） | 富文本需要并发合并；结构化字段用版本控制 | 纯 LWW、OT、纯 Markdown |
| 存储 | SQLite（WAL）+ 内容寻址文件 + 搜索索引 | 单文件、事务、生态成熟、易备份；文件系统存大对象 | Postgres 起步、嵌入式 KV、文档数据库 |
| 搜索 | Tantivy（CJK 分词）+ 结构化 SQL + 可选向量 | 中文检索要可控；混合检索可解释 | 仅 FTS5、外部 Elasticsearch |
| 扩展 | WASM Component + 受信 sidecar | 默认安全隔离；原生能力显式升级信任 | 动态库、JS 运行时、纯声明式 |
| UI | React + TS（Web，已确认）；Tauri 壳；原生渲染器后置 | 生态、可维护性、IME/可访问性优先；协议解耦 | SolidJS、Leptos、Dioxus、Slint |
| 同步 | local-first，单用户先行；同步/多人后置 | 先把个人核心做扎实；CRDT/E2EE 成本高 | 服务器优先、首版多人 |
| 许可证 | 核心 MPL-2.0 + SDK Apache-2.0（已确认，待法律审阅） | 核心保持开放，扩展生态不被 copyleft 过度限制 | AGPL-3.0、Apache-2.0/MIT |

> 这些选择不是永久教条。第 20 节给出了“何时应该推翻”的 kill criteria。

---

## 4. 系统总览

### 4.1 逻辑架构

```mermaid
flowchart TB
  subgraph Clients["客户端"]
    WEB["Web / PWA"]
    DESK["桌面壳 Tauri"]
    NAT["原生渲染器（后续）"]
    CLI["CLI"]
    EXTAPP["外部应用 / 脚本"]
  end

  subgraph Daemon["livehubd 本地守护进程"]
    API["接口层<br/>JSON-RPC / HTTP / WS"]
    APP["应用层<br/>用例、事务、策略"]
    DOM["领域层<br/>纯函数 decide / evolve"]
    PORTS["端口<br/>Store / Search / Blob / Secret / Net"]
    ADAPTERS["适配器<br/>SQLite / Tantivy / FS / Keychain / HTTP"]
    RUNTIME["运行时<br/>命令总线、调度器、Outbox"]
    PLUG["扩展宿主<br/>Wasmtime + 能力代理"]
    INGEST["采集管线<br/>连接器、解析、去重、富化"]
    IDX["索引与查询<br/>FTS / 向量 / 图"]
    SYNC["同步模块<br/>CRDT / E2EE（后续）"]
  end

  subgraph Storage["本地数据"]
    DB[("SQLite<br/>事件日志 + 投影")]
    BLOB[("Blobs<br/>内容寻址")]
    SEARCH[("搜索索引<br/>可重建")]
  end

  subgraph Optional["可选"]
    RELAY["同步中继<br/>E2EE"]
    SIDE["受信 Sidecar<br/>JSON-RPC"]
  end

  WEB & DESK & NAT & CLI & EXTAPP --> API
  API --> APP
  APP --> DOM
  APP --> PORTS
  PORTS --> ADAPTERS
  ADAPTERS --> DB
  ADAPTERS --> BLOB
  ADAPTERS --> SEARCH
  APP --> RUNTIME
  RUNTIME --> PLUG
  RUNTIME --> INGEST
  RUNTIME --> IDX
  INGEST --> APP
  PLUG --> APP
  DB -. 可选 .-> SYNC
  SYNC -. 密文变更 .-> RELAY
  PLUG -. 显式受信 .-> SIDE
```

### 4.2 进程模型

| 进程/组件 | 职责 | 是否必须 |
|---|---|---|
| `livehubd` | 核心守护进程：API、领域、存储、索引、调度、插件宿主 | 是 |
| Web UI | 由 daemon 提供静态资源，通过本机 RPC/WS 访问 | 是（Web 端） |
| 桌面壳 | Tauri 窗口、托盘、全局快捷键、文件关联、自动更新 | 桌面端可选 |
| 原生渲染器 | Rust + GPU 的高性能工作台，消费同一 ViewSpec | 后续可选 |
| WASM 扩展 | 连接器、导入导出、视图、自动化动作、AI 工具 | 可选 |
| 受信 sidecar | 需要原生能力的集成，独立进程、显式授权 | 可选 |
| 同步中继 | 只存储密文变更，供多设备/团队同步 | 可选 |
| CLI | 脚本化、导入导出、诊断、服务管理 | 可选 |

### 4.3 写路径

```text
UI / API / 自动化 / 连接器
        │
        ▼
  命令 Command（含 idempotency_key、expected_version、actor）
        │
        ▼
  应用服务：鉴权、策略、加载聚合状态
        │
        ▼
  领域纯函数 decide(state, command, ctx)
        │ 返回 events + effects，或错误
        ▼
  事件存储：事务内追加事件、校验 stream_seq、写审计哈希链
        │
        ├──▶ 投影更新（items / relations / views / ...）
        ├──▶ Outbox（索引、通知、插件、自动化）
        └──▶ 返回新版本 + 事件
        │
        ▼
  事件订阅推送到 UI；UI 以服务端版本为准做乐观更新对账
```

### 4.4 读路径

```text
ViewSpec / QuerySpec
        │
        ▼
  校验 + 查询规划
        │
        ├──▶ SQLite：结构化过滤、聚合、排序
        ├──▶ Tantivy：全文检索、CJK 分词
        ├──▶ 向量索引：语义召回（可选）
        └──▶ 图查询：关系扩展（递归 CTE）
        │
        ▼
  融合排序 + 可解释评分
        │
        ▼
  ViewModel（只读、带来源/新鲜度/权限信息）
        │
        ▼
  Web / 原生渲染器
```

读写分离是**逻辑上的**，不是独立服务。写模型与读模型共享同一个 SQLite 文件，但通过不同的表和接口隔离。

---

## 5. 分层、模块与依赖规则

### 5.1 分层

| 层 | 职责 | 允许依赖 | 禁止 |
|---|---|---|---|
| L0 领域层 `lh-domain` | 类型、值对象、命令、事件、纯函数、策略、错误 | 标准库、`serde`、`ulid`、`time` 等纯数据类型 | `tokio`、`reqwest`、`sqlx`、文件系统、环境变量、系统时钟 |
| L1 应用层 `lh-app` | 用例编排、事务边界、权限检查、命令/查询总线、Outbox 语义 | 领域层、端口 trait | 具体数据库/HTTP/插件实现 |
| L2 端口 `lh-ports` | `EventStore`、`BlobStore`、`SearchIndex`、`SecretStore`、`NetworkBroker`、`Clock`、`IdGen` | 领域层 | 具体适配器 |
| L3 适配器 `lh-adapters-*` | SQLite、Tantivy、文件系统、Keychain、HTTP、Wasmtime | 端口、领域类型 | 接口层、UI |
| L4 接口 `lh-api` | JSON-RPC、HTTP、WebSocket、OpenAPI、鉴权、错误映射 | 应用层 | 直接访问数据库 |
| L5 客户端 `apps/*` | Web、桌面、原生、CLI | 协议/生成类型 | Rust 领域内部类型 |

依赖方向必须向内：`apps → api → app → domain`，`adapters → ports → domain`。`domain` 不依赖任何外层。

### 5.2 建议的 crate 结构

```text
LiveHub/
├── Cargo.toml
├── crates/
│   ├── lh-domain/            # 纯领域：类型、命令、事件、decide/evolve、策略
│   ├── lh-ports/             # 端口 trait 与 DTO
│   ├── lh-app/               # 用例、命令/查询总线、事务、权限编排
│   ├── lh-adapters/
│   │   ├── lh-store-sqlite/  # 事件存储、投影、迁移
│   │   ├── lh-index-tantivy/ # 全文索引、CJK 分词
│   │   ├── lh-blob-fs/       # 内容寻址文件
│   │   ├── lh-secrets-os/    # Keychain / Credential Manager
│   │   └── lh-net-http/      # HTTP 客户端、网络代理
│   ├── lh-plugin-host/       # Wasmtime、WIT、能力代理、扩展生命周期
│   ├── lh-ingest/            # 采集管线、连接器注册表、去重
│   ├── lh-automation/        # 规则、触发器、执行器
│   ├── lh-sync/              # CRDT 同步、中继协议（后续）
│   ├── lh-api/               # JSON-RPC / HTTP / WS / OpenAPI
│   ├── lh-runtime/           # 组装、调度、outbox worker、诊断
│   ├── lh-server/            # livehubd 二进制
│   ├── lh-cli/               # lh 命令行
│   └── lh-testkit/           # 测试夹具、临时 vault、契约测试
├── apps/
│   ├── web/                  # React + TypeScript + Vite
│   ├── desktop/              # Tauri 2 壳
│   └── native/               # 原生渲染器（后续）
├── extensions/
│   ├── sdk/
│   │   ├── wit/              # 扩展 WIT 定义
│   │   ├── rust/             # Rust 扩展 SDK
│   │   └── ts/               # 类型与脚手架
│   ├── examples/
│   └── schemas/              # 扩展清单 JSON Schema
├── docs/
│   ├── adr/                  # 架构决策记录
│   ├── rfcs/                 # 较大变更的 RFC
│   ├── plugin-api/           # 扩展开发文档
│   └── user-guide/
├── xtask/                    # 代码生成、schema 导出、CI 辅助
└── .github/workflows/
```

### 5.3 Crate 预算

不要一开始就拆 30 个 crate。**先用模块表达边界，等编译/测试/发布边界真的需要时再拆 crate。**

起步建议 8 个 crate：

1. `lh-domain`
2. `lh-ports`
3. `lh-app`
4. `lh-store-sqlite`
5. `lh-index-tantivy`
6. `lh-api`
7. `lh-runtime`
8. `lh-server`

`lh-plugin-host`、`lh-ingest`、`lh-automation`、`lh-sync` 按阶段加入；`lh-testkit` 从第一天就有。

### 5.4 依赖规则的强制

- `xtask check-arch`：解析 `Cargo.toml`，禁止 `lh-domain` 依赖 IO crate。
- `cargo-deny`：许可证、重复依赖、已知漏洞、禁用 crate。
- `cargo-machete`：未使用依赖。
- 自定义 lint/测试：领域层不得出现 `std::fs`、`std::env`、`SystemTime::now`、`rand::` 等符号。
- CI 中运行 `cargo tree -e features` 检查特性泄漏。
- API/类型导出由 `xtask` 生成，CI 检查 drift。

### 5.5 为什么不是微服务

- 个人/小团队没有运维微服务的人力。
- 本地优先要求低延迟、离线、单文件备份；跨进程调用会放大复杂度。
- 插件隔离用 Wasmtime 进程内沙箱即可；只有“受信 sidecar”才需要独立进程。
- 模块化单体的边界通过 trait、事件、DTO 保持；未来真的需要拆分时，按边界拆，不按技术层拆。

---

## 6. 函数式内核

### 6.1 核心循环

```rust
pub fn decide(
    state: &ItemState,
    command: ItemCommand,
    ctx: &CommandContext,
) -> Result<Decision, DomainError> {
    match command {
        ItemCommand::Create { title, kind, properties } => {
            let title = Title::parse(title)?;
            let id = ctx.new_id();
            Ok(Decision {
                events: vec![DomainEvent::ItemCreated {
                    id,
                    title,
                    kind,
                    properties,
                    at: ctx.now(),
                }],
                effects: vec![Effect::IndexItem { id }],
            })
        }
        ItemCommand::Archive { id, expected_version } => {
            ensure_version(state, expected_version)?;
            Ok(Decision {
                events: vec![DomainEvent::ItemArchived {
                    id,
                    at: ctx.now(),
                    actor: ctx.actor(),
                }],
                effects: vec![],
            })
        }
    }
}

pub fn evolve(state: &ItemState, event: &DomainEvent) -> ItemState {
    match event {
        DomainEvent::ItemCreated { id, title, .. } => ItemState::new(*id, title.clone()),
        DomainEvent::ItemArchived { .. } => state.archive(),
        // 编译器强制穷尽匹配
    }
}
```

> 说明：这是示意代码。实际实现中，`ctx.new_id()` 会由 `IdGen` 端口提供，`Title::parse` 是 parse-don't-validate 的新类型；`evolve` 在重放旧事件时先经过 upcaster。

### 6.2 纯度规则

领域层必须满足：

1. **不读时钟**：时间由 `CommandContext.now` 传入。
2. **不生成随机数/ID**：ID 由 `IdGen` 传入。
3. **不访问文件/网络/环境变量**：所有外部信息通过参数或已加载状态传入。
4. **不启动异步任务**：领域函数是同步的；异步在应用/适配器层。
5. **不 `panic!`**：领域错误用 `Result` 和 ADT 表达；`unwrap` 仅限测试。
6. **不隐藏全局状态**：不使用 `static mut`、`lazy_static` 业务单例。
7. **事件是过去式**：`ItemCreated` 而非 `CreateItem`；事件不可变、可序列化。
8. **命令是请求式**：可能被拒绝；事件是已发生事实，不应被拒绝。

### 6.3 命令、事件、效果

| 类型 | 含义 | 例子 |
|---|---|---|
| Command | 用户/系统的意图，可能失败 | `CreateItem`、`ArchiveItem`、`LinkItems`、`RunAutomation` |
| Event | 已发生的事实，进入日志 | `ItemCreated`、`ItemArchived`、`RelationAdded` |
| Effect | 提交后要执行的副作用，可重试 | `IndexItem`、`Notify`、`EmitWebhook`、`RunPlugin` |

关键原则：**领域函数不直接执行 Effect**。应用层在事件成功落库后，把 Effect 写入 outbox，由运行时至少一次执行；Effect 必须幂等，或带幂等键。

### 6.4 聚合与流

- 每个条目、文档、自动化、视图、扩展安装都可以是一个聚合/流。
- 流内 `stream_seq` 单调递增，用于乐观并发控制。
- 全局 `global_seq` 用于投影顺序和审计。
- 跨聚合操作由应用层在一个事务内追加多个流，或通过 process manager/saga 完成。
- 快照按流保存，避免重放全部历史。

### 6.5 事件版本与升级

- 事件有 `type` + `schema_version`。
- 读取旧事件时经过 **upcaster** 转为当前版本；upcaster 是纯函数。
- 不修改历史事件；只在投影/读取时升级。
- 每个事件类型有 JSON Schema 与示例，CI 校验兼容性。
- 删除字段走“弃用 + 新事件类型”，不做破坏性变更。

### 6.6 投影

- 投影是 `fold(events) -> read_model`。
- 每个投影记录 `last_global_seq`，支持断点续跑、重建、校验。
- 投影必须幂等：同一事件重复应用不改变结果。
- 重建索引/投影时进入“维护模式”，UI 显示进度；不阻塞核心写入，或短暂只读。
- 投影不是事实来源；事实来源是事件日志 + 快照。

### 6.7 TypeScript 侧的函数式约束

- 严格 `strict`、`noUncheckedIndexedAccess`、`exactOptionalPropertyTypes`。
- 领域 DTO 由 Rust 生成，前端不手写重复类型。
- 组件只做渲染；业务决策通过 command 发给 daemon。
- 复杂 UI 状态用纯 reducer/selector；副作用集中在 query/mutation 层。
- 使用可辨识联合表达加载/空/错误/成功状态，避免布尔标志爆炸。
- 不在组件里拼 SQL、不绕过权限、不直接读本地存储作为事实来源。

### 6.8 取舍

- **优点**：可测试、可重放、可审计、天然适合自动化和撤销。
- **代价**：事件版本管理、投影一致性、快照/压缩、学习成本。
- **控制手段**：
  - 所有写入都进入 journal/审计；但“是否从事件完整重建聚合”按聚合需要选择，不搞全量教条。
  - 大文本/二进制不进事件；事件只存引用和哈希。
  - 高频编辑（文档正文）走 CRDT + 周期快照，不写入每条 keystroke 事件。
  - 读模型可以直接用 SQL，不强行函数式。

---

## 7. 领域模型

### 7.1 限界上下文

| 上下文 | 职责 | 关键类型 |
|---|---|---|
| Identity & Workspace | 用户、设备、工作区、角色、会话 | `User`、`Device`、`Workspace`、`Role` |
| Vault & Items | 统一条目、Schema、标签、集合、版本 | `Item`、`Schema`、`Tag`、`Collection`、`Revision` |
| Documents | 块文档、富文本、模板、导出 | `BlockDoc`、`Block`、`Template` |
| Relations & Graph | 类型化关系、反链、图查询 | `Relation`、`Predicate` |
| Sources & Ingestion | 连接器、源、抓取游标、原始信封、管线 | `Source`、`RawEnvelope`、`IngestRun` |
| Search & Discovery | 查询、排序、混合检索、保存视图 | `QuerySpec`、`SearchHit`、`SavedView` |
| Views & Dashboards | 布局、面板、渲染器、仪表盘 | `ViewSpec`、`Layout`、`Dashboard` |
| Automation | 触发器、条件、动作、运行记录 | `Automation`、`Trigger`、`Action`、`Run` |
| Decision Support | 决策记录、选项、标准、评分、证据 | `Decision`、`Option`、`Criterion` |
| Creation & Publishing | 文档、画布、图表、静态发布 | `Artifact`、`Publication` |
| Analytics | 聚合查询、指标、时间序列、报表 | `Metric`、`QueryResult`、`Report` |
| Extensions | 扩展清单、权限、安装、版本 | `Extension`、`Grant`、`Installation` |
| Sync & Collaboration | 设备、变更、冲突、共享 | `Change`、`DeviceClock`、`ShareLink` |
| Audit & Governance | 审计、网络账本、导出、保留策略 | `AuditEntry`、`NetworkEvent`、`RetentionPolicy` |

### 7.2 统一 Item 模型

LiveHub 不把“笔记、文章、任务、书签、联系人、事件、指标”做成完全独立的表。它们共享一个 **Item** 基座，通过 `kind` + `schema` 扩展：

```text
Item
├── id: Ulid
├── workspace_id
├── kind: string                  # note / article / task / bookmark / contact / event / metric ...
├── schema_id + schema_version    # 决定 properties 的结构与校验
├── title
├── body: DocRef | null           # 块文档引用；短文本可直接放 properties
├── properties: JSON              # 由 schema 校验
├── tags: TagRef[]
├── collections: CollectionRef[]
├── provenance: Provenance
├── sensitivity: public | internal | private | secret
├── lifecycle: active | archived | trashed
├── version: u64
├── created_at / updated_at
└── deleted_at
```

优点：

- 统一搜索、关系、权限、审计、导出。
- 内置类型和用户自定义类型共享基础设施。
- 扩展可以注册新 `kind` 和 `schema`，不需要改核心表。

风险与对策：

- JSON 属性查询性能：核心字段建列；扩展 schema 可声明“可索引字段”，迁移时生成表达式索引或物化索引表。
- 类型安全：写入时用 JSON Schema 校验；Rust 侧内置类型用强类型，扩展类型用动态 `Value` + schema。
- 迁移：schema 版本 + 惰性迁移 + 批处理迁移；不阻塞读取。

### 7.3 Schema Registry

- 内置 schema 用 Rust 定义，同时导出 JSON Schema。
- 用户/扩展可以用 UI 或 JSON 定义自定义 schema。
- Schema 支持字段类型：text、number、boolean、date、datetime、duration、enum、reference、relation、json、blob、formula（后续）。
- Schema 可声明：
  - 必填/默认值/校验规则。
  - 可索引字段。
  - 展示提示（图标、颜色、字段顺序、分组）。
  - 允许的视图类型。
- Schema 本身是版本化实体，变更走命令/事件，可审计。

### 7.4 关系

- 关系是一等实体：`from`、`predicate`、`to`、`weight`、`provenance`、`created_at`。
- 支持反向关系/反链查询。
- 内置谓词：`references`、`cites`、`derived_from`、`mentions`、`part_of`、`related_to`、`supports`、`contradicts`。
- 扩展可注册谓词，但需命名空间（如 `dev.livehub.cites`）。
- 关系删除用事件 + 软删除，保留审计。

### 7.5 来源与证据链（Provenance）

每个条目、关系、附件、AI 生成内容都带来源：

```json
{
  "origin": "connector:rss",
  "source_id": "src_01...",
  "external_id": "https://example.com/post/42",
  "canonical_url": "https://example.com/post/42",
  "fetched_at": "2026-12-09T07:00:00Z",
  "content_hash": "blake3:...",
  "author": "…",
  "license": "…",
  "confidence": 0.92,
  "derived_from": ["item_01..."]
}
```

原则：

- 原始内容不可变；处理结果可追溯。
- 去重基于 canonical URL、外部 ID、内容哈希。
- AI 生成内容标记 `generated_by`、模型、提示词哈希、引用来源。
- 导出时保留 provenance，用户可迁移证据链。

### 7.6 时间

- 所有持久化时间用 UTC（`time::OffsetDateTime`），UI 按用户时区显示。
- 区分：
  - `occurred_at`：事件实际发生时间（文章发布时间、任务截止时间）。
  - `recorded_at`：系统记录时间。
  - `valid_from/valid_to`：可选的有效期（用于事实/指标）。
- 需要“当时是什么样”的场景，用修订/快照，而不是覆盖。

### 7.7 修订、撤销、回收站

- 条目每次实质变更生成 `Revision`，保存变更前后快照或 diff。
- 撤销是“生成一个新的反向事件”，不是删除历史。
- 回收站是 `lifecycle=trashed` + 保留期；到期可硬删除，需审计。
- 文档正文由 CRDT 历史 + 周期快照管理；保留策略可配置。

### 7.8 文档与块

- 文档是块树：段落、标题、列表、引用、代码、表格、图片、嵌入、查询块、图表块、决策块。
- 规范存储格式是版本化 JSON AST；Markdown 是导入/导出格式，不是唯一真相。
- 图片/附件走内容寻址 blob。
- 查询块/图表块保存 `QuerySpec`，渲染时执行，结果可缓存。
- 协作时用 Loro 文档承载块结构/文本；投影到只读 AST 供搜索和导出。

### 7.9 决策记录

决策不是“待办事项”的别名。建议内置 `decision` kind：

```json
{
  "question": "是否在 v1 引入同步？",
  "options": [
    { "id": "now", "label": "v1 就做" },
    { "id": "later", "label": "v1 后做" }
  ],
  "criteria": [
    { "id": "cost", "label": "成本", "weight": 0.4 },
    { "id": "value", "label": "用户价值", "weight": 0.6 }
  ],
  "scores": { "now": { "cost": 2, "value": 5 }, "later": { "cost": 5, "value": 3 } },
  "evidence": ["item_01...", "item_02..."],
  "status": "open",
  "outcome": null,
  "review_at": "2027-03-01"
}
```

能力：

- 加权评分 + 敏感性分析（权重变化时结论是否翻转）。
- 证据链接、反方观点、未知项。
- 决策日志、复盘日期、结果回填。
- 导出为 Markdown/表格/图表。

### 7.10 标签、集合、保存视图

- 标签是扁平/层级可选；集合是用户组织树。
- 保存视图是“查询 + 渲染 + 权限”的可复用对象。
- 智能集合 = 保存的 QuerySpec；手动集合 = 显式成员。
- 所有组织方式都支持批量操作、导出、权限继承。

---

## 8. 数据与存储

### 8.1 存储选型

| 数据 | 存储 | 理由 |
|---|---|---|
| 事件日志、投影、元数据 | SQLite（WAL） | 事务、单文件、易备份、SQL 查询、生态成熟 |
| 大文本/二进制 | 文件系统，内容寻址 | 避免数据库膨胀；可去重；可直接备份/同步 |
| 全文索引 | Tantivy | 性能好、可定制分词、CJK 可控、可重建 |
| 向量索引 | 可选（sqlite-vec / usearch） | 先做成可选能力，避免首版复杂化 |
| 搜索缓存/聚合 | SQLite 物化表 | 简单、可重建 |
| 审计/网络账本 | SQLite 表 + 哈希链 | 与事件同事务；可导出校验 |

**不选**：

- 不用 Postgres 起步：个人/小团队安装成本高；后续可作为团队版适配器。
- 不用文档数据库：查询/事务/备份不如 SQLite 直接。
- 不用纯文件 + 内存索引：关系、权限、审计、并发控制会变得零散。

### 8.2 核心表（示意）

```sql
-- 事件日志：事实来源
CREATE TABLE events (
  global_seq     INTEGER PRIMARY KEY AUTOINCREMENT,
  event_id       TEXT NOT NULL UNIQUE,
  stream_id      TEXT NOT NULL,
  stream_seq     INTEGER NOT NULL,
  event_type     TEXT NOT NULL,
  schema_version INTEGER NOT NULL,
  payload_json   TEXT NOT NULL,
  metadata_json  TEXT NOT NULL, -- actor, correlation, causation, device
  recorded_at    TEXT NOT NULL,
  prev_hash      TEXT NOT NULL,
  hash           TEXT NOT NULL,
  UNIQUE (stream_id, stream_seq)
);

-- 快照：加速聚合加载
CREATE TABLE snapshots (
  stream_id   TEXT NOT NULL,
  stream_seq  INTEGER NOT NULL,
  state_json  TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  PRIMARY KEY (stream_id, stream_seq)
);

-- 投影：条目
CREATE TABLE items (
  id            TEXT PRIMARY KEY,
  workspace_id  TEXT NOT NULL,
  kind          TEXT NOT NULL,
  schema_id     TEXT NOT NULL,
  schema_version INTEGER NOT NULL,
  title         TEXT NOT NULL,
  body_doc_id   TEXT,
  properties_json TEXT NOT NULL,
  provenance_json TEXT NOT NULL,
  sensitivity   TEXT NOT NULL,
  lifecycle     TEXT NOT NULL,
  version       INTEGER NOT NULL,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL,
  deleted_at    TEXT
);

-- 关系
CREATE TABLE relations (
  id          TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL,
  from_id     TEXT NOT NULL,
  predicate   TEXT NOT NULL,
  to_id       TEXT NOT NULL,
  weight      REAL,
  provenance_json TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  deleted_at  TEXT
);

-- Outbox：提交后副作用
CREATE TABLE outbox (
  id          TEXT PRIMARY KEY,
  event_id    TEXT NOT NULL,
  effect_type TEXT NOT NULL,
  payload_json TEXT NOT NULL,
  status      TEXT NOT NULL, -- pending / running / done / dead
  attempts    INTEGER NOT NULL DEFAULT 0,
  next_at     TEXT,
  last_error  TEXT
);

-- 审计/网络账本（可独立表，也可从事件派生）
CREATE TABLE audit_entries (
  seq         INTEGER PRIMARY KEY AUTOINCREMENT,
  entry_id    TEXT NOT NULL UNIQUE,
  actor_json  TEXT NOT NULL,
  action      TEXT NOT NULL,
  resource    TEXT NOT NULL,
  outcome     TEXT NOT NULL,
  detail_json TEXT NOT NULL,
  recorded_at TEXT NOT NULL,
  prev_hash   TEXT NOT NULL,
  hash        TEXT NOT NULL
);
```

> 实际 schema 会拆得更细；这里只表达关键关系。迁移由 `refinery` 或自研版本化迁移管理。

### 8.3 事件日志与哈希链

- 单写者模型：所有写命令进入一个串行写队列，保证 `global_seq` 与哈希链顺序。
- 每条事件 `hash = BLAKE3(prev_hash || canonical_json(event))`。
- 定期生成 checkpoint（seq + hash），可导出、可校验。
- 哈希链提供**篡改证据**，不是绝对防篡改；本机管理员仍可改库。需要更强保证时可外锚（导出到外部存储/签名）。
- 审计日志不记录秘密值；敏感字段脱敏。

### 8.4 投影与重建

- 每个投影有 `projection_state(name, last_seq, updated_at)`。
- 投影失败进入 dead-letter，不阻塞后续事件；UI 显示“索引落后”。
- 重建步骤：停止投影 → 清空投影 → 从快照/事件重放 → 校验计数/哈希 → 恢复。
- 搜索索引可完全丢弃重建，不影响事实数据。

### 8.5 并发与事务

- SQLite WAL，单写多读。
- 写路径：一个专用写线程/任务；读路径用连接池。
- 命令携带 `expected_version`；不匹配返回冲突，UI 提示合并/重试。
- 事务边界：追加事件 + 更新投影 + 写 outbox 在同一事务内；外部副作用在事务外。
- 长任务（抓取、嵌入、导出）不在写事务内执行。

### 8.6 Blob 存储

```text
vault/
├── livehub.sqlite
├── blobs/
│   └── ab/cd/abcdef...        # BLAKE3/SHA-256 前缀分片
├── exports/
├── backups/
└── livehub.toml               # 本地配置（不含秘密）
```

- 内容寻址：默认 BLAKE3；导出/互操作场景可同时记录 SHA-256。写入前计算哈希，已存在则复用。
- 元数据在 SQLite：MIME、大小、原始文件名、尺寸、EXIF、引用计数。
- 删除采用引用计数 + 延迟回收；回收前进入审计。
- 大文件流式处理，不一次性读入内存。

### 8.7 迁移

- 数据库迁移：版本号、前向迁移、备份、失败回滚。
- 事件 upcaster：按 `event_type + schema_version` 注册。
- Schema Registry 迁移：字段新增/重命名/类型变更；批量任务可暂停/续跑。
- 插件数据迁移：插件声明迁移脚本，宿主在升级时执行；失败回滚插件版本。
- **原则**：任何迁移都必须先做 vault 快照；迁移后跑一致性校验。

### 8.8 备份与恢复

- 一键导出：`livehub.sqlite` + `blobs/` + `manifest.json`（版本、哈希、时间）。
- 在线备份：SQLite backup API 或 `VACUUM INTO`，避免直接拷贝 WAL。
- 恢复：校验 manifest → 恢复到新目录 → 迁移 → 重建索引 → 启动。
- 自动备份：本地轮转（默认每日/保留 7 份），可选外部目录。
- 恢复演练是 CI/E2E 的固定项。

### 8.9 加密

- 默认依赖操作系统全盘加密；可选 vault 级加密（SQLCipher 或应用层加密）。
- 秘密（API key、OAuth token）不进入 SQLite 明文，放 OS Keychain；数据库只存引用。
- 同步使用 E2EE（见第 16 节）。
- 导出时可选择加密包（age/XChaCha20-Poly1305）。

### 8.10 规模与扩展

- 目标：单 workspace 10 万–100 万条目；团队几十人。
- 超出时：
  - `EventStore`/`Query` 端口可替换为 Postgres 适配器。
  - Blob 可替换为 S3 兼容对象存储。
  - 搜索可替换为外部服务。
- 不在首版做分片/多租户；避免过早分布式化。

---

## 9. 搜索与发现

### 9.1 QuerySpec

所有查询用声明式 `QuerySpec`，不让 UI 直接拼 SQL：

```json
{
  "from": "items",
  "where": {
    "kind": ["article", "note"],
    "tags": { "has_any": ["rust", "architecture"] },
    "created_at": { "gte": "2026-01-01" },
    "properties.author": { "eq": "…" }
  },
  "text": "local first",
  "sort": [{ "field": "updated_at", "dir": "desc" }],
  "limit": 50,
  "cursor": null
}
```

- 编译到 SQL + 全文/向量查询。
- 参数化，拒绝注入。
- 支持游标分页，避免大 offset。
- 查询可保存为 `SavedView`，可分享、可导出。
- 高级用户可用只读 SQL（沙箱、超时、行数限制），但默认不暴露。

### 9.2 全文检索与中文

- 默认 Tantivy；字段：title、body、tags、properties 可搜索字段、extracted_text。
- 中文分词用 `jieba-rs` 或 `lindera`（需 spike 对比质量/性能/许可证）。
- 英文/代码用 Tantivy 默认 tokenizer；混合文本按字段配置。
- 支持短语、前缀、模糊（有限）、字段加权、同义词（可选）。
- 高亮片段 + 原文定位。
- 索引按 workspace 过滤；大团队可考虑分片索引。

**P1.2–P1.6 实现**：Tantivy + 中文单字/重叠二元组；未加引号多字中文查询使用 bigram 精度；支持短语、AND/OR/NOT、括号、`title:`/`body:`；`items.search_page` 支持高亮与 keyset cursor。

### 9.3 语义检索（可选）

- 向量化：标题 + 摘要 + 关键段落；分块，保留 item_id/offset。
- 本地嵌入模型（ONNX/candle）或用户配置的远程 provider。
- 向量索引：`sqlite-vec` 或 `usearch`；按模型版本分库。
- 嵌入失败/模型变更可重建；不阻塞主搜索。
- 默认关闭，用户显式开启并选择模型/数据范围。

### 9.4 图查询

- 关系表 + 递归 CTE 做 1–3 跳扩展。
- 大图可视化用抽样/聚合，避免一次渲染 10 万节点。
- 支持“相关条目”“引用链”“影响路径”等查询模板。

### 9.5 混合排序

```text
score = w_bm25 * normalize(bm25)
      + w_vector * normalize(cosine)
      + w_recency * recency_decay
      + w_graph * graph_proximity
      + w_user * user_signal
```

- 默认用 RRF（Reciprocal Rank Fusion）融合，减少权重调参。
- 每个结果可展开“为什么排在这里”：命中字段、向量相似度、关系路径、时间。
- 用户可保存排序偏好；不同视图可有不同策略。

### 9.6 搜索体验

- 全局命令面板：输入即搜，支持 `tag:`、`kind:`、`source:`、`before:` 等语法。
- 搜索页：过滤器侧栏、结果预览、批量操作、保存视图。
- 空状态：最近、常用、推荐（可关闭）。
- 搜索历史本地保存，可清除。
- 搜索结果带来源/新鲜度/权限标记。

---

## 10. 信息接入与处理

### 10.1 连接器模型

```text
Connector
├── manifest: id, name, version, runtime, permissions
├── config schema: 用户配置（feed URL、API endpoint、账号引用）
├── auth: OAuth / API key / none（秘密存 Keychain）
├── fetch(cursor) -> RawEnvelope[]
├── parse(RawEnvelope) -> ParsedItem[]
└── normalize(ParsedItem) -> ItemDraft[]
```

- 内置连接器用 Rust 实现，随核心发布。
- 第三方连接器用 WASM 实现，通过 host 能力访问网络/KV/条目写入。
- 需要浏览器自动化、原生 SDK、本地数据库的集成用受信 sidecar。
- 连接器只负责“取回 + 映射”，不直接写核心表；通过应用服务提交命令。

### 10.2 采集管线

```text
Source
  → Fetch（HTTP/IMAP/FS/Webhook）
  → Store Raw（原始响应 + 哈希 + 头信息）
  → Parse（HTML/PDF/JSON/EPUB/音频转写）
  → Normalize（映射到 schema）
  → Dedupe（canonical URL / external id / content hash）
  → Enrich（实体、标签、语言、摘要、嵌入）
  → Validate（schema + 权限 + 敏感级别）
  → Commit（命令 → 事件）
  → Index（全文/向量/图）
```

- 每一步有输入/输出哈希、耗时、错误、重试次数。
- 管线是 DAG，可配置并发/优先级/限流。
- 失败进入 dead-letter，可在 UI 查看、重试、丢弃。
- 原始响应保留一段时间（可配置），便于重新解析。
- 同一 source 的抓取串行或带锁，避免重复。

### 10.3 去重

优先级：

1. `source_id + external_id` 完全相同。
2. `canonical_url` 规范化后相同（去 utm、排序参数、跟随短链需谨慎）。
3. `content_hash` 相同（转载/镜像）。
4. 标题 + 作者 + 时间近似（仅提示，不自动合并）。

合并策略：

- 保留最早来源与最新内容；其他来源作为 `also_seen_at`。
- 用户可手动合并/拆分；操作可审计、可撤销。
- 不自动删除原始条目，除非策略明确。

### 10.4 增量同步

- 每个 source 保存 cursor/etag/last_modified/watermark。
- 支持全量刷新与增量抓取。
- 失败退避：指数退避 + 抖动；连续失败暂停并通知。
- 速率限制：按 host/connector 配置；尊重 `Retry-After`。
- 变更检测：ETag、Last-Modified、内容哈希、更新时间。
- 删除检测：软删除/标记，不立即硬删除。

### 10.5 网页剪藏

- 浏览器扩展：发送当前页 URL、选中文本、可读正文、截图（可选）。
- PWA share target：移动端分享链接/文本。
- 剪藏 API：`POST /clip`，带 token，支持模板。
- 正文提取：Readability 类算法；保留原始 HTML 快照。
- 用户可选择目标 collection、schema、标签。

### 10.6 导入/导出

| 格式 | 导入 | 导出 | 说明 |
|---|---|---|---|
| Markdown + frontmatter | 是 | 是 | 文件夹/单文件；保留链接 |
| JSONL | 是 | 是 | 完整条目/关系/事件可选 |
| CSV | 是 | 是 | 表格视图/数据集 |
| SQLite | 恢复 | 备份 | 原生格式 |
| HTML | 是 | 是 | 静态导出/打印 |
| PDF | 是（文本） | 是（打印） | 保留附件 |
| OPML | 是 | 是 | RSS 源 |
| Parquet | 可选 | 是 | 分析/大数据 |
| ZIP（vault） | 是 | 是 | 完整迁移 |

原则：导出必须包含 ID、关系、来源、时间、schema 版本；导入时能保留就保留，不能保留则明确报告丢失项。

### 10.7 非开放信息与法律边界

- 只对接用户**有权访问**的账号/API。
- 不绕过 DRM、验证码、付费墙、访问控制。
- OAuth 使用标准流程；token 存 Keychain；最小 scope。
- 遵守服务条款与速率限制；扩展作者承担其连接器的合规责任。
- 提供“数据来源/许可”字段，方便用户判断可用范围。
- 企业/团队场景可配置审计与数据保留策略。

---

## 11. 自动化、决策、创作、统计与可视化

### 11.1 自动化

**触发器**：条目创建/更新/删除、关系变化、定时、Webhook、手动、搜索结果匹配、插件事件。

**条件**：QuerySpec、字段比较、标签、来源、权限、时间窗口、表达式 DSL（安全、无 eval）。

**动作**：创建/更新/关联/打标签、移动集合、发送通知、HTTP 请求、运行插件、生成文档、调用 AI（需审批）、导出、Webhook。

**执行语义**：

- 定义版本化；修改即新版本，运行记录绑定版本。
- dry-run：显示将匹配的条目和将执行的动作。
- 至少一次执行 + 幂等键；失败重试 + 退避 + 死信。
- 破坏性动作（删除、外发、付款类）默认需要人工确认。
- 运行日志：触发原因、输入、每步输出、耗时、错误。
- 资源配额：单次运行时长、条目数、网络请求数。

**编辑器**：

- 可视化规则构建器（表单/流程图）。
- 高级用户可编辑 JSON/YAML。
- 模板库（“保存网页到阅读列表”“每周生成回顾”）。

### 11.2 决策支持

- 决策记录（见 7.9）。
- 决策矩阵：加权评分、敏感性分析、共识/分歧标记。
- 证据板：把条目、关系、引用拖入决策。
- 情景模拟：改变权重/评分，观察排序变化。
- 复盘：到期提醒、结果回填、经验沉淀。
- 导出：Markdown、CSV、图表、静态页。

### 11.3 创作

- 块编辑器：标题、段落、列表、引用、代码、表格、图片、嵌入、查询块、图表块、决策块。
- 模板：日报/周报/会议记录/阅读笔记/项目复盘。
- 画布：自由布局的卡片/便签/连线（后续）。
- AI 辅助：续写、摘要、改写、翻译、提纲；默认不自动发布。
- 所有创作产物都是 Item/Document，可搜索、可关联、可导出。
- 发布：静态 HTML、Markdown、PDF、加密分享链接。

### 11.4 统计与可视化

- 查询 → 聚合 → 数据集 → 图表。
- 图表规格用 Vega-Lite JSON 保存（可移植、可版本化）。
- 图表类型：折线、柱状、面积、散点、饼图、热力、时间线、桑基（后续）、地图（后续）。
- 仪表盘：网格布局、过滤器联动、刷新策略、权限。
- 指标：从条目/事件/外部数据计算；支持时间窗口、分组、同比/环比。
- 导出：PNG/SVG/CSV/Parquet；可嵌入文档。
- 性能：大结果集分页/抽样；聚合在 SQLite/分析引擎执行，不拉全量到前端。

### 11.5 回顾与提醒

- 每日/每周回顾：新条目、待处理、决策到期、自动化失败。
- 间隔重复（可选）：闪卡/复习队列。
- 通知：本地通知、邮件（可选）、Webhook；默认克制，可配置免打扰。
- “收件箱”作为未处理信息的默认入口。

---

## 12. 扩展系统

### 12.1 扩展类型

| 类型 | 运行时 | 典型能力 | 示例 |
|---|---|---|---|
| Connector | WASM / 内置 Rust / sidecar | 网络、KV、写条目 | RSS、HTTP JSON、GitHub、IMAP |
| Importer/Exporter | WASM | 读文件、写条目/导出 | Markdown、CSV、Notion 导出 |
| View Renderer | 声明式 / 沙箱 iframe | 只读查询、渲染 | 看板、时间线、日历 |
| Automation Action | WASM | 读写条目、网络 | “发送到 webhook” |
| AI Tool | WASM / sidecar | 检索、读写（受控） | 本地 RAG、摘要 |
| Schema Pack | 声明式 | 注册 kind/schema/视图 | 读书、旅行、CRM |
| Theme | 声明式 | 设计 token | 主题包 |
| Language Pack | 声明式 | UI 文案 | 中/英/日 |

### 12.2 运行时分层

1. **声明式扩展**（JSON/TOML）：schema、视图、模板、自动化、主题。无代码，最安全。
2. **WASM 扩展**（Component Model）：连接器、导入导出、动作、AI 工具。默认沙箱。
3. **受信 sidecar**（原生进程）：需要浏览器自动化、本地数据库、专用 SDK 的集成。显式信任，权限更大，审计更严。

> 原则：能用声明式解决，就不用 WASM；能用 WASM 解决，就不用 sidecar。

### 12.3 WASM 宿主

- 使用 Wasmtime + Component Model（WASI Preview 2 方向）。
- 每个扩展独立 `Store`/实例；调用级超时、燃料（fuel）、内存上限、epoch 中断。
- 无环境文件系统/网络；只能通过 host 接口。
- 扩展崩溃隔离；宿主记录错误并禁用/重启。
- 扩展 KV 命名空间隔离，带配额。
- 扩展只能看到被授权的 workspace/条目范围。
- 扩展日志进入宿主日志，秘密脱敏。

### 12.4 WIT 接口（示意）

```wit
package livehub:extension@1.0.0;

interface host-log {
  log: func(level: u8, message: string);
}

interface host-http {
  request: func(req: request) -> result<response, error>;
}

interface host-kv {
  get: func(key: string) -> option<list<u8>>;
  set: func(key: string, value: list<u8>) -> result<_, error>;
  delete: func(key: string) -> result<_, error>;
}

interface host-items {
  emit: func(item: item-draft) -> result<string, error>;
}

world connector {
  import host-log;
  import host-http;
  import host-kv;
  import host-items;
  export run: func(cursor: option<string>) -> result<run-result, error>;
}
```

> 正式 WIT 会拆分包/版本，并用 `wit-bindgen` 生成 Rust/TS 绑定。

### 12.5 扩展清单（示意）

```toml
[extension]
id = "dev.livehub.connector.rss"
name = "RSS / Atom Connector"
version = "0.1.0"
api = "1"
runtime = "wasm"
entry = "rss.wasm"
description = "把 RSS/Atom 源接入 LiveHub"
license = "Apache-2.0"

[permissions]
# 声明意图；实际 host 在用户配置源时逐源确认
network = { mode = "user-approved-hosts" }
kv = { quota_mb = 16 }
items = { write = ["connector:rss/*"] }
events = ["source.sync.requested"]

[contributes]
connectors = [{ id = "rss", title = "RSS / Atom" }]
config_schema = "schema/config.json"
```

### 12.6 能力模型

| 能力 | 风险 | 执行方式 |
|---|---|---|
| `items.read` | 数据泄露 | 作用域查询 + 字段级过滤 + 用户授权 |
| `items.write` | 数据污染 | schema 校验 + 来源标记 + 审计 |
| `network` | 外发/SSRF | 网络代理：域名/IP 校验、方法/大小限制、逐请求审计 |
| `kv` | 存储滥用 | 命名空间 + 配额 + 清理策略 |
| `secrets` | 凭证泄露 | 句柄式访问，不暴露明文；按扩展/源隔离 |
| `schedule` | 资源滥用 | 配额 + 可见计划 + 可暂停 |
| `ui` | 钓鱼/误导 | 声明式原语 + 沙箱 iframe + 来源标识 |
| `process`（sidecar） | 完全信任 | 显式安装确认 + 进程隔离 + 审计 |

能力授予是**短期、可撤销**的；扩展更新后权限变化必须重新确认。

### 12.7 UI 贡献

- 扩展可以贡献：
  - 命令（命令面板）。
  - 面板/视图（用 `ViewSpec` 描述）。
  - 字段类型/渲染器。
  - 设置页（schema 驱动表单）。
  - 主题/图标/语言包。
- 默认使用宿主提供的声明式原语：表格、列表、看板、画廊、日历、时间线、图、图表、表单、Markdown。
- 需要富交互时，使用沙箱 iframe（Web）或宿主原生扩展点；不允许扩展直接操作宿主 DOM。
- 扩展 UI 必须显示来源/权限提示；危险动作二次确认。
- 原生渲染器实现同一套原语；自定义 iframe 在原生端可退化为 WebView 岛或不可用（明确标注）。

### 12.8 受信 sidecar

- 独立进程，通过 Unix domain socket / named pipe 上的 JSON-RPC 通信。
- 清单声明可执行文件、哈希、权限、启动方式。
- 安装时显示“此扩展可在你的账户权限下运行任意代码”，需显式确认。
- 宿主提供请求代理、秘密句柄、取消、超时、资源限制；但无法像 WASM 一样强隔离。
- 适用：OAuth 浏览器流程、本地数据库、系统 API、专用 SDK、重型 ML。
- 审计：启动/退出、请求方法、资源使用、网络（尽量）。

### 12.9 生命周期

```text
发现 → 下载/选择文件 → 校验哈希/签名 → 展示权限 → 用户确认
  → 安装（隔离目录）→ 启用 → 运行/贡献 UI
  → 更新（权限 diff）→ 迁移 → 回滚
  → 禁用 → 卸载（保留/导出/删除数据）
```

- 扩展数据与核心数据分离；卸载时可选择保留扩展 KV 或导出。
- 扩展不能删除核心条目；只能通过 API 标记/归档。
- 版本固定与自动更新可选；自动更新默认关闭或仅安全更新。
- 失败安装不影响现有系统；原子替换。

### 12.10 注册表与分发

- 初期：本地文件/Git URL 安装；提供官方示例仓库。
- 中期：静态 registry index（JSON），可选签名；用户可添加第三方 registry。
- 不做强制中心化市场；不做付费墙。
- 展示：下载量、最近更新、权限、签名、源码链接、兼容 API 版本。
- 安全策略：恶意扩展可被本地拉黑；registry 可撤销。

### 12.11 版本与兼容

- 扩展 API 用 semver；宿主声明支持的 API 范围。
- WIT 包版本化；废弃先警告，至少一个大版本后移除。
- 清单 schema 版本化；旧清单可迁移。
- 扩展测试套件：宿主提供 `lh-testkit`，可在 CI 中跑连接器/视图契约测试。

---

## 13. API 与协议

### 13.1 传输

| 用途 | 协议 | 说明 |
|---|---|---|
| UI 主要通信 | JSON-RPC 2.0 over WebSocket | 双向、事件订阅、低开销 |
| 简单集成/脚本 | HTTP JSON-RPC | 同一方法集；便于 curl |
| 外部系统/自动化 | REST/OpenAPI（可选） | 面向 webhook/第三方；与 RPC 共享用例 |
| 事件流 | WebSocket / SSE | 增量事件、索引状态、同步状态 |
| CLI | 本地 RPC | 不直接读数据库，保证审计 |
| 插件 | WIT / sidecar JSON-RPC | 宿主能力代理 |

> 不首版同时维护 GraphQL + REST + gRPC。JSON-RPC 为主，OpenAPI 作为可选导出。

### 13.2 本地安全

- 默认只监听 `127.0.0.1`；随机端口或固定端口 + 配置文件。
- 启动时生成本地会话 token，存 OS Keychain；Web UI 通过一次性 bootstrap token 换取会话。
- 校验 `Origin`/`Host`，防止 DNS rebinding/CSRF。
- 局域网访问需显式开启，配 TLS + 配对码。
- API token 按设备/用途发放，可撤销、可限权、可过期。

### 13.3 方法示例

```json
{"jsonrpc":"2.0","id":"c1","method":"items.create","params":{
  "kind":"note",
  "title":"LiveHub 架构",
  "properties":{"status":"draft"},
  "idempotency_key":"01J...:create:1"
}}
```

```json
{"jsonrpc":"2.0","id":"c1","result":{
  "id":"01J...",
  "version":1,
  "events":[{"type":"item.created","stream_seq":1}]
}}
```

```json
{"jsonrpc":"2.0","id":"s1","method":"events.subscribe","params":{
  "query":{"kinds":["item","relation"],"workspace_id":"ws_01..."},
  "since": 1024
}}
```

### 13.4 约定

- 每个命令有 `idempotency_key`；重复提交返回同一结果。
- 更新命令带 `expected_version`；冲突返回结构化错误。
- 错误码稳定：`validation_failed`、`permission_denied`、`version_conflict`、`not_found`、`rate_limited`、`plugin_error`。
- 不在错误里返回堆栈/秘密；日志里有 correlation id。
- 分页用 cursor；排序稳定。
- 所有时间 ISO 8601 UTC；ID 用 ULID 字符串。
- API 版本 `/rpc/v1`；破坏性变更升 v2，旧版至少支持一个周期。

### 13.5 订阅与一致性

- 订阅返回初始快照 + 增量事件；客户端用 `global_seq` 去重/续传。
- 断线重连带 `since`；服务端保留有限事件窗口，超出则要求重新拉快照。
- UI 乐观更新带 command id；收到对应事件后确认或回滚。
- 索引/同步状态单独推送，避免 UI 猜测。

### 13.6 CLI

```bash
lh serve --vault ~/LiveHub
lh item create --kind note --title "..."
lh import markdown ./notes
lh export --format jsonl --out ./export
lh search "local first" --kind article
lh audit verify
lh plugin install ./rss.wasm
lh doctor
```

- CLI 通过本地 RPC 调用，不绕过权限/审计。
- `lh doctor` 输出诊断包（脱敏），便于 issue。
- 支持 `--json` 便于脚本。

### 13.7 MCP / AI 工具接口

- 可选内置 MCP server，把只读检索、条目读取、视图查询暴露给 AI 客户端。
- 写操作默认不暴露；如开启，必须逐项授权/审批，并记录审计。
- MCP 工具与插件 AI Tool 共享能力模型，不另造权限系统。
- 这样可以与 DeepSeek Harness 等外部 agent 生态对接，但 LiveHub 不依赖特定 agent。

### 13.8 Webhook

- 入站：`POST /hooks/{id}`，HMAC 签名、时间戳防重放、速率限制。
- 出站：自动化动作，签名、重试、超时、响应大小限制。
- 所有出站请求进入网络账本，显示目标、状态、字节数。

---

## 14. GUI 架构与可定制性

### 14.1 设计目标

- **快**：键盘优先、命令面板、即时搜索、虚拟列表。
- **稳**：布局可恢复、崩溃不丢工作、离线可用。
- **可见**：查询、来源、权限、同步状态、索引状态都能看到。
- **可改**：布局、视图、主题、快捷键、字段、模板都可定制。
- **可组合**：面板可拆分、拖拽、保存为工作区；视图可嵌入文档/仪表盘。

### 14.2 UI as Data

工作区是一个可版本化的文档：

```json
{
  "schema": "livehub.workspace/v1",
  "id": "ws_01...",
  "layout": {
    "type": "split",
    "direction": "horizontal",
    "children": [
      { "type": "panel", "panel": "sidebar", "size": 260 },
      { "type": "tabs", "panels": ["inbox", "search", "doc:01J..."] }
    ]
  },
  "panels": {
    "inbox": {
      "view": "list",
      "query": { "from": "items", "where": { "status": "inbox" }, "sort": [{ "field": "created_at", "dir": "desc" }] },
      "options": { "density": "compact", "columns": ["title", "source", "created_at"] }
    }
  },
  "theme": "default-dark",
  "keymap": "default"
}
```

- 布局/面板/视图存 workspace；个人偏好存本地。
- 支持导出/导入/分享；分享时可剥离私有查询/数据。
- 内置视图可“fork”成用户视图，不修改内置定义。

### 14.3 视图协议

`ViewSpec` 是核心契约：

- `query`：数据来源（QuerySpec）。
- `renderer`：宿主原语 ID（table/list/board/calendar/timeline/graph/chart/form/markdown）。
- `mapping`：字段 → 列/轴/颜色/分组。
- `options`：密度、排序、分组、聚合、分页。
- `actions`：可用命令（带权限）。
- `empty/loading/error`：状态展示。
- `permissions`：可见性/可编辑性提示。

扩展贡献的视图也走这个协议；自定义渲染器是例外，需沙箱。

### 14.4 工作台

- 左侧：空间/集合/保存视图/来源/自动化/扩展。
- 主区：标签页、分屏、面板。
- 右侧：检查器（属性、关系、来源、历史、权限、AI 建议）。
- 底部/状态栏：索引、同步、任务、离线状态。
- 全局：命令面板（Cmd/Ctrl+K）、快速捕获、全局搜索、通知中心。
- 拖拽：条目到集合/关系/看板列/文档嵌入。
- 多窗口：桌面端支持；同一 vault 多窗口通过 daemon 同步状态。

### 14.5 玻璃盒交互

- 每个视图有“解释”按钮：显示 QuerySpec、执行计划、扫描行数、耗时、索引命中。
- 每个条目有“来源”面板：原始链接、抓取时间、内容哈希、解析器版本、修订历史。
- 每个扩展有“权限/网络/存储”面板：请求记录、拒绝记录、配额使用。
- 每个自动化有“为什么没触发/为什么失败”：条件求值、输入、错误。
- 每个 AI 结果有“引用/模型/提示词哈希/是否使用外部服务”。

### 14.6 主题与个性化

- 设计 token：颜色、字体、间距、圆角、阴影、密度、动效。
- 主题是 JSON/CSS variables，可导入导出；支持浅色/深色/高对比/减少动效。
- 每工作区可设默认主题；每用户可覆盖。
- 字体本地加载，避免外部请求；支持系统中文字体回退。
- 图标集可替换；布局密度可调。
- 快捷键方案可导入（VS Code/Obsidian 风格映射可选）。

### 14.7 插件 UI 的边界

| 方式 | 能力 | 安全 | 跨端 |
|---|---|---|---|
| 声明式 ViewSpec | 中 | 高 | Web/原生均可 |
| 宿主原语组合 | 中高 | 高 | 是 |
| 沙箱 iframe | 高 | 中 | Web 是；原生需 WebView 岛 |
| 原生扩展点 | 最高 | 低 | 需逐端实现 |

默认推荐前两种；iframe 仅用于确实需要富交互的视图，并明确标记来源/权限。

### 14.8 Web 技术栈（建议）

- React 19 + TypeScript + Vite。
- 路由：TanStack Router；服务端状态：TanStack Query；UI 状态：纯 reducer/局部 store。
- 组件：Radix UI / Ark UI（可访问性）+ 自有设计系统；样式用 CSS variables + 原子化 CSS（可选 Tailwind）。
- 编辑器：ProseMirror/Tiptap（块编辑）；代码块用 CodeMirror 6。
- 图表：Vega-Lite + vega-embed；大图用 Canvas/WebGL。
- 虚拟列表：TanStack Virtual；拖拽：dnd-kit。
- 测试：Vitest + Testing Library + Playwright。
- 类型：由 Rust `specta`/`ts-rs` 生成；CI 检查 drift。
- 不引入重型全栈框架；Web 只是 daemon 的客户端。

### 14.9 原生渲染器（后续）

- 目标：非 WebView 的高性能工作台，尤其是大列表、搜索、看板、时间线。
- 候选：Slint、egui、Dioxus/Blitz、GPUI；需 spike 评估：
  - 中文 IME/文本输入。
  - 可访问性（AccessKit）。
  - 大列表性能。
  - 跨平台打包/签名。
  - 富文本编辑器可行性。
- 共享 `ViewSpec` + `ViewModel` 协议；原生端只实现渲染与交互，不复制业务逻辑。
- 复杂编辑器/第三方 iframe 可作为 WebView 岛，但导航/搜索/列表等高频路径是原生。
- 如果 spike 失败，Tauri 仍是正式桌面方案；架构不阻塞，但不承诺时间表。

### 14.10 可访问性与国际化

- 键盘可达所有主要操作；焦点可见；快捷键可改。
- 屏幕阅读器标签、角色、实时区域；错误可朗读。
- 对比度/字号/减少动效；不只靠颜色传达状态。
- 中文/英文首发；文案集中管理；日期/数字本地化。
- RTL 支持后置，但布局避免硬编码方向。

---

## 15. 多端策略

### 15.1 Web / PWA

- 第一优先；功能最全。
- 由 daemon 提供静态资源；本地访问低延迟。
- PWA：离线 shell、安装、share target、通知（需权限）。
- 远程访问：反向代理 + TLS + 强认证；默认不暴露公网。
- 浏览器限制：文件系统访问通过 daemon；大文件上传分片。

### 15.2 桌面（Tauri 2）

- 打包 daemon + Web UI；或连接已有 daemon。
- 系统集成：托盘、全局快捷键、文件关联、拖拽导入、通知、自动更新、开机启动。
- 原生菜单/快捷键；多窗口。
- 代码签名/公证；自动更新可选、签名校验、可回滚。
- 优点：快、复用 Web UI、IME/可访问性好。
- 缺点：WebView 性能/一致性；因此保留原生渲染器路径。

### 15.3 原生桌面（后续）

- Rust + GPU 渲染；共享协议。
- 先做高频只读视图（搜索、列表、看板、时间线），再做编辑器。
- 与 Tauri 版并存，用户可选“性能模式”。
- 不把整个应用重写一遍；按视图逐步替换。

### 15.4 移动端

- 首版：PWA + 响应式布局；分享剪藏；离线缓存。
- 后续：原生壳（iOS/Android）嵌入核心（UniFFI）或连接桌面/中继；离线写入 + 同步。
- 移动端插件：默认不支持 WASM/ sidecar，或仅支持声明式扩展；明确能力差异。
- 相机/扫描/语音输入作为后续。

### 15.5 打包与分发

| 平台 | 形式 |
|---|---|
| macOS | 签名/公证 `.dmg`，Homebrew Cask |
| Windows | MSI/EXE，签名；winget（可选） |
| Linux | AppImage/deb/rpm；Flatpak（可选） |
| Server | 单二进制 + Docker 镜像（可选） |
| Web | 静态资源由 daemon 提供；也可反向代理 |
| CLI | `cargo install` / 发布二进制 |

原则：单二进制优先；不要求 Docker；数据目录可配置；卸载不删 vault（除非用户确认）。

---

## 16. 多用户、同步与协作

### 16.1 模式

| 模式 | 说明 | 阶段 |
|---|---|---|
| 本地单人 | 默认；无账号；本地 token | MVP |
| 团队服务器 | daemon 跑在服务器/LAN；账号/角色；集中备份 | 阶段 3 |
| 本地 + 中继同步 | 多设备 E2EE 同步；中继只存密文 | 阶段 3 |
| 只读分享 | 签名快照/加密链接/静态导出 | 阶段 2–3 |
| 联邦 | 跨实例共享/订阅 | 非目标（远期） |

### 16.2 角色与权限

- Workspace 角色：Owner、Admin、Editor、Commenter、Viewer。
- Space/Collection 级权限；私有条目；共享链接。
- 扩展/自动化以“服务主体”运行，权限不超过授权者。
- 权限变更审计；敏感操作二次确认。
- 小团队默认 workspace 级角色，避免过早做复杂 ACL。

### 16.3 CRDT 与变更

- 文档正文：Loro CRDT（文本/列表/块结构），支持并发编辑。
- 结构化字段：每字段 LWW + `(timestamp, device_id)` 决胜；保留冲突版本。
- 标签/关系：OR-Set 语义（增删并发不丢）。
- 删除：墓碑 + 延迟 GC；所有设备确认后清理。
- 事件日志本地仍保留；同步交换的是 CRDT 操作/变更包，不是原始命令。
- 投影从 CRDT 快照 + 本地事件物化。

### 16.4 E2EE 中继

```text
设备 A ──加密变更包──▶ 中继（只存密文 + 元数据）◀──加密变更包── 设备 B
```

- 每个 workspace 一个对称密钥；设备加入时通过邀请/QR 分发；支持密钥轮换。
- 变更包用 XChaCha20-Poly1305；签名用设备密钥。
- 中继只看到：workspace id、设备 id、密文大小、时间；不看到内容。
- 中继可自托管；存储可用文件系统/S3。
- 若用户需要服务端搜索/自动化，选择“非 E2EE 团队模式”，明确告知。
- 元数据最小化；不记录 IP（或短保留）。

### 16.5 冲突体验

- 文本：CRDT 自动合并；显示他人光标/选择（可选）。
- 字段：自动 LWW，但保留“另一版本”可查看/恢复。
- 关系/标签：合并集合；显示新增/删除来源。
- 删除 vs 编辑：保留编辑版本，提示“已删除但有新修改”。
- 冲突不静默丢失；所有冲突进入审计/恢复入口。

### 16.6 团队服务器模式

- daemon + 账号系统（Argon2id）+ 可选 OIDC。
- SQLite 支持几十人；更大规模换 Postgres 适配器。
- 备份、审计、保留策略、数据导出（按用户/ workspace）。
- 管理界面：成员、角色、扩展白名单、网络策略、存储配额。
- 不强制 E2EE；由管理员选择。

### 16.7 分享

- 只读快照：导出 HTML/PDF/静态站点。
- 加密链接：内容加密，密钥放 URL fragment；可设过期/密码。
- 协作邀请：workspace/space 级；邮件/链接/QR。
- 分享可撤销；访问审计（在非 E2EE 模式下）。

### 16.8 同步的工程风险

- CRDT + E2EE + 多用户 + 权限是四个复杂系统叠加；必须分阶段。
- 首版只做本地单人；数据模型/ID/版本预留。
- 同步协议先做双设备 spike，再扩展团队。
- 任何同步功能都必须有“关闭开关”和“导出明文”路径。

---

## 17. 安全、隐私与审计

### 17.1 威胁模型

| 威胁 | 场景 | 对策 |
|---|---|---|
| 恶意扩展 | 安装的插件窃取/破坏数据 | WASM 沙箱、能力授权、网络代理、审计、签名/来源 |
| 供应链攻击 | 依赖/构建产物被篡改 | 锁文件、`cargo-deny`/`cargo-vet`、SBOM、可复现构建、签名发布 |
| SSRF | 连接器访问内网/元数据服务 | 网络代理校验 DNS/IP、禁止 link-local、逐源授权 |
| XSS | 抓取内容/插件 UI 注入 | 默认转义、CSP、无 raw HTML、iframe sandbox |
| CSRF/DNS rebinding | 恶意网页调用本地 API | token、Origin/Host 校验、SameSite、随机端口 |
| 凭证泄露 | API key/token 进入日志/DB | OS Keychain、句柄、脱敏、最小 scope |
| 同步中继泄露 | 中继被攻破 | E2EE、元数据最小化、密钥轮换 |
| 提示词注入 | 抓取内容操纵 AI | 内容视为数据、工具白名单、副作用审批、引用标注 |
| 数据丢失 | 磁盘故障/误删/迁移失败 | WAL、备份、快照、恢复演练、回收站 |
| 本地攻击者 | 同机其他进程 | OS 权限、可选加密、API token、审计 |
| 插件权限升级 | 更新后请求更多权限 | 权限 diff + 重新确认；能力短期化 |
| 资源耗尽 | 扩展/自动化死循环 | fuel/超时/内存/请求配额；熔断 |

### 17.2 能力执行点

- API 入口：认证 principal（用户/设备/扩展/自动化/AI）。
- 应用服务：策略检查（workspace 角色、条目敏感级、扩展 grant）。
- 适配器：最后一层强制（如网络代理、文件路径校验）。
- UI 只做提示，不作为安全边界。

### 17.3 网络代理

所有外部请求（连接器、插件、自动化、AI）经过统一 `NetworkBroker`：

- 解析并校验目标：scheme、host、IP、端口；阻止 loopback/link-local/私网（除非显式授权）。
- 逐扩展/逐源 allowlist；动态 host 需用户确认。
- 方法/头/体大小/超时/重定向限制；重定向重新校验。
- 记录：principal、URL、方法、状态、字节数、耗时；秘密脱敏。
- 速率限制与熔断。
- 支持代理配置；不绕过系统代理。

### 17.4 秘密管理

- OS Keychain（macOS Keychain / Windows Credential Manager / Secret Service）。
- 数据库只存 `secret_ref`；扩展拿不到明文，只能通过 host 发起带凭证的请求。
- 用户可在 UI 查看“哪些扩展/源使用了哪个 secret”；可撤销。
- 导出不包含秘密；迁移需重新授权。
- 日志/错误/诊断包自动脱敏。

### 17.5 审计

审计分两类：

1. **变更审计**：所有命令/事件、actor、时间、来源、结果、correlation id。
2. **访问/网络审计**：登录、权限变更、导出、插件网络请求、敏感条目读取（可配置）。

审计链：

```text
hash_n = BLAKE3(hash_{n-1} || canonical_json(entry_n))
```

- 提供 `audit.verify` / `lh audit verify`；UI 可显示“链完整/某段被修改”，并给出 head hash 供外部锚定。
- 支持按 actor/action/resource/time 过滤；导出 JSONL/CSV。
- 保留策略可配置；删除审计需 Owner + 二次确认（并记录）。
- 审计不是监控用户：默认不记录普通阅读行为，除非用户开启敏感数据策略。

### 17.6 供应链

- 依赖锁定；`cargo-deny` 检查许可证/漏洞/禁用源。
- `cargo-vet` 或人工审计关键依赖。
- 生成 CycloneDX SBOM；发布附校验和/签名。
- 可复现构建（尽量；Tauri/系统库可能受限，记录差异）。
- 扩展签名可选；至少展示哈希/来源/权限。
- 安全公告流程与 CVE 响应。

### 17.7 AI 安全

- AI 是扩展/可选能力，不是核心权限主体。
- 检索内容可能含提示词注入：AI 工具调用必须经过能力系统，不能凭模型输出直接执行。
- 副作用动作（写、发、删、付款）默认需人工确认或明确策略。
- 记录模型、提示词哈希、引用、是否外部传输；用户可关闭外部 AI。
- 敏感级别 `secret` 默认不进入 AI/外部服务。
- 本地模型优先；远程 provider 需显式配置与数据政策提示。

### 17.8 隐私

- 默认无遥测、无分析、无账号。
- 更新检查可选；崩溃报告 opt-in；诊断包本地生成、用户审阅后导出。
- 网络账本让用户看到所有出站请求。
- 数据分类与保留策略；导出/删除权。
- 团队模式提供管理员策略，但不隐藏于用户。

### 17.9 事件响应

- `SECURITY.md`、私密报告渠道、PGP/密钥。
- 严重漏洞：补丁 + 公告 + 迁移建议；扩展下架/拉黑。
- 数据损坏：恢复向导 + 备份校验 + 诊断包。
- 透明披露；不隐瞒。

---

## 18. 工程化

### 18.1 仓库与工具链

- Rust stable，2024 edition；`rust-toolchain.toml` 固定。
- pnpm + Node LTS（Web）。
- `xtask` 统一：`fmt`、`lint`、`test`、`schema`、`bindings`、`arch`、`release`。
- `just` 可选，但 CI 只依赖 `cargo xtask`。
- 编辑器配置：rust-analyzer、ESLint、Prettier、EditorConfig。

### 18.2 Rust 规范

- 库用 `thiserror`；二进制用 `anyhow`；领域错误用 ADT。
- 领域/应用/API crate `#![forbid(unsafe_code)]`；适配器中的 `unsafe` 必须 `// SAFETY` 说明并审查。
- `clippy`：默认 + 选定 pedantic 规则；CI `-D warnings`。
- 禁止 `unwrap`/`expect` 在非测试代码（可用 `expect` 于启动时不可恢复错误，需注释）。
- 异步：Tokio；领域同步；SQLite 写线程；阻塞操作 `spawn_blocking`。
- 取消：所有长任务支持 `CancellationToken`；超时；结构化并发。
- 日志：`tracing` span 带 workspace/command/correlation；秘密脱敏。
- 配置：分层（默认 < 文件 < 环境 < CLI），启动时校验；配置 schema 导出。

### 18.3 TypeScript 规范

- `strict` + `noUncheckedIndexedAccess` + `exactOptionalPropertyTypes`。
- ESLint（类型感知）+ Prettier；禁止 `any` 在边界；用 `unknown` + 校验。
- 生成类型不可手改；API drift 检查。
- 组件/选择器纯函数优先；副作用集中。
- 测试：Vitest + Testing Library；E2E Playwright；可访问性 axe。
- 包管理：pnpm workspace；锁定版本；依赖审计。

### 18.4 测试策略

| 层级 | 内容 | 工具 |
|---|---|---|
| 领域单元 | 命令/事件/不变量/权限 | `cargo test`、`proptest` |
| 重放/投影 | 确定性、幂等、旧事件升级 | 黄金文件、`insta` |
| 存储 | 事务、并发、迁移、备份恢复 | 临时 vault、失败注入 |
| 搜索 | 中文分词、排序、过滤 | 黄金查询集 |
| 插件 | WIT 契约、沙箱逃逸、配额 | 恶意样例、fuzz |
| API | JSON-RPC 契约、错误码、订阅 | 契约测试 |
| Web | 组件、交互、可访问性 | Vitest、Playwright、axe |
| 端到端 | 创建→搜索→导入→导出→恢复 | Playwright + daemon |
| 性能 | 启动、搜索、命令、索引 | Criterion、基准门槛 |
| 安全 | SSRF、XSS、CSRF、路径遍历 | 专门测试集 |

**必须有的“硬测试”**：

- 事件重放 100 次结果一致。
- 投影重建后与在线状态一致。
- 备份→恢复→校验 manifest 通过。
- 插件无法读取未授权文件/网络/其他扩展 KV。
- 中文搜索召回/排序基准。
- 迁移从每个历史版本到最新。
- 审计链篡改可检测。

### 18.5 CI/CD

```text
PR:
  fmt → clippy → arch → unit/property → integration
  → web lint/typecheck/test → build → e2e (smoke)
  → cargo-deny/audit → license → docs link check

Main:
  full matrix (macOS/Linux/Windows)
  → release build → SBOM → sign → artifacts
  → nightly benchmarks
```

- 缓存 Rust target/pnpm store；`sccache` 可选。
- 失败快速反馈；flaky test 隔离并修复，不长期忽略。
- 发布：tag → 构建 → 签名 → 校验和 → 发布说明 → 更新 registry。
- 回滚：保留上一版本；数据库迁移前备份；插件版本可回滚。

### 18.6 文档

- `docs/adr/`：每个关键决策一页，记录背景/选项/后果。
- `docs/rfcs/`：跨模块大变更。
- `docs/plugin-api/`：WIT、清单、权限、示例、迁移。
- `docs/user-guide/`：上手、导入、备份、隐私。
- `docs/operations/`：部署、备份、故障排查。
- `mdbook` 发布；rustdoc 覆盖公共 API；示例可编译测试。
- “文档即验收”：新功能 PR 必须含用户文档/变更日志/迁移说明。

### 18.7 版本与兼容

- 核心 semver；API `/v1`；插件 API `1.x`；事件 schema 独立版本。
- 数据库迁移只向前；保留回滚快照。
- 弃用策略：标记 → 文档 → 至少一个 minor 周期 → 移除（major）。
- 扩展清单/ WIT 变更走 RFC；提供 codemod/迁移指南。

### 18.8 可观测性

- 本地日志：JSON/文本可切换；环形缓冲；UI 可查看最近错误。
- `tracing` span：command、query、ingest、plugin、sync。
- 指标：命令延迟、搜索延迟、索引 lag、插件 CPU/内存、同步延迟；本地 `/metrics` 可选。
- 诊断包：版本、平台、配置（脱敏）、最近日志、迁移状态、索引统计；用户审阅后导出。
- 无远程遥测；性能数据只在本地。

### 18.9 性能预算

| 指标 | 目标 |
|---|---|
| daemon 冷启动 | < 500 ms（无插件） |
| 桌面首屏 | < 1.5 s |
| 命令 p95 | < 50 ms（本地，1 万条目） |
| 搜索 p95 | < 150 ms（10 万条目，全文） |
| 列表滚动 | 60 fps（虚拟化） |
| 索引吞吐 | > 500 条/秒（纯文本，单核） |
| 内存 | < 300 MB（10 万条目，常规使用） |
| 安装包 | < 80 MB（不含用户数据） |
| 插件调用 | 默认超时 5 s；可配置 |

- 基准测试进 CI；回归阈值报警。
- 大对象流式；图片缩略图；避免一次性加载全文。
- 查询计划可解释；慢查询日志（本地）。

### 18.10 依赖策略

- 核心依赖少而稳；避免为小功能引入大框架。
- 许可证白名单：MIT/Apache-2.0/BSD/ISC/MPL-2.0 等；AGPL 依赖需评估。
- 禁止不受控的 git 依赖；锁定 commit。
- 定期升级；安全补丁优先。
- 关键依赖（SQLite、Wasmtime、Tantivy、Tauri）有退出策略/适配器隔离。

### 18.11 团队协作

- 小团队：trunk-based + 短分支；PR 审查；CI 必须绿。
- ADR/RFC 公开；决策记录链接到 issue。
- Issue 模板：bug/feature/rfc/security。
- 发布节奏：每 2 周一个 minor；补丁随时。
- 代码所有权按模块，不按人；避免单点。

---

## 19. 路线图

### 19.1 阶段总览

| 阶段 | 目标 | 主要交付 | 退出标准 | 粗略工作量（2 人） |
|---|---|---|---|---|
| P0 走通骨架 | 端到端最小闭环 | daemon、SQLite 事件、API、Web 壳、创建/列表/搜索、审计、导出 | 本机创建→搜索→导出→恢复 | 3–4 周 |
| P1 个人核心 MVP | 日常可用 | 文档/块编辑、标签/集合/关系、保存视图、命令面板、主题、Tauri 壳、备份 | 连续一周自用；10 万条性能达标 | 8–12 周 |
| P2 采集与扩展 | 外部信息 + 生态 | RSS/HTTP/文件连接器、管线、网页剪藏、自动化、WASM 插件、UI 贡献、混合检索 | 3 个真实源稳定同步；插件示例可用 | 10–14 周 |
| P3 协作与智能 | 团队/多端 | 同步/多人、PWA/移动、原生渲染器 spike、AI 助手/RAG、决策/分析增强 | 双设备同步无丢数据；原生视图可用 | 12–18 周 |
| P4 生态与打磨 | 可持续 | Registry、模板市场、性能/可访问性、文档、治理 | 外部贡献者能独立写扩展 | 持续 |

> 工作量是量级估算，需在 P0 后重估。单人开发按 1.8–2.2 倍；不要并行铺开 P2/P3。

### 19.2 P0：走通骨架（3–4 周）

必须做：

- Cargo workspace、CI、`xtask`、ADR 模板。
- `lh-domain`：Item/Note 最小模型、Create/Archive 命令、事件、`decide/evolve`。
- `lh-store-sqlite`：事件表、快照、items 投影、迁移、哈希链。
- `lh-api`：JSON-RPC over HTTP/WS、token、错误码、事件订阅。
- Web：布局壳、列表、创建、搜索框、条目详情、审计页。
- 导出/导入最小 JSONL；备份/恢复。
- 一个 E2E：创建→搜索→导出→恢复。

不做：插件、连接器、自动化、同步、AI、原生。

### 19.3 P1：个人核心 MVP（8–12 周）

- 块编辑器（基础块；Markdown 导入导出）。
- 标签/集合/关系/反链。
- 保存视图（列表/表格/看板）；布局保存/恢复。
- 命令面板、快速捕获、检查器、历史/撤销。
- 主题/密度/快捷键基础定制。
- Tauri 桌面壳；托盘/全局快捷键/文件拖入。
- 全文检索（中文）+ 过滤/排序/高亮。
- 备份轮转、恢复向导、诊断页。
- 权限/审计 UI（本地单用户也要可见）。
- 性能基准与 10 万条数据集。

**MVP 验收**：作者自己连续使用 7 天；导入 1 万条 Markdown；搜索/编辑不卡；备份恢复成功；导出可被第二实例导入。

### 19.4 P2：采集与扩展（10–14 周）

- 连接器框架 + 内置 RSS/Atom、HTTP JSON、本地文件。
- 采集管线、去重、游标、失败重试、dead-letter UI。
- 浏览器剪藏扩展/PWA share target。
- 自动化规则（触发/条件/动作/dry-run/运行日志）。
- WASM 插件宿主、WIT SDK、示例连接器/视图。
- 声明式 UI 贡献 + 沙箱 iframe（Web）。
- 混合检索（向量可选）。
- 外部导入器（Obsidian/Notion 导出/CSV）。

**验收**：3 个真实信息源连续同步 7 天；插件安装/禁用/卸载不损坏数据；自动化失败可诊断。

### 19.5 P3：协作与智能（12–18 周）

- 团队服务器模式（账号/角色/备份）。
- 双设备 E2EE 同步（先文档，再结构化字段）。
- PWA/移动分享；移动只读/轻编辑。
- 原生渲染器 spike：搜索/列表/看板；IME/可访问性评估。
- AI 助手：本地/远程 provider、RAG、引用、审批；默认关闭。
- 决策矩阵/敏感性分析；仪表盘增强；发布/分享。

**验收**：双设备并发编辑不丢数据；冲突可见可恢复；AI 副作用需审批；原生视图达到性能目标或明确放弃。

### 19.6 P4：生态与打磨（持续）

- Registry/模板/主题；扩展签名与审核指南。
- 可访问性/国际化/性能/稳定性。
- 插件 API 稳定与迁移工具。
- 社区治理、RFC、贡献者文档。
- 可选托管同步/支持服务（不锁定核心）。

### 19.7 先做的技术 spike（各 1–2 周，可与 P0 并行）

1. **CJK 搜索**：Tantivy + jieba/lindera vs SQLite FTS5 + bigram；用真实中文语料评测。
2. **事件溯源复杂度**：用最小 Item 流跑通重放/迁移/快照，评估开发成本。
3. **WASM 组件**：Wasmtime + WIT 跑一个 RSS 连接器，验证权限/网络/配额。
4. **UI 协议**：用 ViewSpec 渲染列表/看板，验证 Web 与假想原生渲染器的表达力。
5. **原生 UI**：Slint/egui/Dioxus 的中文 IME、文本编辑、可访问性、打包。
6. **同步**：Loro 双设备合并 + E2EE 包，验证冲突/密钥/离线。

**原则**：spike 只回答“可行/不可行/成本”，不产出半成品功能。

---

## 20. 风险与对策

| 风险 | 可能性 | 影响 | 对策 |
|---|---|---|---|
| 范围爆炸（“全能”变成“全不能”） | 高 | 高 | 小核心 + 扩展；P1 只做个人核心；每阶段可交付 |
| 事件溯源/投影复杂度过高 | 中 | 高 | 只对需要追溯的聚合使用；快照；读模型可用 SQL；保留 CRUD 逃生口 |
| 原生渲染器成本/IME/可访问性 | 高 | 中 | 后置；spike 先验证；Tauri 保底；高频视图逐步替换 |
| 插件安全漏洞 | 中 | 高 | WASM 沙箱、能力、网络代理、审计、签名、恶意样例测试 |
| 同步/E2EE 复杂 | 高 | 高 | 后置；双设备先跑；冲突可见；可关闭；不做联邦 |
| 中文搜索效果差 | 中 | 中 | 早期 spike；真实语料评测；可换分词器/索引 |
| SQLite 规模/并发瓶颈 | 低–中 | 中 | 单写多读；WAL；投影；Postgres 适配器预留 |
| 性能回归 | 中 | 中 | 基准进 CI；预算；虚拟化；流式 |
| 维护者倦怠 | 中 | 高 | 小核心、清晰边界、自动化、文档、社区治理 |
| 许可证/生态冲突 | 中 | 中 | 核心 MPL + SDK Apache；DCO；商标政策；咨询律师 |
| 连接器合规/ToS | 中 | 中 | 只对接有权数据；不绕过限制；用户责任；审计 |
| AI 幻觉/提示词注入 | 高 | 中 | 引用、审批、能力隔离、敏感数据策略 |
| UI 定制导致碎片化 | 中 | 中 | ViewSpec 协议、原语、迁移/版本、内置默认 |
| 数据损坏/迁移失败 | 低–中 | 高 | 备份、快照、迁移演练、恢复向导、校验 |

### 20.1 Kill criteria / 何时推翻决策

- 若事件溯源在 P0 后仍显著拖慢交付：改为“审计日志 + 当前状态表”混合，不追求全量重放。
- 若原生 UI spike 在中文 IME/可访问性/文本编辑上不可接受：暂停原生渲染器，Tauri 作为正式桌面方案。
- 若 WASM 组件生态/工具链成本过高：先做内置 Rust 连接器 + 声明式扩展，WASM 延后。
- 若 CRDT 同步在双设备上冲突/性能不可控：团队模式改为服务器权威 + 乐观锁，E2EE 延后。
- 若 Tantivy 中文效果不达标：评估 Meilisearch/Sonic 等外部索引，但保持本地单二进制优先。

---

## 21. 决策清单

以下 10 项决策中，**D1–D6 已于 2026-12-09 确认**；D7–D10 暂按推荐默认，进入 ADR/P0 前再确认。后续变更用 ADR 记录。

| ID | 决策 | 选项 | 决定 | 影响 |
|---|---|---|---|---|
| D1 | **MVP 范围** | A. 个人知识核心（笔记/条目/搜索/视图/导入导出）<br>B. 采集连接器优先<br>C. 团队协作优先<br>D. 自动化/AI 优先 | **A（已确认）** | 决定前 3 个月做什么；先让“自己的信息”可用 |
| D2 | **原生端策略** | A. Tauri 桌面先可用；原生渲染器后置（协议预留）<br>B. 直接做 Rust 原生 UI（Slint/egui/Dioxus）<br>C. 只做 Web/PWA，不做桌面<br>D. 只做 headless core，UI 交给社区 | **A（已确认）** | 影响 GUI 体验、进度、维护成本；B 风险最高但最“非套壳” |
| D3 | **同步/多人时机** | A. 首版单用户本地；同步/多人 P3<br>B. 首版就做多设备同步<br>C. 首版就做团队服务器 | **A（已确认）** | B/C 会显著拉长 MVP；但团队场景需要早验证 |
| D4 | **Web 框架** | A. React + TypeScript<br>B. SolidJS + TypeScript<br>C. Svelte 5 + TypeScript<br>D. Leptos（Rust/WASM） | **A（已确认）** | 生态/招聘/可维护性 vs 性能/函数式风格 |
| D5 | **许可证** | A. 核心 MPL-2.0 + SDK Apache-2.0<br>B. AGPL-3.0<br>C. Apache-2.0/MIT<br>D. 双许可（AGPL + 商业） | **A（已确认）** | 影响扩展生态、商业采用、社区意愿；非法律意见 |
| D6 | **AI 时机** | A. 可选扩展，P2/P3 接入；默认关闭<br>B. 首版内置 AI 助手<br>C. 不做 AI | **A（已确认）** | B 会分散核心；AI 应是能力而非中心 |
| D7 | **UI 定制模型** | A. 声明式原语 + ViewSpec；富 UI 沙箱 iframe 为例外<br>B. 允许插件任意 React 组件<br>C. 只允许主题/布局，不允许插件 UI | **A（默认，待确认）** | 安全/跨端一致性 vs 灵活性 |
| D8 | **桌面首发平台** | A. macOS 优先（你的开发环境）<br>B. macOS + Windows + Linux 同时<br>C. Windows 优先 | **A（默认，待确认）** | 签名/打包/测试成本；先 macOS，再 Windows/Linux |
| D9 | **团队模式** | A. Workspace + 角色，但首版单用户<br>B. 首版完整多用户 ACL<br>C. 永不做多人 | **A（默认，待确认）** | 数据模型预留，避免后期大改 |
| D10 | **扩展分发** | A. 本地/ Git 安装 + 可选静态 registry<br>B. 官方中心化市场<br>C. 不做 registry | **A（默认，待确认）** | 开放/可控 vs 发现性/安全审核 |

### 21.1 已确认的六项（2026-12-09）

1. **D1 MVP 范围 = A**：先个人核心，连接器/自动化后置。
2. **D2 原生策略 = A**：Tauri 先可用，原生渲染器后置，UI 协议预留。
3. **D3 同步时机 = A**：首版单用户本地，同步/多人 P3。
4. **D4 Web 框架 = A**：React + TypeScript。
5. **D5 许可证 = A**：核心 MPL-2.0 + SDK Apache-2.0（待法律审阅）。
6. **D6 AI 时机 = A**：可选扩展，P2/P3 接入，默认关闭。

> 这六项将作为 ADR-0001 ~ ADR-0006 的输入；D7–D10 在 P0 设计评审时确认。

---

## 22. 附录

### 22.1 术语表

| 术语 | 含义 |
|---|---|
| Vault | 用户的数据目录：SQLite + blobs + 配置 + 备份 |
| Item | 统一信息条目；kind + schema + properties + body |
| Schema Registry | 类型定义/校验/索引提示的注册表 |
| Journal | 追加式事件日志；事实来源 |
| Projection | 从事件物化的读模型 |
| Outbox | 提交后待执行的副作用队列 |
| ViewSpec | 视图的声明式描述（查询/渲染/映射/动作） |
| Capability | 对资源+动作的授权，带约束与有效期 |
| Sidecar | 受信的原生扩展进程 |
| CRDT | 无冲突复制数据类型；用于并发文档合并 |
| E2EE | 端到端加密；中继只存密文 |
| Glass Box | 所有行为可查看、可解释、可审计的 UI 原则 |

### 22.2 示例：条目 JSON

```json
{
  "id": "01JQ8Z3K7YV9M2N4P6R8S0T2V4",
  "workspace_id": "ws_01JQ8...",
  "kind": "article",
  "schema_id": "livehub.article",
  "schema_version": 1,
  "title": "Local-first software",
  "body": { "doc_id": "doc_01JQ8..." },
  "properties": {
    "url": "https://example.com/local-first",
    "author": "…",
    "published_at": "2026-11-20T08:00:00Z",
    "reading_time_min": 12
  },
  "tags": ["local-first", "architecture"],
  "collections": ["col_reading"],
  "provenance": {
    "origin": "connector:rss",
    "source_id": "src_01JQ8...",
    "external_id": "https://example.com/local-first",
    "fetched_at": "2026-12-09T07:00:00Z",
    "content_hash": "blake3:9f2c..."
  },
  "sensitivity": "private",
  "lifecycle": "active",
  "version": 3,
  "created_at": "2026-12-09T07:00:01Z",
  "updated_at": "2026-12-09T07:10:00Z"
}
```

### 22.3 示例：命令 → 事件 → 效果

```text
Command: items.create { kind: "note", title: "LiveHub 架构", idempotency_key: "..." }
  → Event: item.created { id, title, at, actor }
  → Effect: index.item { id }
  → Effect: automation.emit { type: "item.created", id }

Command: items.archive { id, expected_version: 3 }
  → Event: item.archived { id, at, actor }
  → Effect: index.remove { id }
```

### 22.4 示例：插件清单

见 12.5。

### 22.5 示例：ViewSpec

```json
{
  "schema": "livehub.view/v1",
  "id": "view_inbox",
  "title": "收件箱",
  "query": {
    "from": "items",
    "where": { "status": "inbox", "lifecycle": "active" },
    "sort": [{ "field": "created_at", "dir": "desc" }]
  },
  "renderer": "list",
  "mapping": {
    "title": "title",
    "subtitle": "provenance.origin",
    "meta": ["created_at", "tags"]
  },
  "options": { "density": "compact", "group_by": "source" },
  "actions": ["item.archive", "item.tag", "item.open"]
}
```

### 22.6 示例：审计条目

```json
{
  "seq": 1024,
  "entry_id": "aud_01JQ8...",
  "actor": { "type": "user", "id": "usr_01...", "device": "dev_01..." },
  "action": "item.update",
  "resource": "item:01JQ8...",
  "outcome": "success",
  "detail": { "changed": ["title"], "correlation_id": "cmd_01..." },
  "recorded_at": "2026-12-09T07:10:00Z",
  "prev_hash": "blake3:...",
  "hash": "blake3:..."
}
```

### 22.7 参考与灵感（非依赖）

- Local-first software 原则（Kleppmann 等）。
- Event Sourcing / CQRS 的工程实践。
- Capability-based security、WASI/Component Model。
- CRDT：Loro/Automerge 的设计经验。
- 开源产品形态：Obsidian、Logseq、Anytype、AppFlowy、NocoDB、n8n、Home Assistant、VS Code。
- Rust 生态：SQLite/rusqlite、Tantivy、Wasmtime、Tauri、Loro、Axum、Tokio。

> 本文档是方案，不是最终承诺。所有库/版本需在 spike 与 ADR 中锁定；许可证选择需法律审阅。

---

## 23. 一页结论

- **做“信息操作系统”，不做“又一个笔记 App”**。
- **核心小、协议稳、扩展大**：Rust 函数式内核 + 事件日志 + SQLite + WASM 扩展 + UI as Data。
- **先个人、后团队；先本地、后同步；先 Web/桌面、后原生；先核心、后 AI**。
- **每一步都交付可导出、可审计、可离线使用的纵向切片**。
- **已拍板**：个人核心 MVP、Tauri 先行/原生后置、首版单用户、React、MPL + Apache SDK、AI 后置可选。

---

*v0.90 已记录七项决策；P1.93 workspace/懒加载/Toast 完成。*
