# 路线图

## v0.1 — 只读控制台（当前）

- 扫描 `data/*.json`、倒序列出
- 详情：标题、条目、状态
- 打开成片 / 脚本 / 成片库
- `RUNE_STUDIO_ROOT` 覆盖工作目录
- CI：fmt / lock / build+clippy+test / Release

## v0.2 — 取代成片库首页（当前）

- 成片库页：读取 manifest.json，列出并播放成片
- 文档页：列出 docs/，站内 Markdown 预览
- 侧栏三页导航

## v0.3 — 能触发、能上传

- 渲染按钮：调用 `pnpm pipe news --date --script --slug --render --upload`
- 实时日志面板（stdout/stderr 流式）
- 桌面端拖拽/选择文件上传到 docs/
- 完成通知 + 自动刷新成片状态

## v0.3 — 能改

- 脚本字段编辑（headline / summary / voiceover）
- 条目增删排序
- 保存前 schema 校验
- 变更历史与回滚

## v0.4 — 能发

- 成片预览播放器
- 素材与 credits 查看
- 发布状态（已发 / 草稿 / 限流）记录
