# Rune Studio 团队安装与复用

## 1. 准备依赖

- Windows 10/11，Node.js 22+、pnpm。
- 一份完整 vid 工作区（包含 `package.json`、`data/`、`templates/ai-news/`），并完成 vid 自己的安装与 MinIO/TTS 配置。
- 可访问的 OpenCode server。Rune Studio 不保存密码：使用 `OPENCODE_SERVER_PASSWORD` 或本机 OpenCode `service.json`。
- 只有从源码构建才需要 Rust 1.99+；Release zip 已带 Windows 可执行文件。

产品包不替代 vid 渲染仓库，也不包含任何服务凭据。

## 2. 一次配置

在解压目录执行（路径换成自己的）：

```powershell
.\rune-studio.exe --configure "D:\work\vid" --opencode-url "http://127.0.0.1:4096"
.\rune-studio.exe --install-skills
.\rune-studio.exe --doctor
.\rune-studio.exe
```

配置写入 `%APPDATA%\rune-studio\config.json`，只含 `vid_root` 和 `opencode_base_url`。环境变量 `RUNE_STUDIO_CONFIG`、`RUNE_STUDIO_ROOT`、`OPENCODE_BASE_URL` 可覆盖配置，便于隔离测试。

`--install-skills` 将产品包内的 skill 安装到 `<VID_ROOT>/.opencode/skills/vid-episode-production/`。这是 OpenCode V2 官方项目级目录，Agent 在 vid 中工作时自动发现，无需复制到全局用户目录。

## 3. 更新与人工修改保护

- 相同文件重复安装是幂等的。
- 项目 skill 被人工修改后，默认拒绝覆盖；先检查 diff，再明确使用 `.\rune-studio.exe --install-skills --force`。
- Rune Studio 优先使用 zip 内 `resources/vid-episode-production/scripts/episode-preflight.mjs`，项目 skill 也带同一脚本；首启检查会阻止版本不一致。

## 4. doctor 检查什么

`--doctor` 输出 JSON，任何 `fail` 都返回退出码 1：

- 用户配置、vid 工作区、产品资源、项目级 skill 与版本一致性。
- Node.js、pnpm、产品包预检 fixture。
- OpenCode `/api/info` 连接与鉴权，不输出密码。

隔离环境没有 OpenCode 时可只验离线部分：

```powershell
.\rune-studio.exe --doctor --skip-opencode
```

doctor 不验证 MinIO/TTS 密钥，也不代替真实渲染和抽帧 QA。

## 5. 团队/其他 Agent 的离线验收

无需 vid 仓库、模型、OpenCode 或网络：

```powershell
node .\scripts\check-package.mjs
pwsh -NoProfile -File .\scripts\check-doctor.ps1 -ExePath .\rune-studio.exe -ResourcesPath .\resources
```

第一项在带空格和中文的临时路径验证：五项预检、删除 QA 后 layout 失败、用包内工具补 QA 后恢复 ready。第二项验证：写入独立配置、安装前拒绝 doctor、安装项目 skill 后 doctor ready，且不泄露密码。

离线验收通过后，团队 Agent 按项目内 `SKILL.md` 完成真实创作；两次人工审核、真实渲染、最终帧检查和人工发布仍不可省略。

## 6. 环境变量（自动化可选）

| 变量 | 用途 |
|---|---|
| `RUNE_STUDIO_CONFIG` | 指定用户配置 JSON |
| `RUNE_STUDIO_ROOT` | 覆盖 vid 根目录 |
| `RUNE_STUDIO_RESOURCES` | 覆盖产品 resources 目录 |
| `RUNE_STUDIO_PREFLIGHT` | 覆盖预检脚本（仅兼容/调试） |
| `OPENCODE_BASE_URL` | 覆盖 OpenCode 地址 |
| `OPENCODE_SERVER_PASSWORD` | 提供密码，不写入配置文件 |