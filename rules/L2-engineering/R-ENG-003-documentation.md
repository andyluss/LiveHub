---
id: R-ENG-003
title: 文档规则总则（文档规则族）
status: accepted
layer: L2
strength: MUST
enforcement: review
scope:
  - README.md
  - docs
  - rules
  - CHANGELOG.md
owner: engineering
since: 2026-12-11
review_by: 2027-03-11
---

# R-ENG-003：文档规则总则（文档规则族）

## 规则

本条是**所有文档相关规则的族入口**，不把文档规则散落到多个无关条目。

文档总则：

- 说明性文档优先中文；API/命令/标识符保留英文；
- 文档必须有明确位置和单一事实源，不复制 ADR/规则正文；
- 行为或契约变化必须同步更新相关文档；
- 新增文档必须进入索引或引用链，不能成为孤儿；
- 文档变更必须通过本地链接检查；
- 用户可见变更必须更新 CHANGELOG；
- 未来新增的文档规则应作为本规则族的子规则，而不是另起无关顶层规则。

## 子规则

| ID | 负责内容 |
|---|---|
| [R-ENG-006](R-ENG-006-doc-links.md) | 全仓库 Markdown 链接可解析 |
| [R-ENG-007](R-ENG-007-changelog.md) | 用户可见变更更新 CHANGELOG |
| [R-ENG-008](R-ENG-008-docs-structure.md) | 文档结构、更新与引用链 |

子规则可以独立演进；本总则负责边界和统一入口。

## 验证方式

- 子规则各自的检查；
- 文档评审；
- `pnpm rules:check`；
- 发布清单中的文档项。

## 例外

外部规范原文、上游错误信息、代码标识符可以保留英文；纯内部重构可不更新 CHANGELOG。
