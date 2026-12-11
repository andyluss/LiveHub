---
id: R-PROD-002
title: 同步冲突必须显式声明策略
status: accepted
layer: L3
strength: MUST
enforcement: review
scope:
  - crates/lh-store-sqlite
  - crates/lh-api
  - apps/web
owner: product
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../docs/tasks/64-P1.61-sync-tombstones.md
---

# R-PROD-002：同步冲突必须显式声明策略

## 规则

任何同步写入必须显式选择：

- skip / theirs / fields / lww / field_lww；
- 或逐字段 ours/theirs。

不得静默覆盖用户数据；冲突必须在报告中可见，并保留可恢复路径。

## 验证方式

同步测试、冲突报告 UI、审计事件。
