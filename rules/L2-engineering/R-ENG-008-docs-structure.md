---
id: R-ENG-008
title: 文档结构、更新与引用链
status: accepted
family: R-ENG-003
layer: L2
strength: MUST
enforcement: review
scope:
  - README.md
  - docs
  - rules
owner: engineering
since: 2026-12-11
review_by: 2027-03-11
---

# R-ENG-008：文档结构、更新与引用链

## 规则

新增或修改文档时必须：

- 放到正确目录：入口 `README.md`、决策 `docs/adr/`、执行 `docs/tasks/`、规约 `rules/`；
- 从现有索引或父文档可达，不能产生孤儿文档；
- 行为/契约变更同步更新相关任务、API、ADR 或规则引用；
- 不复制同一事实；需要重复时引用单一事实源；
- 废弃文档标注 deprecated 或迁移到新位置。

## 验证方式

- `pnpm rules:check` 的链接检查；
- 文档评审；
- 发布/任务清单。

## 例外

临时草稿可以暂不索引，但合并前必须进入引用链或删除。
