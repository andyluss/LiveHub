# 颜色

> 状态：Accepted（2026-12-12）  
> 来源：`packages/tokens/src/index.ts`  
> 关联：[设计原则](../principles.md) · [R-PROD-003](../../rules/L3-product/R-PROD-003-ui-accessibility.md)

## 1. 层级

```text
primitive  colors.light / colors.dark / palettes
semantic   semanticColors / semanticPalettes
component  Button/Dialog/Toast 的局部变量
```

页面和业务组件只使用 **semantic** 名称。不要直接写 `#0369a1` 或 `colors.light.accent`。

## 2. 语义色

| Token | 用途 |
|---|---|
| `canvas` | 应用最底层背景 |
| `surface` | 面板、卡片、主内容表面 |
| `surfaceRaised` | 浮起表面、编辑区、选中行 |
| `surfaceMuted` | 次级区块、表头、禁用背景 |
| `border` / `borderStrong` | 分隔与强调边界 |
| `text` / `textMuted` / `textFaint` | 主/次/辅助文字 |
| `accent` / `accentStrong` / `accentInk` | 主操作、链接、选中 |
| `danger` / `dangerSurface` | 删除、错误、危险状态 |
| `success` | 成功、已连接、已完成 |

## 3. 使用规则

- 一个视图最多一个主强调色；
- 语义状态色不用于装饰；
- 不使用纯黑/纯白作为大面积背景；
- 选中态不能只靠颜色，需配合边框/字重/图标；
- 危险按钮必须有文字，不只靠红色；
- 图表/看板颜色要可区分，并考虑色觉差异。

## 4. 主题

- `auto` / `light` / `dark`；
- 6 套调色板：LiveHub、Nord、Catppuccin、Tokyo Night、Solarized、Rosé Pine；
- 调色板只 remap semantic token，不改变组件结构；
- 后续增加高对比模式时，保持同一语义名。

## 5. 对比度底线

- 正文 ≥ 4.5:1；
- 大文本 ≥ 3:1；
- 焦点环、边框、图标 ≥ 3:1（针对相邻背景）；
- 禁用态可以降低对比，但不能低到不可读。

## 6. 代码

```ts
import { semanticColors } from "@livehub/tokens";

const color = semanticColors.light.text;
```
