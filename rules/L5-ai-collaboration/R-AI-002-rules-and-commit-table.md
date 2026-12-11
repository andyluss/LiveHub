---
id: R-AI-002
title: AI 先读规则并保留提交表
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

# R-AI-002：AI 先读规则并保留提交表

## 规则

AI 开始任务时先读 `rules/README.md` 与相关层规则；长任务建立目标/任务清单；每轮有提交时，回复开头放实际提交表。

## 验证方式

任务记录、回复格式、提交历史。
