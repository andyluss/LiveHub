# Architecture Decision Records

| ID | 决策 | 状态 |
|---|---|---|
| [0001](0001-modular-monolith-local-daemon.md) | 模块化单体 + 本地 daemon | Accepted |
| [0002](0002-functional-core-event-journal.md) | 函数式内核 + 事件日志 + 投影 | Accepted |
| [0003](0003-sqlite-blob-search.md) | SQLite + 内容寻址 Blob + Tantivy | Accepted |
| [0004](0004-wasm-extensions-capabilities.md) | WASM 扩展 + 受信 sidecar + 能力安全 | Accepted |
| [0005](0005-ui-as-data-web-first.md) | UI as Data，Web 优先，Tauri 先行 | Accepted |
| [0006](0006-license-mpl-apache-sdk.md) | 核心 MPL-2.0 + SDK Apache-2.0 | Accepted（待法律审阅） |
| [0007](0007-local-session-auth.md) | 本地 session 认证与 CSRF 防护 | Accepted |
| [0008](0008-collaboration-model.md) | 协同编辑模型暂不引入 CRDT | Proposed |
| [0009](0009-react-native-tamagui-dual-ui.md) | Web/Tauri + React Native/Expo，Tamagui 3 共享组件 | Accepted |
| [0010](0010-rules-governance.md) | 规则中心：分层、registry 与 CI 门禁 | Accepted |
| [0011](0011-functional-spec-layer.md) | L1F 函数式规约层 | Accepted |
| [0012](0012-rich-media-input-display.md) | 图片/附件的输入与展示 | Accepted |
| [0013](0013-declarative-plugins-first.md) | 先声明式插件，后补 WASM 宿主 | Accepted |

## 约定

- 一个决策一个文件，文件名 `NNNN-kebab-title.md`。
- 必须包含：背景、决策、后果、替代方案、复审条件。
- 修改已接受决策时，新增 ADR 并在旧文件标注 `Superseded by NNNN`。
- P0 期间的临时取舍写进 `docs/tasks/01-P0-任务拆解.md`，不要伪装成长期决策。
