// Clean-code rules and the boundaries of the architecture (.claude/rules/clean-code.md, react.md).
// Run from the root of the repository by scripts/lint.mjs, which also lints scripts/ with it, so
// every pattern starts with **/.
import { defineConfig, globalIgnores } from 'eslint/config';
import react from 'eslint-plugin-react';
import reactHooks from 'eslint-plugin-react-hooks';
import tseslint from 'typescript-eslint';

const RENDERER = '**/src/renderer/src';
const NODE = {
  group: ['node:*', 'electron', 'electron/*'],
  message: 'The renderer has no Node and no Electron: go through window.chess (src/preload).',
};
const MAIN = {
  group: ['**/main/**', '**/preload/*', '!**/preload/api'],
  message: 'The renderer talks to main through src/shared/ipc.ts and the preload only.',
};
const APP = { group: ['**/app/*'], message: 'Only main.tsx imports the shell of the app.' };
const FEATURES = {
  group: ['**/features/**'],
  message: 'shared/ serves every feature, so it depends on none: move the code here, or into the feature.',
};

const restrict = (...patterns) => ({ 'no-restricted-imports': ['error', { patterns }] });

export default defineConfig(
  globalIgnores(['**/node_modules', '**/out', '**/dist', '**/src/shared/protocol', '**/target', '**/engines']),
  tseslint.configs.recommended,
  {
    files: ['**/*.{ts,tsx,mts}'],
    rules: {
      '@typescript-eslint/no-explicit-any': 'error',
      '@typescript-eslint/no-non-null-assertion': 'error',
      '@typescript-eslint/no-unused-vars': [
        'error',
        { argsIgnorePattern: '^_', varsIgnorePattern: '^_', caughtErrorsIgnorePattern: '^_' },
      ],
      // What went wrong may be said; prints left from debugging may not.
      'no-console': ['error', { allow: ['warn', 'error'] }],
      eqeqeq: ['error', 'always', { null: 'ignore' }],
    },
  },
  // In a test a wrong `!` is a failing test, which is what it is for. In the app it is a blank page.
  { files: ['**/*.test.ts', '**/testing*.ts'], rules: { '@typescript-eslint/no-non-null-assertion': 'off' } },
  // What Electron loads by itself is CommonJS, as the preload of the app is once it is built.
  { files: ['**/*.cjs'], rules: { '@typescript-eslint/no-require-imports': 'off' } },
  // A switch over a union names every member: this needs the types of the project.
  {
    files: ['**/src/**/*.{ts,tsx}'],
    languageOptions: {
      parserOptions: {
        project: ['./tsconfig.node.json', './tsconfig.web.json', './tsconfig.mobile.json'],
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      '@typescript-eslint/switch-exhaustiveness-check': ['error', { considerDefaultExhaustiveForUnions: true }],
    },
  },
  {
    files: ['**/*.tsx'],
    extends: [react.configs.flat.recommended, react.configs.flat['jsx-runtime']],
    settings: { react: { version: 'detect' } },
    rules: { 'react/prop-types': 'off', 'react/no-unescaped-entities': 'off' },
  },
  {
    files: [`${RENDERER}/**/*.{ts,tsx}`],
    plugins: { 'react-hooks': reactHooks },
    rules: { 'react-hooks/rules-of-hooks': 'error', 'react-hooks/exhaustive-deps': 'error', ...restrict(NODE, MAIN) },
  },
  { files: [`${RENDERER}/features/**/*.{ts,tsx}`], rules: restrict(NODE, MAIN, APP) },
  { files: [`${RENDERER}/shared/**/*.{ts,tsx}`], rules: restrict(NODE, MAIN, APP, FEATURES) },
  {
    files: ['**/src/shared/**/*.ts'],
    ignores: ['**/src/renderer/**'],
    rules: restrict(NODE, {
      group: ['**/main/**', '**/renderer/**', '**/preload/**'],
      message: 'src/shared is used by every process, so it depends on none.',
    }),
  },
);
