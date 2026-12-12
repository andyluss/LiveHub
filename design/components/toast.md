# Toast

> 状态：Accepted（2026-12-12）  
> 实现：`packages/ui` 的 `ToastHost` / `toast`  
> 关联：[动效](../foundations/motion.md) · [破坏性操作](../patterns/destructive.md)

## 用途

对**已完成、无需用户决策**的操作给短暂反馈，例如“已保存”“已导入 3 条”。

不用于：

- 需要确认的删除/覆盖；
- 需要用户阅读的错误详情；
- 关键数据的唯一说明。

## 规格

- 右下角/底部安全区，最多同时 3 条；
- 自动消失 2.5–4s；错误可停留更久或手动关闭；
- 文案简短，包含结果和数量；
- 不遮挡主操作；移动端避开键盘/底部导航。

## 状态

- success / info / warning / error；
- 进入/退出使用 `normal` 动效；
- `prefers-reduced-motion` 下直接显示/消失。

## 无障碍

- 用 `role="status"`（非错误）或 `role="alert"`（错误）；
- 不抢焦点；
- 重要错误同时写入页面 Banner/错误区域，不能只靠 Toast。

## 反例

```text
✗ “操作成功” 不说做了什么
✗ 用 Toast 问“是否删除？”
✗ 错误只闪 2 秒就消失
```
