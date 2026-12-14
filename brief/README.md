# LiveHub Brief

这是面向用户与项目介绍的四份独立 HTML：

- `GUIDE.html`：使用指南，从启动、记录、搜索到审计/备份。
- `PROJECT.html`：项目概览，覆盖架构、数据、检索、安全、代码地图、测试、路线图、规则与缺口。
- `RULES.html`：规则体系可视化，含分层、文档规则族、规则索引、CI/评审门禁与演进方式。
- `API.html`：无前端 API 参考与在线测试器，覆盖认证、JSON-RPC、REST、方法、错误码与限制。

## 打开方式

直接双击 HTML 即可；也可以从仓库根目录启动静态服务器：

```bash
python3 -m http.server 8000
# http://127.0.0.1:8000/brief/GUIDE.html
# http://127.0.0.1:8000/brief/PROJECT.html
# http://127.0.0.1:8000/brief/RULES.html
# http://127.0.0.1:8000/brief/API.html
```

## 配套文件

- `styles.css`：共享设计系统、响应式布局、`auto/light/dark` 三态主题。
- `app.js`：主题切换、TOC 高亮、阅读进度、代码复制、移动端目录。
- `api-gateway.mjs`：API.html 的可选本地网关，仅监听 loopback，同源提供 brief 并转发 API；从 vault 读取 bearer token。
- `assets/`：界面截图。

## API 测试器

直接双击 `API.html` 时，浏览器受同源/CORS 限制，无法读取 daemon 响应，页面会提示使用网关：

```bash
node brief/api-gateway.mjs --vault vault
# 打开 http://127.0.0.1:8790/API.html?same-origin=1
```

网关只绑定 `127.0.0.1`，从 `vault/session-token` 读取 bearer token，仅用于本地开发/测试，不要暴露到公网。也可以在测试器里手动填写 `http://127.0.0.1:8787` 与 token；脚本/curl 不受浏览器 CORS 影响。

主题选择保存在 `localStorage` 的 `livehub.brief.theme`：

- `auto`：跟随系统 `prefers-color-scheme`；
- `light` / `dark`：显式覆盖。

## 说明

- 不依赖 CDN 或构建工具，可离线打开。
- `PROJECT.html` / `RULES.html` 的“深入阅读”链接指向仓库 `docs/`、`rules/`；单独分发 `brief/` 时请一并携带这些目录，或删除相对链接。
