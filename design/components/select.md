# Select

> 状态：Accepted（2026-12-12）  
> 实现：`packages/ui` 的 `UiSelect`（Tamagui Select）  
> 关联：[字体](../foundations/typography.md) · [间距](../foundations/spacing.md)

## 用途

从一组有限选项中选择一个值。选项超过 8 个或需要搜索时，使用 Combobox，而不是 Select。

## 规格

- 触发器高度与 Input 一致：舒适 36px / 紧凑 30px；
- 宽度按内容/场景给定，不无限拉伸；
- 当前值完整可读，不用截断来隐藏关键差异；
- 下拉层 `surfaceRaised` + `shadow-overlay`，圆角 `md`；
- 选中项使用 accent 文本/左侧标记，不只靠背景色。

## 状态

- default / open / focus-visible / disabled；
- 空选项显示“无可用选项”，而不是空下拉；
- 长列表可滚动，键盘 ↑/↓/Enter/Escape 可用。

## 无障碍

- 触发器有 `aria-label` 或关联 label；
- 展开状态可被读屏识别；
- 焦点不丢，关闭后回到触发器；
- 不用原生 `<select>` 的默认样式作为最终视觉，但保留其语义或等价 ARIA。

## 反例

```text
✗ 20 个选项塞进 Select
✗ 选项只有颜色差异
✗ 选中后不显示当前值
```
