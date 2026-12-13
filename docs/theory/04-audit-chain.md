# 审计链与可信边界

> 对应功能：事件哈希链、`audit.verify`、checkpoint、审计面板  
> 关联：[01 事件溯源](01-event-sourcing.md) · [08 安全边界](08-security-boundary.md)

## 1. 结论

审计链提供的是**本机防篡改证据**，不是外部不可抵赖性。

它能回答：

- 事件顺序是否自洽？
- 某条事件是否被改写？
- 当前 head 是否与上次锚点一致？

它不能单独回答：

- 这条事件在外部世界是否真实发生？
- 本机管理员是否重写了整条链和 head？
- 时间是否被外部权威证明？

## 2. 哈希链模型

项目链：

```text
hash_i = BLAKE3(prev_hash | event_id | recorded_at | payload)
```

- `prev_hash` 把当前事件绑定到前一条；
- 改一条事件，后续 hash 全部失配；
- head hash 是整条链的摘要；
- verify 重算并报告第一个不一致位置。

性质：

- **顺序完整性**：中间插入/删除会破坏链；
- **内容完整性**：payload 改动会破坏 hash；
- **可定位**：报告 `prev_hash_mismatch` / `hash_mismatch`；
- **不防重放/截断**：只比链本身，不知道“应该有多长”。

## 3. 检查点

`checkpoint` 保存：

```text
head_seq / head_hash / checkpoint_hash
```

用途：

- 把某个时刻的 head 存到 vault 外部；
- 之后对比 head 是否变化；
- 发现“链被整体替换”的情况（如果你信任外部 anchor）。

没有外部 anchor 时，checkpoint 只是在同一信任域内的记录。

## 4. 信任边界

| 威胁 | 链能否发现 |
|---|---|
| 改一条事件 payload | 能（后续 hash 失配） |
| 删除中间事件 | 能（prev_hash 失配） |
| 重写整条链 + head | 不能，除非外部 anchor |
| 本机管理员改 DB | 不能，若同时重算链 |
| 磁盘损坏 | 不一定；可能表现为读取失败 |
| 外部时间真实性 | 不能 |

因此 UI/文档必须写：

> 本机链完整 ≠ 外部真实性；请对比 head hash。

## 5. 为什么不是区块链

区块链通常有：

- 多方共识；
- 经济激励/算力；
- P2P 复制；
- 公开可验证。

LiveHub 的链是：

- 单机 SQLite；
- 单写者；
- 无共识；
- 不作为公开证明。

把本地链说成“区块链”会制造错误信任。

## 6. 可验证性的边界

- hash 算法假设抗碰撞；
- 时间戳来自本机，不是可信时间源；
- 事件 payload 可能不含完整上下文；
- 删除/隐私要求可能与永久审计冲突；
- 审计日志本身也要备份；
- 本机恶意进程可读/改数据库（同 OS 用户威胁）。

## 7. 项目映射

- `crates/lh-domain/src/lib.rs`：事件模型；
- `crates/lh-store-sqlite/src/lib.rs`：append + hash + verify；
- `audit.verify` RPC / `GET /api/audit/verify`；
- `audit.checkpoint`；
- Web 活动/审计弹窗；
- 规则 `R-CONST-004`：不得宣称外部真实性。

## 8. 不变量

- 事件追加时计算 hash；
- hash 覆盖 prev/event/time/payload；
- verify 不修改链；
- 报告 head/hash/位置；
- UI 不把“链完整”写成“数据真实”；
- checkpoint 可导出/复核。

## 9. 未来可选增强

- 外部时间戳/透明日志；
- 设备签名；
- 多副本交叉验证；
- 加密审计；
- 更细的删除/保留策略。

这些都需要新的信任模型，不是“加个 hash”就能得到。

## 10. 延伸阅读

- Merkle, *A Digital Signature Based on a Conventional Encryption Function*
- Schneier, *Applied Cryptography*（哈希/时间戳）
- 本项目 `docs/api.md` 中 audit 方法
