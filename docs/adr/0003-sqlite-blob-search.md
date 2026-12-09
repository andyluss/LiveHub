# ADR-0003：SQLite + 内容寻址 Blob + Tantivy 搜索

- **状态**：Accepted
- **日期**：2026-12-09
- **决策者**：项目发起人
- **相关**：总体方案 v0.2 §8、§9

## 背景

个人/小团队需要安装简单、单文件备份、事务、结构化查询和可重建索引。大附件不能塞进数据库；中文全文检索不能只靠默认分词。

## 决策

- **结构化数据**：SQLite（WAL、单写多读）。事件日志、投影、关系、视图、审计都在 SQLite。
- **大对象**：文件系统内容寻址 Blob；SQLite 存元数据与引用。
- **全文搜索**：P1 使用 Tantivy；P0 先用 `LIKE` 做最小可用搜索，并在配置/文档中标注升级路径。
- **向量检索**：可选，P2 再引入。
- **迁移**：版本化、前向迁移、迁移前快照、失败回滚。
- **备份**：SQLite backup API / `VACUUM INTO`，不直接复制 WAL。

P0 表：

```text
events(global_seq, event_id, stream_id, stream_seq, event_type,
       payload_json, recorded_at, prev_hash, hash)
items(id, title, body, created_at, updated_at, version)
```

## 后果

**正面**

- 单文件 + blobs 目录即可完整备份/迁移。
- SQL 查询、事务、FTS/JSON 扩展生态成熟。
- 搜索索引可以完全重建，不伤害事实数据。
- 不需要外部数据库服务。

**负面**

- SQLite 单写者限制；团队规模大时需 Postgres 适配器。
- 中文检索需要额外分词/索引工作，P0 的 `LIKE` 只是临时方案。
- 大 Blob 的备份/同步需要单独策略。

## 替代方案

1. **Postgres 起步**：团队版更强，但个人安装成本高。
2. **纯文件 + 内存索引**：备份简单，但关系/权限/审计难统一。
3. **DuckDB/Parquet 作为主库**：分析强，OLTP/并发弱。

## 复审条件

- 团队版并发写/容量超出 SQLite 可靠范围。
- Tantivy 中文效果不达标：评估 Meilisearch/Sonic，但保持本地单二进制优先。
