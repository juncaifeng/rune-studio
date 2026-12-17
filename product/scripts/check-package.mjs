#!/usr/bin/env node
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const productRoot = fileURLToPath(new URL('../', import.meta.url));
const resources = path.join(productRoot, 'resources');
const skill = path.join(resources, 'vid-episode-production');
const fixture = path.join(resources, 'fixtures', 'preflight');
for (const rel of ['SKILL.md', 'references/preflight-contract.md', 'scripts/episode-preflight.mjs', 'scripts/title-score.mjs', 'scripts/write-qa-record.mjs']) assert.ok(fs.existsSync(path.join(skill, rel)), `缺产品包文件 ${rel}`);
const walk = (dir) => fs.readdirSync(dir, {withFileTypes: true}).flatMap((entry) => {
  const full = path.join(dir, entry.name);
  return entry.isDirectory() ? walk(full) : [full];
});
for (const file of walk(skill)) {
  if (!/\.(md|mjs|json)$/.test(file)) continue;
  const text = fs.readFileSync(file, 'utf8');
  assert.ok(!/E:\\git\\/i.test(text), `含机器路径 ${file}`);
  assert.ok(!/C:\\Users\\/i.test(text), `含用户路径 ${file}`);
}
const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'rune studio 团队 '));
const root = path.join(temp, 'workspace with spaces', 'vid 克隆');
const script = path.join(root, 'data', 'ai-news-2026-01-01-portable-check.json');
const preflight = path.join(skill, 'scripts', 'episode-preflight.mjs');
const writeQa = path.join(skill, 'scripts', 'write-qa-record.mjs');
const run = (file, args, expected) => {
  const result = spawnSync(process.execPath, [file, ...args], {cwd: temp, encoding: 'utf8'});
  assert.equal(result.status, expected, `${file}\n${result.stdout}\n${result.stderr}`);
  return result;
};
const check = (ready) => {
  const result = run(preflight, ['--root', root, '--script', script], ready ? 0 : 1);
  const report = JSON.parse(result.stdout);
  assert.equal(report.ready, ready);
  return report;
};
const copyTree = (source, destination) => {
  fs.mkdirSync(destination, {recursive: true});
  for (const entry of fs.readdirSync(source, {withFileTypes: true})) {
    const from = path.join(source, entry.name);
    const to = path.join(destination, entry.name);
    if (entry.isDirectory()) copyTree(from, to);
    else fs.writeFileSync(to, fs.readFileSync(from));
  }
};
try {
  copyTree(fixture, root);
  assert.ok(fs.existsSync(script), `样例复制失败：${script}`);
  const first = check(true);
  assert.deepEqual(first.checks.map((c) => c.id), ['script', 'title', 'assets', 'duration', 'layout']);
  const qa = path.join(root, 'data', 'qa-ai-news-2026-01-01-portable-check.json');
  fs.rmSync(qa);
  const failed = check(false);
  assert.equal(failed.checks.find((c) => c.id === 'layout').status, 'fail');
  run(writeQa, ['--root', root, '--script', script, '--stills', 'out/check-cover.png', '--notes', '独立 Agent 隔离验收恢复 QA'], 0);
  const restored = check(true);
  console.log(JSON.stringify({ok: true, isolatedRoot: root, portablePaths: true, checks: restored.checks.map(({id, status}) => ({id, status})), failureGate: 'layout fail → write QA → ready=true', externalServices: false}, null, 2));
} finally {
  fs.rmSync(temp, {recursive: true, force: true});
}