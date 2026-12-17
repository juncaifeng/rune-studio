#!/usr/bin/env node
/**
 * 标题置信度评估（MVP：规则基线 + 证据锚定）
 *
 * 目标不是预测点击率，而是判断：
 *   1. 标题对正文的承诺，正文兑现了多少
 *   2. 标题有没有卖弄、空转、复述常识
 *
 * 用法：
 *   node scripts/title-score.mjs --script data/x.json --candidates data/titles.json [--json]
 */
import fs from 'node:fs';
import { pathToFileURL } from 'node:url';

const HYPE = [
  '震惊', '必看', '炸裂', '骚操作', '绝了', '颠覆', '王炸', '史上最',
  '不看后悔', '万万没想到', '彻底疯了', '杀疯了', '封神',
];

// 领域常识：命中只扣「信息增量」，不一票否决
const COMMON = [
  { re: /^\s*M4\s*(很|太|真)?(贵|强)/, why: '「M4 强/贵」是已知事实' },
  { re: /DeepSeek.{0,6}(便宜|免费|划算)/, why: '「DeepSeek 便宜」是已知事实' },
  { re: /大模型.{0,4}(很强|厉害)/, why: '泛泛的「模型很强」是常识' },
];

const STOP = new Set(['的', '了', '是', '在', '和', '与', '也', '就', '都', '一个', '这个', '那个']);

const clamp = (x, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, x));
const norm = (s) => s.replace(/\s+/g, '').replace(/[，。！？、；：""''（）()《》【】…—]/g, '');
const lower = (s) => s.toLowerCase();

export function bigrams(text) {
  const s = norm(text);
  const out = new Set();
  for (let i = 0; i < s.length - 1; i += 1) {
    const bg = s.slice(i, i + 2);
    if (!STOP.has(bg)) out.add(bg);
  }
  return out;
}

export function splitSentences(text) {
  return text
    .split(/(?<=[。！？!?\n])/)
    .map((s) => s.trim())
    .filter(Boolean);
}

function dice(a, b) {
  if (a.size === 0 || b.size === 0) return 0;
  let hit = 0;
  for (const x of a) if (b.has(x)) hit += 1;
  return (2 * hit) / (a.size + b.size);
}

function numbers(text) {
  return [...text.matchAll(/\d+(?:\.\d+)?%?/g)].map((m) => m[0]);
}

function latinTokens(text) {
  return [...text.matchAll(/[A-Za-z][A-Za-z0-9.+-]*/g)]
    .map((m) => m[0])
    .filter((t) => t.length >= 2);
}

/** 给标题里的数字/英文实体找证据句 */
export function evidenceFor(title, body) {
  const sentences = splitSentences(body);
  const anchors = [...numbers(title), ...latinTokens(title)];
  const claims = [];
  for (const anchor of anchors) {
    const hit = sentences.find((s) => lower(s).includes(lower(anchor)));
    claims.push({ claim: anchor, evidence: hit ? [hit] : [], supported: Boolean(hit) });
  }
  return claims;
}

