// Writes .cursor/rules/*.mdc from .claude/rules/*.md: Cursor attaches each one to the files an agent
// touches, and it points at the rule Claude Code loads by itself. The rules stay in .claude/rules.
// Usage: npm run gen:rules (npm run docs:check fails when the result is out of date).
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { repoRoot } from './lib/proc.mjs';

const RULES = '.claude/rules';
const CURSOR_RULES = '.cursor/rules';

/** The patterns one pattern with {a,b} stands for: Cursor separates patterns with commas. */
const expand = (pattern) => {
  const braces = /\{([^{}]*)\}/.exec(pattern);
  if (!braces) return [pattern];
  return braces[1].split(',').flatMap((part) => expand(pattern.replace(braces[0], () => part)));
};

function cursorRule(name, text) {
  const [, frontmatter, body] = /^---\n([\s\S]*?)\n---\n([\s\S]*)$/.exec(text) ?? [];
  const globs = [...(frontmatter ?? '').matchAll(/^\s+-\s+"(.+)"$/gm)].flatMap(([, pattern]) => expand(pattern));
  const title = /^# (.+)$/m.exec(body ?? '')?.[1];
  if (globs.length === 0 || !title) throw new Error(`${RULES}/${name}.md: needs "paths" and a "# " title`);
  return [
    '---',
    // Quoted: a title may hold ": ", which ends a plain YAML value.
    `description: ${JSON.stringify(title)}`,
    `globs: ${globs.join(',')}`,
    'alwaysApply: false',
    '---',
    '',
    `Trước khi sửa các file này, đọc \`${RULES}/${name}.md\` và làm theo: đó là quy tắc và bẫy của vùng code này.`,
    '',
  ].join('\n');
}

/** Every file of .cursor/rules as it must be: path from the root -> content. */
export function cursorRules() {
  const names = fs.readdirSync(path.join(repoRoot, RULES)).filter((name) => name.endsWith('.md'));
  return new Map(
    names.sort().map((file) => {
      const name = path.basename(file, '.md');
      const text = fs.readFileSync(path.join(repoRoot, RULES, file), 'utf8');
      return [`${CURSOR_RULES}/${name}.mdc`, cursorRule(name, text)];
    }),
  );
}

if (
  process.argv[1] &&
  fs.realpathSync.native(process.argv[1]) === fs.realpathSync.native(fileURLToPath(import.meta.url))
) {
  // A rule that was removed must not leave its pointer behind.
  fs.rmSync(path.join(repoRoot, CURSOR_RULES), { recursive: true, force: true });
  fs.mkdirSync(path.join(repoRoot, CURSOR_RULES), { recursive: true });
  const rules = cursorRules();
  for (const [file, content] of rules) fs.writeFileSync(path.join(repoRoot, file), content);
  console.log(`${rules.size} files written to ${CURSOR_RULES}.`);
}
