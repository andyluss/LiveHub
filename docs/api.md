# LiveHub API 参考

> 适用版本：P1.25（2026-12-09）
>
> 传输：JSON-RPC 2.0 over HTTP；另有少量 REST 端点。
>
> 默认地址：`http://127.0.0.1:8787`。

---

## 1. 认证

### 1.1 方式

- CLI/脚本：`Authorization: Bearer <vault>/session-token`。
- Web UI：`GET /api/session` 设置 HttpOnly + SameSite=Strict cookie。
- cookie 写操作需要额外 header：

```http
X-LiveHub-Request: 1
```

### 1.2 失败

| 状态 | 含义 |
|---|---|
| `401` | 无 token/cookie |
| `403` | cookie 写操作缺少 CSRF header |

---

## 2. JSON-RPC

请求：

```json
{
  "jsonrpc": "2.0",
  "id": "req-1",
  "method": "items.list",
  "params": { "lifecycle": "active", "limit": 20 }
}
```

响应：

```json
{ "jsonrpc": "2.0", "id": "req-1", "result": [] }
```

错误：

```json
{
  "jsonrpc": "2.0",
  "id": "req-1",
  "error": {
    "code": -32004,
    "message": "item not found: 01J...",
    "data": { "kind": "not_found" }
  }
}
```

---

## 3. 方法

### 3.1 健康

| 方法 | 参数 | 返回 |
|---|---|---|
| `health` | `{}` | `{status, service, version}` |

### 3.2 插件

| 方法 | 参数 | 返回 |
|---|---|---|
| `plugins.list` | `{}` | `{plugins, errors}` |
| `plugins.run` | `{plugin_id, action, params?}` | `{plugin_id, action, result}` |

说明：

- 当前为声明式插件，清单位于 `extensions/<id>/plugin.json`；`LIVEHUB_PLUGINS_DIR` 可覆盖目录。
- `plugins.run` 只执行宿主已实现并已声明的 handler；未知 handler 返回 `-32014`。
- `chrome-bookmarks/scan` 只读扫描本机 Chrome profile 的 `Bookmarks` JSON，返回 profile / 文件夹 / 重复 URL / 协议报告；不写入 vault、不联网。
- `chrome-bookmarks/import` 将扫描结果幂等写入书签暂存库（不创建条目）；可通过 `bookmarks.runs` / `bookmarks.list` 查询。
- 第一阶段不支持 WASM 执行、插件安装/启用/禁用；详见 [ADR-0013](adr/0013-declarative-plugins-first.md)。

### 3.3 条目

| 方法 | 参数 | 返回 |
|---|---|---|
| `items.create` | `{title, body?, blocks?}` | `Item` |
| `items.import_bulk` | `{items: [{title, body}]}` | `{imported}` |
| `items.update` | `{id, title, body?, tags?, collections?, relations?, blocks?, expected_version}` | `Item` |
| `items.archive` | `{id, expected_version}` | `Item` |
| `items.trash` | `{id, expected_version}` | `Item` |
| `items.restore` | `{id, expected_version}` | `Item` |
| `items.get` | `{id}` | `Item` |
| `items.list` | `{lifecycle?, tag?, collection?, collection_id?, sort?, limit?}` | `Item[]` |
| 旧 `items.list` | `{lifecycle?, tag?, collection?, sort?, limit?}` | `Item[]` |
| `items.search` | `{query, lifecycle?, limit?}` | `Item[]` |
| `items.search_page` | `{query, lifecycle?, cursor?, offset?, limit?}` | `SearchPageResult` |
| `items.history` | `{id}` | `ItemVersion[]` |
| `items.undo` | `{id}` | `Item` |

说明：

- `blocks` 存在时以结构化文档为准，并渲染 Markdown 到 `body`。
- `items.list.sort`：`updated` / `created` / `title` / `relevance`。
- `items.search_page` 的 `cursor` 是 v2 keyset cursor；stale 返回 `-32008`。
- `items.import_bulk` 限制 1..=10000 条。
- `items.undo` 恢复到上一版并生成新事件。

