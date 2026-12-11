---
id: R-ENG-003
title: 说明性文档优先中文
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

# R-ENG-003：说明性文档优先中文

## 规则

- 根目录、`docs/`、`rules/`、ADR、README、验收记录、发布说明优先中文；
- API 方法、字段、类型、命令、代码标识符、标准/协议名保留英文；
- 新增文档先写中文；需要英文原文时附中文解释；
- 不复制 ADR/规则正文，引用链接；
- `CHANGELOG` 的更新要求由 R-ENG-007 负责。

## 验证方式

评审文档语言与引用方式；发布清单。

## 例外

外部规范原文、上游错误信息、代码标识符可以保留英文。
