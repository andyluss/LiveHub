# LiveHub 规则体系中心

> 状态：Accepted（2026-12-11，规则集版本 0.6.0，registry schema 1）  
> 方案：[00-规则体系方案.md](00-规则体系方案.md) · 演进：[01-规则体系演进方案.md](01-规则体系演进方案.md) · 机器清单：[registry.yaml](registry.yaml)

本目录是 LiveHub 的规约中心。开始任务先读本文件，再按任务类型读对应层规则；`AGENTS.md` 只保留高频入口。

## 阅读顺序

1. [L0 宪章](#l0-宪章层)：安全、数据、许可底线；
2. [L1 架构](#l1-架构层)：依赖、schema、ViewSpec；
3. [L2 工程](#l2-工程层)：测试、提交、文档、依赖；
4. [L3 产品](#l3-产品层)：生命周期、同步、UI、搜索；
5. [L4 运营](#l4-运营层)：发布、恢复演练、安全、事故；
6. [L5 AI 协作](#l5-ai-协作层)：证据、推送、提交表。

## 强制与冲突

- 优先级：法律/安全义务 > L0 > Accepted ADR > L1 > L1F > L2–L5 > 任务文档 > 本地风格。
- `MUST + ci` 由 CI 硬门执行；`MUST + review` 由评审清单执行；`SHOULD/MAY` 为提示/建议。
- 例外写入 [waivers/](waivers/)，必须有到期日、负责人和补偿措施。
- 冲突时停下来记录，不用“就近原则”静默覆盖。

## 规则层

| 层 | 目录 | 作用 |
|---|---|---|
| L0 | [L0-constitution](L0-constitution/) | 安全、数据、许可、审计底线 |
| L1 | [L1-architecture](L1-architecture/) | 依赖方向、schema、ViewSpec、数据所有权 |
| L1F | [L1F-functional](L1F-functional/) | 公共纯函数契约、spec 与可执行测试映射 |
| L2 | [L2-engineering](L2-engineering/) | 质量门禁、提交、文档、依赖、规则注册表 |
| L3 | [L3-product](L3-product/) | 生命周期、同步、UI、搜索 |
| L4 | [L4-operations](L4-operations/) | 发布、恢复演练、安全披露、事故 |
| L5 | [L5-ai-collaboration](L5-ai-collaboration/) | AI 证据、推送、提交表 |

## 规则族

规则族用于把同一主题的子规则收在一个稳定入口下；当前文档规则族以 `R-ENG-003` 为入口。

- [`R-ENG-003`](L2-engineering/R-ENG-003-documentation.md) 文档规则总则（文档规则族）
  - [`R-ENG-006`](L2-engineering/R-ENG-006-doc-links.md) 全仓库 Markdown 文档链接必须可解析
  - [`R-ENG-007`](L2-engineering/R-ENG-007-changelog.md) 用户可见变更必须更新 CHANGELOG
  - [`R-ENG-008`](L2-engineering/R-ENG-008-docs-structure.md) 文档结构、更新与引用链

## 规则索引

### L0 宪章层

| ID | 规则 | 强制 | 检查 |
|---|---|---|---|
| [`R-CONST-001`](L0-constitution/R-CONST-001-loopback-only.md) | 默认只监听 loopback | MUST | review |
| [`R-CONST-002`](L0-constitution/R-CONST-002-secrets.md) | 不在日志、提交和文档中泄露密钥 | MUST | review |
| [`R-CONST-003`](L0-constitution/R-CONST-003-backup-before-migration.md) | 数据迁移和恢复前必须可回退 | MUST | review |
| [`R-CONST-004`](L0-constitution/R-CONST-004-audit-caveat.md) | 审计链不能宣称外部真实性 | MUST | review |

### L1 架构层

| ID | 规则 | 强制 | 检查 |
|---|---|---|---|
| [`R-ARCH-001`](L1-architecture/R-ARCH-001-dependency-direction.md) | 依赖方向与 domain 纯函数 | MUST | review |
| [`R-ARCH-002`](L1-architecture/R-ARCH-002-schema-compatibility.md) | schema/API 变更必须说明兼容与迁移 | MUST | review |
| [`R-ARCH-003`](L1-architecture/R-ARCH-003-viewspec-contract.md) | UI as Data 与 ViewSpec 是渲染契约 | MUST | review |
| [`R-ARCH-004`](L1-architecture/R-ARCH-004-data-ownership.md) | 持久化数据必须可导出、可恢复 | MUST | review |

### L1F 函数式规约层

| ID | 规则 | 强制 | 检查 |
|---|---|---|---|
| [`R-FP-001`](L1F-functional/R-FP-001-pure-function-specs.md) | 公共纯函数必须有可执行规约 | MUST | ci |

### L2 工程层

| ID | 规则 | 强制 | 检查 |
|---|---|---|---|
| [`R-ENG-001`](L2-engineering/R-ENG-001-quality-gates.md) | 提交前质量门禁 | MUST | ci |
| [`R-ENG-002`](L2-engineering/R-ENG-002-commits-dco.md) | Conventional Commits 与 DCO | MUST | review |
| [`R-ENG-003`](L2-engineering/R-ENG-003-documentation.md) | 文档规则总则（文档规则族） | MUST | review |
| [`R-ENG-004`](L2-engineering/R-ENG-004-dependencies-license.md) | 依赖引入与许可证 | MUST | review |
| [`R-ENG-005`](L2-engineering/R-ENG-005-rules-registry.md) | 规则注册表必须通过 CI 校验 | MUST | ci |
| [`R-ENG-006`](L2-engineering/R-ENG-006-doc-links.md) | 全仓库 Markdown 文档链接必须可解析 | MUST | ci |
| [`R-ENG-007`](L2-engineering/R-ENG-007-changelog.md) | 用户可见变更必须更新 CHANGELOG | MUST | review |
| [`R-ENG-008`](L2-engineering/R-ENG-008-docs-structure.md) | 文档结构、更新与引用链 | MUST | review |

### L3 产品层

| ID | 规则 | 强制 | 检查 |
|---|---|---|---|
| [`R-PROD-001`](L3-product/R-PROD-001-lifecycle.md) | 条目生命周期必须走显式状态机 | MUST | review |
| [`R-PROD-002`](L3-product/R-PROD-002-sync-conflict.md) | 同步冲突必须显式声明策略 | MUST | review |
| [`R-PROD-003`](L3-product/R-PROD-003-ui-accessibility.md) | UI 主题与可访问性 | MUST | review |
| [`R-PROD-004`](L3-product/R-PROD-004-search-semantics.md) | 搜索语义必须稳定 | MUST | review |

### L4 运营层

| ID | 规则 | 强制 | 检查 |
|---|---|---|---|
| [`R-OPS-001`](L4-operations/R-OPS-001-release-checklist.md) | 发布必须走清单 | MUST | review |
| [`R-OPS-002`](L4-operations/R-OPS-002-restore-drill.md) | 数据变更前做恢复演练 | MUST | review |
| [`R-OPS-003`](L4-operations/R-OPS-003-security-disclosure.md) | 安全漏洞走私密渠道 | MUST | review |
| [`R-OPS-004`](L4-operations/R-OPS-004-incident-review.md) | 事故必须复盘并落规则 | SHOULD | review |

### L5 AI 协作层

| ID | 规则 | 强制 | 检查 |
|---|---|---|---|
| [`R-AI-001`](L5-ai-collaboration/R-AI-001-evidence-and-push.md) | AI 不虚构验证、不擅自推送 | MUST | review |
| [`R-AI-002`](L5-ai-collaboration/R-AI-002-rules-and-commit-table.md) | AI 先读规则并保留提交表 | MUST | review |

## 函数式规约

L1F 层的公共纯函数契约；每条 spec 映射到可执行测试，详见 [specs.yaml](L1F-functional/specs.yaml)。

| Spec | 符号 | 状态 |
|---|---|---|
| [`FS-DOMAIN-001`](L1F-functional/FS-DOMAIN-001-decide.md) | `lh_domain::decide` | active |
| [`FS-DOMAIN-002`](L1F-functional/FS-DOMAIN-002-evolve.md) | `lh_domain::evolve` | active |
| [`FS-DOMAIN-003`](L1F-functional/FS-DOMAIN-003-replay.md) | `lh_domain::replay` | active |
| [`FS-BLOCKS-001`](L1F-functional/FS-BLOCKS-001-validate.md) | `lh_blocks::BlockDocument::validate` | active |
| [`FS-BLOCKS-002`](L1F-functional/FS-BLOCKS-002-render.md) | `lh_blocks::BlockDocument::render_markdown` | active |
| [`FS-BLOCKS-003`](L1F-functional/FS-BLOCKS-003-parse.md) | `lh_blocks::parse_markdown` | active |

## 例外与模板

- [例外说明](waivers/README.md)
- [规则模板](templates/rule.md)
- [ADR 模板](templates/adr.md)
- [任务模板](templates/task.md)
- [PR 清单](templates/pr.md)
- [发布清单](templates/release.md)
- [事故模板](templates/incident.md)

## 校验

```bash
node scripts/check-rules.mjs
node scripts/generate-rules-readme.mjs --check
```

CI `rules` job 会执行同一脚本；检查 registry/frontmatter 一致性、全仓库文档链接、过期 waiver、README 是否由生成器产生，以及 `MUST+ci` 的 checks。

## 变更

规则变更走 PR；影响架构的变更同时补 ADR；变更记录见 [changelog.md](changelog.md)。
