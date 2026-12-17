#!/usr/bin/env node
/**
 * 渲染前完整性预检：Agent/人负责把脚本与素材准备好，Rune Studio 只有 ready=true 才能开始渲染。
 * 用法：node scripts/episode-preflight.mjs --script data/ai-news-YYYY-MM-DD-slug.json [--root <VID_ROOT>]
 * 输出：{ready, script, checks:[{id,label,status,message}]}；status = pass | warn | fail。
 */
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {fileURLToPath} from 'node:url';
import {scoreTitle, scriptText} from './title-score.mjs';

const repoRoot = fileURLToPath(new URL('../', import.meta.url));
const argv = process.argv.slice(2);
const getArg = (name) => {
  const i = argv.indexOf(name);
  return i >= 0 ? argv[i + 1] : undefined;
};
const scriptArg = getArg('--script');
if (!scriptArg) {
  console.error('用法: node scripts/episode-preflight.mjs --script <script.json> [--root <vid>]');
  process.exit(2);
}
const scriptPath = path.resolve(scriptArg);
const root = path.resolve(getArg('--root') ?? repoRoot);
const stem = path.basename(scriptPath, '.json');
const script = JSON.parse(fs.readFileSync(scriptPath, 'utf8'));
const checks = [];
const add = (id, label, status, message) => checks.push({id, label, status, message});
const placeholders = ['待补充', '未命名', 'tttt', 'TBD', 'TODO'];
const isPlaceholder = (s) => !s || placeholders.some((p) => String(s).trim().toLowerCase() === p.toLowerCase());

// 1. 脚本与口播：字段齐、无占位、条数与口播预算不越界。
{
  const errors = [];
  const warnings = [];
  if (isPlaceholder(script.intro?.title)) errors.push('开场标题为空或仍是占位');
  if (isPlaceholder(script.intro?.voiceover)) errors.push('开场 voiceover 口播为空');
  const items = script.items ?? [];
  if (items.length === 0) errors.push('items 为空');
  if (items.length > 4) warnings.push('快讯条目超过 4 条，建议压缩');
  items.forEach((item, i) => {
    const at = '第 ' + (i + 1) + ' 条';
    if (isPlaceholder(item.headline)) errors.push(at + ' headline 为空/占位');
    if (isPlaceholder(item.summary)) errors.push(at + ' summary 为空');
    if (isPlaceholder(item.voiceover)) errors.push(at + ' voiceover 为空');
    if ((item.headline ?? '').length > 40) errors.push(at + ' headline 超过 40 字');
    if ((item.summary ?? '').length > 120) errors.push(at + ' summary 超过 120 字');
    if (!item.source) warnings.push(at + ' source 为空');
    if (!item.tag) warnings.push(at + ' tag 为空');
  });
  add('script', '脚本与口播', errors.length ? 'fail' : warnings.length ? 'warn' : 'pass',
    errors.concat(warnings).join('；') || (items.length + ' 条，标题/口播/摘要齐全'));
}

// 2. 标题候选与评分：SELECTED 必须与脚本标题一致，且不能带封面/事实硬伤。
{
  const date = script.date ?? stem.slice(0, 10);
  const candidates = [
    path.join(root, 'data', 'titles-' + stem.replace(/^ai-news-/, '') + '.json'),
    path.join(root, 'data', 'titles-' + date + '.json'),
  ];
  let titleFile = candidates.find((p) => fs.existsSync(p));
  if (!titleFile && fs.existsSync(path.join(root, 'data'))) {
    const files = fs.readdirSync(path.join(root, 'data'))
      .filter((f) => f.startsWith('titles-') && f.endsWith('.json'))
      .map((f) => path.join(root, 'data', f));
    titleFile = files.find((p) => {
      try {
        const raw = JSON.parse(fs.readFileSync(p, 'utf8'));
        const list = Array.isArray(raw) ? raw : raw.candidates;
        return list?.some((c) => (typeof c === 'string' ? c : c.text) === script.intro?.title);
      } catch { return false; }
    });
  }
  if (!titleFile) {
    add('title', '标题评分', 'fail', '找不到标题候选文件 data/titles-*.json，先写候选并跑评分');
  } else {
    const raw = JSON.parse(fs.readFileSync(titleFile, 'utf8'));
    const candidatesList = (Array.isArray(raw) ? raw : raw.candidates).map((c) => typeof c === 'string' ? c : c.text);
    const body = scriptText(script);
    const ranked = candidatesList.map((t) => scoreTitle(t, body)).sort((a, b) => b.confidence - a.confidence);
    const HARD = ['标题过长', '封面过长', '文不对题', '数字无依据', '空词/卖弄', '实体不完整', '主语不明'];
    const eligible = ranked.filter((r) => !r.flags.some((f) => HARD.includes(f)));
    const pool = eligible.length ? eligible : ranked;
    const EVENT = /(接入|上线|新增|支持|发布|开放|更新)/;
    const nearTie = pool.length > 1 && pool[0].confidence - pool[1].confidence < 0.02;
    const selected = nearTie && EVENT.test(pool[1].title.slice(0, 12)) && !EVENT.test(pool[0].title.slice(0, 12))
      ? pool[1] : pool[0];
    const selectedHard = selected?.flags?.filter((f) => HARD.includes(f)) ?? [];
    if (!selected || selected.title !== script.intro?.title) {
      add('title', '标题评分', 'fail', '评分器 SELECTED 是「' + (selected?.title ?? '无') + '」，与脚本标题「' + (script.intro?.title ?? '') + '」不一致');
    } else if (selectedHard.length) {
      add('title', '标题评分', 'fail', '选中标题有硬伤：' + selectedHard.join('、'));
    } else {
      add('title', '标题评分', selected.verdict === '打回' ? 'fail' : selected.verdict === '备选' ? 'warn' : 'pass',
        'SELECTED 一致 · conf=' + selected.confidence + ' · ' + path.basename(titleFile));
    }
  }
}

