# LiveHub 协作规则

## 规则中心

- 开始任务先读 [`rules/README.md`](rules/README.md)，再按任务类型读对应层规则。
- `rules/` 是规约事实源；本文件只保留高频入口与操作摘要，不复制规则正文。
- 优先级：法律/安全义务 > L0 > Accepted ADR > L1 > L1F > L2–L5 > 任务文档 > 本地风格。
- `MUST + ci` 由 CI 硬门执行；`MUST + review` 由评审清单执行；例外必须走 [`rules/waivers/`](rules/waivers/)。
- 规则注册表由 `pnpm rules:check` 校验；CI `rules` job 执行同一脚本。

本文件约束在本仓库工作的 AI 协作者与人类贡献者。除非用户明确要求，默认遵守。

## 文档语言

- 根目录、`docs/`、ADR、README、验收记录、发布说明等说明性文档**优先使用中文**。
- 以下内容保留英文更合适：
  - API 方法、字段、类型、命令、代码标识符；
  - 标准/协议/产品名称，如 JSON-RPC、SQLite、BLAKE3、WASM、Contributor Covenant；
  - 代码块、提交信息、issue/PR 标题中的 Conventional Commits 类型与 scope。
- 新增文档先写中文；只有在英文更准确、更通用或属于外部规范原文时使用英文，并在必要时附中文解释。
- 代码注释可英文；面向用户的说明、错误提示和文档优先中文。

## 每次回复的 Git 提交表

只要本轮对话产生了 Git 提交，回复的**最开头**必须放提交记录表，然后再写其他内容：

| 提交 | 类型/范围 | 说明 |
|---|---|---|
| `abc1234` | `docs` | 一句话说明 |

规则：

- 使用本轮实际产生的提交，不虚构、不省略。
- 多个提交全部列出；没有提交则不写空表。
- 表格放在回复第一行，不要先写“已完成”等前言。
- 说明使用中文；提交类型/scope 保持仓库约定。

## Git 工作流

- 主分支：`main`。
- **默认不推送**：除非用户明确要求“推送/发布”，否则只做本地提交；不要为了跑 CI 自动推送（远端 CI 较慢）。
- 提交信息使用 [Conventional Commits](https://www.conventionalcommits.org/)：
  `type(scope): 中文摘要`。
- 提交信息的摘要与正文使用中文；`type`、`scope`、API 名称、命令、类型名等技术标识保留英文。
  例如：`feat(api): 增加本地 session 认证`。
- 一个提交只做一件逻辑上的事；重构与行为变更分开。
- 每个提交使用 `git commit -s` 签名（DCO）。
- 提交前检查 `git status`，不要提交密钥、本地 vault、`target/`、`dist/`、`node_modules/`。
- 不改写已推送历史；需要修正时追加提交或明确说明。
- 版本遵循 SemVer；用户可见变更同步更新 `CHANGELOG.md`。

## 架构边界

- `lh-domain` 保持纯函数：不读时钟、不访问文件/网络/数据库、不启动异步任务。
- 依赖方向：`server → api → app → ports → domain`；适配器实现端口。
- 新架构决策写入 `docs/adr/`，不直接改写旧 ADR。
- 公共 API、事件 schema、快照版本变更必须说明兼容性与迁移方式。

## 验证要求

提交前至少运行：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm -r --if-present typecheck
pnpm --filter livehub-web test
pnpm --filter livehub-web build
pnpm --filter livehub-web test:e2e
pnpm rules:check
```

行为变更需补测试；存储变更需临时 vault 测试；文档变更需检查本地链接。

## 安全

- 默认只监听 loopback；不要把 daemon 暴露到公网。
- 不记录 token、密钥、用户数据到日志。
- 安全漏洞走私密渠道，不公开 issue。
- 审计链校验只证明本机链自洽，不证明外部真实性；需要外部锚定。
