# Design · Rune Studio

新增：`rune-studio-agent.pen` + `AGENT-UX.md`（Agent 创作工作台 UI/UX：任务状态机、两次人工审核、素材与 QA、预检通过与失败补齐，见 `screens-agent/`）。

`rune-studio.pen` 可在 [pen.dev](https://pen.dev) / Pencil 桌面端打开；`screens/` 是逐画板导出的 PNG。

## 色板（对齐 Rune `tok::theme(false)` 浅色主题）

| Token | 值 | 用途 |
|---|---|---|
| bg | `#F0F1F4` | 主区背景、搜索框底 |
| panel / card | `#FFFFFF` | 侧栏、卡片 |
| border | `#D9DCE2` | 1px 描边 |
| ink | `#1A1C1F` | 主文字 |
| ink2 | `#3E4249` | 正文 |
| dim | `#606369` | 次要文字 / 元信息 |
| accent | `#2F7FE3` | 主操作、选中、链接（`tok::accent(0)`） |
| accentSoft | `#E8F1FD` | 选中行、禁用主按钮底 |
| ok | `#1DA758` | 成功 / 已发布 / 导入完成 |
| warn | `#DF7B0C` | 渲染中 / 待办 |
| night | `#0E1116` | 视频画面、原则区 |

字体：Inter（UI）+ IBM Plex Mono（元信息、slug、日志）。

## 画板

| 画板 | 内容 |
|---|---|
| 00 信息架构与流程 | 输入(文档) → 生产(期数) → 分发(成片库) 主线与设计原则 |
| 01 期数工作台 | 侧栏搜索 + 期数列表，条目列表 + 渲染日志 + 主操作 |
| 02 新建期 | 日期 / slug / 标题表单与生成结果说明 |
| 03 成片库·内嵌播放 | 侧栏发布状态，9:16 播放器 + 发布前检查 |
| 04 文档中心·链接导入 | URL 导入 + 上传 + Markdown 预览 |
| 05 渲染中状态 | 禁用主按钮、进度条填充、日志流 |

## UX 优化点

- 侧栏顶部加搜索入口，统一期数 / 成片 / 文档
- 成片库列表显示「已发布 / 未发布」状态
- 渲染中主按钮进入禁用样式，日志面板显示进度与状态徽章
- 全部色值与 Rune 原生控件一致，设计与实现不再两套色
- v0.7 落地：上传文档改用 Rune 原生异步文件对话框（不阻塞事件循环）；成片库发布状态接入本地注册表，详情可标记 / 取消并持久化
- v0.8 落地：新建期从素材开始——不再手填标题，表单选择一篇已导入文档，自动从 Markdown 生成标题、导语与章节条目并写入 material 关联；文档页「开始创作」可直接用当前文章建期
- v0.9 落地：渲染前完整性门禁——期数详情显示脚本/标题评分/背景与插图/时长/版式 QA 五项检查，未齐禁用渲染；与标准 skill `vid-episode-production` 共用 `scripts/episode-preflight.mjs` 契约
- v0.10 M0 落地：`AGENT-UX.md` 的工作台已接入 OpenCode session/prompt/event，含任务持久化、两次人工审核与失败局部补齐
- v0.11 M1/M2 落地：真实 OpenCode 完成态轮询、失败补齐自动 ready、标题/副标题在线编辑与重新预检；成片库新增发布稿、7 项红线检查与 UTF-8 复制，仍由人工发布。右栏使用有界滚动容纳长发布稿
- 真机证据：`out-shots/m1-long-title-rejected.png`、`m2-publish-copied-button.png`、`m2-redline-blocked.png`，验收记录见 `docs/VERIFICATION.md`

## 重新生成

```powershell
cd design
node build-pen.mjs   # 生成 rune-studio.pen
```
