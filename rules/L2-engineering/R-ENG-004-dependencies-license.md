---
id: R-ENG-004
title: 依赖引入与许可证
status: accepted
layer: L2
strength: MUST
enforcement: review
scope:
  - Cargo.toml
  - pnpm-lock.yaml
  - apps/*
owner: engineering
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../docs/adr/0006-license-mpl-apache-sdk.md
---

# R-ENG-004：依赖引入与许可证

## 规则

新增依赖必须说明：

- 用途与替代方案；
- 许可证兼容性（核心 MPL-2.0 / SDK Apache-2.0 边界）；
- 体积/供应链风险；
- 锁文件更新。

不得引入来源不明的二进制或未锁定版本。

## 验证方式

评审依赖 diff、license 检查、规则/ADR 记录。
