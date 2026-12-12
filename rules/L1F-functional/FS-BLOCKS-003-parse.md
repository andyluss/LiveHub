---
id: FS-BLOCKS-003
kind: spec
symbol: lh_blocks::parse_markdown
source: crates/lh-blocks/src/lib.rs
status: active
owner: blocks
since: 2026-12-11
review_by: 2027-03-11
---

# FS-BLOCKS-003：parse_markdown 解析契约

## 签名

```rust
parse_markdown(markdown: &str) -> BlockDocument
```

## 契约

- 对齐标题、段落、引用、bullet、代码块等基础 Markdown；
- 不承诺恢复 inline marks 或嵌套列表；
- 对任意字符串不 panic；
- 生成文档应可通过 `validate()`（除非文本/结构超限）；
- 解析是纯函数，不读 IO。

## 测试映射

- `fp_spec_blocks_003_parse_contracts`
- `fp_spec_blocks_003_parse_property`
