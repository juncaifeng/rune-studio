# 变更日志

## v0.7.0

- 上传文档改为 Rune 原生异步文件对话框（tx.open_files），选文件期间窗口持续绘制并响应事件；上传在后台线程执行，完成后自动刷新文档列表并保留结果提示
- 启用 rune 的 native-file-dialog 特性，文件选择框带「文档 / 所有文件」过滤与标题
- 成片库真实接入发布状态：本地持久化注册表 %APPDATA%\rune-studio\published.json（可用 RUNE_STUDIO_PUBLISHED 覆盖）
- 侧栏成片列表显示「日期 · 大小 · 已发布 / 未发布」，已发布为绿色；成片详情新增「标记为已发布 / 取消发布标记」与「发布」状态行
- 单元测试增至 9 个（新增发布注册表解析测试）
- CUA 真机验证：v7-upload-dialog-open.png（原生对话框打开时点击耗时 1.7s、AX 查询 2.1s 正常返回）、v7-upload-done.png（异步上传完成并刷新）、v7-video-published.png（deepseek/portrait 标记为已发布，其他成片显示未发布；重启后状态保持）

## v0.6.0

- 文档页 Markdown 图片预览：解析正文里的图片地址（http(s) 与相对路径），后台下载后交给 Rune ImageCache 解码渲染；切换文档 / 重新导入会清空并取消旧任务
- 状态行显示「文档图片 x/y 加载中 / 已加载」；下载或解码失败时明确提示「N 张加载失败，以替代文字显示」，缺图不再只有「图片1」占位
- 修复上传文档后状态提示被 reload 覆盖的问题：先刷新列表，再显示「已上传 x/y 个文件到 docs/<日期>」
- 单元测试增至 8 个（新增 Markdown 图片目标解析：绝对地址、相对路径、尖括号 URL）
- CUA 真机验证（out-shots/）：v6-docs-images.png 文档图片 21/21 实际渲染；v6-upload-doc.png 上传文档成功并显示 1/2 · 1 张加载失败降级提示；v6-new-episode-form.png 新建期表单；v6-importing.png / v6-import-done.png 链接导入进行中与导入完成

## v0.5.0

- 视觉对齐 Pencil 设计稿与 Rune 浅色主题：冷灰底、白色卡片、分段式导航 tab、侧栏搜索框
- 侧栏搜索覆盖期数 / 成片 / 文档，实时过滤，无匹配时给出空状态提示
- 期数页改为两栏：左侧条目列表，右侧渲染日志面板；渲染中主按钮变灰禁用并显示分阶段进度条
- 进度按流水线阶段估算：配音 0-30% → 组装 35% → 渲染 40-90% → 上传 92% → 完成 100%
- 日志流按 \r / \n 即时切分：Remotion 百分比实时驱动进度条，开头的「渲染 portrait ...」占位行不再入日志
- 成片库详情改为两栏：316×562 内嵌 9:16 播放器 + 当前成片 / 源地址 / 验收要点信息卡，窗口内不再溢出
- 文档页重整：标题操作行与链接导入行分离，长链接输入框更宽；Markdown 缺图时显示替代文字而非破图图标
- 日志脱敏：去掉 MinIO 预签名 URL 的 ?X-Amz-... 查询串，日志不再被签名刷屏或泄露临时凭据
- 单元测试增至 7 个（进度阶段、\r 实时切分、URL 脱敏）
- CUA 真机验证截图：out-shots/v5-episodes.png、v5-video-player.png、v5-docs.png、v5-rendering-progress.png

## v0.4.0

- 成片库：内嵌播放器（Rune 原生 Player，从 MinIO URL 播放），暂停/继续
- 期数页：新建期表单（日期、slug、标题），生成 `data/ai-news-<日期>[-slug].json` 骨架
- 文档页：粘贴链接导入（调用 `pnpm ingest <url>`，日志复用渲染面板）
- CUA 验证：新建期落盘、内嵌播放状态切换、链接导入到 docs/2026-12-15/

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
