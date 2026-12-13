# Quiet Instrument · 平台与实现

> 属于：[Quiet Instrument](../quiet-instrument.md) · [设计语言索引](../README.md)  
> 内容：平台适配、实现映射

## 13. 平台适配

| 平台 | 适配 |
|---|---|
| Web | 高密度、多面板、键盘优先 |
| Tauri | 沿用 Web，补系统集成 |
| Expo/RN | 窄屏、单手、低频操作；同一语义/语气 |
| 打印/导出 | 保留层级，不用交互色 |

平台差异只能是布局/交互，不是语义漂移。

## 14. 实现映射

| 语言元素 | 实现 |
|---|---|
| 语义色 | `packages/tokens` `semanticColors` |
| 字体/间距/圆角 | `packages/tokens` |
| 阴影/动效/z-index | `packages/tokens` |
| primitives | `packages/ui` |
| 页面样式 | `apps/web/src/styles.css` 的 `--lh-*` |
| 样张 | `design/preview/index.html` |
| 视觉回归 | `apps/web/e2e/design-preview.spec.ts` |
| 检查 | `pnpm design:check` |

