---
id: R-CONST-001
title: 默认只监听 loopback
status: accepted
layer: L0
strength: MUST
enforcement: review
scope:
  - crates/lh-server
  - crates/lh-api
  - docs
owner: constitution
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../docs/adr/0007-local-session-auth.md
---

# R-CONST-001：默认只监听 loopback

## 规则

daemon 默认必须只监听 `127.0.0.1` / `localhost`。允许非 loopback 监听必须同时满足：

- 显式环境变量或配置；
- 文档明确说明风险；
- 有认证/授权方案；
- 经过安全评审。

## 为什么

LiveHub 是本地优先的个人/小团队工具，默认暴露会直接放大 token、数据和 CSRF 风险。

## 验证方式

- 评审 `LIVEHUB_ADDR` 默认值与启动日志；
- 新增非 loopback 路径必须有 ADR/安全说明；
- 文档检查。

## 例外

L0 规则原则上不适用 waiver；确有需要时按 [waiver](../templates/waiver.md) 并由发起人批准。
