#!/usr/bin/env node
/**
 * 写入版式验收记录：node write-qa-record.mjs --script <脚本.json> --stills out/a.png,out/b.png --notes "验收说明"
 * 可选 --root <VID_ROOT>；--stills 可给逗号分隔列表，文件必须真实存在。
 */
import fs from 'node:fs';
import path from 'node:path';

const argv = process.argv.slice(2);
const get = (name) => {
  const i = argv.indexOf(name);
  return i >= 0 ? argv[i + 1] : undefined;
};
const scriptArg = get('--script');
if (!scriptArg) {
  console.error('用法: node write-qa-record.mjs --script <script.json> --stills out/a.png,out/b.png --notes "验收说明" [--root <vid>]');
  process.exit(2);
}
const scriptPath = path.resolve(scriptArg);
const root = path.resolve(get('--root') ?? process.cwd());
const stem = path.basename(scriptPath, '.json');
const stills = (get('--stills') ?? '').split(',').map((s) => s.trim()).filter(Boolean);
if (!stills.length) {
  console.error('至少给一张抽帧：--stills out/check-a.png,out/check-b.png');
  process.exit(2);
}
for (const rel of stills) {
  const full = path.isAbsolute(rel) ? rel : path.join(root, rel);
  if (!fs.existsSync(full)) {
    console.error('抽帧不存在：' + full);
    process.exit(2);
  }
}
const record = {
  passed: true,
  script: stem,
  checkedAt: new Date().toISOString(),
  notes: get('--notes') ?? '封面与条目抽帧检查通过',
  stills,
};
const out = path.join(root, 'data', 'qa-' + stem + '.json');
fs.mkdirSync(path.dirname(out), {recursive: true});
fs.writeFileSync(out, JSON.stringify(record, null, 2) + '\n');
console.log('wrote ' + out);