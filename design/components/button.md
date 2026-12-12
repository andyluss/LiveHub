# Button

> 状态：Accepted（2026-12-12）  
> 实现：`packages/ui` + `apps/web/src/styles.css`  
> 关联：[颜色](../foundations/color.md) · [R-PROD-003](../../rules/L3-product/R-PROD-003-ui-accessibility.md)

## 用途

触发一个明确动作。不是导航链接；导航用 `<a>`。

## 变体

| 变体 | 用途 | 规则 |
|---|---|---|
| `primary` | 页面唯一主操作 | 一屏最多一个 |
| `secondary` | 常规操作 | 默认按钮 |
| `ghost` | 工具栏/低权重 | 不用于关键路径 |
| `danger` | 删除/覆盖 | 必须配合确认 |
| `danger-fill` | 确认框最终危险动作 | 只出现在确认层 |

## 尺寸

- 默认 32–36px 高；
- 紧凑模式 28–30px；
- 图标按钮最小 32×32px 点击区；
- 移动端点击区 ≥ 44px。

## 状态

- default / hover / active / focus-visible / disabled / loading；
- loading 时保留原宽度，文案变为“处理中…”；
- disabled 不能只靠降低透明度，需阻止事件。

## 无障碍

- 使用 `<button type="button">`；
- 图标按钮必须有 `aria-label`；
- 焦点环不能被 `outline: none` 移除；
- 不用 `<div>` 模拟按钮。

## 反例

```text
✗ 用蓝色文字当按钮
✗ 一屏三个 primary
✗ 危险操作没有确认
✗ 按钮内只放一个无标签图标
```
