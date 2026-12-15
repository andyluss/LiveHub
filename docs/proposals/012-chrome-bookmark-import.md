# P-012：Chrome 书签导入与分类

> 状态：Proposed（2026-12-15）  
> 优先级：P1  
> 依赖：[P-007](007-import-connectors.md)  
> 关联：[API 参考](../api.md) · [当前可用](../01-当前可用.md) · [规则中心](../../rules/README.md) · [P-001](001-event-upcasting.md) · [ADR-0013](../adr/0013-declarative-plugins-first.md)

> 实施记录（2026-12-15）：Phase 1 只读扫描与声明式插件入口已落地（包含 Chrome `AccountBookmarks` 与 `Bookmarks` 合并）；Phase 2 的幂等暂存导入、导入 run、快照 v6 和 CLI 已落地；Phase 3 的 Web 审阅、筛选、分类、忽略与提升为条目已落地。HTML 兜底、后台异步导入/取消、重复合并和增量 missing 处理尚未实现。

## 结论

**可以解析并导入 Chrome 书签，但不建议在当前版本里直接把几万条书签灌入主条目流。**

当前导入能力适合“少量、一次性、标题 + 正文”的导入；面对多个 Chrome profile、文件夹层级、重复 URL、后续增量更新和批量分类，需要先补一套**可预检、可回退、可分类的书签导入流程**。

本提案推荐：

```text
只读扫描报告
  → 书签暂存库（按 profile / 文件夹保留来源）
  → 审阅、筛选、去重、分类
  → 选择性提升为 LiveHub 条目
  → 后续增量扫描
```

同时保留“全部提升为条目”的快捷路径，避免把“先暂存”变成必须人工完成的负担。

## 背景与问题

Chrome 书签有以下特点：

- 一个 Chrome 用户数据目录下可能有 `Default`、`Profile 1`、`Profile 2` 等多个人物资料；
- 每个 profile 的 `Bookmarks` 是一个树形 JSON，含文件夹、URL、GUID、时间戳、最近使用时间等；
- 同一条 URL 可能出现在不同 profile、不同文件夹，甚至同一文件夹多次；
- 文件夹名和层级是用户长期积累的分类信息，不能简单丢掉；
- 用户可能还会保留导出的 Netscape HTML 书签，但 HTML 不含完整 GUID / 最近使用时间；
- 几万条书签的导入需要进度、批次、失败恢复和可撤回性。

当前 LiveHub 的导入限制：

- `items.import_bulk` 单次最多 10,000 条，只接受 `title` / `body`；
- 不支持 tags、collections、blocks、来源标识、去重键或幂等；
- 每条都创建独立的 `Created` 事件，没有导入批次和进度；
- `items.create` / `items.update` 支持元数据，但只能逐条调用，几十万次调用不适合；
- 集合是扁平结构，没有 Chrome profile / 文件夹层级；
- 现有 `data.import` 要求空 vault，不适合增量导入。

因此，需要区分两个问题：

1. **解析**：能否读出 Chrome 的 `Bookmarks` JSON / HTML？可以。
2. **入库**：怎样在不污染主信息流的前提下，安全地导入、分类和后续同步？需要先设计。

## 目标

- 支持 Chrome profile 的 `Bookmarks` JSON，HTML 导出作为兜底；
- 保留 profile、文件夹路径、标题、原始 URL、Chrome GUID、添加时间、最近使用时间；
- 支持多 profile 的来源区分和重复 URL 分组；
- 提供只读扫描报告：条目数、profile、文件夹、重复数、异常协议、日期范围；
- 支持批次导入、进度、取消、失败恢复和幂等重导；
- 支持在进入主信息流前审阅、忽略、批量添加标签 / 集合、再提升为条目；
- 保留完整备份 / 导出 / 恢复路径；
- 几万条规模下不阻塞 daemon，不在 Web 一次渲染全部数据；
- 不联网抓取页面，不读取 Chrome 密码、Cookie 或同步数据。

## 非目标

- 第一版不做 Chrome 扩展、浏览器内实时同步或自动后台抓取；
- 不保存网页全文、截图、favicon 或表单数据；
- 不自动删除、归档或覆盖 LiveHub 中的用户编辑；
- 不把所有 Chrome 文件夹自动创建成 LiveHub 集合；
- 不在第一版承诺 Chromium / Edge / Brave / Safari 全支持；
- 不把原始书签库默认纳入跨设备同步（备份 / 导出必须支持）。

## 输入格式

