# P-003：同步协议 v2：因果与设备

> 状态：Proposed（2026-12-13）  
> 优先级：P0  
> 依赖：P-001、HLC、sync pack  
> 关联：[理论 03](../theory/03-time-causality.md) · [ADR-0008](../adr/0008-collaboration-model.md)

## 背景与问题

当前同步具备：

- HLC；
- SyncPack / apply；
- LWW / field LWW / fields / skip / theirs；
- 冲突报告；
- 墓碑。

但：

- `vector_clock` 是每设备事件计数，不是因果向量；
- 没有设备注册/游标协议；
- 冲突策略不是 CRDT；
- 多设备/离线场景缺少可证明的收敛条件；
- 旧客户端/旧 pack 兼容需要明确。

## 目标

- 明确每个 stream 的因果/版本元数据；
- 幂等、可重试、可乱序 apply；
- 冲突策略结果可解释；
- 设备注册/游标/健康可见；
- 旧 pack 可导入或明确拒绝；
- 为未来 CRDT 留接口，但不假装已是 CRDT。

## 非目标

- 第一版不做实时协作；
- 不做全局强一致；
- 不做拜占庭容错；
- 不强制云端 relay。

## 方案选项

### A. HLC + per-stream version vector

每个 stream 维护 `device -> max_counter`；pack 带 causal context；apply 检查缺口。

优点：能判断并发/缺口；缺点：设备多时元数据膨胀。

### B. 仅 HLC + LWW

简单，但无法判断并发，只能“选新”。

### C. 直接上 CRDT

收敛强，但需要重写模型/存储/UI，成本高。

## 推荐方案

**A 的渐进版**：

- stream 级 `version_vector`；
- HLC 作为 tie-break；
- 设备注册表（device_id、last_seen、cursor）；
- pack 带 `base_version` + `events`；
- apply 检测缺口/重复/并发；
- 冲突报告保留 ours/theirs/字段选择；
- 旧 pack 通过 adapter 读取；
- 不宣称 CRDT。

## 范围与阶段

### Phase 1：元数据与设备

- device registry；
- per-stream vector；
- pack schema v2；
- 兼容旧 pack。

### Phase 2：apply 语义

- 幂等；
- 缺口检测；
- 冲突策略；
- 收敛测试。

### Phase 3：UI/诊断

- 设备/游标/健康；
- 冲突可视化；
- 重试/回滚。

## 数据 / API / 迁移

- `sync_status` 增加设备/stream 维度；
- pack v2；
- 旧 pack adapter；
- 数据库索引；
- 冲突报告字段。

## 验收标准

- 重复 apply 不重复写；
- 乱序/缺口明确；
- 两台设备离线编辑后按策略收敛；
- 旧 pack 可导入；
- 冲突不静默丢失；
- 元数据大小可接受。

## 风险与缓解

| 风险 | 缓解 |
|---|---|
| 向量膨胀 | 设备压缩/快照 |
| 兼容性 | adapter/feature flag |
| 冲突复杂 | 明确策略/UI |
| 性能 | 批量/索引 |

## 开放问题

- stream 粒度是 item 还是 workspace？
- 设备多久清理？
- 是否允许“仅拉取”设备？
- 冲突策略是否可 per-view 配置？
