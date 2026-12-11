---
id: R-CONST-002
title: 不在日志、提交和文档中泄露密钥
status: accepted
layer: L0
strength: MUST
enforcement: review
scope:
  - crates/*
  - apps/*
  - docs
  - rules
owner: constitution
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../SECURITY.md
---

# R-CONST-002：不在日志、提交和文档中泄露密钥

## 规则

不得提交或记录：

- session token、私钥、证书密码；
- 用户真实数据、vault 内容；
- 未脱敏的认证头、cookie；
- 带 token 的 URL。

测试/示例统一使用明显的占位值。

## 为什么

本地项目同样会推送远端仓库；泄露一次就需要轮换并可能造成不可逆审计风险。

## 验证方式

- 评审 `git diff` 与日志语句；
- 搜索 `Bearer `、`private key`、`session-token` 等模式；
- 发现后按安全流程处理，不公开细节。