### 3.4 事件、统计、审计

| 方法 | 参数 | 返回 |
|---|---|---|
| `events.list` | `{limit?}` | `AuditEvent[]` |
| `data.stats` | `{}` | `{items, events}` |
| `audit.verify` | `{}` | `AuditVerification` |
| `audit.checkpoint` | `{note?}` | `AuditCheckpoint` |
| `audit.checkpoints` | `{limit?}` | `AuditCheckpoint[]` |
| `audit.verify_checkpoint` | `AuditCheckpoint` | `CheckpointVerification` |

### 3.5 书签暂存

| 方法 | 参数 | 返回 |
|---|---|---|
| `bookmarks.runs` | `{limit?}` | `{runs}` |
| `bookmarks.list` | `{source_id?, folder_path?, domain?, status?, duplicate_only?, query?, limit?, offset?}` | `{bookmarks, total}` |
| `bookmarks.facets` | `{}` | `{profiles, folders, domains, statuses, duplicate_groups}` |
| `bookmarks.update` | `{ids, status?, tags?, collections?}` | `{updated}` |
| `bookmarks.promote` | `{ids}` | `{promoted, skipped}` |

说明：

- 导入由插件动作 `chrome-bookmarks/import` 触发，按 `(profile, Chrome GUID)` 幂等更新暂存记录。
- `bookmarks.list` 支持 profile、文件夹前缀、域名、状态、重复 URL 和标题/URL 搜索筛选；默认最多 500 条。
- `bookmarks.update.status` 限定 `new` / `kept` / `ignored`；tags / collections 是提升条目时使用的目标分类。
- `bookmarks.promote` 为每条书签创建普通 Item，写入链接块、目标 tags / collections，并在 `bookmark_entries.item_id` 记录来源映射；单次最多 200 条。
- 条目响应在由书签提升而来时附带 `bookmark_source`（bookmark_id/source_id/url/folder_path/root）。
- 暂存数据进入快照 v6；跨设备同步暂不包括书签库。

### 3.6 集合、关系

| 方法 | 参数 | 返回 |
|---|---|---|
| `collections.create` | `{name}` | `Collection` |
| `collections.list` | `{}` | `Collection[]` |
| `collections.rename` | `{id, name}` | `Collection` |
| `collections.delete` | `{id}` | `{deleted}` |
| `relations.backlinks` | `{item_id}` | `Backlink[]` |

### 3.7 视图

| 方法 | 参数 | 返回 |
|---|---|---|
| `views.list` | `{}` | `SavedView[]` |
| `views.create` | `{name, query?, lifecycle?, tag?, collection?, sort?}` | `SavedView` |
| `views.delete` | `{id}` | `{deleted}` |

### 3.8 资产

| 方法 | 参数 | 返回 |
|---|---|---|
| `assets.upload` | `{name, mime?, data}`（base64） | `Asset` |
| `assets.list` | `{limit?}` | `Asset[]` |

- 单文件上限 10 MB；HTTP body 上限 16 MB。
- 资产按 BLAKE3 内容哈希去重。

### 3.9 备份、诊断

| 方法 | 参数 | 返回 |
|---|---|---|
| `backups.create` | `{keep?}` | `Backup` |
| `backups.list` | `{}` | `Backup[]` |
| `backups.inspect` | `{name}` | `RestoreManifest`（含 changes/plan_token） |
| `sync.plan` | `{name}` | `EventSyncPlan` |
| `sync.apply` | `{name, conflict_policy?: skip\|theirs\|fields\|lww\|field_lww}` |
| `auth.rotate` | `{}` | `{rotated:true}` |
| `sync.status` | `{}` | `{device_id,items,events,head_seq,head_hash}` |
| `sync.pack` | `{since?}` | `{device_id,from_seq,to_seq,items,events}` |
| `sync.apply_pack` | `{pack, conflict_policy?, field_choices?}` | `SyncApplyReport` |
| `sync.peers.list` | `{}` | `SyncPeer[]` |
| `sync.peers.save` | `{id?,name,url,token,since_seq?,enabled?}` | `SyncPeer` |
| `sync.peers.delete` | `{id}` | `{deleted:true}` |
| `sync.push_peer` | `{id}` | `SyncApplyReport` |
| `sync.pull` | `{peer_url,token,since?,conflict_policy?}` | `SyncApplyReport` |
| `sync.apply_snapshot` | `{snapshot, conflict_policy?}` | `SyncApplyReport` | `{applied_streams, applied_events, skipped_streams, conflicted_streams, resolved_conflicts, skipped_events}` |
| `backups.restore` | `{name, replace?, merge?, overwrite_conflicts?, plan_token?}` | `{items, events, added, updated, skipped, replaced, merged, pre_backup}` |
| `diagnostics.get` | `{}` | `Diagnostics` |

