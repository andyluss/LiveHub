# ADR-0011：函数式规约层 L1F，以可执行契约替代手写说明

- **状态**：Accepted
- **日期**：2026-12-12
- **决策者**：项目发起人
- **相关**：[ADR-0010](0010-rules-governance.md) · [L1F 规则](../../rules/L1F-functional/R-FP-001-pure-function-specs.md) · [spec registry](../../rules/L1F-functional/specs.yaml)

## 背景

LiveHub 的函数式核心集中在：

- `lh_domain::decide`：`(state, command, context) -> events`；
- `lh_domain::evolve`：`event -> state`；
- `lh_domain::replay`：事件流折叠；
- `lh_blocks` 的校验、Markdown 渲染和解析。

项目发起人提出：能否增加一层规则，形式化描述函数式代码逻辑，理论上与函数式代码一一对应。

此前的方案回答建议：

- 新增 L1F，放在 L1 与 L2 之间；
- 不做逐行注释，而做公共纯函数边界的前置/后置/不变量/错误集合；
- 先用文档 + property/model tests，不直接上 Lean/Coq；
- spec 必须有测试映射，否则会退化成手写说明。

该回答已被采纳。

## 决策

### 1. 新增 L1F 函数式规约层

优先级位于 L1 架构之后、L2 工程之前：

```text
L1 架构 → L1F 函数式规约 → L2 工程
```

### 2. 一一对应的粒度

以**公共纯函数边界**为单位，而不是每一行代码或每个私有 helper：

- `decide`
- `evolve`
- `replay`
- `BlockDocument::validate`
- `BlockDocument::render_markdown`
- `parse_markdown`

每个 spec 包含：签名、前置条件、后置条件、不变量、错误集合、测试映射。

### 3. R-FP-001

`R-FP-001` 要求：

- 公共纯函数必须在 `specs.yaml` 登记；
- 每个 spec 映射至少一个可执行测试；
- 测试名包含 FS ID；
- 签名/行为/错误变化同步更新 spec；
- 私有 helper 通过公共入口覆盖，不单独逐行描述。

### 4. 执行方式

- spec 文档在 `rules/L1F-functional/`；
- 可执行测试在 `crates/lh-domain/tests/fp_specs.rs` 与 `crates/lh-blocks/tests/fp_specs.rs`；
- 使用 proptest 做部分性质测试；
- `scripts/check-fp-specs.mjs` 校验 symbol/source/docs/tests 映射；
- `pnpm rules:check` 包含该检查；
- `cargo test --workspace` 执行契约测试。

### 5. 不采用的方案

- **手写逐行说明**：会与代码漂移，不采用；
- **Lean/Coq 全量证明**：成本和维护风险过高，暂不采用；
- **TLA+/Alloy 全量模型**：可作为后续专项，不作为第一版门槛；
- **Kani 全量有界验证**：可作为可选增强，不进入初始 CI。

## 后果

**正面**

- `decide`/`evolve`/`replay` 的边界和错误集合被显式记录；
- spec 与测试有机器可查的映射；
- 后续重构时可用 spec 判断行为是否变化；
- 规则层不再只是架构口号，而是可执行契约。

**负面**

- spec 和测试需要同步维护；
- property tests 增加编译/测试时间；
- spec 只覆盖公共纯函数，私有 helper 的行为仍需通过入口测试；
- 文档化不等于定理证明，不能宣称“绝对正确”。

## 复审条件

- 公共纯函数增加，但 spec 覆盖率长期不足；
- spec 与测试映射经常失效；
- 需要证明更强性质（如完整状态机安全性）时，评估 TLA+/Kani/Lean；
- 维护成本超过收益时，缩减 spec 范围或调整粒度。

## 当前落地

- 规则集版本 `0.6.0`；
- 27 条规则 + 6 条 FS spec；
- 4 个 CI 硬门（质量门禁、registry、全仓库链接、函数式规约）；
- Rust 测试 70 + 新增 10 条 spec 测试 = 80。
