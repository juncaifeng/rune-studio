# 变更日志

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
