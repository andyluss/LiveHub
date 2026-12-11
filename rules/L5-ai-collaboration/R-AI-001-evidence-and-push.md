---
id: R-AI-001
title: AI 不虚构验证、不擅自推送
status: accepted
layer: L5
strength: MUST
enforcement: review
scope:
  - global
owner: ai-collaboration
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../AGENTS.md
---

# R-AI-001：AI 不虚构验证、不擅自推送

## 规则

AI 协作者必须：

- 只报告实际运行过的命令/结果；
- 不虚构测试、CI、截图、提交；
- 不擅自 push、发布、删除数据、改密钥；
- 推送/发布必须得到用户明确指示；
- 无法验证时明确说明边界。

## 验证方式

人工评审、CI 记录、提交历史。
