# Quiet Instrument（安静仪器）

> 状态：Accepted（2026-12-13）  
> 类型：LiveHub 主设计语言  
> 关联：[语言索引](README.md) · [设计原则](../principles.md) · [DS-0001](../decisions/DS-0001-quiet-instrument.md) · [静态样张](../preview/index.html)

## 1. 一句话

**安静、精确、可信的个人信息系统：让信息退后，让任务向前。**

## 2. 设计命题

LiveHub 不是展示型网站，也不是聊天玩具。它是每天打开、长期使用、存放个人/团队信息的工具。

因此它需要：

- 低噪音，但不冷漠；
- 高信息密度，但不拥挤；
- 有技术可信感，但不炫耀；
- 可定制，但不失去识别度；
- 键盘优先，但不排斥鼠标/触控；
- 本地优先，但不假装云端。

## 3. 阅读地图

| 章节 | 内容 | 文件 |
|---|---|---|
| 身份与命题 | 一句话、命题、视觉签名、气质 | [01-identity.md](quiet-instrument/01-identity.md) |
| 基础 | 颜色、字体、间距/形状/层级、动效 | [02-foundations.md](quiet-instrument/02-foundations.md) |
| 组件语气 | Button、Input、Dialog、Select/Tabs/Toast | [03-components.md](quiet-instrument/03-components.md) |
| 页面骨架与模板 | 页面层级、应用骨架、6 类模板、布局选择、区域 | [04-page-shell.md](quiet-instrument/04-page-shell.md) |
| 信息流/详情/捕获/覆盖层 | 区域细则、覆盖层尺寸与层级 | [05-page-patterns.md](quiet-instrument/05-page-patterns.md) |
| 状态/响应式/验收 | 状态反馈、响应式、导航、开发者清单 | [06-page-states.md](quiet-instrument/06-page-states.md) |
| 内容语气与无障碍 | 文案、无障碍底线 | [07-voice-accessibility.md](quiet-instrument/07-voice-accessibility.md) |
| 平台与实现 | Web/Tauri/Expo、token/组件映射 | [08-platform-implementation.md](quiet-instrument/08-platform-implementation.md) |
| 反模式、融合与评审 | 不该做什么、如何吸收其它语言 | [09-fusion-review.md](quiet-instrument/09-fusion-review.md) |

## 4. 当前结论

- 主气质：安静、精确、可信、克制；
- 主结构：低噪音表面 + 清晰边框 + 一个强调色；
- 主交互：键盘/IME 优先、可恢复、破坏性操作确认；
- 主迁移：渐进替换，不做一次性重写；
- 与其它语言：只吸收局部签名，不混两套交互。

## 5. 实现与验证

| 元素 | 位置 |
|---|---|
| Semantic token | `packages/tokens` |
| Primitives | `packages/ui` |
| 页面 CSS | `apps/web/src/styles.css` 的 `--lh-*` |
| 样张 | [design/preview](../preview/index.html) |
| 视觉回归 | `apps/web/e2e/design-preview.spec.ts` |
| 检查 | `pnpm design:check` |

## 6. 评审入口

- 大尺度页面：[页面骨架与模板](quiet-instrument/04-page-shell.md)
- 页面区域：[信息流/详情/捕获/覆盖层](quiet-instrument/05-page-patterns.md)
- 状态与响应式：[状态/响应式/验收](quiet-instrument/06-page-states.md)
- 语言融合：[反模式、融合与评审](quiet-instrument/09-fusion-review.md)
