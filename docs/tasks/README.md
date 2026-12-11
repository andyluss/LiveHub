# 任务文档

本目录按阶段保存任务拆解、验收记录与已知限制。架构决策仍在 [`docs/adr/`](../adr/README.md)，总体方案在 [`docs/00-LiveHub-总体方案.md`](../00-LiveHub-总体方案.md)。

| 阶段 | 文档 | 状态 |
|---|---|---|
| P0 | [P0：最小端到端骨架](01-P0-任务拆解.md) | 已完成（历史） |
| P1 | [P1：本地认证 + 条目生命周期](02-P1-任务拆解.md) | 已完成（历史） |
| P1.1 | [P1.1：审计链校验](03-P1.1-audit-verify.md) | 已完成 |
| P1.2 | [P1.2：Tantivy 中文检索](04-P1.2-tantivy-search.md) | 已完成 |
| P1.3 | [P1.3：搜索高亮与分页](05-P1.3-search-highlight-pagination.md) | 已完成 |
| P1.4 | [P1.4：短语查询与游标分页](06-P1.4-cursor-phrase.md) | 已完成 |
| P1.5 | [P1.5：keyset 搜索与稳定排序](07-P1.5-keyset-search.md) | 已完成 |
| P1.6 | [P1.6：搜索查询语法](08-P1.6-query-syntax.md) | 已完成 |
| P1.7 | [P1.7：审计 checkpoint 与外部锚定](09-P1.7-audit-checkpoint.md) | 已完成 |
| P1.8 | [P1.8：标签、集合与关系（基础版）](10-P1.8-tags-collections-relations.md) | 已完成 |
| P1.9 | [P1.9：集合实体与反链表](11-P1.9-collections-backlinks.md) | 已完成 |
| P1.10 | [P1.10：tag:/collection: 搜索](12-P1.10-tag-collection-search.md) | 已完成 |
| P1.11 | [P1.11：Tauri 桌面壳](13-P1.11-tauri-shell.md) | 基础版完成 |
| P1.12 | [P1.12：块编辑器基础版](14-P1.12-block-editor.md) | 基础版完成 |
| P1.13 | [P1.13：集合 ID 与 CRUD（过渡版）](15-P1.13-collection-id-crud.md) | 已完成 |
| P1.14 | [P1.14：结构化 block schema](16-P1.14-block-schema.md) | schema 完成 |
| P1.15 | [P1.15：Tauri sidecar 与托盘](17-P1.15-tauri-sidecar-tray.md) | 基础版完成 |
| P1.16 | [P1.16：富内容块与协同编辑 spike](18-P1.16-rich-blocks-collab-spike.md) | spike 完成 |
| P1.17 | [P1.17：结构化 block 持久化接入](19-P1.17-block-persistence.md) | 已完成 |
| P1.18 | [P1.18：附件资产存储](20-P1.18-asset-storage.md) | 已完成 |
| P1.19 | [P1.19：CRDT/OT 选型 spike](21-P1.19-collaboration-spike.md) | spike 完成 |
| P1.20 | [P1.20：发布流水线与签名/公证/自动更新占位](22-P1.20-release-pipeline.md) | 脚手架 |
| 盘点 | [P1 盘点：已完成、部分完成与剩余项](23-P1-inventory.md) | 2026-12-09 |
| P1.21 | [P1.21：保存视图、排序与筛选](24-P1.21-saved-views.md) | 已完成 |
| P1.22 | [P1.22：命令面板、检查器与撤销](25-P1.22-command-palette-inspector-undo.md) | 已完成 |
| P1.23 | [P1.23：备份轮转、恢复与诊断](26-P1.23-backup-recovery-diagnostics.md) | 已完成 |
| P1.24 | [P1.24：100k 基准与 10k Markdown 导入](27-P1.24-benchmark-import.md) | 已完成 |
| P1.25 | [P1.25：安装包 sidecar、签名/公证与 updater](28-P1.25-installer-signing-updater.md) | sidecar/签名脚手架；updater 未接线 |
| P1.26 | [P1.26：表格视图、资产 GC、定时备份](29-P1.26-easy-closeout.md) | 已完成 |
| P1.27 | [P1.27：任意版本恢复与前端测试](30-P1.27-restore-version-frontend-tests.md) | 已完成 |
| P1.28 | [P1.28：非空 vault 覆盖恢复](31-P1.28-nonempty-restore.md) | 已完成 |
| P1.29 | [P1.29：备份合并恢复](32-P1.29-merge-restore.md) | 已完成 |
| P1.30 | [P1.30：资产随快照导出/恢复](33-P1.30-assets-in-snapshot.md) | 已完成 |
| P1.31 | [P1.31：恢复 manifest/预览](34-P1.31-restore-manifest.md) | 已完成 |
| P1.32 | [P1.32：看板视图与 React 组件测试](35-P1.32-board-view-component-tests.md) | 已完成 |
| P1.33 | [P1.33：资产 bundle 导出](36-P1.33-asset-bundle.md) | 已完成 |
| P1.34 | [P1.34：合并冲突策略](37-P1.34-merge-conflicts.md) | 已完成 |
| P1.35 | [P1.35：内容级 diff 与 plan token](38-P1.35-content-diff-plan-token.md) | 已完成 |
| P1.36 | [P1.36：资产包导入与 gzip](39-P1.36-bundle-import-gzip.md) | 已完成 |
| P1.37 | [P1.37：看板拖拽与 group_by](40-P1.37-board-drag-groupby.md) | 已完成 |
| P1.38 | [P1.38：事件级同步/冲突检查](41-P1.38-event-sync-plan.md) | spike 完成 |
| P1.39 | [P1.39：行级 diff 与删除预览](42-P1.39-line-diff-removed-preview.md) | 已完成 |
| P1.40 | [P1.40：看板列配置与拖拽测试](43-P1.40-board-columns-drag-test.md) | 已完成 |
| P1.41 | [P1.41：流式资产 bundle](44-P1.41-streaming-bundle.md) | chunked |
| P1.42 | [P1.42：新 stream 事件级同步](45-P1.42-sync-apply.md) | 已完成（新 stream） |
| P1.43 | [P1.43：已有 stream 前缀合并](46-P1.43-existing-stream-merge.md) | 已完成（prefix） |
| P1.44 | [P1.44：Block diff 与删除详情](47-P1.44-block-diff-removed-details.md) | 已完成 |
| P1.45 | [P1.45：age 加密资产包](48-P1.45-encrypted-bundle.md) | 已完成 |
| P1.46 | [P1.46：磁盘级资产 bundle](49-P1.46-disk-bundle.md) | 已完成 |
| P1.47 | [P1.47：Playwright 拖拽 E2E](50-P1.47-playwright-drag.md) | 已完成 |
| P1.48 | [P1.48：发散 stream 冲突策略](51-P1.48-sync-conflict-policy.md) | 已完成（fields） |
| P1.49 | [P1.49：会话密钥轮换](52-P1.49-session-key-rotation.md) | 已完成 |
| P1.50 | [P1.50：真实 daemon Playwright E2E](53-P1.50-real-daemon-e2e.md) | 已完成 |
| P1.51 | [P1.51：多端同步现状](54-P1.51-multi-device-sync-status.md) | 非 CRDT |
| P1.52 | [P1.52：设备 ID 与 sync.status](55-P1.52-device-id-sync-status.md) | 已完成 |
| P1.53 | [P1.53：远程 sync snapshot 与 LWW](56-P1.53-remote-sync-lww.md) | 已完成 |
| P1.54 | [P1.54：同步游标 pack 与 G-Set](57-P1.54-sync-pack-gset.md) | 已完成（G-Set） |
| P1.55 | [P1.55：字段级 LWW](58-P1.55-field-lww.md) | 已完成 |
| P1.56 | [P1.56：同步状态/同步包 UI](59-P1.56-sync-ui.md) | 已完成（手动） |
| P1.57 | [P1.57：loopback sync.pull](60-P1.57-sync-pull.md) | 已完成（自动同步基础） |
| P1.58 | [P1.58：结构化富块编辑器](61-P1.58-rich-block-editor.md) | 已完成 |
| P1.59 | [P1.59：搜索 facet 与视图布局](62-P1.59-search-facets-views.md) | 已完成 |
| P1.60 | [P1.60：集合 ID/缩略图/附件块/索引重建](63-P1.60-data-model-assets.md) | 已完成 |
| P1.61 | [P1.61：同步 tag/collection 墓碑](64-P1.61-sync-tombstones.md) | 已完成（LWW-element set） |
| P1.62 | [P1.62：事件 HLC](65-P1.62-hlc.md) | 已完成 |
| P1.63 | [P1.63：桌面/自动拉取/RSS](66-P1.63-desktop-sync-connectors.md) | 可本地实现部分完成 |
| P1.64 | [P1.64：异步索引重建](67-P1.64-async-rebuild.md) | 已完成 |
| P1.65 | [P1.65：诊断磁盘指标](68-P1.65-diagnostics-metrics.md) | 已完成 |
| P1.66 | [P1.66：同步 peer 表](69-P1.66-sync-peers.md) | 已完成 |
| P1.67 | [P1.67：同步冲突 stream 列表](70-P1.67-sync-conflict-list.md) | 已完成 |
| P1.68 | [P1.68：peer 推送](71-P1.68-sync-push.md) | 已完成 |
| P1.69 | [P1.69：桌面 CI 编译门](72-P1.69-desktop-ci.md) | 已完成 |
| P1.70 | [P1.70：自动同步退避](73-P1.70-sync-backoff.md) | 已完成 |
| P1.71 | [P1.71：自动推送](74-P1.71-auto-push.md) | 已完成 |
| P1.72 | [P1.72：SSE 实时刷新](75-P1.72-sse-refresh.md) | 已完成 |
| P1.73 | [P1.73：逐字段 ours/theirs](76-P1.73-manual-field-merge.md) | 已完成 |
| P1.74 | [P1.74：后台同步调度](77-P1.74-sync-scheduler.md) | 已完成 |
| P1.75 | [P1.75：集合 ID 过滤](78-P1.75-collection-id-filter.md) | 已完成 |
| P1.76 | [P1.76：collection_id: 搜索](79-P1.76-collection-id-query.md) | 已完成 |
| P1.77 | [P1.77：items.list 返回 collection_ids](80-P1.77-collection-ids-response.md) | 已完成 |
| P1.78 | [P1.78：向量时钟观测](81-P1.78-vector-clock.md) | 已完成 |
| P1.79 | [P1.79：集合 ID 筛选 UI](82-P1.79-collection-id-ui.md) | 已完成 |
| P1.80 | [P1.80：更新签名脚手架](83-P1.80-updater-scaffold.md) | 文档脚手架 |
| P1.81 | [P1.81：Tamagui Phase 0](84-P1.81-tamagui-phase0.md) | 已完成 |
| P1.82 | [P1.82：Tamagui Phase 1a](85-P1.82-tamagui-phase1-web-shell.md) | 已完成 |
| P1.83 | [P1.83：Tamagui Phase 1b](86-P1.83-tamagui-phase1b.md) | 已完成 |
| P1.84 | [P1.84：Tamagui Phase 1c](87-P1.84-tamagui-phase1c.md) | 已完成 |
| P1.85 | [P1.85：Tamagui Phase 1d](88-P1.85-tamagui-phase1d.md) | 已完成 |
| P1.86 | [P1.86：Tamagui Phase 1e](89-P1.86-tamagui-phase1e.md) | 已完成 |
| P1.87 | [P1.87：Tamagui Phase 1f](90-P1.87-tamagui-phase1f.md) | 已完成 |
| P1.88 | [P1.88：Tamagui Phase 1g](91-P1.88-tamagui-phase1g.md) | 已完成 |
| P1.89 | [P1.89：Tamagui Phase 1h](92-P1.89-tamagui-phase1h.md) | 已完成 |
| P1.90 | [P1.90：Tamagui Phase 1i](93-P1.90-tamagui-phase1i.md) | 已完成 |
| P1.91 | [P1.91：主题三态](94-P1.91-theme-tri-state.md) | 已完成 |
| P1.92 | [P1.92：Web 代码分割](95-P1.92-web-code-splitting.md) | 已完成 |
| P1.93 | [P1.93：Workspace/懒加载/Toast](96-P1.93-workspace-lazy-toast.md) | 已完成 |
| P1.94 | [P1.94：三态主题视觉核对](97-P1.94-theme-visual-review.md) | 已完成 |
| P1.95 | [P1.95：主题调色板](98-P1.95-themes-palettes.md) | 已完成 |

## 约定

- 每个阶段一份任务文档，文件名使用 `NN-<阶段>-<主题>.md`。
- 文档包含：范围、非目标、实现/算法、验收记录、已知限制、下一步。
- 已完成阶段保留历史，不覆盖；后续阶段通过“已完成，见 …”链接。
- 新增阶段时同步更新本索引、`README.md` 和总体方案的状态。