### 1. Chrome `Bookmarks` JSON（首选）

典型位置：

```text
~/Library/Application Support/Google/Chrome/Default/Bookmarks
~/Library/Application Support/Google/Chrome/Profile 1/Bookmarks
~/Library/Application Support/Google/Chrome/Profile 2/Bookmarks
```

解析字段：

```text
roots.bookmark_bar
roots.other
roots.synced
node.type                 url | folder
node.name                 标题 / 文件夹名
node.url                  原始 URL
node.guid                 稳定来源标识
node.id                   文件内 id
node.date_added           Chrome/WebKit 时间
node.date_last_used       可选
node.children             文件夹子树
```

- Chrome 时间按其 epoch 转换，统一保存为 UTC ISO-8601；
- 保留原始时间戳或可追溯的原始值，避免转换后无法核对；
- `Local State` 中的 `profile.info_cache` 可作为 profile 显示名，但目录名仍是稳定键的一部分；
- 读取时先做只读快照 / 复制，不修改 Chrome 文件；文件正在写入或损坏时报告错误，不静默跳过整个 profile。

### 2. Netscape HTML 书签（兜底）

可解析 `DL / DT / H3 / A` 层级并保留文件夹路径、`ADD_DATE`、`HREF`。但：

- 没有 Chrome GUID；
- 通常没有最近使用时间；
- 重名文件夹和重复 URL 需要合成键；
- 导入前必须在报告中标记“HTML 来源，无法保证后续重导幂等”。

HTML 用于浏览器导出文件或无法读取 JSON 时的迁移；推荐 JSON 为正式来源。

## 方案选项

### A. 直接导入为 LiveHub 条目

把每条书签直接变成 `Item`，标题是书签标题，正文 / Block 是链接，profile / 文件夹映射为标签或集合。

优点：

- 可以直接复用现有搜索、集合、视图、标签、条目详情；
- 用户心智模型最简单；
- 不需要新的书签库 UI。

问题：

- 几万条书签会立刻进入活跃条目流；
- 当前条目没有 URL / 来源字段，需要扩展 schema 或把 URL 塞进 body；
- profile / 文件夹层级在扁平集合中表达能力有限；
- 每条一个 `Created` 事件，导入成本高；
- 误导入后需要逐条清理，缺少审阅和暂存层。

### B. 书签暂存库，再提升为条目（推荐）

先写入独立的书签来源数据，不马上进入主条目流：

- 一条 Chrome 书签 occurrence 对应一条暂存记录；
- 同一 URL 可在多个 profile / 文件夹出现，保留所有 occurrence；
- 用户审阅、筛选、去重、分类后，再把选中的记录提升为 LiveHub 条目；
- 提升后的条目与来源记录保持映射，便于追溯和后续同步。

优点：

- 适合几万条规模和“先看清楚再导入”；
- 保留完整文件夹 / profile / 来源元数据；
- 支持忽略、批量分类、重复 URL 审阅；
- 不污染现有条目 schema 和活跃信息流；
- 可把“全部提升”作为一键快捷路径。

代价：

- 需要新的存储、导入任务、RPC、UI、导出 / 恢复支持；
- 书签库和条目库暂时是两套对象；
- 需要明确“重导时是否更新已提升条目”的规则。

### C. 独立书签管理器

把 Chrome 书签作为 LiveHub 之外的另一套完整管理器。

不推荐作为第一版：会重复 LiveHub 的搜索 / 标签 / 集合 / 视图能力，长期维护成本最高。

## 推荐方案

采用 **B，但允许一键全部提升**：

1. **Phase 1：只读扫描**
   - CLI 解析一个或多个 Chrome profile / HTML 文件；
   - 输出扫描报告和规范化 manifest；
   - 不写 vault，不联网，不修改 Chrome 文件。
2. **Phase 2：书签暂存导入**
   - 服务端创建 `import_run`，按批次写入来源和书签 occurrence；
   - 基于来源键幂等，重复运行不重复建记录；
   - 支持进度、取消、失败重试。
3. **Phase 3：审阅与分类**
   - 按 profile、root、文件夹、域名、状态、重复标记、日期筛选；
   - 批量忽略、批量添加目标 tags / collections；
   - 选择记录提升为条目。
4. **Phase 4：增量重扫**
   - 重扫按来源键更新暂存记录；
   - Chrome 中消失的条目标记为 missing，不自动删除；
   - 已提升条目默认不被覆盖，显示差异后让用户决定。

### 为什么不是直接走 `items.import_bulk`

