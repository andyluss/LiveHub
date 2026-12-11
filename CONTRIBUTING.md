# 为 LiveHub 做贡献

感谢你帮助构建一个 local-first、可审计的信息中心。

## 开始之前

- 先阅读[规则中心](rules/README.md)，再按任务类型阅读对应层规则。
- 再阅读[总体方案](docs/00-LiveHub-总体方案.md)与 [ADR](docs/adr/README.md)。
- 非小型改动请先开 issue 或写 RFC 草稿；不要在 Pull Request 里突然提交大规模架构变更。
- 安全漏洞不要公开提交，请先看 [SECURITY.md](SECURITY.md)。

## 开发环境

要求：Rust 1.85+、Node.js 20+、pnpm。

```bash
pnpm install
pnpm --filter livehub-web build

cargo test --workspace
cargo run -p lh-server --bin livehubd
```

提交 PR 前建议运行：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm -r --if-present typecheck
pnpm --filter livehub-web test
pnpm --filter livehub-web build
pnpm --filter livehub-web test:e2e
node scripts/check-rules.mjs
```

## 提交约定

使用 [Conventional Commits](https://www.conventionalcommits.org/)：

```text
<type>(<scope>): <summary>

<body>

<footer>
```

常用类型：`feat`、`fix`、`docs`、`refactor`、`test`、`perf`、`build`、`ci`、`chore`。
常用 scope：`domain`、`ports`、`app`、`store`、`search`、`api`、`server`、`web`、`docs`、`ci`。

示例（提交信息保留英文是合适的）：

```text
feat(api): add local session authentication
fix(store): keep item projection atomic with event append
docs(adr): record SQLite and search storage decision
```

规则：

- 一个提交只做一件逻辑上的事。
- summary 使用祈使语气、小写开头、不加句号。
- 在 footer 引用 issue（如 `Closes #12`）。
- 每个提交都用 `git commit -s` 签名（DCO）。签名即表示你同意
  [Developer Certificate of Origin 1.1](https://developercertificate.org/)。

## Pull Request

- 保持 PR 聚焦；重构与行为变更分开。
- 说明问题、方案与验证方式。
- 行为变更补测试：领域变更需要纯函数测试，存储变更需要临时 vault 测试。
- 行为或契约变化时同步更新文档、ADR 和 `CHANGELOG.md`。
- 不要提交密钥、本地 vault、构建产物或生成的 `dist/`。

## 架构规则

- `lh-domain` 必须保持纯函数：不读时钟、不访问文件/网络/数据库、不启动异步任务。
- 依赖方向：`server → api → app → ports → domain`。
- 适配器实现端口，不把数据库类型泄漏到应用层。
- 新架构决策写入 `docs/adr/`，不要改写已有 ADR 的历史。
- 公共 API、事件 schema、快照版本变更必须附版本与迁移说明。

## 代码风格

- Rust：`cargo fmt`、`clippy -D warnings`；库用 `thiserror`，二进制用 `anyhow`。
- TypeScript：严格模式；边界不用 `any`；优先使用生成/共享的 DTO，避免重复定义。
- 优先小而纯的函数与显式数据，避免隐藏的全局状态。
- 注释解释**为什么**，而不是重复代码已经说清楚的**是什么**。

## 许可证

核心贡献按 MPL-2.0 接受；SDK/示例计划采用 Apache-2.0。
提交贡献即表示你同意按适用的项目许可证授权，并确认你有权提交该内容。
