// Keeps the documents usable by a session that reads only a few of them:
//  - every link and anchor between them resolves, and so does every docs/*.md named in code;
//  - every file of docs/ is in docs/index.md, so it can be found without guessing its name;
//  - AGENTS.md and .claude/rules, which load by themselves, and the documents stay small;
//  - CLAUDE.md only imports AGENTS.md, so every agent reads the same instructions;
//  - .cursor/rules is what gen-rules.mjs writes from .claude/rules.
// Usage: npm run docs:check (also a step of npm run check). Rules: .claude/rules/docs.md.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { cursorRules } from './gen-rules.mjs';
import { repoRoot } from './lib/proc.mjs';

const KB = 1024;
/** The largest size of a file, by the first pattern that matches its path. */
const LIMITS = [
  [/^AGENTS\.md$/, 12 * KB],
  [/^\.claude\/rules\//, 16 * KB],
  [/^docs\/history\//, Infinity],
  [/^docs\//, 45 * KB],
];
const CODE_ROOTS = ['crates', 'scripts', 'app/src', 'app/e2e', 'data'];
const CODE = /\.(rs|toml|mjs|mts|ts|tsx|css|yml)$/;
const SKIPPED = new Set(['node_modules', 'target', 'out', 'dist', 'protocol']);

function walk(dir, wanted) {
  const full = path.join(repoRoot, dir);
  if (!fs.existsSync(full)) return [];
  return fs.readdirSync(full, { withFileTypes: true }).flatMap((entry) => {
    const rel = `${dir}/${entry.name}`;
    if (entry.isDirectory()) return SKIPPED.has(entry.name) ? [] : walk(rel, wanted);
    return wanted.test(entry.name) ? [rel] : [];
  });
}

const read = (rel) => fs.readFileSync(path.join(repoRoot, rel), 'utf8');

/** The anchor GitHub gives a heading. */
const slug = (text) =>
  text
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{M}\p{N}\s_-]/gu, '')
    .replace(/\s/g, '-');

/** The text without its code blocks and inline code: what is quoted there is not a link. */
const prose = (text) => text.replace(/^[ \t]*```[\s\S]*?^[ \t]*```/gm, '').replace(/`[^`\n]*`/g, '');

function anchorsOf(text) {
  const seen = new Map();
  const anchors = new Set();
  for (const [, title] of text.replace(/^[ \t]*```[\s\S]*?^[ \t]*```/gm, '').matchAll(/^#{1,6} (.*)$/gm)) {
    const base = slug(title);
    const count = seen.get(base) ?? 0;
    seen.set(base, count + 1);
    anchors.add(count === 0 ? base : `${base}-${count}`);
  }
  return anchors;
}

/** What is wrong with the documents, one line each. */
export function docProblems() {
  const problems = [];
  const documents = [...walk('docs', /\.md$/), ...walk('.claude', /\.md$/), 'AGENTS.md', 'CLAUDE.md', 'README.md'];
  const texts = new Map(documents.map((file) => [file, read(file)]));
  const anchors = new Map();

  const claude = texts.get('CLAUDE.md');
  if (!/^@AGENTS\.md$/m.test(claude) || Buffer.byteLength(claude) > KB)
    problems.push('CLAUDE.md: must be only the line "@AGENTS.md" and a note: instructions go in AGENTS.md');

  const pointers = cursorRules();
  const stale = [...pointers].some(
    ([file, wanted]) => !fs.existsSync(path.join(repoRoot, file)) || read(file) !== wanted,
  );
  if (stale || walk('.cursor/rules', /./).some((file) => !pointers.has(file)))
    problems.push('.cursor/rules: does not match .claude/rules: run "npm run gen:rules"');

  for (const [file, text] of texts) {
    if (text.includes('\r')) problems.push(`${file}: has CRLF line ends, the repository uses LF`);
    const limit = LIMITS.find(([pattern]) => pattern.test(file))?.[1] ?? Infinity;
    const size = Buffer.byteLength(text);
    if (size > limit)
      problems.push(
        `${file}: ${(size / KB).toFixed(1)} KB, more than ${limit / KB} KB: split it by subject (.claude/rules/docs.md)`,
      );

    for (const [, target, anchor] of prose(text).matchAll(/\]\(([^)\s#]*)(?:#([^)\s]*))?\)/g)) {
      if (/^[a-z]+:/i.test(target)) continue;
      const wanted = target ? path.posix.normalize(path.posix.join(path.posix.dirname(file), target)) : file;
      if (!fs.existsSync(path.join(repoRoot, wanted))) {
        problems.push(`${file}: the link to ${target} leads nowhere`);
      } else if (anchor && texts.has(wanted)) {
        if (!anchors.has(wanted)) anchors.set(wanted, anchorsOf(texts.get(wanted)));
        if (!anchors.get(wanted).has(decodeURIComponent(anchor)))
          problems.push(`${file}: ${wanted} has no heading #${anchor}`);
      }
    }
  }

  const code = CODE_ROOTS.flatMap((root) => walk(root, CODE)).map((file) => [file, read(file)]);
  for (const [file, text] of [...texts, ...code]) {
    // The history tells what files were called at the time.
    if (file.startsWith('docs/history/')) continue;
    for (const [named] of text.matchAll(/\bdocs\/[\w/-]+\.md\b/g)) {
      if (!fs.existsSync(path.join(repoRoot, named))) problems.push(`${file}: names ${named}, which does not exist`);
    }
  }

  const index = texts.get('docs/index.md') ?? '';
  for (const file of documents.filter((name) => name.startsWith('docs/') && name !== 'docs/index.md')) {
    const rel = file.slice('docs/'.length);
    // Roadmaps and their histories are listed by the table of docs/roadmap/README.md.
    if (/^(roadmap|history)\//.test(rel)) continue;
    if (!index.includes(`](${rel})`)) problems.push(`${file}: is not in docs/index.md`);
  }
  return [...new Set(problems)];
}

if (
  process.argv[1] &&
  fs.realpathSync.native(process.argv[1]) === fs.realpathSync.native(fileURLToPath(import.meta.url))
) {
  const problems = docProblems();
  for (const problem of problems) console.error(problem);
  console.log(problems.length === 0 ? 'The documents are in order.' : `${problems.length} problems in the documents.`);
  process.exitCode = problems.length === 0 ? 0 : 1;
}
