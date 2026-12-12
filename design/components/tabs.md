# Tabs / Segmented Control

> 状态：Accepted（2026-12-12）  
> 实现：`apps/web` 的 view-tabs / layout-switch（后续收敛为共享组件）  
> 关联：[颜色](../foundations/color.md) · [搜索模式](../patterns/search.md)

## 用途

在同一上下文内切换视图/范围，不离开当前页面。

- Tabs：内容区域切换（活跃/归档/回收站）；
- Segmented control：轻量模式切换（列表/表格/看板、密度）。

## 规格

- 标签文字短、名词化；
- 当前项有明确选中态：背景/字重/下划线，不能只靠颜色；
- 计数与标签一起显示时，数字使用等宽/表格数字；
- 不换行成多行；移动端可横向滚动，但保留可见边缘提示。

## 状态

- default / hover / active / focus-visible / disabled；
- 切换时保留滚动位置或明确回到顶部；
- 选中项使用 `--lh-color-accent` 语义，不使用任意蓝色。

## 无障碍

- 使用 `role="tablist"` / `role="tab"` / `aria-selected`，或等价的按钮组语义；
- 左右方向键切换，Home/End 到首尾；
- 焦点与选中态分离，键盘焦点始终可见。

## 反例

```text
✗ 选中只靠颜色
✗ 标签太多导致换行/溢出
✗ 切换后丢失当前筛选
```
