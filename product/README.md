# 标准产品包

- `resources/vid-episode-production/`：项目级 Agent skill、预检契约、标题评分、预检和 QA 写入工具。
- `resources/fixtures/preflight/`：不依赖外部服务的最小完整工作区。
- `scripts/check-package.mjs`：Node 离线契约测试，覆盖中文/空格路径和失败恢复。
- `scripts/check-doctor.ps1`：真实可执行文件 + 隔离配置 + 项目 skill 安装验收。
- `INSTALL.md`：团队安装、更新、doctor 与人工审核边界。
- `rune-studio.example.json`：不含密码的配置示例。

Release workflow 会把 `resources/` 和 `scripts/` 一并放入 Windows zip，并在压缩前对实际 `dist/` 运行 `check-doctor.ps1`。