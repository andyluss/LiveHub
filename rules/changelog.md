# 规则变更记录

## 0.6.0（2026-12-11）

- 新增 L1F 函数式规约层与 R-FP-001；
- 新增 6 条 FS spec：decide、evolve、replay、BlockDocument 校验/渲染、parse_markdown；
- 新增 domain/blocks spec 测试与 proptest；
- `pnpm rules:check` 增加 `check-fp-specs`。

## 0.5.0（2026-12-11）

- 将 R-ENG-003 扩展为“文档规则总则（文档规则族）”；
- 新增 R-ENG-008 文档结构/更新/引用链；
- R-ENG-006、R-ENG-007、R-ENG-008 标记 `family: R-ENG-003`；
- README 生成器新增规则族分组。

## 0.4.0（2026-12-11）

- 从 R-ENG-003 抽出 CHANGELOG 规则，新增 R-ENG-007（MUST + review）。
- R-ENG-003 更名为“说明性文档优先中文”，文件同步改名；规则 ID 保持稳定。

## 0.3.0（2026-12-11）

- 文档链接检查从 R-ENG-003/R-ENG-005 中抽出，新增 R-ENG-006（MUST + ci）。
- 全仓库 Markdown 链接检查继续由 `scripts/check-rules.mjs` 执行。

## 0.2.0（2026-12-11）

- `registry.schema_version: 1`；
- README 改为 `scripts/generate-rules-readme.mjs` 生成，CI 校验是否最新；
- 文档链接检查扩展到全仓库 Markdown；
- PR 模板加入规则影响评估；
- `pnpm rules:check` 统一本地检查。

## 0.1.0（2026-12-11）

- 建立 `registry.yaml`、L0–L5 分层与规则模板；
- 落地 23 条初始规则：宪章、架构、工程、产品、运营、AI 协作；
- 增加 `scripts/check-rules.mjs`，校验 registry/frontmatter、链接、过期 waiver 与 `MUST+ci` 的 checks；
- 规则优先级、例外与 CI 门禁见 [README](README.md)；
- 补充 [规则体系演进方案](01-规则体系演进方案.md)：版本、ID 迁移、复审、指标、反模式、工具路线。
