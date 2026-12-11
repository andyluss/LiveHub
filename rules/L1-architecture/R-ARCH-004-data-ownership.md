---
id: R-ARCH-004
title: 持久化数据必须可导出、可恢复
status: accepted
layer: L1
strength: MUST
enforcement: review
scope:
  - crates/*
  - apps/*
owner: architecture
since: 2026-12-11
review_by: 2027-03-11
---

# R-ARCH-004：持久化数据必须可导出、可恢复

## 规则

新增持久化状态时，必须回答：

- 如何导出？
- 如何备份/恢复？
- 是否需要进快照/sync pack？
- 删除/迁移后旧数据如何处理？

只有 UI 缓存且可重建的数据可以例外。

## 验证方式

- 快照/资产包/恢复测试；
- 文档与迁移说明。
