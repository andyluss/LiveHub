---
id: FS-DOMAIN-002
kind: spec
symbol: lh_domain::evolve
source: crates/lh-domain/src/lib.rs
status: active
owner: domain
since: 2026-12-11
review_by: 2027-03-11
---

# FS-DOMAIN-002：evolve 事件应用契约

## 签名

```rust
evolve(state: Option<&Item>, event: &ItemEvent) -> Option<Item>
```

## 契约

- `Created` 忽略旧 state，返回事件中的 item；
- `Updated` 只接受同 ID；`None` 可选字段保留旧值，`Some` 覆盖；
- `Updated` 保留 `created_at` 与 lifecycle；
- `Archived`/`Trashed`/`Restored` 只改 lifecycle/updated_at/version；
- ID 不匹配返回 `None`；
- 对未知旧事件，应先由 upcaster 处理，不在此函数内猜测。

## 不变量

- 全函数：对任意事件都返回 `Option`，不 panic；
- 不读时钟/IO；
- 不修改输入。

## 测试映射

- `fp_spec_domain_002_evolve_contracts`
