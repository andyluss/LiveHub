---
id: R-OPS-001
title: 发布必须走清单
status: accepted
layer: L4
strength: MUST
enforcement: review
scope:
  - .github/workflows
  - scripts
  - docs/release.md
owner: operations
since: 2026-12-11
review_by: 2027-03-11
related:
  - ../templates/release.md
---

# R-OPS-001：发布必须走清单

## 规则

发布前必须确认：

- SemVer 与 CHANGELOG；
- 质量门禁；
- 备份/恢复（如涉及数据）；
- 安装包/签名/公证（外部条件）；
- updater/回滚路径；
- 发布说明与已知问题。

## 验证方式

发布清单模板 + 人工签核。
