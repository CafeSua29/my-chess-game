// PreToolUse hook: stops the two mistakes that cost a session the most. Exit code 2 refuses the
// call and shows the reason to Claude.
//  - Editing app/src/shared/protocol/: it is generated from Rust and wiped by every gen:types.
//  - Running, in the foreground, a command that never ends by itself.
import path from 'node:path';

const GENERATED = 'app/src/shared/protocol/';
const NEVER_ENDS = [
  /^npm run dev\b/,
  /^(npx )?electron-vite (dev|preview)\b/,
  /^node \S*scripts[\\/]dev\.mjs\b/,
  /^(cargo run\b.*\s)?\S*chess-cli(\.exe)?(\s(.*\s)?--)?\s+play\b/,
];

const readStdin = async () => {
  let text = '';
  for await (const chunk of process.stdin) text += chunk;
  return text;
};

/** The commands of a line without their quoted parts: text that is searched for or printed does not run. */
const commandsIn = (line) =>
  line
    .replace(/'[^']*'|"[^"]*"/g, '""')
    .split(/[;&|\n(){}]+/)
    .map((part) => part.trim());

const neverEnds = (line) => commandsIn(line).some((command) => NEVER_ENDS.some((pattern) => pattern.test(command)));

const refusal = ({ tool_input: input = {} }) => {
  if (typeof input.file_path === 'string') {
    const root = process.env.CLAUDE_PROJECT_DIR ?? process.cwd();
    const relative = path.relative(root, input.file_path).split(path.sep).join('/');
    if (relative.toLowerCase().startsWith(GENERATED)) {
      return `${GENERATED} is generated from the Rust types: change those, then run "npm run gen:types".`;
    }
  }
  if (typeof input.command === 'string' && !input.run_in_background && neverEnds(input.command)) {
    return 'This command never ends by itself. Check with "npm run check", "npm run host:smoke" or "npm run e2e", or run it in the background.';
  }
  return null;
};

const main = async () => {
  const reason = refusal(JSON.parse(await readStdin()));
  if (reason) {
    console.error(reason);
    process.exitCode = 2;
  }
};

// A guard that breaks must not block the work.
main().catch(() => {});
