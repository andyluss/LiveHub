# P-005：插件与 WASM 能力模型

> 状态：Proposed（2026-12-13）  
> 优先级：P2  
> 依赖：安全边界、API 稳定  
> 关联：[ADR-0004](../adr/0004-wasm-extensions-capabilities.md) · [ADR-0013](../adr/0013-declarative-plugins-first.md) · [理论 08](../theory/08-security-boundary.md)

## 背景与问题

LiveHub 的可组合性需要扩展，但插件会带来：

- 任意代码执行；
- 数据外泄；
- UI 一致性；
- 权限/审计；
- 跨端（Web/Tauri/Expo）。

ADR-0004 提出 WASM + 能力安全，但尚未实现。

## 目标

- 插件只能做被授权的事；
- 插件可审计/可禁用；
- UI 不破坏设计语言；
- 不把任意 React/JS 注入主应用；
- 跨端可解释。

## 非目标

- 第一版不做插件市场；
- 不做任意 Node/native 扩展；
- 不开放无限制文件/网络；
- 不让插件直接改事件日志。

## 方案选项

### A. WASM + capability manifest

插件声明：

```toml
[capabilities]
read_items = true
network = ["https://api.example.com"]
ui = "declarative"
```

宿主提供受限 host functions；UI 只允许声明式 ViewSpec。

### B. JS sandbox（iframe/worker）

开发快，但权限/性能/跨端弱。

### C. 仅声明式扩展（无代码）

JSON/TOML 连接器/模板/主题；最安全，但能力有限。

## 推荐方案

**A 为主，C 为第一版**：

- 先支持声明式连接器/模板/主题；
- 再评估 WASM；
- 插件 manifest + capability；
- 网络/文件/密钥逐项授权；
- UI 只接受 ViewSpec/受控组件；
- 插件操作产生审计事件；
- 可禁用/卸载/回滚。

## 范围与阶段

### Phase 1：声明式扩展

- 连接器/模板/主题 schema；
- 导入/导出；
- 权限声明（即使无代码）。

### Phase 2：WASM PoC

- host functions；
- 资源限制；
- 网络 allowlist；
- 审计。

### Phase 3：UI 扩展

- ViewSpec 渲染；
- 受控组件；
- 不注入任意 React。

## 数据 / API / 迁移

- plugin manifest；
- capability grant；
- secret 存储（Keychain）；
- 审计事件；
- 版本/兼容。

## 验收标准

- 未授权能力调用失败；
- 插件不能读未授权数据；
- 插件可禁用/卸载；
- UI 不破坏设计系统；
- 网络 allowlist 生效；
- 审计可追踪。

## 风险与缓解

| 风险 | 缓解 |
|---|---|
| 沙箱逃逸 | WASM/最小 host |
| 供应链 | 签名/审核 |
| UI 漂移 | 声明式 UI |
| 权限滥用 | 逐项授权/审计 |

## 开放问题

- 第一版只做声明式是否够？
- 插件是否能写事件？
- 网络 allowlist 还是代理？
- 插件市场何时需要？
