---
id: FS-DOMAIN-003
kind: spec
symbol: lh_domain::replay
source: crates/lh-domain/src/lib.rs
status: active
owner: domain
since: 2026-12-11
review_by: 2027-03-11
---

# FS-DOMAIN-003：replay 折叠契约

## 签名

```rust
replay(events: &[ItemEvent]) -> Option<Item>
```

## 契约

- 空流返回 `None`；
- 等价于从左到右 `fold(None, evolve)`；
- 第一个事件无法应用时，后续事件不能凭空创建状态；
- 事件顺序是事实，不排序、不去重。

## 不变量

- 纯函数；
- 不产生事件；
- 不读时钟/IO。

## 测试映射

- `fp_spec_domain_003_replay_fold_law`
- `fp_spec_domain_003_replay_property`
