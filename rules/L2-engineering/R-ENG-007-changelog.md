---
id: R-ENG-007
title: 用户可见变更必须更新 CHANGELOG
status: accepted
family: R-ENG-003
layer: L2
strength: MUST
enforcement: review
scope:
  - CHANGELOG.md
  - "**/*"
owner: engineering
since: 2026-12-11
review_by: 2027-03-11
---

# R-ENG-007：用户可见变更必须更新 CHANGELOG

## 规则

用户可感知的变更必须同步更新 `CHANGELOG.md`：

- 新功能、行为变化、兼容性变化；
- 用户可见的 UI/命令/API 变化；
- 安全修复（不泄露细节）；
- 发布相关的重要操作变化。

纯内部重构、测试、注释可以例外。

## 验证方式

PR 评审；发布清单；必要时检查 CHANGELOG diff。

## 例外

不改变外部行为的内部提交不需要更新。
