# P-007：导入连接器与剪藏

> 状态：Proposed（2026-12-13）  
> 优先级：P1  
> 关联：[理论 06](../theory/06-information-architecture.md) · [理论 08](../theory/08-security-boundary.md)

## 背景与问题

当前导入：

- Markdown 多文件；
- RSS/Atom；
- 快照/资产包/同步包。

缺口：

- 浏览器剪藏；
- Readwise/Instapaper/Notion/Obsidian；
- 去重/来源追踪；
- 定时同步；
- OAuth/token 安全。

## 目标

- 统一“来源 → 条目”的导入模型；
- 幂等/去重；
- 保留来源/作者/URL/时间；
- 凭据安全；
- 可暂停/重试/审计。

## 非目标

- 第一版不做全平台双向同步；
- 不做网页全文抓取农场；
- 不绕过付费墙/授权；
- 不把第三方 HTML 直接注入 UI。

## 方案选项

### A. 浏览器扩展剪藏

选中文本/整页 → 本地 daemon。

优点：体验好；缺点：扩展权限/多浏览器。

### B. Bookmarklet

轻量；缺点：能力弱/易被 CSP 阻止。

### C. 服务端连接器（RSS/Readwise/Notion API）

定时拉取；缺点：token/网络/隐私。

### D. 文件导入

Markdown/HTML/JSON；优点：简单；缺点：非实时。

## 推荐方案

**分阶段 A + C + D**：

- 先做通用 `ImportSource` 模型 + 文件导入；
- 再做浏览器剪藏（最小权限）；
- 再做 RSS/Readwise 等连接器；
- 所有来源有 `source_id`/`external_id` 去重；
- 凭据 Keychain/本地加密；
- 导入产生事件/审计。

## 范围与阶段

### Phase 1：模型

- source schema；
- 去重键；
- 原始 HTML/文本保存策略；
- 导入报告。

### Phase 2：剪藏

- 浏览器扩展/bookmarklet；
- 选中文本/标题/URL；
- 失败重试。

### Phase 3：连接器

- RSS/Readwise；
- OAuth/token；
- 定时/手动；
- 速率限制。

## 数据 / API / 迁移

- `import_sources` 表；
- `source_id`/`external_id`；
- 去重；
- 凭据存储；
- 导入事件；
- 删除/保留。

## 验收标准

- 同一来源重复导入不重复；
- 来源/URL 可追溯；
- 凭据不明文进 DB/日志；
- 失败可重试；
- 删除来源不影响已导入条目（或明确策略）。

## 风险与缓解

| 风险 | 缓解 |
|---|---|
| 重复 | external_id 唯一 |
| 凭据泄露 | Keychain/加密 |
| 版权 | 用户授权/最小保存 |
| HTML 注入 | 清洗/只存结构化 |

## 开放问题

- 是否需要全文存档？
- 剪藏扩展支持哪些浏览器？
- 连接器是否默认关闭？
