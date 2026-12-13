# 安全边界：本地认证与能力

> 对应功能：loopback、session token、cookie、CSRF、本地 vault、peer token  
> 关联：[02 本地优先](02-local-first.md) · [04 审计链](04-audit-chain.md) · [SECURITY.md](../../SECURITY.md)

## 1. 结论

LiveHub 的安全模型是**本机信任边界**，不是多租户云安全。

它假设：

- daemon 只监听 loopback；
- OS 用户是主要信任主体；
- 同 OS 用户的其他进程是潜在威胁；
- 浏览器中的恶意网页是现实威胁；
- 没有多用户 ACL/OIDC/TLS。

因此安全目标是：

- 不让网页随便调用本地 API；
- 不让 token 出现在日志/URL；
- 不让默认配置暴露公网；
- 不把“本地”当成“自动安全”。

## 2. 信任边界

```text
本机 OS 用户
  ├─ 浏览器（Web UI）
  ├─ CLI/脚本
  ├─ 其他同用户进程（潜在恶意）
  └─ livehubd
        └─ vault/SQLite/assets
```

边界外：

- 公网；
- 其他 OS 用户；
- 远端 peer（通过 token/URL 连接）。

同用户进程仍可读 vault/token，这是本机信任的已知限制，不应隐藏。

## 3. 认证

项目使用：

- Bearer token（CLI/脚本）；
- HttpOnly/SameSite cookie（Web UI）；
- 写操作要求 `X-LiveHub-Request: 1`（CSRF 防护）；
- token 文件 `0600`。

目标：

- 浏览器自动带 cookie，但不让跨站表单直接写；
- 脚本用 Bearer；
- token 不进入 URL/日志；
- 轮换密钥让旧 token 失效。

## 4. CSRF 与 DNS rebinding

本地服务同样面临：

- 恶意网页向 `127.0.0.1` 发请求；
- DNS rebinding 把域名解析到本地；
- 浏览器自动带 cookie；
- 默认 CORS/Origin 检查不足。

防线：

- 默认 loopback；
- Origin/Host 校验（按实现）；
- SameSite cookie；
- 自定义 CSRF header；
- 不提供宽松 CORS；
- 非 loopback 必须显式配置并承担风险。

## 5. 能力安全

“能力（capability）”直觉：

- 持有 token 才能调用；
- token 可撤销/轮换；
- 最小权限；
- 不依赖“用户已登录”这种全局状态。

当前是简化能力模型：

- session token 是 bearer capability；
- peer token 是远端能力；
- 没有细粒度 scope；
- 没有多用户角色。

未来若要多人/插件，需要：

- scope；
- 过期；
- 审计；
- 能力撤销；
- 最小权限。

## 6. 威胁模型

| 威胁 | 当前应对 | 残余风险 |
|---|---|---|
| 公网访问 | 默认 loopback | 用户显式暴露 |
| 恶意网页 CSRF | cookie + header | 浏览器/配置错误 |
| DNS rebinding | Origin/Host 校验 | 实现依赖 |
| token 泄露 | `0600`、不入日志 | 同用户进程可读 |
| 本地管理员改库 | 审计链 | 可重算链 |
| 备份泄露 | 可选加密 | 用户未加密 |
| 供应链 | 依赖/锁文件 | 上游漏洞 |

## 7. 不变量

- 默认只监听 loopback；
- 非 loopback 需要显式配置/风险说明；
- token 不出现在日志/URL；
- cookie 写操作要求 CSRF header；
- token 文件权限 `0600`；
- 不在 UI 宣称“外部不可抵赖”。

## 8. 反模式

- 默认 `0.0.0.0`；
- 关闭 CORS/Origin 检查“为了方便”；
- token 放 query string；
- 把本地服务当公网服务；
- 用“本地”作为不加密/不备份的理由；
- 把审计链说成区块链。

## 9. 延伸阅读

- OWASP, *CSRF Prevention Cheat Sheet*
- Saltzer & Schroeder, *The Protection of Information in Computer Systems*
- 本项目 ADR-0007、SECURITY.md
