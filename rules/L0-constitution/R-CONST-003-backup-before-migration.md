---
id: R-CONST-003
title: 数据迁移和恢复前必须可回退
status: accepted
layer: L0
strength: MUST
enforcement: review
scope:
  - crates/lh-store-sqlite
  - crates/lh-api
  - apps/web
owner: constitution
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../docs/tasks/26-P1.23-backup-recovery-diagnostics.md
---

# R-CONST-003：数据迁移和恢复前必须可回退

## 规则

任何会改变 vault 数据、事件、快照 schema 或投影的变更，必须：

- 在操作前创建备份或 `pre_restore`；
- 说明迁移/回滚路径；
- 在临时 vault 上验证；
- 失败时不留下半迁移状态。

## 验证方式

- 迁移/恢复测试；
- 检查备份文件与回滚步骤；
- R2 风险评审。

## 例外

只读查询、纯 UI 变更不适用。
