# Quiet Instrument · 组件与控件

> 属于：[Quiet Instrument](../quiet-instrument.md) · [设计语言索引](../README.md)  
> 内容：组件原则、状态矩阵、现有组件、计划组件、组合模式与测试要求

## 9. 组件语气

### 9.1 组件的目标

组件不是“可复用 HTML”，而是**行为契约**：

- 同一语义在不同页面表现一致；
- 状态完整：default / hover / focus / active / disabled / loading / error；
- 可键盘操作，可被读屏理解；
- 只消费 semantic token，不接收任意颜色/间距；
- 复杂组件由 primitives 组合，不各自造轮子。

Quiet Instrument 的组件应给人：

```text
安静、精确、可预测、可恢复
```

而不是：

```text
炫技、弹跳、玻璃、彩虹状态、无限动画
```

### 9.2 组件层级

```text
Primitives         Button / Input / Select / Checkbox / Badge / Toast / Dialog
Compounds          SearchBar / FileDrop / DataTable / CommandPalette / ActivityPanel
Patterns           Capture / FilterBar / ViewBar / Maintenance / History / Board
```

规则：

- `packages/ui` 放跨端 primitives 和稳定 compound；
- 页面专属组合留在 `apps/web`，但必须遵循本语言；
- 计划组件先写规格，再实现，不先做“万能组件”。

### 9.3 通用状态矩阵

所有交互组件至少考虑：

| 状态 | 要求 |
|---|---|
| default | 正常可读，不依赖 hover 才能理解 |
| hover | 只做轻微背景/边框变化；触屏不依赖 |
| focus-visible | 2px accent outline，偏移 2px；不可移除 |
| active/pressed | 轻微位移或背景变化，不弹跳 |
| disabled | 阻止事件；解释原因；不只降低透明度 |
| loading | 保留原尺寸；文案/骨架明确；防重复提交 |
| error | 文本说明 + 关联字段/操作；不只红色 |
| empty | 说明为什么空 + 下一步 |
| read-only | 可读、可复制；不伪装成 disabled |
| selected | 背景/边框/字重/图标组合；不只颜色 |

通用尺寸：

| 尺寸 | 高度 | 用途 |
|---|---:|---|
| `sm` | 28–30px | 紧凑工具栏、表格行 |
| `md` | 34–36px | 默认表单/按钮 |
| `lg` | 40–44px | 捕获主操作、移动端 |

圆角：`sm`（9px）用于控件，`md`（12px）用于卡片/弹层。

---

## 9.4 操作类

### Button

实现：`UiButton` / `PrimaryButton`；规格：[Button](../../components/button.md)

| 变体 | 用途 | 约束 |
|---|---|---|
| primary | 页面/区域唯一主操作 | 一屏一个 |
| secondary | 默认操作 | 不与 primary 等权堆叠 |
| ghost | 工具栏/低权重 | 不用于关键路径 |
| danger | 删除/覆盖 | 必须确认 |
| danger-fill | 确认层最终动作 | 只出现在确认层 |
| icon | 工具栏 | 必须有 `aria-label` + tooltip |
| link | 内联跳转 | 不用于提交 |

规则：

- 危险按钮文字用动词：删除集合、移入回收站、覆盖恢复；
- loading 保留宽度，按钮文案变“处理中…”；
- 一屏最多一个 primary；工具栏不放 primary；
- 不允许 `<div role="button">`。

### Segmented Control / Tabs

实现：`view-tabs` / `layout-switch`（后续收敛为共享组件）

- 用于同上下文切换（活跃/归档/回收站、列表/表格/看板）；
- 选中态 = 背景 + 字重 + 边框，不只颜色；
- 标签短、名词化；不换行；
- 键盘 ←/→、Home/End；
- 不用 Tabs 承载长表单。

### Link

- 用 `<a>`，不是按钮；
- 外链有可识别提示；
- 文档内链接保持 accent 色，正文链接可下划线；
- 危险操作不用链接伪装。

### Command Palette

实现：`CommandPalette`

