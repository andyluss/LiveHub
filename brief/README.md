# LiveHub Brief

这是面向用户与项目介绍的两份独立 HTML：

- `GUIDE.html`：使用指南，从启动、记录、搜索到审计/备份。
- `PROJECT.html`：项目概览，覆盖架构、数据、检索、安全、代码地图、测试、路线图与缺口。

## 打开方式

直接双击 HTML 即可；也可以从仓库根目录启动静态服务器：

```bash
python3 -m http.server 8000
# http://127.0.0.1:8000/brief/GUIDE.html
```

## 配套文件

- `styles.css`：共享设计系统、响应式布局、`auto/light/dark` 三态主题。
- `app.js`：主题切换、TOC 高亮、阅读进度、代码复制、移动端目录。
- `assets/`：界面截图。

主题选择保存在 `localStorage` 的 `livehub.brief.theme`：

- `auto`：跟随系统 `prefers-color-scheme`；
- `light` / `dark`：显式覆盖。

## 说明

- 不依赖 CDN 或构建工具，可离线打开。
- `PROJECT.html` 的“深入阅读”链接指向仓库 `docs/`；单独分发 `brief/` 时请一并携带 `docs/`，或删除这些相对链接。
