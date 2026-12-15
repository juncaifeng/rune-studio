# Design · Rune Studio

`rune-studio.pen` 可在 [pen.dev](https://pen.dev) / Pencil 桌面端打开；`screens/` 是逐画板导出的 PNG。

## 画板

| 画板 | 内容 |
|---|---|
| 00 信息架构与流程 | 输入(文档) → 生产(期数) → 分发(成片库) 主线与设计原则 |
| 01 期数工作台 | 侧栏期数 + 条目列表 + 渲染日志 + 主操作 |
| 02 新建期 | 日期 / slug / 标题表单与生成结果说明 |
| 03 成片库·内嵌播放 | 9:16 播放器 + 发布前检查 |
| 04 文档中心·链接导入 | URL 导入 + 上传 + Markdown 预览 |
| 05 渲染中状态 | 主按钮禁用态、进度、日志流 |

## 重新生成

```powershell
cd design
node build-pen.mjs   # 生成 rune-studio.pen
```

字体：Inter（UI）+ IBM Plex Mono（元信息）。颜色变量在 .pen 的 `variables` 中定义。
