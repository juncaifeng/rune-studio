# 变更日志

## v0.3.0

- 期数页：新增「渲染并上传」，后台调用与命令行一致的 `pnpm pipe`，实时日志面板
- 完成提示修正：渲染结束状态不再被 reload 覆盖；进度行已过滤避免刷屏
- 文档页：新增「上传文档」，系统文件选择框，直传 MinIO `docs/<今天>/`
- CUA 真机验证：点渲染 → 日志滚动 → 状态「渲染完成，已上传」

## v0.2.0

- 新增「成片库」页：读取 MinIO manifest.json，列出全部成片，一键播放
- 新增「文档」页：列出 docs/ 下文档，站内 Markdown 预览
- 侧栏三页导航：期数 / 成片库 / 文档
- CLI：新增 `--videos`、`--docs` 便于脚本化验证
- 新增 reqwest 依赖（rustls），单元测试 4 个

## v0.1.0

- 扫描 data/ai-news-*.json，倒序列出期数
- 详情：标题、条目、状态
- 打开成片 / 脚本 / 成片库
- RUNE_STUDIO_ROOT 覆盖工作目录
- CI：fmt / lock / build+clippy+test / Release
