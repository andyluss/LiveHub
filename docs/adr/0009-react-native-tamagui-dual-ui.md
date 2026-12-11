# ADR-0009：Web/Tauri + React Native/Expo 双端 UI，Tamagui 3 共享组件

- **状态**：Accepted
- **日期**：2026-12-11
- **决策者**：项目发起人
- **相关**：[ADR-0005](0005-ui-as-data-web-first.md)、[UI 组件库选型方案](../02-UI组件库选型方案.md)

## 背景

当前 Web 端是 React 19 + Vite 8 + 手写 CSS；桌面端是 Tauri 2 WebView。ADR-0005 原计划“原生渲染器后置”，由 ViewSpec 驱动独立原生实现。

项目发起人现在明确：

- 未来原生平台是 **React Native / Expo 真原生**；
- UI 组件库选 **Tamagui 3**；
- 第一阶段只迁移 **壳 + 常用控件**，不全量重写。

这与 ADR-0005 的“原生渲染器后置、ViewSpec 协议优先”部分冲突，需要新决策记录。

## 决策

### 目标形态

```text
apps/web        React 19 + Vite + Tamagui（Web/Tauri WebView）
apps/mobile     Expo + React Native + Tamagui
packages/ui     Tamagui 组件、主题、平台适配
packages/tokens 设计 token（颜色/间距/圆角/字号）
```

- **Web/Tauri 继续使用 React DOM + Vite**，不切 React Native Web 作为桌面主运行时；
- **Expo/RN 原生端**复用 `packages/ui` 的 Tamagui 组件；
- 通过 Tamagui 的 `.web.tsx` / `.native.tsx` 与 platform props 处理差异；
- **ViewSpec 仍是数据契约**：原生端可以把 ViewSpec 渲染成 Tamagui 原生视图，但不要求与 Web 共用同一棵 React 组件树；
- 富文本 `BlockEditor` 不在第一阶段迁移；原生端可先用简化编辑器或 WebView 岛，后续单独立项。

### 迁移边界

第一阶段只迁移：

- 顶部栏/侧栏/布局；
- Button、Input、Select、Checkbox、Switch；
- Dialog/Sheet/Popover/Tooltip；
- Tabs、Badge、Card、EmptyState、Toast；
- 命令面板/搜索框的外壳。

暂不迁移：

- `BlockEditor`；
- 看板拖拽；
- 虚拟列表/大数据表格（先评估 TanStack Virtual）；
- 复杂同步冲突面板的内部布局。

### 实施顺序

1. **基础层**：pnpm workspace + `packages/tokens` + `packages/ui` + Tamagui 配置；
2. **Web PoC**：搜索壳 + 编辑抽屉 + 同步面板，验证 React 19/Vite/Tauri；
3. **Expo PoC**：同一组组件在 iOS/Android 渲染，接通 daemon 只读 API；
4. **逐页替换**：每页保留旧 CSS 回退；
5. **原生扩展**：ViewSpec 渲染器/离线缓存/本地凭据单独立项。

## 后果

**正面**

- Web 与 RN 共享组件和 token，减少两套设计系统漂移；
- 原生端可直接使用 RN 生态（手势、导航、原生弹层）；
- Tamagui v3 支持语义元素、Tailwind 语法与编译优化。

**负面**

- 引入 RN/Expo 工程与第二套构建链，CI 时间增加；
- Tamagui 3 较新，Web 端编译/样式边界需要 PoC；
- 与 ADR-0005 的“原生渲染器后置”不再完全一致；
- 手机端如何访问本地 daemon 尚未解决（同机 daemon、局域网 peer、远端同步三种模式需另定）；
- 组件库不能替代数据表格、虚拟列表、编辑器等重组件。

## 替代方案

| 方案 | 不选原因 |
|---|---|
| Tauri 2 Mobile WebView + shadcn/ui | 不满足“RN 真原生”目标 |
| Gluestack v2 + NativeWind | 组件覆盖/数据密集场景弱于 Tamagui，生态较小 |
| React Native Reusables | 更年轻，复杂组件需自建 |
| Mantine + RN Paper | 两套设计系统，长期漂移 |
| 保持手写 CSS/Headless | 不满足跨端组件复用 |

## 复审条件

- Tamagui 3 在 Web/Tauri 的 PoC 出现不可接受的构建/样式/性能问题；
- Expo 端无法稳定访问 daemon 或离线数据；
- 组件迁移导致 BlockEditor/看板回归不可控；
- RN 工程维护成本超过双端独立实现。

满足任一条件时，回到本 ADR 重新评估，不直接改旧 ADR。