`items.import_bulk` 可以解决“少量字节导入”，不能解决本次的核心问题：

- 没有 profile / 文件夹 / URL / GUID；
- 没有幂等键；
- 没有暂存和审阅；
- 没有批量标签 / 集合；
- 没有进度、取消、恢复；
- 10,000 条上限和每条一条事件，无法覆盖 50k 级导入。

它可以继续作为通用快速导入保留；Chrome 书签使用新的导入路径。

## 数据模型（若采用 B）

### 来源

```text
import_sources
  id
  kind                 chrome-json | chrome-html
  source_key           profile 目录键或文件键
  profile_label        展示名（如 Default / Work）
  profile_name         可选：Local State 中的显示名
  path_fingerprint     路径哈希；避免把敏感绝对路径写进日志
  created_at
  last_scanned_at
```

来源键不是全局 URL，而是“哪一个 profile / 哪一份导出文件”。同一个 Chrome 账号的两个 profile 不应混成一个来源。

### 书签 occurrence

```text
bookmark_entries
  id
  source_id
  external_id          JSON: Chrome guid；HTML: 合成键
  root                 bookmark_bar | other | synced | imported
  folder_path          JSON 数组，保留文件夹层级与同名节点
  title
  url_raw              原始 URL
  url_key              仅用于去重的规范化键
  domain
  date_added
  date_last_used
  status               new | kept | ignored | promoted | missing
  duplicate_group      可选：规范化 URL 分组
  target_tags          提升时使用的标签
  target_collections   提升时使用的集合
  item_id              已提升条目
  imported_at / updated_at
```

唯一键建议：

```text
(source_id, external_id)
```

- JSON 来源优先使用 Chrome `guid`；
- HTML 没有 GUID 时使用 `folder_path + url_raw + date_added + title` 的哈希，并在 UI 标记“合成来源键”；
- 同 URL 不同 profile / 文件夹是不同 occurrence，不做静默合并；
- `duplicate_group` 只用于查看、筛选和批量操作，不等于删除。

### 导入任务

```text
import_runs
  id
  source_id
  status               running | completed | failed | cancelled
  total / processed / imported / skipped / duplicate
  started_at / finished_at
  error
```

`import_runs` 不替代审计事件；它记录导入过程本身，便于 UI 展示、取消和恢复。若后续需要严格审计，再增加批次级 summary event。

### 与条目的关系

- B 方案第一阶段不修改 `Item` 的核心 schema；
- 提升时创建普通条目，并通过 `bookmark_entries.item_id` 建立来源映射；
- 标题默认使用书签标题；空标题回退为域名或 URL，并在报告中标记；
- 正文 / Block 保存可点击的链接，并保留原始 URL；具体 block 形状在实现前确定；
- 标签 / 集合在提升时从暂存记录复制；
- 提升后用户在条目中的手动编辑是用户内容，后续重扫不静默覆盖。

如果未来需要条目上的“来源”徽标或 `source:chrome` 搜索语法，再单独扩展 Item / 对外 API；不要在书签导入中顺手改 item schema。

## API 与流程

建议遵循 [P-007](007-import-connectors.md) 的通用导入模型，新增（名称待定）：

```text
imports.begin / imports.append / imports.finish
bookmarks.list / bookmarks.facets / bookmarks.update
bookmarks.promote
```

批次约束：

- 一次请求不超过 1,000–2,000 条记录；
- 客户端 / CLI 负责切片；
- 单条请求有大小上限，不能依赖把整个 50k 文件塞进 16 MB 的 `/rpc`；
- 每批可重试，来源键保证重复批次不会产生重复记录；
- 进度和取消通过 `import_runs` 查询；
- UI 文件上传需要单独的流式 / 分片入口，或先由 CLI 生成 manifest 再导入。

搜索与筛选：

- Phase 2 至少提供 profile、root、文件夹、域名、状态、重复标记、日期范围的服务端筛选；
- 不要一次把 50k 条发到浏览器再过滤；
- 书签库的文本搜索如进入全局搜索语法，必须按 [R-PROD-004](../../rules/L3-product/R-PROD-004-search-semantics.md) 记录语义和分页测试；
- 提升后的条目继续使用现有条目搜索。

## 分类与重复处理

默认建议：