- 触发：`Cmd/Ctrl+K`；
- 输入即筛选，↑/↓ 选择，Enter 执行，Escape 关闭；
- 每个命令有 label + 快捷键 + 分组；
- 无结果给“没有匹配命令”；
- 不在面板内放长表单。

---

## 9.5 输入类

### Input / Textarea

规格：[Input](../../components/input.md)

- label 可见，不依赖 placeholder；
- focus 用 accent outline；
- error 关联 `aria-describedby`；
- 中文 IME 组合输入不触发提交；
- 多行 `Cmd/Ctrl+Enter` 提交，Enter 换行；
- 禁用/只读区分。

### SearchField / SearchBar

实现：`SearchField` / `SearchBar`

- 搜索框宽度约 320–420px；
- 有 label/aria-label；
- 提交按钮与输入框同一行，移动端可换行；
- 支持清除；
- 搜索中显示状态，空结果给下一步；
- 不把筛选器塞进搜索框 placeholder。

### Select / Combobox

规格：[Select](../../components/select.md)

- ≤8 项用 Select；更多用 Combobox；
- 当前值完整可读；
- 键盘 ↑/↓/Enter/Escape；
- 空选项显示“无可用选项”；
- 选项不能只靠颜色区分。

### Checkbox / Radio / Switch

实现：`UiCheckbox`；Radio/Switch 计划

- Checkbox：多选/确认；
- Radio：互斥选项，≤5 项；
- Switch：立即生效的设置，不用于提交表单；
- 必须有关联 label；
- 点击目标 ≥ 32px（移动 44px）；
- 状态变化有文本反馈。

### FileDrop（图片/附件）

实现：capture 的 `.file-drop`

- 虚线边框 + “添加图片 / 附件” + 支持类型；
- 键盘可触发，支持多选与拖入；
- 上传中显示禁用态；
- 失败保留已成功上传的块与错误；
- 不裸露原生 file input 作为主视觉。

### ItemMedia（媒体展示）

实现：`ItemMedia` + `.item-media-*`

- 列表展示缩略图/附件卡，不显示 Markdown 原文；
- 图片使用 `/thumbnail`，懒加载；
- 点击图片打开 lightbox，保留 alt/caption；
- 附件显示名称、MIME、大小与下载；
- 无媒体不渲染空容器；
- 看板卡片顶部使用第一张图片作为 cover；
- 表格标题旁显示小缩略图/附件数。

### FormField / Fieldset（计划）

- `label + description + control + error` 四段式；
- 必填/可选、限制说明在 label 附近；
- 错误不替换 label；
- 一组字段用 fieldset/legend 或标题分组；
- 不允许 placeholder 当 label。

### Date / Time Picker（计划）

- 默认文本输入 + 日历弹层；
- 时区/相对时间明确；
- 键盘可输入；
- 不做无限滚轮。

---

## 9.6 反馈类

### Badge / StatPill

实现：`Badge` / `StatPill`

- Badge：状态/标签，短文本；
- StatPill：数字 + 单位/说明；
- 数字使用等宽/表格数字；
- 状态 badge 同时有文本；
- 不用 badge 承载长句。

### Banner

实现：`Banner`

- 页面/区域级信息、错误、成功；
- `role="alert"` 用于错误；
- 有标题/说明/操作；
- 不自动消失（错误）；
- 不替代 Toast 的瞬时反馈。

### Toast

规格：[Toast](../../components/toast.md)

- 只报“已完成/已发生”；
- 2.5–4s 自动消失；
- 错误可停留更久；
- 不用于确认；
- 重要错误同时进入 Banner/错误区域；
- `role="status"` / `role="alert"`。

### EmptyState

实现：`EmptyState`

- 一句为什么空；
- 一个明确下一步；
- 可选图标，不放大插图；
- 不伪装成 loading；
- 不把空态做成整页营销页。

### Skeleton / Progress / Spinner（计划）

- 优先 skeleton 保留布局；
- 局部 loading 不用全屏 spinner；
- Progress 显示确定进度；不确定用 skeleton/轻量指示；
- 减少动态下不闪烁。

