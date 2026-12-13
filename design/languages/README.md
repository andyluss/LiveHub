# 设计语言

> 状态：Accepted（2026-12-13）  
> 当前语言：[Quiet Instrument](quiet-instrument.md)  
> 关联：[设计系统方案](../00-设计系统方案.md) · [设计原则](../principles.md) · [DS-0001](../decisions/DS-0001-quiet-instrument.md)

## 1. 这个目录放什么

这里放**设计语言（Design Language）**，不是组件清单，也不是 token 表。

设计语言回答：

- 这个产品看起来/用起来像什么？
- 什么是它的视觉签名？
- 它如何组织信息、节奏和语气？
- 哪些差异是平台适配，哪些是语言漂移？
- 未来如果融合另一种语言，哪些可以混，哪些不能混？

组件规格在 `design/components/`，基础值在 `design/foundations/`，可执行 token 在 `packages/tokens`。

## 2. 语言 vs 系统

```text
设计语言：气质、视觉语法、标志性选择、语气
设计系统：tokens、primitives、patterns、治理、代码
```

- 一种设计语言可以对应一套设计系统；
- 一套设计系统也可以承载多个语言变体（主题/品牌）；
- **语言是决策层，系统是实现层**；
- 融合时先改语言，再改 token 映射，最后才改组件。

## 3. 当前语言

| 语言 | 状态 | 文件 | 关键词 |
|---|---|---|---|
| Quiet Instrument | Accepted | [quiet-instrument.md](quiet-instrument.md) | 安静、精确、可信、键盘优先 |
| Editorial Archive | Reference（未采用） | [editorial-archive.md](editorial-archive.md) | 编辑感、纸张、强排版 |
| Signal Console | Reference（未采用） | [signal-console.md](signal-console.md) | 仪表、数据密集、暗色 |
| Palette-led | Reference（未采用） | [palette-led.md](palette-led.md) | 调色板驱动、结构中性 |
| Lattice | Reference（未采用） | [lattice.md](lattice.md) | 网格空间、可调卡片、秩序与灵活 |

候选语言只在需要时建独立文档；不要为“可能”预建空文件。

## 4. 一种设计语言的最小文档

每个语言文件至少包含：

1. **一句话主张**；
2. **设计命题**：为谁、在什么场景、解决什么；
3. **视觉签名**：别人一眼能认出的 3–5 个特征；
4. **材质/表面**；
5. **颜色与语义**；
6. **字体与排版**；
7. **间距/形状/层级**；
8. **动效**；
9. **密度与平台适配**；
10. **组件语气**；
11. **页面模式**；
12. **内容语气**；
13. **无障碍底线**；
14. **反模式**；
15. **实现映射**；
16. **融合/退出规则**。

## 5. 融合规则（未来用）

当需要把另一种语言引入 LiveHub 时：

### 5.1 先判断融什么

| 层 | 可以融合 | 不建议直接融合 |
|---|---|---|
| 主张/气质 | 可以形成“主语言 + 场景变体” | 两个互相冲突的主张同时做主轴 |
| 视觉签名 | 选 1–2 个标志性元素 | 把所有特征拼在一起 |
| 颜色 | 通过 semantic remap | 直接替换 primitive 色值 |
| 字体 | 可局部用于展示层 | 正文/控件混用多套字体 |
| 形状/阴影 | 可做主题参数 | 同一层级出现两套圆角/阴影逻辑 |
| 动效 | 可调时长/曲线 | 混用弹跳 + 克制两套节奏 |
| 组件/pattern | 不应“融合”，应选择一套 | 同一操作两套交互 |

### 5.2 融合的否决条件

- 破坏可读性/对比度；
- 破坏键盘/IME/焦点；
- 同一页面出现两个主强调色；
- 同一组件在不同页面语义不一致；
- 视觉回归基线大面积变化但没有迁移说明。

### 5.3 融合流程

```text
语言提案
  → 选 1 个页面试点
  → 静态样张 + 视觉回归
  → 语义 token 映射（不改 primitive）
  → 评审语言签名是否冲突
  → 小范围上线
  → 决定“吸收 / 作为变体 / 放弃”
```

### 5.4 语言变体

允许的变体：

- 品牌/调色板；
- 高对比；
- 密度；
- 平台布局；
- 场景化语气（阅读/展示）。

不允许的变体：

- 同一组件两套交互；
- 同一状态两套颜色语义；
- 无障碍底线因品牌降低。

## 6. 语言评审清单

- 是否有清晰的一句话主张？
- 是否有可识别的视觉签名？
- 是否与现有语言冲突？
- 是否能映射到 semantic token，而不是散落颜色？
- 是否保留键盘/IME/焦点/对比度？
- 是否有静态样张和视觉回归？
- 是否说明采用范围（全站/单页/实验）？
- 是否有退出/回滚方案？

## 7. 与代码的关系

| 层 | 位置 |
|---|---|
| 语言文档 | `design/languages/` |
| 原则 | `design/principles.md` |
| foundations | `design/foundations/` |
| components | `design/components/` |
| patterns | `design/patterns/` |
| tokens | `packages/tokens/src/index.ts` |
| 共享组件 | `packages/ui` |
| 页面样式 | `apps/web/src/styles.css` |
| 样张 | `design/preview/` |

语言文档不复制 token 值；它引用 semantic 名称和设计意图。