- **不自动**按文件夹创建 LiveHub 集合，避免几千个文件夹污染集合列表；
- profile / 文件夹作为结构化的**来源筛选维度**保存；
- 可选的自动标签仅作为可关闭的导入预设（例如 `chrome`、profile 名、文件夹名、域名），默认不强行添加；
- 原始文件夹层级始终可查；
- 用户分类操作至少支持：按 profile / 文件夹 / 域名筛选后批量加标签或集合、忽略、提升、恢复为未处理；
- 同一 URL 的多个 occurrence 保留在暂存库中并分组，默认不自动删除任何一条；
- 用户可以选择“合并为一条条目”或“每条 occurrence 各自提升”，合并时保留全部来源映射。

## 规模与性能

必须用合成 fixture 覆盖 10k 和 50k 规模，而不是只用手写 100 条样例：

- 解析：逐 profile 处理，避免把全部 JSON 同时复制进多个大字符串；
- 写入：批次事务，避免每行一条独立 RPC / 一条独立提交；
- 索引：提升时按批建立搜索索引，失败可重试；
- UI：服务端分页 / 筛选，表格虚拟化，不一次渲染 50k DOM 行；
- 进度：每个 batch 报告 processed / imported / skipped / failed；
- 取消：在批次边界检查取消标志，已提交批次保留并可重试；
- 性能基准记录：扫描耗时、导入耗时、内存峰值、UI 首屏，以及 50k 条下的重启 / 恢复表现。

## 安全与隐私

- 读取 Chrome 目录前需要用户明确授权；只读，不修改 Chrome 文件；
- 不读取 Chrome 的密码、Cookie、历史记录、登录数据或同步凭据；只解析 Bookmarks JSON / HTML；
- 不联网访问书签 URL，不抓取标题 / 内容 / favicon；
- 标题和 URL 按纯文本处理，不做 HTML 注入；HTML 实体只做必要的解码；
- `javascript:`、`data:`、`file:`、`chrome:` 等协议默认保留为来源记录，但在 UI 中标记并禁止直接执行 / 点击；是否需要导入由用户决定；
- 绝对路径、带 token / query 的 URL 不写日志；扫描报告对敏感 query 做脱敏；
- 是否把书签库纳入备份 / 导出 / 同步必须显式决定；原始来源数据属于用户数据，至少必须可导出和恢复；
- 书签库可能包含内部 URL，默认只保存在本机，不自动同步到其他设备。

## 备份、恢复与迁移

按 [R-ARCH-004](../../rules/L1-architecture/R-ARCH-004-data-ownership.md)：

- 暂存库、来源表、导入任务、来源映射必须进入备份 / 恢复范围；
- 快照 / 导出格式变化需要版本号、旧版本处理说明和迁移 / 回滚路径；
- 大规模首次导入前建议先创建备份；
- 导入任务支持按 run / source 查看，删除 / 忽略不破坏已提升条目的用户内容；
- 若原始书签库不进入 sync pack，必须在 UI 明确标注“仅本机”；若进入，则需评估同步包体积和敏感 URL 暴露。

## UI 与 CLI

### CLI（适合先验证和批处理）

```text
livehub bookmarks scan <profile-dir-or-html> [--json]
livehub bookmarks import <manifest> [--profile LABEL] [--dry-run]
livehub bookmarks list [--profile ...] [--folder ...] [--status ...]
livehub bookmarks promote <id...> [--tag ...] [--collection ...]
```

- `scan` 只读；输出 profile / 文件夹 / 重复 / 异常协议报告；
- `import --dry-run` 必须显示预计新增、重复、跳过、错误，再允许真正写入；
- CLI 不打印 token、完整路径或带敏感 query 的 URL。

### Web UI

- 在数据 / 维护入口附近增加“书签导入”；
- 推送式向导：选择来源 → 扫描预览 → 选择 profile / 筛选 → 导入 → 审阅；
- 审阅表支持按 profile / 文件夹 / 域名 / 状态 / 重复分组筛选；
- 批量操作：忽略、加标签、加集合、提升、合并重复；
- 提升后显示来源徽标 / 原文件夹（通过来源映射读取）；
- 处理 50k 条时分页、虚拟滚动、明确进度，不用一次性渲染。

## 分阶段建议

### Phase 0：决策

- 确认是否采用暂存库；
- 确认来源扫描范围、profile / 文件夹策略、重复策略和分类策略；
- 写 ADR（数据模型、来源键、导出 / 恢复）。

### Phase 1：只读扫描（最先做）

- 解析 JSON（首选）和 HTML（兜底）；
- profile / 文件夹 / 重复 / 异常协议报告；
- 单元测试 fixture + 50k 合成数据基准；
- 不写 vault，不改 schema。

