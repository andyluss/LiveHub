---
id: R-ENG-006
title: 全仓库 Markdown 文档链接必须可解析
status: accepted
family: R-ENG-003
layer: L2
strength: MUST
enforcement: ci
scope:
  - "**/*.md"
owner: engineering
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../scripts/check-rules.mjs
---

# R-ENG-006：全仓库 Markdown 文档链接必须可解析

## 规则

仓库内所有 Markdown 的相对链接（文档、图片、规则、模板）必须指向真实路径。

检查范围包括：

- 根目录、`docs/`、`rules/`、`.github/` 等 Markdown；
- 规则 frontmatter 的 `related`；
- 链接中的 `#anchor` / query 会先剥离路径再检查目标文件。

外部 URL、纯 anchor、以 `/` 开头的站内路由链接不检查。

## 为什么

文档散落在 README、ADR、任务、规则和模板中；链接失效会让规则体系和贡献指南逐渐不可用。

## 排除

- `node_modules/`、`target/`、`dist/`、`vault/`、`.tmp/`、`.git/`、缓存目录；
- 外部 URL；
- 生成产物中的 Markdown。

## 验证方式

```bash
node scripts/check-rules.mjs
```

CI `rules` job 硬门；当前检查全仓库 Markdown 文件。

## 例外

不适用。文档迁移必须同时修正引用，不得留下长期死链。
