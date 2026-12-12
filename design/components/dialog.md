# Dialog / Confirm / Prompt

> 状态：Accepted（2026-12-12）  
> 实现：`packages/ui` 的 `Modal`、`ConfirmDialog`、`PromptDialog`  
> 关联：[删除确认模式](../patterns/destructive.md)

## 用途

- Dialog：承载一段需要聚焦的任务；
- Confirm：让用户确认有后果的动作；
- Prompt：收集一个短输入（名称、URL、口令）。

## 结构

```text
标题（必须）
说明（可选，但破坏性操作必须有）
主体/输入（可选）
取消 | 确认（右下）
```

## 规则

- 标题说明“做什么”，不是“提示”；
- 破坏性确认必须写出对象和后果；
- 确认按钮使用动词（“移入回收站”），不用“确定”；
- 处理中禁用按钮，保留宽度；
- Escape/遮罩关闭可取消；提交中不允许关闭；
- 关闭后焦点返回触发元素；
- 不用 Dialog 承载长页面；长内容用页面/抽屉。

## 无障碍

- `role="dialog"` + `aria-modal`；
- 标题关联 `aria-labelledby`；
- 焦点陷阱，初始焦点在标题/输入；
- 背景滚动锁定；
- 不用 `window.confirm/prompt`。

## 反例

```text
✗ “确定要执行吗？”
✗ 删除对象放在正文最后一行
✗ 三个以上同权重按钮
✗ 确认后无反馈
```
