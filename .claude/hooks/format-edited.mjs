// PostToolUse hook (Write | Edit): formats the one code file that was just edited, with rustfmt or
// prettier. Data, documents and generated files are left alone. `npm run check` still checks
// everything, so files changed by scripts are not missed.
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import path from 'node:path';

const PRETTIER_ROOTS = [
  'app/src/',
  'app/e2e/',
  'app/eslint.config.mjs',
  'app/electron.vite.config.ts',
  'app/vitest.config.mts',
  'scripts/',
  '.claude/hooks/',
];
const PRETTIER_EXTENSIONS = new Set(['.ts', '.tsx', '.mts', '.mjs', '.css', '.html']);
const GENERATED = 'app/src/shared/protocol/';

const readStdin = async () => {
  let text = '';
  for await (const chunk of process.stdin) text += chunk;
  return text;
};

const main = async () => {
  const payload = JSON.parse(await readStdin());
  const file = payload?.tool_response?.filePath ?? payload?.tool_input?.file_path;
  if (typeof file !== 'string' || !existsSync(file)) return;

  const root = process.env.CLAUDE_PROJECT_DIR ?? process.cwd();
  const relative = path.relative(root, file).split(path.sep).join('/');
  const run = (command, args) => spawnSync(command, args, { cwd: root, stdio: 'inherit', windowsHide: true });

  if (relative.startsWith('crates/') && file.endsWith('.rs')) {
    run('rustfmt', ['--edition', '2024', file]);
    return;
  }
  const inRoot = PRETTIER_ROOTS.some((prefix) => relative.startsWith(prefix)) && !relative.startsWith(GENERATED);
  const prettier = path.join(root, 'app/node_modules/prettier/bin/prettier.cjs');
  if (!inRoot || !PRETTIER_EXTENSIONS.has(path.extname(file)) || !existsSync(prettier)) return;
  run(process.execPath, [prettier, '--write', '--log-level', 'warn', file]);
};

// Formatting must never stand in the way of an edit: whatever goes wrong, exit 0.
main().catch(() => {});
