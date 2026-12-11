---
id: R-ENG-003
title: 文档语言、链接与 CHANGELOG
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

# R-ENG-003：文档语言、链接与 CHANGELOG

## 规则

- 说明性文档优先中文；API/命令/标识符保留英文；
- 新增/修改文档必须检查相对链接；
- 用户可见变更同步 `CHANGELOG.md`；
- 不复制规则/ADR 正文，引用链接。

## 验证方式

链接检查、评审、发布清单。
