---
id: R-FP-001
title: 公共纯函数必须有可执行规约
status: accepted
layer: L1F
strength: MUST
enforcement: ci
scope:
  - crates/lh-domain
  - crates/lh-blocks
  - rules/L1F-functional
owner: architecture
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../docs/adr/0011-functional-spec-layer.md
---

# R-FP-001：公共纯函数必须有可执行规约

## 规则

`lh-domain` 与 `lh-blocks` 的公共纯函数必须有 FS spec：

- `rules/L1F-functional/specs.yaml` 登记 `symbol`、`source`、`docs`、`tests`；
- 每个 spec 至少映射一个可执行测试；
- 测试名包含 spec ID；
- 签名、行为、错误集合变化时同步更新 spec；
- 私有 helper 由公共入口的 spec 覆盖，不单独造一份逐行说明。

## 不适用范围

- IO/存储适配器；
- 只转调的 wrapper；
- 纯 UI 组件内部状态。

## 验证方式

```bash
node scripts/check-fp-specs.mjs
cargo test -p lh-domain --test fp_specs
cargo test -p lh-blocks --test fp_specs
```

CI `rules` job 校验 spec 注册表；Rust CI 执行 spec tests。

## 例外

新增公共纯函数但暂未补 spec 时，必须有带到期日的 waiver；不得长期跳过。
