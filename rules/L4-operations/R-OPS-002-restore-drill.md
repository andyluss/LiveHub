---
id: R-OPS-002
title: 数据变更前做恢复演练
status: accepted
layer: L4
strength: MUST
enforcement: review
scope:
  - crates/lh-store-sqlite
  - scripts
owner: operations
since: 2026-12-11
review_by: 2027-03-11
---

# R-OPS-002：数据变更前做恢复演练

## 规则

涉及 DB schema、快照、备份格式的发布，必须至少验证一次：

- 备份创建；
- 恢复到空/非空 vault；
- 失败回滚；
- 恢复后审计链/搜索重建。

## 验证方式

临时 vault 测试、恢复清单。
