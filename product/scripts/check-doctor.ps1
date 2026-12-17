param(
  [Parameter(Mandatory = $true)][string]$ExePath,
  [string]$ResourcesPath = (Join-Path $PSScriptRoot '..\resources'),
  [switch]$Keep
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$base = Join-Path $env:TEMP ('opencode\rune studio 团队 doctor ' + [guid]::NewGuid().ToString('N'))
try {
  $root = Join-Path $base 'workspace with spaces\vid 克隆'
  New-Item -ItemType Directory -Force (Split-Path $root -Parent) | Out-Null
  Copy-Item (Join-Path $ResourcesPath 'fixtures\preflight') $root -Recurse -ErrorAction Stop
  $env:RUNE_STUDIO_CONFIG = Join-Path $base 'config\studio.json'
  $env:RUNE_STUDIO_RESOURCES = (Resolve-Path $ResourcesPath).Path
  Remove-Item Env:RUNE_STUDIO_ROOT -ErrorAction SilentlyContinue
  $exe = (Resolve-Path $ExePath).Path
  & $exe --configure $root --opencode-url 'http://127.0.0.1:4096' | Out-Null
  if ($LASTEXITCODE -ne 0) { throw 'configure 失败' }
  $beforeProcess = Start-Process $exe -ArgumentList @('--doctor', '--skip-opencode') -NoNewWindow -Wait -PassThru -RedirectStandardOutput (Join-Path $base 'before.json') -RedirectStandardError (Join-Path $base 'before.stderr.txt')
  $beforeExit = $beforeProcess.ExitCode
  & $exe --install-skills | Out-Null
  if ($LASTEXITCODE -ne 0) { throw 'install-skills 失败' }
  $afterProcess = Start-Process $exe -ArgumentList @('--doctor', '--skip-opencode') -NoNewWindow -Wait -PassThru -RedirectStandardOutput (Join-Path $base 'after.json') -RedirectStandardError (Join-Path $base 'after.stderr.txt')
  $afterExit = $afterProcess.ExitCode
  $before = Get-Content -Raw -Encoding UTF8 (Join-Path $base 'before.json') | ConvertFrom-Json
  $after = Get-Content -Raw -Encoding UTF8 (Join-Path $base 'after.json') | ConvertFrom-Json
  $beforeProject = ($before.checks | Where-Object id -eq 'project_skill').status
  $projectInstalled = Test-Path (Join-Path $root '.opencode\skills\vid-episode-production\SKILL.md')
  $passwordPresent = (Get-Content -Raw -Encoding UTF8 (Join-Path $base 'after.json')) -match 'password'
  $result = [pscustomobject]@{
    ok = ($beforeExit -eq 1 -and -not $before.ready -and $beforeProject -eq 'fail' -and $afterExit -eq 0 -and $after.ready -and $projectInstalled -and -not $passwordPresent)
    isolatedRoot = $root
    before = @{ exit = $beforeExit; ready = $before.ready; projectSkill = $beforeProject }
    after = @{ exit = $afterExit; ready = $after.ready; projectSkillInstalled = $projectInstalled }
    configUsed = $after.vidRoot
    preflightOutsideVid = $after.preflightScript
    checks = @($after.checks | ForEach-Object { "$($_.id)=$($_.status)" })
    failures = @($after.checks | Where-Object status -eq 'fail' | ForEach-Object { "$($_.label)：$($_.message)" })
    passwordPresent = $passwordPresent
  }
  $result | ConvertTo-Json -Depth 5
  if (-not $result.ok) { throw '隔离 doctor 验收未通过' }
} finally {
  Remove-Item Env:RUNE_STUDIO_CONFIG -ErrorAction SilentlyContinue
  Remove-Item Env:RUNE_STUDIO_RESOURCES -ErrorAction SilentlyContinue
  if (-not $Keep) { Remove-Item $base -Recurse -Force -ErrorAction SilentlyContinue }
}