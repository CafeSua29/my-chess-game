// Builds the app for Android (app/android) into one .apk. Everything it starts is in the package as a
// "native library", the only files of a package Android lets an app start; ChessHost.java finds them.
import fs from 'node:fs';
import path from 'node:path';
import { androidSdk, buildAndroidHosts } from './android.mjs';
import { step } from './cross.mjs';
import { stageFsf } from './fsf.mjs';
import { appDir, buildPage, copyLicences, dataDir } from './phone.mjs';
import { stagePikafish } from './pikafish.mjs';
import { repoRoot } from './proc.mjs';
import { stageStockfish } from './stockfish.mjs';
import { readZip, zipFolder } from './zip.mjs';

const project = path.join(appDir, 'android');
/** app/android/app/build.gradle takes `lib` and `assets` from here. */
const stageDir = path.join(repoRoot, 'target', 'dist-stage', 'android');
/** Folder of the libraries for each processor. The makers of Stockfish and Pikafish have an Android build
 * for ARM64 only: the app offers their bots where it finds them. */
const FOLDERS = { arm64: 'arm64-v8a', x64: 'x86_64' };
const LIBRARIES = {
  arm64: ['libchess_host.so', 'libfairy_stockfish.so', 'libstockfish.so', 'libpikafish.so', 'libpikafish_nnue.so'],
  x64: ['libchess_host.so', 'libfairy_stockfish.so'],
};

async function stage() {
  const hosts = buildAndroidHosts();
  fs.rmSync(stageDir, { recursive: true, force: true });
  const assets = path.join(stageDir, 'assets');
  const engines = path.join(stageDir, 'engines');
  fs.mkdirSync(assets, { recursive: true });

  await stageStockfish('android', 'arm64', path.join(engines, 'stockfish'));
  await stagePikafish('android', path.join(engines, 'pikafish'));
  for (const [arch, folder] of Object.entries(FOLDERS)) {
    const fsf = path.join(engines, `fairy-stockfish-${arch}`);
    await stageFsf('android', arch, fsf);
    const from = {
      'libchess_host.so': hosts[arch],
      'libfairy_stockfish.so': path.join(fsf, 'fairy-stockfish'),
      'libstockfish.so': path.join(engines, 'stockfish', 'stockfish'),
      'libpikafish.so': path.join(engines, 'pikafish', 'pikafish'),
      'libpikafish_nnue.so': path.join(engines, 'pikafish', 'pikafish.nnue'),
    };
    const libraries = path.join(stageDir, 'lib', folder);
    fs.mkdirSync(libraries, { recursive: true });
    for (const name of LIBRARIES[arch]) fs.copyFileSync(from[name], path.join(libraries, name));
  }
  for (const [folder, engine, ...programs] of [
    ['fairy-stockfish-arm64', 'fairy-stockfish', 'fairy-stockfish'],
    ['stockfish', 'stockfish', 'stockfish'],
    ['pikafish', 'pikafish', 'pikafish', 'pikafish.nnue'],
  ])
    copyLicences(path.join(engines, folder), path.join(assets, 'licences', engine), programs);
  zipFolder(dataDir, path.join(assets, 'data.zip'), () => 0o644);
}

/** What has to be in the package. */
function check(apk) {
  const names = new Set(readZip(apk).map((entry) => entry.name));
  const must = [
    ...Object.entries(FOLDERS).flatMap(([arch, folder]) => LIBRARIES[arch].map((name) => `lib/${folder}/${name}`)),
    'assets/data.zip',
    'assets/public/index.html',
    'assets/public/net.html',
    'assets/licences/fairy-stockfish/Copying.txt',
    'assets/licences/fairy-stockfish/SOURCE.txt',
    'assets/licences/stockfish/Copying.txt',
    'assets/licences/pikafish/NNUE-License.md',
  ];
  const missing = must.filter((name) => !names.has(name));
  if (missing.length > 0) throw new Error(`${apk} lacks ${missing.join(', ')}`);
}

/** Builds the app and returns the path of the .apk. `variant` is "release", or "debug" for the test on
 * a device (app/e2e/android.mjs), which needs to look into the page. */
export async function buildApk(variant) {
  await stage();
  buildPage('android');
  // The wrapper itself instead of its script, which on Windows only a shell can run.
  const java = process.env.JAVA_HOME ? path.join(process.env.JAVA_HOME, 'bin', 'java') : 'java';
  const wrapper = path.join(project, 'gradle', 'wrapper', 'gradle-wrapper.jar');
  const task = variant === 'release' ? 'assembleRelease' : 'assembleDebug';
  step(java, ['-jar', wrapper, '--no-daemon', '--console=plain', task], {
    cwd: project,
    env: { ANDROID_HOME: androidSdk() },
    timeout: 1_800_000,
  });
  const apk = path.join(project, 'app', 'build', 'outputs', 'apk', variant, `app-${variant}.apk`);
  check(apk);
  return apk;
}
