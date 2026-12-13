# 事件溯源与可重建投影

> 对应功能：事件日志、item 投影、重放、撤销、审计  
> 关联：[ADR-0002](../adr/0002-functional-core-event-journal.md) · [总体方案](../00-LiveHub-总体方案.md) · [03 时间与因果](03-time-causality.md)

## 1. 结论

LiveHub 把“发生了什么”与“现在是什么”分开：

- **事件**是不可变事实；
- **状态**是事件流经过 `evolve` 折叠出的当前视图；
- **命令**是用户意图，可能被拒绝；
- **投影**是为了查询/界面而保存的状态，可重建。

核心等式：

```text
state_t = fold(evolve, ∅, [event_1 … event_t])
```

这不是实现细节，而是系统可解释、可恢复、可审计的基础。

## 2. 三个概念

### 2.1 事件是事实

事件描述已经发生的事：

```text
ItemCreated { item }
ItemUpdated { id, title, body, at, version, … }
ItemArchived { id, at, version }
```

事件不表达“希望发生什么”，也不应该被原地修改。错误通过新事件修正，而不是改旧事件。

### 2.2 命令是意图

命令是用户/系统的请求：

```text
Create { title, body }
Update { id, expected_version, title, body }
Archive { id, expected_version }
```

命令可以被拒绝：

- 标题为空；
- 版本冲突；
- 状态不允许；
- 内容超限。

拒绝不产生事件。

### 2.3 状态是投影

`Item` 是事件流的结果，不是事实源。`items` 表是为查询和界面保存的投影；它可以从事件重建。

这带来一个关键性质：

```text
事件流是权威的；投影是可丢弃、可重建的缓存。
```

## 3. 函数式内核

LiveHub 的纯函数核心：

```rust
decide(state, command, context) -> Result<Decision, DomainError>
evolve(state, event) -> Option<Item>
replay(events) -> Option<Item>
```

性质：

1. **无 IO**：不读时钟/文件/网络/数据库；时间与 ID 由 `CommandContext` 提供；
2. **确定性**：同样输入产生同样事件/状态；
3. **全函数**：`evolve` 对任意事件返回 `Option`，不 panic；
4. **失败无副作用**：`decide` 返回 `Err` 时不产生事件；
5. **版本单调**：更新/状态转换事件使 `version` 递增；
6. **重放一致**：`replay` 等价于从左到右 `fold(evolve)`。

项目实现见 `crates/lh-domain/src/lib.rs`；契约见 `rules/L1F-functional/`。

## 4. 为什么不是“直接改行”

直接 `UPDATE items` 也能得到当前状态，但会丢失：

- 为什么变成现在这样；
- 谁/何时改的；
- 能否重放/撤销；
- 能否重建索引/投影；
- 能否证明历史未被静默改写。

事件溯源用**存储成本/复杂度**换取**可解释性/可恢复性**。

## 5. 投影与重建

```text
事件日志 (SQLite events)
  ├─ item 投影 (items)
  ├─ 搜索索引 (Tantivy)
  ├─ 审计视图
  └─ 统计/诊断
```

投影规则：

- 同一事务内写事件 + item 投影，避免“事件成功、投影失败”；
- 投影可重建，索引可重建；
- 重建过程中系统应可读或明确标记“重建中”；
- 索引版本/游标失效要显式提示，不静默返回旧结果。

## 6. 事件 schema 演进

事件会长期存在，因此需要：

- **版本化**：事件 payload 带 schema 版本；
- **upcaster**：旧事件在进入 `evolve` 前升级；
- **兼容窗口**：旧客户端/旧快照可读；
- **不修改历史**：升级是读取时转换，不是回写旧事件；
- **测试**：旧 fixture 重放。

反例：

```text
✗ 直接删除旧字段
✗ 直接改旧事件 JSON
✗ 让 evolve 猜测多个不兼容版本
```

## 7. 并发与幂等

事件溯源本身不解决并发；需要：

- 乐观版本：`expected_version`；
- 事件 ID 唯一；
- apply 幂等：重复事件不重复产生副作用；
- 冲突策略显式（见 [03 时间与因果](03-time-causality.md)）；
- 不把“最后写入”当成“正确写入”。

## 8. 边界

当前实现不是：

- 分布式共识；
- 完整事件总线；
- 多写者 CRDT；
- 不可变存储（本机管理员仍可改库）；
- 加密事件日志。

事件溯源提供的是**应用层可解释性**，不是外部不可抵赖性。外部真实性见 [04 审计链](04-audit-chain.md)。

## 9. 不变量

- 事件只追加，不原地改；
- 事件顺序是事实，不排序/去重；
- `decide` 失败不产生事件；
- `evolve` 不读 IO；
- `replay` 与 fold 等价；
- 投影可重建；
- 版本单调；
- 旧事件有 upcast/兼容策略。

## 10. 延伸阅读

- Martin Fowler, *Event Sourcing*
- Greg Young, *CQRS and Event Sourcing*
- Martin Kleppmann, *Designing Data-Intensive Applications*（日志与状态）
- 本项目 ADR-0002、`rules/L1F-functional/FS-DOMAIN-001…003`