---

## 9.7 覆盖层类

### Dialog / Modal

规格：[Dialog](../../components/dialog.md)

- 标题说明做什么；
- 尺寸：Confirm/Prompt 430、Command 560、Activity 720、Maintenance 900；
- 关闭后焦点返回触发元素；
- 背景滚动锁定；
- 提交中禁止关闭；
- 不嵌套第三个弹窗。

### ConfirmDialog

实现：`ConfirmDialog`

- 对象 + 后果 + 可恢复性；
- 确认按钮用动词；
- 取消默认焦点；
- 危险确认不自动聚焦危险按钮；
- 用于删除/覆盖/密钥轮换。

### PromptDialog

实现：`PromptDialog`

- 只收集一个短输入（名称/URL/口令）；
- 默认值可选；
- 密码输入不明文回显；
- Enter 提交，Escape 取消；
- 复杂表单用页面/抽屉。

### Drawer / Sheet（计划）

- 用于保持上下文的编辑/详情；
- 桌面右侧 360–420px；移动底部/全屏；
- 有标题、关闭、焦点陷阱；
- 不与 Dialog 同时叠三层；
- 长表单优先页面，不用 Drawer 硬塞。

### Tooltip / Popover / Menu（计划）

- Tooltip：补充说明，不承载关键操作；
- Popover：轻量内容/筛选；
- Menu：动作列表，键盘导航；
- 都需焦点管理、Escape 关闭；
- 不把表单塞进 Tooltip。

### Command Palette

见 9.4。

---

## 9.8 数据展示类

### Chip

实现：`.chip`（tag/collection/relation/removable）

- 短标签；
- 可点击 chip 有 hover/focus；
- removable 有明确 ×；
- 不用 chip 承载长文本；
- 关系 chip 显示 predicate → target。

### Card / MetricCard（计划）

- 卡片是容器，不是默认布局；
- header：标题/来源/状态/操作；
- body：内容；
- footer：元信息；
- 不卡片套卡片；
- MetricCard：数字 + 标签 + 趋势/状态，数字等宽。

### DataTable（计划）

- 用于比较，不用于阅读长文；
- 表头固定、列对齐、数字右对齐/等宽；
- 行 hover/选中/操作；
- 窄屏横向滚动，保留首列；
- 分页/加载更多在底部；
- 空/loading/error 不塌陷；
- 排序状态可见。

### List / Board

实现：`.list` / `BoardView`

- 列表：标题、状态、时间、操作；
- 看板：分组选择在列选择之前；状态分组显示生命周期列，标签/集合分组显示对应分组列；拖拽 + 键盘替代；
- 拖拽有落位/插入提示；
- 移动端单列/横向滚动，不隐藏关键操作。

### Pagination / Load More

- 保留已加载内容；
- 显示“已加载/总数”；
- stale cursor 提示重新搜索；
- 加载更多不禁用滚动之外的操作。

### Breadcrumb（计划）

- 层级 ≤4；
- 当前页不可点；
- 移动端可折叠为返回；
- 不替代页面标题。

---

## 9.9 复合组件

### CapturePanel

实现：快速捕获面板；模式：[Capture](../../patterns/capture.md)

- 标题、块编辑器、图片/附件、保存；
- 提供「详细捕获」入口：在弹窗中集中填写标题、正文、媒体、标签、集合与关系；
- 数据主权/同步/维护独立入口；
- 集合管理列表在右栏；集合输入使用大尺寸可搜索弹层，空间不足时自动向上展开；
- 一屏一个 primary；
- 失败保留输入；
- 打开即可输入。

### ViewBar / FilterBar

实现：`.view-toolbar` / `.filter-toolbar`

- 视图选择、保存、删除、布局在视图工具条；
- 标签、集合、排序、当前筛选摘要在筛选工具条；
- 标签/集合下拉只显示计数 > 0 的项；
- 生命周期 tabs 直接显示计数；
- 过滤条件可见、可清除；
- 计数与列表一致；
- 不把 8 个控件挤成一行不换行。

