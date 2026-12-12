---
id: FS-DOMAIN-001
kind: spec
symbol: lh_domain::decide
source: crates/lh-domain/src/lib.rs
status: active
owner: domain
since: 2026-12-11
review_by: 2027-03-11
---

# FS-DOMAIN-001：decide 命令决策契约

## 签名

```rust
decide(state: Option<&Item>, command: ItemCommand, ctx: &CommandContext)
    -> Result<Decision, DomainError>
```

## 前置条件

- `Create`：title 非空；body 在限制内；
- `Update`：item 存在、版本匹配、当前 active；
- `Archive`：item 存在、版本匹配、当前 active；
- `Trash`：item 存在、版本匹配、当前不是 trashed；
- `Restore`：item 存在、版本匹配、当前不是 active。

## 后置条件

- 成功只返回一个事件，事件顺序稳定；
- `Create` 返回 `Created`，`version=1`、`lifecycle=Active`；
- `Update` 返回 `Updated`，`version=current.version+1`；
- 状态转换事件返回对应 `Archived`/`Trashed`/`Restored`；
- 输入 title 被 trim；可选字段 `None` 保留旧值；
- 失败不产生事件。

## 不变量

- 不读时钟/IO；时间来自 `ctx.now`；
- 不修改输入 state；
- 不静默吞掉非法状态转换。

## 错误集合

`EmptyTitle`、`TitleTooLong`、`BodyTooLarge`、`NotFound`、`VersionConflict`、`InvalidTransition`、`LabelTooLong`、`TooManyLabels`、`InvalidRelationPredicate`、`InvalidRelationTarget`、`TooManyRelations`、`DuplicateRelation`、`InvalidBlocks`。

## 测试映射

- `fp_spec_domain_001_decide_contracts`
- `fp_spec_domain_001_decide_create_property`
- `fp_spec_domain_blocks_are_rendered`
