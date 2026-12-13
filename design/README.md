# LiveHub Design

> 状态：Accepted（2026-12-12）  
> 主方案：[00-设计系统方案.md](00-设计系统方案.md)  
> 关联：[UI 组件库选型](../docs/02-UI组件库选型方案.md) · [ADR-0009](../docs/adr/0009-react-native-tamagui-dual-ui.md) · [UI 规则](../rules/L3-product/R-PROD-003-ui-accessibility.md)

`design/` 用于沉淀 LiveHub 的设计决策、基础规范、组件/模式说明和设计评审记录。**不复制代码**：token 的来源仍是 `packages/tokens`，共享组件在 `packages/ui`，页面样式在 `apps/web`。

## 当前内容

- [设计系统方案](00-设计系统方案.md)
- [设计原则](principles.md)
- [设计语言](languages/README.md) · [Quiet Instrument](languages/quiet-instrument.md)
- [Quiet Instrument 决策](decisions/DS-0001-quiet-instrument.md)
- [静态样张](preview/index.html)
- Foundations：[颜色](foundations/color.md) · [字体](foundations/typography.md) · [间距](foundations/spacing.md) · [动效](foundations/motion.md)
- Components：[Button](components/button.md) · [Input](components/input.md) · [Select](components/select.md) · [Dialog](components/dialog.md) · [Toast](components/toast.md) · [Tabs](components/tabs.md)
- Patterns：[快速捕获](patterns/capture.md) · [搜索](patterns/search.md) · [破坏性操作](patterns/destructive.md)

## 当前落地范围

已落地：

- 设计原则与 Quiet Instrument 决策；
- 颜色/字体/间距/动效 foundations；
- Button / Input / Dialog 规格；
- 捕获 / 搜索 / 破坏性操作 patterns；
- `packages/tokens` 的 semantic colors、typography、shadows、motion、zIndex、breakpoints、density；
- 可离线打开的 [静态样张](preview/index.html)。

渐进落地：

- `apps/web` 已加 `--lh-*` 桥接层；后续把历史 CSS 变量逐步反转为以 semantic token 为唯一源；
- 更多 primitives/patterns 规格；
- 视觉回归基线与设计评审门。

## 结构

```text
design/
  README.md
  00-设计系统方案.md
  principles.md
  languages/{README,quiet-instrument}.md
  foundations/{color,typography,spacing,motion}.md
  components/{button,input,dialog}.md
  patterns/{capture,search,destructive}.md
  decisions/
  preview/
```

后续只新增真正有内容的目录，不预建空壳。
