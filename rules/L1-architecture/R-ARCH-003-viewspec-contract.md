---
id: R-ARCH-003
title: UI as Data 与 ViewSpec 是渲染契约
status: accepted
layer: L1
strength: MUST
enforcement: review
scope:
  - apps/web
  - apps/mobile
  - docs
owner: architecture
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../../docs/adr/0005-ui-as-data-web-first.md
---

# R-ARCH-003：UI as Data 与 ViewSpec 是渲染契约

## 规则

视图、布局、查询、主题、快捷键应通过版本化数据描述；Web 与原生渲染器共同消费 `ViewSpec`/`ViewModel` 契约。

不得把关键视图状态只存在组件内部而无法导出/迁移。

## 验证方式

- 视图保存/加载测试；
- schema 版本检查；
- 新增渲染器评审。