export function scoreTitle(title, body) {
  const t = title.trim();
  const bodyBigrams = bigrams(body);
  const titleBigrams = bigrams(t);
  const sentences = splitSentences(body);
  const claims = evidenceFor(t, body);

  // 1. 事实一致：锚点命中 + 标题 bigram 覆盖率
  const anchorTotal = claims.length;
  const anchorHit = claims.filter((c) => c.supported).length;
  const anchorScore = anchorTotal ? anchorHit / anchorTotal : 1;
  const coverage = titleBigrams.size ? dice(titleBigrams, bodyBigrams) : 0;
  const factual = clamp(0.6 * anchorScore + 0.4 * clamp(coverage * 1.8));
  const missingNumbers = claims.filter((c) => /\d/.test(c.claim) && !c.supported);

  // 2. 承诺兑现：问题/悬念是否被正文回答
  const isQuestion = /(怎么|如何|为什么|吗|？|到底|多少|哪)/.test(t);
  const resolution = ['因为', '办法', '做法', '步骤', '第一', '第二', '官方数据', '省', '降', '可以', '结果'];
  const resolutions = resolution.filter((w) => body.includes(w)).length;
  let promise = isQuestion ? clamp(0.25 + resolutions * 0.12) : 0.85;
  if (/(真相|秘密|内幕)/.test(t) && resolutions < 2) promise = Math.min(promise, 0.3);

  // 3. 信息增量：有没有具体动作/数字/结果，而不是只说常识
  const infoSignals = [
    '怎么', '如何', '省', '降', '倍', '区别', '前提', '限制', '效果', '成本',
    '接入', '上线', '新增', '支持', '发布', '更新', '开放', '换成',
  ];
  const signalHits = infoSignals.filter((w) => t.includes(w)).length + (numbers(t).length ? 1 : 0);
  let informativeness = clamp(0.35 + signalHits * 0.12, 0, 0.95);
  const commonHit = COMMON.find((c) => c.re.test(t));
  if (commonHit) informativeness = clamp(informativeness - 0.25);

  // 实体可识别性：正文里是 DeepSeek Flash，标题只写 Flash，读者认不出来
  const aliasPenalty = [];
  if (/DeepSeek[^，。！？]{0,14}Flash/i.test(body) && /Flash/i.test(t) && !/DeepSeek/i.test(t)) {
    aliasPenalty.push('实体不完整');
    informativeness = clamp(informativeness - 0.18);
  }

  // 主语明确性：标题以「订阅/平台/工具」开头，却不说这是谁的
  const ACTORS = /(MiniMax|DeepSeek|M4|Qwen|OpenAI|Anthropic|Claude|Gemini|Google)/i;
  const GENERIC_START = /^(订阅|平台|工具|模型|它|这个)/;
  if (GENERIC_START.test(t) && !ACTORS.test(t) && ACTORS.test(body)) {
    aliasPenalty.push('主语不明');
    informativeness = clamp(informativeness - 0.2);
  }

  // 4. 具体性：数字 / 英文实体 / 限制条件
  const specificity = clamp(
    0.2 +
      Math.min(numbers(t).length, 2) * 0.25 +
      Math.min(new Set(latinTokens(t)).size, 3) * 0.15 +
      (/(前|后|前提|限制|条件|以内|以上|至少)/.test(t) ? 0.1 : 0),
  );

  // 5. 空词/卖弄
  const hypeHits = HYPE.filter((w) => t.includes(w)).length + (t.includes('！') ? 1 : 0);
  const hype = clamp(hypeHits / 2);

  // 6. 文不对题：看标题的词有多少能在正文里找到，而不是对称 dice
  let hit = 0;
  for (const x of titleBigrams) if (bodyBigrams.has(x)) hit += 1;
  const coverageOfTitle = titleBigrams.size ? hit / titleBigrams.size : 1;
  const offTopic = clamp(1 - coverageOfTitle * 1.15);

  // 7. 常识折扣
  const commonPenalty = commonHit ? 0.5 : 0;

  // 长度按平台口径：中文按字，英文按单词（小红书规则），不是按字母
  const cjkCount = (t.match(/[\u4e00-\u9fff]/g) || []).length;
  const wordCount = (t.match(/[A-Za-z][A-Za-z0-9.+-]*/g) || []).length;
  const titleLen = cjkCount + wordCount;
  // 按词贪心折行估算封面行数：一行约 8.8em（106px / 940px）
  const atoms = t.match(/[A-Za-z][A-Za-z0-9.+-]*|\d+(?:\.\d+)?%?|[\u4e00-\u9fff]|[，。！？、；：]/g) || [];
  let lines = 1;
  let used = 0;
  for (const a of atoms) {
    const w = /[A-Za-z]/.test(a) ? a.length * 0.55 : /[\u4e00-\u9fff]/.test(a) ? 1 : 0.5;
    if (used > 0 && used + w > 8.8) {
      lines += 1;
      used = 0;
    }
    used += w;
  }
  const coverTooLong = lines > 2;
  const lengthPenalty = coverTooLong ? 0.1 : titleLen > 20 ? 0.06 : 0;

  const confidence = clamp(
    0.3 * factual +
      0.2 * promise +
      0.15 * informativeness +
      0.1 * specificity +
      0.1 * (1 - offTopic) +
      0.1 * (1 - hype) +
      0.05 * (1 - commonPenalty) -
      lengthPenalty,
  );

  const flags = [];
  if (missingNumbers.length) flags.push('数字无依据');
  if (commonHit) flags.push('常识复述');
  for (const a of aliasPenalty) flags.push(a);
  if (hype > 0) flags.push('空词/卖弄');
  if (promise < 0.6) flags.push('钩子未兑现');
  if (offTopic > 0.5) flags.push('文不对题');
  if (titleLen > 20) flags.push('标题过长');
  if (coverTooLong) flags.push('封面过长');

  const verdict = confidence > 0.75 ? '可发' : confidence > 0.55 ? '备选' : '打回';

  return {
    title: t,
    confidence: Number(confidence.toFixed(3)),
    verdict,
    scores: {
      factual: Number(factual.toFixed(3)),
      promise: Number(promise.toFixed(3)),
      informativeness: Number(informativeness.toFixed(3)),
      specificity: Number(specificity.toFixed(3)),
      offTopic: Number(offTopic.toFixed(3)),
      hype: Number(hype.toFixed(3)),
      commonSensePenalty: commonPenalty,
    },
    flags,
    claims,
    evidence: sentences
      .map((s) => ({ s, score: dice(bigrams(s), titleBigrams) }))
      .sort((a, b) => b.score - a.score)
      .slice(0, 3)
      .map((x) => x.s),
  };
}

