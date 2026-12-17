# 路线图

## v0.1–v0.8 — 桌面流水线基础（已完成）

- 期数、文档、成片库与内嵌播放
- 新建期、链接导入、异步上传文档
- 渲染上传、实时日志、发布状态持久化
- Markdown 图片预览、ASCII-safe slug

## v0.9 — 渲染前完整性门禁（已完成）

- 脚本/标题/素材/时长/QA 五项 preflight
- `ready=false` 禁止渲染
- 标准 `vid-episode-production` 创作契约

## v0.10 — Agent 创作工作台（已完成）

- OpenCode session/prompt/event 与任务持久化
- 两次人工审核、五步状态、失败局部补齐

## v0.11 — 真实联调与发布稿闭环（已完成）

- 真实 OpenCode server 鉴权与完成态轮询
- 失败补齐后自动 ready；标题/副标题在线修改与重新预检
- 真实渲染上传进入成片库
- 发布稿生成、7 项红线检查、UTF-8 复制与人工发布边界
- 既有稿件/发布记录防覆盖，跨模板无 slug 文件隔离

## v1.0 — 团队可复用产品（验收后收尾）

已完成首步产品化：

- 标准 skill、契约、标题评分、预检、QA 工具与最小 fixture 纳入 `product/resources`，Release 同步打包
- `--configure` 提供可移植 vid/OpenCode 配置；`--install-skills` 安装到项目级 `.opencode/skills`
- `--doctor` 与首启横幅提供可操作检查；`check-package.mjs` 和 `check-doctor.ps1` 可独立复验
- CI 增加干净 Windows 契约测试，并在实际 Release dist 上验证配置、安装和 doctor

已完成的真实验收：

- 干净 Hyper-V Windows 11 Pro VM（Build 26300）由独立 Agent 走通 WikiSkill 文章：真实导入 → OpenCode 创作 → 两次人审 → ready → 渲染上传 → 最终 MP4 抽帧 QA → 发布稿红线 → 用户授权发布 → 真实 note_id=`6b23f07b000000001003de2d`，见 `docs/CLEAN-VM-ACCEPTANCE.md`
- 验收产物是 main 源码构建 debug 可执行文件 + product resources，不是已发布 tag Release zip

仍需收尾：

- 将干净 VM 实测缺口纳入安装/doctor：VC++ 运行库、OpenCode CLI/授权 bootstrap、Remotion 浏览器统一缓存、Windows 防火墙规则、小屏窗口响应
- 强制“已审核标题变更必须重新人工确认”，优化中文口播字幕断行
- 新 Release 打包后用同一 Windows zip 复验；增加发布稿在线编辑、版本 diff 与人工确认记录，不引入自动发布