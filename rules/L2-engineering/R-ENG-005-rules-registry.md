---
id: R-ENG-005
title: 规则注册表必须通过 CI 校验
status: accepted
layer: L2
strength: MUST
enforcement: ci
scope:
  - rules
  - scripts/check-rules.mjs
owner: engineering
since: 2026-12-11
review_by: 2027-03-11
---

# R-ENG-005：规则注册表必须通过 CI 校验

## 规则

`rules/registry.yaml` 必须与规则文件 frontmatter 一致，且：

- ID 唯一；
- 文件存在；
- layer/strength/enforcement/status 合法；
- `MUST + ci` 有 checks；
- 文档链接由 R-ENG-006 单独检查；
- 过期 waiver 被发现。

## 验证方式

```bash
node scripts/check-rules.mjs
```

CI `rules` job 硬门。