- `replace=false`（默认）仅接受空 vault；`replace=true` 会先创建 pre-restore 备份再覆盖当前数据。
- `merge=true` 在非空 vault 中添加缺失条目；`overwrite_conflicts=true` 时同 ID 以快照内容生成新版本。
- 合并是条目级，不导入快照事件历史。
- `plan_token` 不匹配返回 `-32009 stale_manifest`。
- `diagnostics` 返回 items/events/assets/asset_bytes/backups/db_bytes。

### 3.10 导入导出

| 方法 | 参数 | 返回 |
|---|---|---|
| `data.export` | `{}` | `Snapshot` |
| `data.import` | `Snapshot` | `{items, events}` |

- `SNAPSHOT_SCHEMA_VERSION = 6`。
- v5 的 `assets` 内嵌 base64 资产；v6 增加书签暂存（sources/runs/entries）。
- 导入接受 v1–v6；旧快照缺省字段按空值处理。
- 仅允许导入空 vault；非空返回 `409`。

---

## 4. HTTP 端点

| 方法 | 路径 | 说明 |
|---|---|---|
| `GET` | `/health` | 健康检查 |
| `GET` | `/api/session` | 设置 session cookie |
| `POST` | `/rpc` | JSON-RPC |
| `GET` | `/api/export` | 下载快照 |
| `POST` | `/api/import` | 导入快照 |
| `GET` | `/api/events/stream` | SSE tick |
| `GET` | `/api/stats` | 统计 |
| `GET` | `/api/audit/verify` | 校验审计链 |
| `GET` | `/api/audit/checkpoints` | checkpoint 列表 |
| `POST` | `/api/audit/checkpoint` | 创建 checkpoint |
| `POST` | `/api/audit/checkpoint/verify` | 校验 checkpoint |
| `GET` | `/api/assets` | 资产列表 |
| `POST` | `/api/assets` | 上传资产 |
| `GET` | `/api/assets/bundle?gzip=1&stream=1&encrypt=1&disk=1` | 下载资产 tar/gzip/age/disk 包 |
| `POST` | `/api/assets/bundle` | 导入资产 tar/gzip/age 包 |
| `GET` | `/api/assets/{id}` | 下载资产 |
| `GET` | `/api/assets/{id}/thumbnail` | 资产 JPEG 缩略图 |

---

## 5. 错误码

| code | 含义 |
|---|---|
| `-32600` | JSON-RPC 请求错误 |
| `-32601` | 方法不存在 |
| `-32602` | 参数错误 |
| `-32001` | 领域校验失败 |
| `-32002` | 存储错误 |
| `-32003` | 搜索错误 |
| `-32004` | 条目/资源不存在 |
| `-32005` | 版本冲突 |
| `-32006` | 非法生命周期转换 |
| `-32008` | 搜索 cursor 过期 |
| `-32009` | 恢复预览过期 |
| `-32014` | 插件动作/能力错误 |

---

## 6. 示例

```bash
TOKEN=$(tr -d '\n' < vault/session-token)

curl -s http://127.0.0.1:8787/rpc \
  -H 'content-type: application/json' \
  -H "Authorization: Bearer $TOKEN" \
  -d '{
    "jsonrpc":"2.0",
    "id":"1",
    "method":"items.search_page",
    "params":{"query":"tag:rust AND 中文","limit":20}
  }'
```
