# 架构

```
src/main.rs    AppSpec：窗口、初始状态、视图入口
src/state.rs   扫描 data/*.json → Episode 列表；选择、打开、刷新
src/pages.rs   三栏布局：侧栏期数 / 详情 / 条目列表
```

## 数据流

启动 → `State::new()` 读取 `RUNE_STUDIO_ROOT`（默认 `E:\git\vid`）→ `scan(data/)` 解析 JSON → 选择触发 `State::select` → 视图重绘。

解析只依赖三个字段：`date`、`intro.title`、`items[].headline/tag`。其余字段忽略，避免和流水线 schema 双写。

## 成片判定

按顺序尝试：

1. `out/ai-news-<date>-<slug>-portrait.mp4`
2. `out/ai-news-<date>-portrait.mp4`

命中即「已出片」。不读取 MinIO，避免网络依赖。

## 与流水线的边界

Rune Studio 不 import 流水线代码，也不复制渲染逻辑。v0.2 起通过子进程调用 `pnpm pipe`，把输出流回桌面端；真相仍在 TS 仓库。
