---
id: R-ENG-002
title: Conventional Commits 与 DCO
status: accepted
layer: L2
strength: MUST
enforcement: review
scope:
  - global
owner: engineering
since: 2026-12-11
review_by: 2027-03-11
---

# R-ENG-002：Conventional Commits 与 DCO

## 规则

- 提交格式：`type(scope): 中文摘要`；
- type/scope/API 名称保留英文；
- 一个提交只做一件逻辑上的事；
- 每个提交使用 `git commit -s`；
- 不改写已推送历史。

## 验证方式

评审 git log / PR；DCO 检查（后续可上 CI）。
