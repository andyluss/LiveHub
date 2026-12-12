# Input / Textarea

> 状态：Accepted（2026-12-12）  
> 关联：[字体](../foundations/typography.md) · [间距](../foundations/spacing.md)

## 用途

单行/多行文本输入。搜索使用 `SearchBar`，不是普通 Input。

## 规格

- 高度：舒适 36px / 紧凑 30px；
- 圆角 `sm`；
- 背景 `surfaceRaised` 或 `surfaceMuted`；
- 边框 `border`，focus 用 `accent` + 2px outline；
- placeholder 使用 `textMuted`，不能替代 label。

## 状态

- default / hover / focus / invalid / disabled / read-only；
- 错误信息在输入下方，使用 `danger`；
- 必填/限制说明在 label 附近，不藏在 placeholder。

## 中文 IME

- composition 期间不触发提交/快捷键；
- Enter 提交仅限明确场景；
- 多行输入 Ctrl/Cmd+Enter 提交，Enter 换行。

## 无障碍

- 每个输入有可关联 `<label>` 或 `aria-label`；
- 错误通过 `aria-describedby` 关联；
- 不只靠红色表示错误。
