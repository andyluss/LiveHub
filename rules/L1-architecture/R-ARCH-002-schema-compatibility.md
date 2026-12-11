---
id: R-ARCH-002
title: schema/API 变更必须说明兼容与迁移
status: accepted
layer: L1
strength: MUST
enforcement: review
scope:
  - crates/lh-ports
  - crates/lh-store-sqlite
  - crates/lh-api
  - docs/api.md
owner: architecture
since: 2026-12-11
review_by: 2027-03-11
---

# R-ARCH-002：schema/API 变更必须说明兼容与迁移

## 规则

事件 schema、快照版本、DB 投影、公共 JSON-RPC/HTTP API 的破坏性变更，必须同时提供：

- 兼容性说明；
- 迁移或回滚路径；
- 旧客户端/旧数据的行为；
- 版本号/CHANGELOG。

## 验证方式

- 迁移测试；
- 旧快照/旧事件 fixture；
- API 兼容性评审。