### ActivityPanel / Audit

实现：`activity-trigger` + `activity-dialog`

- 事件总数、最近显示范围、校验、锚点、最近事件；
- 入口按钮 + 弹窗，不常驻；
- 明确“本机链完整 ≠ 外部锚定”。

### MaintenanceDialog

实现：`maintenance-dialog`

- 分组：导出/恢复/同步/安全维护；
- 危险操作确认；
- 关闭后回到触发入口；
- 嵌套 prompt 先关闭维护层。

### Peer / Sync Panel

- peer 名称、URL、token、cursor/ack；
- 保存/推送/删除；
- 自动同步开关；
- token 不明文展示；
- 删除 peer 需确认。

### History / Manifest / Sync Report

- 历史：版本、时间、恢复；
- Manifest：新增/已存在/移除/资产大小；
- Sync report：应用/冲突/跳过；
- 都用明确数字与可执行下一步；
- 长内容可滚动，不无限弹窗。

### Backlinks / Relations

- 显示入边/出边；
- predicate 明确；
- 可点击跳转；
- 空态“没有反链”；
- 不在列表行内嵌复杂编辑器。

---

## 9.10 计划组件清单

| 组件 | 状态 | 优先级 | 备注 |
|---|---|---|---|
| Button / IconButton | 已有/部分 | P0 | 统一 variants |
| Input / Textarea | 已有 | P0 | FormField 包装 |
| SearchBar | 已有 | P0 | 与筛选分离 |
| Select / Combobox | 已有/计划 | P1 | >8 项用 Combobox |
| Checkbox / Radio / Switch | 部分 | P1 | 统一 label/状态 |
| Dialog / Confirm / Prompt | 已有 | P0 | 焦点/层级 |
| Toast / Banner | 已有 | P0 | 语义分开 |
| Tabs / Segmented | 部分 | P1 | 共享组件 |
| FileDrop | 已有 | P1 | 上传状态 |
| DataTable | 计划 | P1 | 排序/分页/空态 |
| Drawer / Sheet | 计划 | P2 | 保持上下文 |
| Tooltip / Popover / Menu | 计划 | P2 | 焦点管理 |
| Skeleton / Progress | 计划 | P2 | 保留布局 |
| Breadcrumb / Pagination | 计划 | P2 | 长列表 |
| FormField / Fieldset | 计划 | P1 | 表单一致性 |
| DatePicker | 计划 | P3 | 文本优先 |
| GridCanvas / Card | 参考 Lattice | P3 | 不默认启用 |

## 9.11 组件 API 原则

- 变体有限：`variant`/`size`/`tone` 枚举，不接受任意色值；
- 受控优先：`value + onChange`；非受控仅用于简单内部状态；
- 组合优先：`Dialog` + header/body/actions，而不是一个巨型 props；
- loading/error/disabled 是显式状态，不靠调用方猜；
- 所有图标按钮必须有 label；
- 所有输入有 label/描述/错误关联；
- 组件不读全局 store；由页面注入数据；
- 组件不直接读写 localStorage；
- 组件不偷偷改变布局（如加载时高度塌陷）。

## 9.12 组件测试要求

- 单元/Testing Library：状态、键盘、ARIA、禁用、错误；
- Playwright：关键弹窗、保存、删除确认、焦点返回；
- 视觉回归：默认/深浅/紧凑/空态/错误；
- 对比度：正文/边框/焦点；
- IME：中文组合输入不误触；
- 移动端：触控目标、换行、滚动。

## 9.13 反模式

- 每个页面一套按钮样式；
- 组件接受 `color`/`padding` 任意 props；
- 只用颜色表达状态；
- 图标按钮无 label；
- Dialog 里再套 Dialog；
- 用 Toast 做确认；
- 用 Card 包所有内容；
- 用 `div` 模拟 button/checkbox；
- loading 时布局塌陷；
- 错误只显示“失败”，不给下一步。
