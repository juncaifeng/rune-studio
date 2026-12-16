# 变更日志

## v0.11.0

- M1 真实 OpenCode 联调：支持本机 service.json 鉴权回退，SSE 之外每 3 秒轮询 session outcome；Agent 未写 material 时按素材日期回退关联脚本，补齐后短延迟复核并自动回到 ready
- Agent 工作台新增「重新预检」；标题/副标题可在线保存并重跑预检，失败展示具体原因，Ready 的「去渲染」进入对应期数而非误开其他页面
- 真机完成「创作 → 两次审核 → QA 补齐 → ready → 渲染上传」：deepseek-m1 成片 91.0 秒、22.58 MB 已进入 MinIO；超长标题拒绝与恢复原题两条路径均通过 CUA
- M2 成片库新增发布稿：从关联脚本生成标题、正文、4 个话题、来源和 video key，写入 `data/xhs-*.json`，复制为人工粘贴文本，不自动发布
- 发布前检查标题长度、福利措辞、引导动作、界面描述、视频 key、渠道红线与标签数量；未通过不写文件且隐藏复制按钮；渠道活动模板直接拦截
- 既有手工稿与已发布记录只载入不覆盖；无 slug 的不同模板使用独立文件名；来源 URL 为空时回退到素材文档
- 修复 PowerShell 剪贴板默认代码页导致的中文乱码，显式使用 UTF-8；真机逐字比对 280 字符完全一致，按钮显示「已复制 ✓」
- 单元测试增至 16 个；新增发布稿/人工发布与真实验收文档

## v0.10.0

- 新增「Agent 创作」工作台：文档页「Agent 创作」或新建期「用 Agent 完成创作」进入任务，左侧任务列表、中间五步状态、右侧真实脚本预览
- OpenCode 接入（opencode-api GitHub rev）：session_create → session_prompt → 订阅 /api/event，等 SessionIdle 后推进；支持 OPENCODE_BASE_URL / OPENCODE_SERVER_PASSWORD
- 两次人工审核：事实/脚本/标题完成后停在「采用并继续」，素材与 QA 完成后停在「验收通过并继续」；通过后才跑 episode-preflight
- 预检失败只补失败项：让 Agent 补齐 → 重新预检；支持停止任务、重试本步、重新创作、查看脚本、去渲染
- 任务持久化到 data/agent-runs/*.json，可重启恢复；异步线程不阻塞 UI
- 单元测试增至 14 个（Agent 任务状态与预检 issue）
- 验证：用本地 mock OpenCode server 跑通「启动 → 审核① → 审核② → ready=true」并截图（v10-agent-review-facts / v10-agent-review-qa / v10-agent-ready）；停 server 后显示明确连接失败与「让 Agent 补齐」（v10-agent-offline-error）。mock 仅用于协议与状态机验证，不冒充真实模型生成。

## v0.9.0

- 新增「渲染前准备」完整性门禁：期数详情展示脚本与口播、标题评分、背景与插图、时长预算、版式验收五项检查及失败原因，未齐时主按钮变「准备未齐」并禁用
- 与 agent 创作流程共用 `scripts/episode-preflight.mjs`（vid 仓库）：校验脚本字段、SELECTED 标题一致、背景/插图与 credits（sha256）、时长估算、QA 记录；`start_render` 在 ready=false 时直接拒绝
- 标准 skill `vid-episode-production`：SKILL.md + references/preflight-contract.md + scripts/write-qa-record.mjs，任何 agent 按同一流程完成选题/写稿/标题/素材/抽帧验收，再交由 Rune Studio 渲染
- 单元测试增至 12 个（预检 JSON 契约解析）
- CUA 验证：`2026-12-16 · minimax-msa2` 五项全过显示「完整，可渲染」且按钮可用；`2026-12-14 · m4-cost` 缺 credits 与 QA 记录显示「准备未齐」，按钮禁用且不会启动渲染

## v0.8.1

- 修复素材文档名为中文时自动生成的 slug 带中文，渲染阶段被 TTS id 校验拒绝（`TTS id 非法`）的问题
- Rune Studio 的 slug 只保留 ASCII 字母数字与连字符（如 `MiniMax-Sparse-Attention-2-从硬件第一性原理到超长上下文.md` → `minimax-sparse-attention-2`）；纯中文素材名回退为稳定的 `doc-xxxxxxxx`；手动输入的纯中文 slug 同样回退到素材名生成的安全 slug
- vid 流水线新增 `safeTtsKey`：对已存在的 Unicode slug 期数也生效，保留 ASCII 前缀并追加 FNV-1a 哈希，配音目录与 TTS 片段 id 同步安全化，避免中文文章共用/覆盖缓存
- 测试：Rune Studio 11 个单元测试通过；vid 新增 `tts.test.ts`，7 个 Node 测试通过
- 实测：直接用截图里已存在的 `ai-news-2026-12-15-minimax-sparse-attention-2-从硬件第一性原理到超长上下.json` 运行 `pnpm pipe news --voice --tts=http`，配音 3/3 成功，组装 902 帧 / 30.1s；CUA 验证新建期选中 MiniMax 文档后自动 slug 为 `minimax-sparse-attention-2`

## v0.8.0

- 新建期不再手填标题：表单改为「关联素材」必选，从已导入的文档中点选一篇文章开始创作
- 选中素材后自动读取正文：回填文章日期与 slug，预览将生成的标题、章节数与来源链接
- 从 Markdown 生成可继续编辑的脚本草稿：取正文真实 H1 为标题、首段为导语，H2 章节转为最多 6 个条目（标题 + 首段摘要），不再创建单条「待补充」占位
- 脚本 JSON 写入 material 关联（doc / name / title / url）；期数详情展示关联素材条，可「查看素材」回到文档页或「打开原文」
- 文档页新增「开始创作」：用当前文章直接创建一期草稿；若该素材已关联过某期，直接打开已存在的那一期
- 单元测试增至 11 个（文章草稿解析、无章节回退、行内 Markdown 清理、slug 生成）
- CUA 真机验证：v8-new-material-form.png（无标题输入、素材列表）、v8-new-material-selected.png（选中 news261214 自动带出日期 2026-12-15 / slug / 标题 / 5 个章节）、v8-material-episode-created.png（创建后 5 条真实章节并显示关联素材条）；测试期数已清理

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
