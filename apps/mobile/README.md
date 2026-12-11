# LiveHub Mobile（Phase 0）

Expo + React Native + Tamagui 原生端骨架。

## 运行

```bash
pnpm install
pnpm --dir apps/mobile start
```

## 验证

```bash
pnpm -r --if-present typecheck
pnpm --dir apps/mobile export:web
```

`export:web` 用 Metro 打包一份 Web 版本，用于验证共享组件在浏览器侧也能渲染；正式 Web 仍由 `apps/web` 的 Vite 构建。

## 当前范围

- Tamagui Provider + 深色主题；
- 共享 `@livehub/ui` 的 AppHeader / SearchField / EmptyState；
- 只读 PoC，尚未接 daemon。

## 后续

- 接 daemon 搜索/条目；
- 原生导航、离线缓存、token 存储；
- Web 端接入同一套 Tamagui 组件（Phase 1）。
