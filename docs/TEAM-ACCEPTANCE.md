# 团队复用验收：另一名 Agent 的离线报告

日期：2026-12-17。验收 Agent session：`ses_d7e9e32b8ffe4mOtGwOITSl7xh`。该 Agent 未参与实现，按 `product/INSTALL.md` 独立执行，仓库保持只读。

## 范围与边界

未访问现有 `E:\git\vid` 或全局 `~/.config/opencode/skills`，未调用 OpenCode、模型、渲染或网络服务。本报告证明产品包可被另一名 Agent 按文档离线复用，**不等于**真实创作、渲染、抽帧 QA 和人工发布的团队全程验收。

## 实际结果

### 包契约

```powershell
node product\scripts\check-package.mjs
```

退出码 0：`ok=true`、`portablePaths=true`，实际使用带中文和空格的临时路径；`script/assets/duration/layout=pass`，`title=warn` 不阻塞。删除 QA 后 `layout=fail`，包内工具补写后恢复 `ready=true`。

### 隔离 doctor

```powershell
pwsh -NoProfile -File product\scripts\check-doctor.ps1 -ExePath target\debug\rune-studio.exe
```

退出码 0：

```text
before.exit=1  before.ready=false  before.projectSkill=fail
after.exit=0   after.ready=true    after.projectSkillInstalled=true
passwordPresent=false
```

安装后 config/vid/resources/project_skill/node/pnpm/opencode_config/package_fixture 均 pass，OpenCode 按参数跳过。

### Rust 测试

`cargo test --locked`：18 passed / 0 failed。Agent 为保持仓库只读使用仓库外构建目录；首次因 C 盘空间不足（OS error 112）中断，改到 E 盘外部目录后全部通过。这是环境空间问题，不是产品测试失败。

### CI 静态检查

确认干净 Windows runner 执行包契约与隔离 doctor，Release 在压缩前对实际 dist 再验。验收时提出的 `release.needs` 观察已处理：当前 Release 显式依赖 `[build-test, package-contract]`。

## 非阻断观察

嵌套 PowerShell 捕获输出中的中文临时路径可能显示乱码，但 JSON 解析、路径操作和断言均通过；Node 输出中文路径正常。后续可统一测试脚本的控制台编码，不能把显示乱码误判为路径失败。

## 本机隔离真实验收补充

用户指定 Gemini Titanium 文章已完成本机隔离真实全流程，并由用户授权 MCP 发布，真实 note_id=`6b2395c5000000000401ce75`。详见 `docs/LOCAL-ISOLATED-ACCEPTANCE.md`。这不替代干净 Windows OS 验收。

## 下一项人工/团队验收

在干净 Windows 环境配置真实 vid、MinIO/TTS 与 OpenCode，由另一名 Agent 或人完成：素材 → 创作 → 两次人工审核 → 预检 → 渲染 → 最终帧 QA → 发布稿 → 人工发布。只有该报告补齐后，才能把 v1.0 的团队完整复用验收标为完成。