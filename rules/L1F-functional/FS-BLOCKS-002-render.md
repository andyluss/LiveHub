---
id: FS-BLOCKS-002
kind: spec
symbol: lh_blocks::BlockDocument::render_markdown
source: crates/lh-blocks/src/lib.rs
status: active
owner: blocks
since: 2026-12-11
review_by: 2027-03-11
---

# FS-BLOCKS-002：BlockDocument Markdown 渲染契约

## 签名

```rust
BlockDocument::render_markdown(&self) -> Result<String, BlockError>
```

## 契约

- 先 `validate()`；无效文档返回错误；
- 输出由 block 顺序决定，block 间用空行连接；
- 同一合法文档多次渲染结果相同；
- 渲染不修改文档。

## 测试映射

- `fp_spec_blocks_002_render_contracts`
