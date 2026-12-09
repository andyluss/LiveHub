# ADR-0007：本地 session 认证与 CSRF 防护

- **状态**：Accepted
- **日期**：2026-12-09
- **决策者**：项目发起人
- **相关**：总体方案 v0.4 §13、§17；P1 第一切片

## 背景

P0 daemon 仅监听 loopback 且没有认证，本机任意进程都可以调用 API。P1 要先让个人用户“可安全自用”，同时不能把一个单机产品变成复杂的账号系统。Web UI 与 CLI 的认证方式还需要同时成立。

## 决策

1. **仅 loopback 默认**：`LIVEHUB_ADDR` 默认 `127.0.0.1:8787`；非 loopback 打警告，但不提供公网 TLS/OIDC 方案。
2. **Bearer token**：启动时生成 32 字节随机 token（hex 64 字符），写入 `vault/session-token`，Unix 权限 `0600`；`LIVEHUB_TOKEN` 可覆盖。CLI/脚本用 `Authorization: Bearer <token>`。
3. **Web session cookie**：`GET /api/session` 下发 `livehub_session`，属性 `HttpOnly; SameSite=Strict; Path=/; Max-Age=604800`；Web UI 同源 fetch 自动携带。
4. **CSRF**：cookie 认证的写操作必须带 `X-LiveHub-Request: 1`。自定义 header 会触发 CORS 预检，而 daemon 不开放 CORS；跨站表单无法设置该 header。SameSite=Strict 作为第二层。
5. **保护面**：`/health`、`/api/session`、静态资源公开；`/rpc` 与其余 `/api/*` 受保护。
6. **常量时间比较**：避免 token 比较的明显时序侧信道；token 不写日志。
7. **无 CORS**：P1 不添加 `Access-Control-Allow-*`；Vite dev 通过同源代理访问。

## 后果

**正面**

- 本机其他进程不能无成本地调用 API；Web 与 CLI 都有可用凭证。
- 不引入账号系统/数据库用户表，符合单用户 local-first 阶段。
- CSRF 防护成本低，不依赖第三方服务。

**负面**

- token 文件与 vault 同权限；同用户恶意进程仍可读，属于本地信任边界。
- 没有 TLS/OIDC/多用户/速率限制；不能直接暴露公网。
- cookie 通过公开 `/api/session` 下发；恶意本地页面无法读取响应（SOP），但仍可诱导用户访问。

## 替代方案

1. **不做认证**：P0 状态，不能接受。
2. **仅 OS 用户/文件权限**：实现简单，但本机任意进程仍可调用 RPC。
3. **每请求 token（Web 也一样）**：需要把 token 注入页面或让用户粘贴，体验差且容易泄漏。
4. **OAuth/OIDC**：团队版需要，但 P1 单用户过重。
5. **mTLS**：本地证书分发/轮换成本高。

## 复审条件

- 支持团队/远程访问：引入 TLS、OIDC/本地账号、角色 ACL、速率限制。
- 移动端/多设备：token 存储进入 OS keychain，配对流程替代明文文件。
- 发现 CSRF/SOP 绕过：增加 Origin 校验、CSP、双提交 cookie 或自定义 token header。
