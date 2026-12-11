---
id: R-ARCH-001
title: 依赖方向与 domain 纯函数
status: accepted
layer: L1
strength: MUST
enforcement: review
scope:
  - crates/lh-domain
  - crates/lh-ports
  - crates/lh-app
  - crates/lh-api
  - crates/lh-server
owner: architecture
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../docs/adr/0001-modular-monolith-local-daemon.md
---

# R-ARCH-001：依赖方向与 domain 纯函数

## 规则

依赖方向必须是：

```text
server → api → app → ports → domain
```

`lh-domain` 不得：

- 读时钟、文件、网络、数据库；
- 启动异步任务；
- 依赖具体适配器。

## 验证方式

- 评审 `Cargo.toml` 与 imports；
- 架构测试/CI 检查（后续可加）；
- ADR 评审。
