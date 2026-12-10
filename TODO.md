# LiveHub 后续 TODO

> 记录截至 P1.80 收口时仍未完成或只做了部分实现的事项。
> 最近验证：Rust 70 个测试、前端 12 个 Vitest、2 个 Playwright E2E；CI `48553758733` success。
> 本文件只列边界，不代表这些项已经实现。

## P0：外部条件 / 发布

- [ ] **真实 macOS 签名与 notarization**
  - 需要 Apple Developer 证书、Team ID、notary 凭据。
  - 当前 CI 只透传 secret；没有证书时产物未签名。
- [ ] **真实 Windows 代码签名**
  - 需要 Windows 证书与 `WINDOWS_CERTIFICATE*` secret。
- [ ] **Tauri updater 真正接通**
  - 目前只有 `docs/release-updater.md` 与 `apps/desktop/updater.example.json` 脚手架。
  - 还缺：`tauri-plugin-updater` 依赖/初始化、真实公钥、更新端点、`latest.json` 托管、升级/回滚实测。
- [ ] **7 天连续真实使用**
  - 记录每天启动、检索、编辑、同步、退出是否异常。
  - 需要真实数据与真实桌面环境，不能由单元测试替代。

## P1：数据与同步架构

- [ ] **纯集合 ID 投影**
  - 当前 `Item.collections` 仍保存/返回名称；`collection_ids` 只是 API 额外字段。
  - 目标：事件/投影保存 ID，展示层解析名称；迁移旧快照与旧事件。
  - 涉及：`lh-domain::Item`、事件 payload、SQLite 投影、快照/sync pack、UI 类型。
- [ ] **完整 causal context / 向量时钟参与裁决**
  - 当前 `SyncPack/SyncStatus.vector_clock` 只是按设备统计事件数的观测向量。
  - 未实现：per-device 逻辑时钟、因果比较、并发/先后判断、冲突裁决使用向量。
- [ ] **peer 消息级 ack 与并发保护**
  - 当前 push 后只记录对端 `head_seq` 快照（`remote_head`）。
  - 未实现：每条 pack/stream 的确认、重试幂等、并发同步互斥、后台任务状态查询。
- [ ] **pull 冲突的逐字段手工解决**
  - 当前 `field_choices` 只作用于 `sync.apply_pack` 手工导入。
  - 未实现：pull 冲突在 UI 中选择 ours/theirs、展示 base 值、批量选择。
- [ ] **严格集合语义的完整 causal context**
  - 当前 tag/collection 使用事件 id dot 的 observed-remove 风格。
  - 未实现：跨副本完整 causal context、per-stream dot 的持久化与压缩/GC。

## P2：索引、实时与 UI

- [ ] **索引重建断点恢复**
  - 已实现：异步状态、每 256 条进度、取消。
  - 未实现：中断后从 checkpoint 继续；当前取消/失败后需重新全量重建。
- [ ] **SSE 事件级增量**
  - 当前 `/api/events/stream` 每 15s 发一次 `tick`，UI 收到后全量刷新。
  - 未实现：按 mutation 推送、`Last-Event-ID`、断线补发、增量合并。
- [ ] **多集合 ID 筛选**
  - 当前 UI 单选集合 ID；API `collection_id` 也是单值。
  - 未实现：多选 ID / `collection_id IN (...)`。
- [ ] **搜索索引字段 ID 化**
  - 当前 `collection_id:` 在查询前解析成名称；索引字段仍是名称。
  - 未实现：索引直接存 collection ID，展示时反解名称。
- [ ] **进程级指标**
  - 当前诊断有 `vault_bytes` / `index_bytes` / DB / asset 大小。
  - 未实现：RSS/CPU、Windows/Linux 实测指标；`sysinfo` 依赖当前未引入。

## 验证与工程

- [ ] 为 16 个一次性推送的提交补更细的 CI 记录
  - 当前 CI `48553758733` 覆盖最终范围（rust/web/desktop 全成功），但不是逐提交。
- [ ] 补 pull 冲突、后台调度失败、索引断点恢复的集成测试
  - 现有测试覆盖：70 Rust、12 Vitest、2 Playwright、第二实例脚本。
- [ ] 复核 `docs/tasks/23-P1-inventory.md` 与实现是否完全同步
  - 盘点已刷新，但架构性剩余项仍以本文件为准。

## 相关文档

- [P1 盘点](docs/tasks/23-P1-inventory.md)
- [同步调度](docs/tasks/77-P1.74-sync-scheduler.md)
- [逐字段冲突](docs/tasks/76-P1.73-manual-field-merge.md)
- [更新/签名脚手架](docs/release-updater.md)
- [总体方案](docs/00-LiveHub-总体方案.md)
