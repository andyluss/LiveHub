# P-008：移动端访问与离线

> 状态：Proposed（2026-12-13）  
> 优先级：P1  
> 关联：[ADR-0009](../adr/0009-react-native-tamagui-dual-ui.md) · [理论 02](../theory/02-local-first.md) · [理论 03](../theory/03-time-causality.md)

## 背景与问题

`apps/mobile` 目前是 Expo/Tamagui 骨架，只读 PoC，未接 daemon。

移动端需要回答：

- 如何访问本机/局域网 daemon？
- 离线读写如何处理？
- token 存哪里？
- 与 Web/Tauri 共享哪些 UI？
- 如何避免把本地 daemon 暴露到公网？

## 目标

- 手机上可读/可捕获；
- 离线可用；
- token 安全存储；
- 与桌面同步一致；
- 不要求云端账号；
- 不牺牲本地优先。

## 非目标

- 第一版不做完整编辑/看板；
- 不做公网 relay；
- 不做多人共享；
- 不做后台常驻同步。

## 方案选项

### A. 局域网直连 daemon

手机与电脑同网，直连 `http://<lan-ip>:8787`，token/IP 允许列表。

优点：简单；缺点：网络配置/安全。

### B. Sync Pack（文件/URL）

桌面导出，手机导入；离线。

优点：无需常驻连接；缺点：手动/延迟。

### C. 云 relay

跨网方便；违反本地优先/隐私；需要账号/加密。

### D. 手机本地 daemon

SQLite on device；同步复杂；资源限制。

## 推荐方案

**A + B 组合**：

- 第一版：局域网直连 + 明确的非 loopback 警告/allowlist；
- 离线：本地缓存 + 待同步队列；
- 同步用 v2 sync pack（P-003）；
- token 存 OS Keychain；
- 不默认云 relay；
- 移动端只读/捕获优先。

## 范围与阶段

### Phase 1：只读

- 搜索/列表/详情；
- token 安全存储；
- 本地缓存。

### Phase 2：捕获

- 新建条目；
- 离线队列；
- 冲突策略。

### Phase 3：同步

- pack/向量；
- 重试；
- 状态 UI。

## 数据 / API / 迁移

- LAN allowlist；
- token/Keychain；
- 离线 SQLite；
- 同步队列；
- device_id；
- 冲突 UI。

## 验收标准

- 同网可读；
- 离线可捕获；
- 重连不丢/不重复；
- token 不进日志；
- 非 loopback 有明确风险提示；
- 与桌面收敛。

## 风险与缓解

| 风险 | 缓解 |
|---|---|
| LAN 暴露 | allowlist/警告 |
| 离线冲突 | P-003 策略 |
| token 泄露 | Keychain |
| 缓存过期 | 版本/刷新 |

## 开放问题

- 是否支持 Tailscale/VPN？
- 移动端是否要本地 SQLite？
- 只读是否足够 P1？
