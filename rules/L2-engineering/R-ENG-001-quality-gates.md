---
id: R-ENG-001
title: 提交前质量门禁
status: accepted
layer: L2
strength: MUST
enforcement: ci
scope:
  - global
owner: engineering
since: 2026-12-11
review_by: 2027-03-11
---

# R-ENG-001：提交前质量门禁

## 规则

合并前至少通过：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm -r --if-present typecheck
pnpm --filter livehub-web test
pnpm --filter livehub-web build
pnpm --filter livehub-web test:e2e
```

数据/存储变更另需临时 vault 测试；文档变更需检查链接。

## 验证方式

CI `rust`、`web` job；规则 job 检查注册表。