export function scriptText(script) {
  const parts = [script.intro?.voiceover, script.outro?.voiceover];
  for (const item of script.items ?? []) {
    parts.push(item.headline, item.summary, item.voiceover);
  }
  return parts.filter(Boolean).join('\n');
}

function main() {
  const args = process.argv.slice(2);
  const get = (k) => {
    const i = args.indexOf(k);
    return i >= 0 ? args[i + 1] : undefined;
  };
  const scriptPath = get('--script');
  const candidatesPath = get('--candidates');
  if (!scriptPath || !candidatesPath) {
    console.error('usage: node scripts/title-score.mjs --script <json> --candidates <json> [--json]');
    process.exit(2);
  }
  const script = JSON.parse(fs.readFileSync(scriptPath, 'utf8'));
  const raw = JSON.parse(fs.readFileSync(candidatesPath, 'utf8'));
  const candidates = (Array.isArray(raw) ? raw : raw.candidates).map((c) =>
    typeof c === 'string' ? c : c.text,
  );
  const body = scriptText(script);
  const EVENT = /(接入|上线|新增|支持|发布|开放|更新)/;
  const leadsWithFact = (t) => EVENT.test(t.slice(0, 12));

  const ranked = candidates
    .map((t) => scoreTitle(t, body))
    .sort((a, b) => b.confidence - a.confidence);

  // 硬伤标题不参与选择：超长、文不对题、数字无依据、空词
  const HARD = ['标题过长', '封面过长', '文不对题', '数字无依据', '空词/卖弄', '实体不完整', '主语不明'];
  const eligible = ranked.filter((r) => !r.flags.some((f) => HARD.includes(f)));
  const pool = eligible.length ? eligible : ranked;

  // 分差在噪声范围内时，事实优先（钩子先说发生了什么）；只影响选择，不改排序
  const nearTie = pool.length > 1 && pool[0].confidence - pool[1].confidence < 0.02;
  const selected = nearTie && leadsWithFact(pool[1].title) && !leadsWithFact(pool[0].title)
    ? pool[1]
    : pool[0];

  if (args.includes('--json')) {
    console.log(JSON.stringify({ bodyChars: body.length, ranked }, null, 2));
    return;
  }
  console.log('rank  conf  verdict  sel  flags                  title');
  ranked.forEach((r, i) => {
    console.log(
      String(i + 1).padStart(4),
      String(r.confidence).padStart(5),
      r.verdict.padEnd(6),
      (r === selected ? '*' : ' ').padEnd(4),
      (r.flags.join(',') || '-').padEnd(22),
      r.title,
    );
  });
  const top = selected;
  console.log('\nSELECTED:', top.title);
  if (nearTie) console.log('  tie-break: 分差 < 0.02，事实优先');
  console.log(
    '  scores:',
    Object.entries(top.scores).map(([k, v]) => k + '=' + v).join(' '),
  );
  if (top.evidence.length) {
    console.log('  evidence:');
    top.evidence.forEach((e) => console.log('   -', e.slice(0, 80)));
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
