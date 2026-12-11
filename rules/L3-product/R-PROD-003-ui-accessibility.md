---
id: R-PROD-003
title: UI 主题与可访问性
status: accepted
layer: L3
strength: MUST
enforcement: review
scope:
  - apps/web
  - apps/mobile
  - packages/ui
owner: product
since: 2026-12-11
review_by: 2027-03-11
---

# R-PROD-003：UI 主题与可访问性

## 规则

- 颜色/间距/圆角使用 token，不散落硬编码；
- 文字与背景必须满足可读对比度；
- 关键操作可用键盘完成；
- 保留 `aria-label`/`role` 与既有语义选择器；
- 中文 IME、Tab/Enter/Escape 不得回归。

## 验证方式

Playwright、截图/对比度检查、人工 IME 验证。
