# DS-0001：Quiet Instrument 设计语言

- **状态**：Accepted
- **日期**：2026-12-12
- **决策者**：项目发起人
- **关联**：[设计系统方案](../00-设计系统方案.md) · [设计原则](../principles.md) · [ADR-0009](../../docs/adr/0009-react-native-tamagui-dual-ui.md)

## 背景

LiveHub 已有 tokens、Tamagui 组件和大量手写 CSS，但缺少统一的视觉方向，容易出现“每页一套”的风格。需要一套适合长期使用、信息密度高、跨 Web/Tauri/Expo 的设计语言。

## 决策

采用 **Quiet Instrument**：

- 安静、精确、可信；
- 纸感/雾面表面 + 清晰边框，少阴影；
- 一个主强调色 + 语义状态色；
- 中文可读性优先；
- 克制动效；
- 键盘/IME/可恢复性为一等公民；
- 调色板作为语义 token 的 remap，不改变结构。

## 不采用

- [Editorial Archive](../languages/editorial-archive.md)：更适合阅读产品，弱于高密度工作台；
- [Signal Console](../languages/signal-console.md)：技术感强但压迫普通用户；
- [Palette-led](../languages/palette-led.md)：容易像主题演示，缺少识别度；
- [Lattice](../languages/lattice.md)：网格/卡片工作台适合复杂组合，但容易走向卡片汤，暂不作为主语言。

## 后果

- 新组件默认低装饰、强层级；
- 设计评审以“任务完成/可读性/可恢复性”优先；
- 现有页面逐步收敛，不做一次性重写；
- 6 套调色板保留。

## 复审

- 新平台/新用户群需要不同气质；
- 可读性/密度指标持续下降；
- 品牌方向变化。
