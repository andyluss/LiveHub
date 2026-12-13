# P-001：事件 schema 版本与 upcaster

> 状态：Proposed（2026-12-13）  
> 优先级：P0  
> 依赖：事件日志、`lh-domain`  
> 关联：[理论 01](../theory/01-event-sourcing.md) · [ADR-0002](../adr/0002-functional-core-event-journal.md)

## 背景与问题

事件会长期存在，但代码会演进：

- 新增字段；
- 字段语义变化；
- 枚举增加/拆分；
- 旧事件来自旧版本客户端；
- 快照/同步包跨版本导入。

当前事件枚举/快照有 schema 版本，但缺少统一的**逐事件版本 + 读取时升级**机制。一旦直接改旧 payload 或让 `evolve` 猜测版本，重放会变得不可靠。

## 目标

- 旧事件可读、可重放；
- 新事件可被旧代码明确拒绝，而不是静默误解；
- upcast 是纯函数、可测试；
- 不修改历史事件；
- 快照/同步包/搜索重建使用同一升级路径。

## 非目标

- 不建立通用 schema registry 服务；
- 不做在线双写；
- 不保证无限向后兼容；
- 不替代数据库迁移。

## 方案选项

### A. 每条事件带 `schema_version`

```json
{
  "event_id": "...",
  "type": "item.updated",
  "schema_version": 2,
  "payload": { ... }
}
```

读取时：

```text
event_v1 → upcast_to_v2 → evolve_v2
```

优点：粒度细、可逐事件升级；缺点：每条事件多字段，upcast 链要维护。

### B. 全局事件版本

所有事件共享一个版本。

优点：简单；缺点：任一事件变更迫使全局升级，粒度太粗。

### C. 只升级快照/导出格式

优点：成本低；缺点：事件重放仍会坏，不能解决核心问题。

## 推荐方案

**A + 纯 upcast 链**：

- `StoredEvent`/`ItemEvent` envelope 增加 `schema_version`；
- `upcast(event) -> event'` 纯函数，可多级；
- 读取路径统一先 upcast；
- 旧事件不 rewrite；
- 新版本事件被旧二进制读取时明确报错；
- fixture 覆盖每个历史版本；
- 快照/同步包复用同一规则。

## 范围与阶段

### Phase 1：格式与读取

- 增加版本字段；
- 读取时 upcast；
- 旧事件 fixture；
- 错误码。

### Phase 2：写入与兼容

- 新事件写当前版本；
- 兼容窗口；
- 快照/同步包版本检查。

### Phase 3：清理

- 旧 upcast 保留策略；
- 文档/迁移；
- 可选批量重写（不推荐默认）。

## 数据 / API / 迁移

- 数据库 `events` 增加 `schema_version`（默认 1）；
- 旧行按 1 处理；
- 不要求重写旧行；
- 导出包含版本；
- 导入时拒绝未知未来版本，除非显式 allow；
- `replay` 使用 upcast 后的事件。

## 验收标准

- 旧事件 fixture 全部可重放；
- upcast 幂等/可组合；
- 未知版本报错清晰；
- 快照/同步包跨版本测试；
- 不改变旧事件 bytes；
- 性能退化可接受。

## 风险与缓解

| 风险 | 缓解 |
|---|---|
| upcast 链复杂 | 每级小步、fixture、pure |
| 双版本逻辑漂移 | 单一入口、测试 |
| 性能 | 缓存/惰性、基准 |
| 旧客户端写新事件 | 版本拒绝/兼容窗口 |

## 开放问题

- 事件版本放 envelope 还是 payload？
- 是否允许“未来版本”只读降级？
- upcast 是否在 store 读路径还是 domain 入口？
- 旧版本保留多久？