### Phase 2：暂存导入

- 来源、书签 occurrence、导入任务表；
- 批量 RPC / 导入 run / 幂等 / 取消；
- CLI `scan` / `import --dry-run` / `import`；
- 备份、导出、恢复测试。

### Phase 3：审阅、分类、提升

- Web 审阅 / 筛选 / 批量分类 / 提升；
- 条目来源映射和来源徽标；
- 书签库筛选性能测试。

### Phase 4：增量与合并

- 重扫差分、missing 标记、重复合并；
- 是否纳入 sync pack 的决策与测试；
- Chromium / Edge / Brave 等兼容格式。

## 验收标准

- [ ] 一个包含多个 Chrome profile 的 fixture 能正确识别 profile 和文件夹层级；
- [ ] JSON 与 HTML 的标题、URL、文件夹、时间字段解析可核对；
- [ ] 同一条来源重复扫描 / 重复导入不会生成重复 occurrence；
- [ ] 50k 条合成数据扫描和导入可完成，内存有界；
- [ ] 导入可显示进度、可取消、失败批次可重试；
- [ ] 审阅时可筛选 profile / 文件夹 / 域名 / 状态 / 重复；
- [ ] 批量忽略 / 标签 / 集合 / 提升不会误改其他记录；
- [ ] 已提升条目不会被重扫静默覆盖；
- [ ] 书签暂存数据可导出、备份、恢复；
- [ ] 不联网、不执行 URL、不泄露敏感路径或 query；
- [ ] 现有条目、集合、搜索和同步行为不回归。

## 风险与缓解

| 风险 | 缓解 |
|---|---|
| 几万条导入拖慢 daemon | 批次事务、后台导入任务、进度与取消、50k 基准 |
| 重复 URL / 多 profile 造成重复条目 | occurrence 保留 + URL 分组；默认不静默合并 |
| HTML 没有 GUID，重导产生重复 | 合成键 + HTML 来源标记；JSON 优先 |
| 文件夹 / profile 映射成集合后污染 UI | profile / 文件夹保存为来源元数据，不自动建集合 |
| 书签 URL 含敏感 token | 不联网、不日志、报告脱敏、原始数据本地保存 |
| `javascript:` / `file:` 等协议 | 标记并禁止直接执行；用户显式决定是否保留 |
| 新增表破坏备份 / 同步 | 纳入导出 / 恢复；sync 范围单独决策；schema 版本说明 |
| 用户编辑内容被重导覆盖 | 默认只更新暂存记录，提升条目需显式 diff / 确认 |
| 50k UI 卡顿 | 服务端分页 / 筛选、虚拟滚动、禁止全量发浏览器 |

## 开放问题

在实现前需要确认：

1. **目标模式**：书签应先进入暂存库审阅后再提升（B，推荐），还是直接变成 LiveHub 条目（A）？是否需要同时提供“一键全部提升”？
2. **读取授权**：是否允许只读扫描本机 Chrome 用户数据目录中的所有 profile？还是由你提供 JSON / HTML 快照？JSON 优先、HTML 兜底是否接受？
3. **文件夹与 profile**：是否接受“profile / 文件夹作为来源元数据保存，不自动建集合”？是否需要把选定的文件夹映射为集合或标签？
4. **重复策略**：同一 URL 出现在多个 profile / 文件夹时，默认保留全部 occurrence 并分组（推荐），还是合并成一条？合并时保留哪些来源？
5. **重导与删除**：后续重扫时，Chrome 中删除 / 移动 / 改标题的书签，默认只更新暂存记录、不自动改条目、不自动删除，是否接受？是否需要可选同步删除？
6. **分类方式**：你希望先看到哪些筛选维度（profile、文件夹、域名、状态、重复）？是否需要自动按文件夹/域名打标签？默认不自动分类是否接受？
7. **敏感协议与同步**：`javascript:` / `file:` / `chrome:` / 内网 URL 是否要导入？原始书签库是否只保留本机备份，还是也要进入 sync pack？
8. **范围优先**：先做 CLI 的只读扫描报告，还是先做 Web 导入向导？是否只需要 Chrome，还是也要 Chromium / Edge / Brave？

推荐默认：**B + JSON 优先 + profile/文件夹保留为来源元数据 + 全部 occurrence 保留 + 不自动删除 + 不自动建集合 + 原始数据仅本机备份**。确认这些默认后，下一步可以先实现 Phase 1 的只读扫描器，再决定是否进入暂存库。
