# Agent 创作工作台 · UI/UX 设计稿

源文件：`design/rune-studio-agent.pen`（Pencil 可继续编辑）
生成脚本：`design/build-agent-pen.mjs`（改设计后 `node build-agent-pen.mjs`）
画板截图：`design/screens-agent/`

## 设计目标

Rune Studio 不是「一键 AI 出片」黑盒，而是 **Agent 创作工作台 + 人工审核台 + 渲染执行台**。
Agent 执行 `vid-episode-production` skill，所有阶段必须留下真实文件；两次人工审核后，仍由 `episode-preflight.mjs` 的 `ready=true` 决定是否允许渲染。

## 画板

| 画板 | 状态 | 核心 UX |
|---|---|---|
| 00 Agent 创作流程与边界 | 信息架构 | Agent/人 → 审核台 → 流水线三段边界，两次人工审核 |
| 01 Agent 创作中 | 运行中 | 左侧任务列表、中间 5 步状态与里程碑日志、右侧实时脚本预览 |
| 02 审核① 事实脚本与标题 | 人工审核 1 | 核对数字出处、标题 SELECTED、封面实测两行；采用/重试/编辑 |
| 03 素材与 credits | 素材检查 | 背景/插图卡片 + credits 文件 + 文件存在/sha256/来源检查 |
| 04 审核② 抽帧与版式 QA | 人工审核 2 | 抽帧大图 + 验收清单 + QA 记录写入，支持退回修改 |
| 05 预检通过与渲染 | ready=true | 五项全绿，渲染由用户明确触发，不自动发布 |
| 06 预检失败与 Agent 补齐 | ready=false | 失败项回传同一 session，只补失败项，不重选题、不重复渲染 |

## 状态机

```
素材已选
  → 事实清单(done)
  → 脚本与标题(待审核①)
  → 素材与 credits(可替换)
  → 抽帧与 QA(待审核②)
  → 预检 ready=true
  → 用户点击渲染并上传

任何一步失败：
  标记 fail → 展示失败原因 → 让 Agent 只补失败项 → 重新预检
```

## 视觉与交互约束

- 色板继续沿用 Rune 浅色 tok：bg `#F0F1F4`、card `#FFFFFF`、border `#D9DCE2`、accent `#2F7FE3`、ok `#1DA758`、warn `#DF7B0C`、danger `#C0442F`。
- 主色只给当前主动作：采用并继续 / 验收通过并继续 / 渲染并上传 / 让 Agent 补齐。
- 运行中只显示里程碑，不滚动铺满原始命令日志；右侧永远展示真实产物或失败原因。
- 不自动发布小红书；渲染完成后另走发布稿与人工确认。
- Agent 权限文案固定在左下：只允许写 `data/ · public/ · out/`。

## M1/M2 落地补充

- OpenCode 同时监听 SSE 与轮询 session outcome，避免仅依赖事件结束判断。
- Failed/Ready 都可「重新预检」；标题和副标题在右侧原地编辑，保存后重跑同一 preflight，不跳到期数页。
- 标题不合格展示评分器的具体失败原因；恢复合格标题后自动回到 ready。
- 渲染上传后进入成片库生成发布稿；长文案与 7 项检查在右栏滚动，复制按钮提供「已复制 ✓」反馈。
- 发布稿只做文案和渠道自动检查；第三方 UI/logo 的画面判断仍属于抽帧 QA 与人工审核。

## 实现验收（M0 必须满足）

1. 选中文档可进入 Agent 创作，步骤状态可恢复。
2. 两个审核点都能看真实产物并通过/退回，不能只点下一步。
3. 失败可以「让 Agent 补齐」且只重做失败步骤。
4. `ready=false` 时渲染按钮禁用；全部通过后按钮才可点击。
5. OpenCode 断线/权限/预检失败有明确提示与重试，不冻结 UI。