// 3. 整期背景与全部插图：文件必须存在于 public/，且同目录 credits.json 有对应 sha256 记录。
{
  const assets = new Set();
  const background = script.background || script.intro?.image;
  if (background) assets.add(background);
  if (script.intro?.image) assets.add(script.intro.image);
  for (const item of script.items ?? []) if (item.image) assets.add(item.image);
  if (assets.size === 0) {
    add('assets', '背景与插图', 'fail', '缺少整期背景图 background（或 intro.image）');
  } else {
    const errors = [];
    const warnings = [];
    for (const rel of assets) {
      if (rel.startsWith('http://') || rel.startsWith('https://')) {
        errors.push(rel + '：插图应先落 public/，不要用远程地址');
        continue;
      }
      const full = path.join(root, 'public', rel);
      if (!fs.existsSync(full)) {
        errors.push(rel + '：文件不存在');
        continue;
      }
      const dir = path.dirname(full);
      const creditsPath = path.join(dir, 'credits.json');
      if (!fs.existsSync(creditsPath)) {
        errors.push(rel + '：同目录缺 credits.json');
        continue;
      }
      const credits = JSON.parse(fs.readFileSync(creditsPath, 'utf8'));
      const base = path.basename(rel);
      const stemName = base.replace(/.[^.]+$/, '');
      const entry = Object.entries(credits).find(([key, value]) =>
        key === base || key === stemName || value.file === base
      )?.[1];
      if (!entry) {
        errors.push(rel + '：credits.json 未登记 ' + base);
        continue;
      }
      if (entry.sha256) {
        const actual = crypto.createHash('sha256').update(fs.readFileSync(full)).digest('hex');
        if (actual !== entry.sha256) errors.push(rel + '：credits sha256 不一致');
      } else {
        errors.push(rel + '：credits 缺 sha256');
      }
    }
    add('assets', '背景与插图', errors.length ? 'fail' : warnings.length ? 'warn' : 'pass',
      errors.concat(warnings).join('；') || assets.size + ' 个素材文件与 credits 校验通过');
  }
}

// 4. 时长估算：按 HTTP TTS 实测语速 5.8 字/秒 + 条目间隔，超过 90 秒不可直接渲染。
{
  const speech = (voiceover, ...parts) => voiceover?.trim() || parts.filter(Boolean).join('。');
  const blocks = [speech(script.intro?.voiceover, script.intro?.title, script.intro?.subtitle)];
  for (const item of script.items ?? []) blocks.push(speech(item.voiceover, item.headline, item.summary));
  if (script.outro) blocks.push(speech(script.outro.voiceover, script.outro.text));
  const chars = blocks.join('').replace(/\s/g, '').length;
  const seconds = chars / 5.8 + 2.5 + Math.max(0, (script.items?.length ?? 0) - 1) * 0.7;
  const secText = seconds.toFixed(1) + 's（估算）';
  add('duration', '时长预算', seconds > 95 ? 'fail' : seconds > 90 ? 'warn' : 'pass',
    seconds > 90 ? '预计超过 90 秒：' + secText + '，先压缩口播' : '预计 ' + secText + '，在 90 秒内');
}

// 5. 版式 QA：抽帧检查过并留下 data/qa-<脚本名>.json，passed=true。
{
  const qaPath = path.join(root, 'data', 'qa-' + stem + '.json');
  if (!fs.existsSync(qaPath)) {
    add('layout', '版式验收', 'fail', '缺 data/qa-' + stem + '.json：先抽帧检查并写 QA 记录');
  } else {
    const qa = JSON.parse(fs.readFileSync(qaPath, 'utf8'));
    if (qa.passed !== true) {
      add('layout', '版式验收', 'fail', 'QA 记录 passed 不是 true');
    } else {
      add('layout', '版式验收', 'pass', '已通过 · ' + ((qa.stills?.length ?? 0) + ' 张抽帧') + (qa.notes ? ' · ' + qa.notes : ''));
    }
  }
}

const ready = checks.every((c) => c.status !== 'fail');
const report = {ready, script: stem, scriptPath, checks};
console.log(JSON.stringify(report, null, 2));
process.exitCode = ready ? 0 : 1;
