---
id: R-PROD-004
title: 搜索语义必须稳定
status: accepted
layer: L3
strength: MUST
enforcement: review
scope:
  - crates/lh-app
  - crates/lh-index-tantivy
  - apps/web
owner: product
since: 2026-12-11
review_by: 2027-03-11
---

# R-PROD-004：搜索语义必须稳定

## 规则

搜索行为变更（分词、语法、排序、分页、高亮、collection_id 解析）必须：

- 保持旧查询可解释；
- 有分页/游标测试；
- 不静默改变结果顺序；
- 文档记录新语法。

## 验证方式

搜索测试、Playwright 搜索、文档。
