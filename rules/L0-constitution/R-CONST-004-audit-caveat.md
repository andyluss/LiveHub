---
id: R-CONST-004
title: 审计链不能宣称外部真实性
status: accepted
layer: L0
strength: MUST
enforcement: review
scope:
  - crates/lh-store-sqlite
  - apps/web
  - docs
owner: constitution
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../docs/adr/0002-functional-core-event-journal.md
---

# R-CONST-004：审计链不能宣称外部真实性

## 规则

审计链校验只能声称“本机链自洽”。UI、文档、发布说明不得把它描述为：

- 外部时间戳证明；
- 第三方不可抵赖；
- 已防止本机管理员篡改。

需要外部真实性时必须明确说明依赖外部锚定。

## 验证方式

- 文案/文档评审；
- 安全说明检查。

## 例外

无。
