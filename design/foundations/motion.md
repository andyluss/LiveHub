# 动效

> 状态：Accepted（2026-12-12）  
> 来源：`packages/tokens` 的 `motion`

## 1. 时长

| Token | 时长 | 用途 |
|---|---:|---|
| `fast` | 120ms | hover、focus、按钮 |
| `normal` | 180ms | 面板、Dialog、Toast |
| `slow` | 260ms | 大区域进入 |
| `reduced` | 0ms | 减少动态 |

## 2. 曲线

统一使用：

```text
cubic-bezier(.2,.8,.2,1)
```

不引入弹跳、旋转、持续呼吸等装饰动画。

## 3. 允许

- 面板/弹层进入退出；
- 选中态/状态点变化；
- 加载 skeleton 的轻微渐变；
- 拖拽落位。

## 4. 禁止

- 页面滚动时的视差；
- 自动轮播/无限动画；
- 用动画掩盖加载失败；
- 低性能设备上的大面积模糊/滤镜。

## 5. 减少动态

```css
@media (prefers-reduced-motion: reduce) {
  * {
    animation-duration: 0.01ms !important;
    transition-duration: 0.01ms !important;
  }
}
```

减少动态下仍要保留状态变化的结果，只是不做位移动画。
