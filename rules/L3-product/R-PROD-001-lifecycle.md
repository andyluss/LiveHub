---
id: R-PROD-001
title: 条目生命周期必须走显式状态机
status: accepted
layer: L3
strength: MUST
enforcement: review
scope:
  - crates/lh-domain
  - crates/lh-api
  - apps/web
owner: product
since: 2026-12-11
review_by: 2027-03-11
---

# R-PROD-001：条目生命周期必须走显式状态机

## 规则

条目只能在 active / archived / trashed 之间按允许的操作转换：

- archive/trash/restore；
- 非法转换必须报错，不得静默改状态；
- UI 操作必须显示当前状态。

## 验证方式

domain 测试、API 测试、Playwright 拖拽/E2E。
