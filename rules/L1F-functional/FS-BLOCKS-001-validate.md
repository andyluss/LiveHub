---
id: FS-BLOCKS-001
kind: spec
symbol: lh_blocks::BlockDocument::validate
source: crates/lh-blocks/src/lib.rs
status: active
owner: blocks
since: 2026-12-11
review_by: 2027-03-11
---

# FS-BLOCKS-001：BlockDocument 校验契约

## 签名

```rust
BlockDocument::validate(&self) -> Result<(), BlockError>
```

## 契约

- schema_version 必须匹配；
- block id 非空且全局唯一；
- block 深度、数量、文本长度、marks 数在限制内；
- 子节点只允许出现在 bullet；
- code block 不允许 inline marks；
- 表格/图片/附件/callout 的 data 与 kind 匹配。

## 错误

返回第一个发现的 `BlockError`；错误不修改文档。

## 测试映射

- `fp_spec_blocks_001_validate_contracts`
