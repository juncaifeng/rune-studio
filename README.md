# Rune Studio

**AI 快讯的 Agent 创作与视频发布驾驶舱。** 用 [Rune](https://github.com/anomalyco/rune) 构建，覆盖「素材 → 创作 → 两次人工审核 → 预检 → 渲染 → 成片库 → 发布稿」。

[![CI](https://github.com/juncaifeng/rune-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/juncaifeng/rune-studio/actions/workflows/ci.yml)

## 当前能力

| 页面 | 能力 |
|---|---|
| 期数 | 扫描 `data/ai-news-*.json`；从素材新建期；查看渲染前五项检查；ready 后渲染并上传，实时显示日志 |
| 创作 | 通过真实 OpenCode session 执行标准创作流程；保留两次人工审核；失败只补失败项；在线修改标题/副标题并重新预检 |
| 成片库 | 读取 MinIO `manifest.json`；内嵌播放；生成发布稿；自动检查小红书文案与渠道红线；复制后人工发布 |
| 文档 | 列出 `docs/` 文档，Markdown 与图片预览；上传文档；粘贴链接导入；从当前文档启动 Agent 创作 |

Rune Studio 不重写 TS 渲染流水线，不做黑盒一键出片，不自动发布小红书。`ready=false` 时不能渲染，发布稿未过红线时不能复制。

## 快速开始

要求：Windows 10/11、Rust 1.99+、Visual Studio Build Tools，以及可用的 vid 工作区。

Release zip 已包含可执行文件、标准 skill、预检脚本与离线验收工具。在解压目录执行：

```powershell
.\rune-studio.exe --configure "D:\work\vid" --opencode-url "http://127.0.0.1:4096"
.\rune-studio.exe --install-skills
.\rune-studio.exe --doctor
.\rune-studio.exe
```

配置保存在 `%APPDATA%\rune-studio\config.json`，不保存密码；OpenCode 密码仍用 `OPENCODE_SERVER_PASSWORD` 或本机 `service.json`。项目级 skill 安装到 `<vid>/.opencode/skills/`，不再依赖预装的全局用户目录。

从源码构建时将上述命令换成 `cargo run --locked -- <参数>`。完整安装、升级与隔离验收见[团队安装与复用](product/INSTALL.md)。Agent 只应写 vid 的 `data/`、`public/`、`out/`，发布始终由人确认。

## 发布稿

在成片库选择视频，点「生成发布稿」。应用生成标题、正文、话题和来源，检查标题长度、福利措辞、引导动作、界面描述、视频 key、渠道红线与标签数量。通过后写入 `data/xhs-<slug>-<日期>.json`，可复制为人工粘贴文本；未通过则不写文件、不显示复制按钮。

既有手工稿件和已发布记录只载入、不覆盖。详见[发布稿与人工发布](docs/PUBLISHING.md)。

## CI

| Job | 证明什么 |
|---|---|
| `rustfmt` | 格式一致 |
| `Cargo.lock is current` | 依赖可确定性解析 |
| `Portable product contract` | 在干净 Windows runner 验证包内 skill、中文/空格路径、预检失败与恢复 |
| `Windows build + clippy + tests` | 编译、lint、单元测试，以及隔离 configure/install/doctor |
| `Package Windows release` | 打 `v*` tag；对实际 dist 再跑 doctor，产出含资源的 Windows zip |

构建和发布全部在 GitHub Actions 执行。

## 文档

- [真实联调与真机验收](docs/VERIFICATION.md) · [另一名 Agent 的离线复用报告](docs/TEAM-ACCEPTANCE.md) · [本机隔离真实全流程](docs/LOCAL-ISOLATED-ACCEPTANCE.md) · [干净 Windows VM 真实验收](docs/CLEAN-VM-ACCEPTANCE.md)
- [发布稿与人工发布](docs/PUBLISHING.md)
- [Agent UI/UX](design/AGENT-UX.md)与[设计说明](design/README.md)
- [产品定义](docs/PRODUCT.md) · [路线图](docs/ROADMAP.md) · [架构](docs/ARCHITECTURE.md)

## 许可

MIT。