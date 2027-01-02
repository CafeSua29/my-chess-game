// The tools of Android (docs/dev/packaging.md): where its SDK is, and the compiler of its NDK for
// the programs of the app (chess-host here, Fairy-Stockfish in fsf-build.mjs).
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { step } from './cross.mjs';
import { isWindows, repoRoot } from './proc.mjs';

const NDK_VERSION = '29.0.14206865';
/** The oldest Android the app runs on (minSdkVersion in app/android/variables.gradle). */
const ANDROID_API = 26;

function sdkPlaces() {
  if (isWindows) return [path.join(process.env.LOCALAPPDATA ?? '', 'Android', 'Sdk')];
  return [path.join(os.homedir(), 'Library', 'Android', 'sdk'), path.join(os.homedir(), 'Android', 'Sdk')];
}

/** The folder of the Android SDK. Throws when there is none. */
export function androidSdk() {
  const named = process.env.ANDROID_HOME ?? process.env.ANDROID_SDK_ROOT;
  const found = (named ? [named] : sdkPlaces()).find((place) => fs.existsSync(place));
  if (!found) throw new Error('the Android SDK was not found: see docs/dev/packaging.md');
  return found;
}

/** The processors the app has programs for: phones, and Android on a computer (emulators, Chromebooks). */
const TARGETS = { arm64: 'aarch64-linux-android', x64: 'x86_64-linux-android' };

/** clang of the NDK, with the option that makes it compile for Android on `arch`. */
export function androidClang(arch) {
  const ndk = path.join(androidSdk(), 'ndk', NDK_VERSION);
  // The folder is called x86_64 on a Mac with Apple's processor too: its programs hold both.
  const system = { win32: 'windows', darwin: 'darwin' }[process.platform] ?? 'linux';
  const bin = path.join(ndk, 'toolchains', 'llvm', 'prebuilt', `${system}-x86_64`, 'bin');
  const command = path.join(bin, `clang++${isWindows ? '.exe' : ''}`);
  if (!fs.existsSync(command)) throw new Error(`the Android NDK ${NDK_VERSION} was not found at ${ndk}`);
  return { bin, command, args: [`--target=${TARGETS[arch]}${ANDROID_API}`] };
}

/** Compiles the release chess-host for Android and returns where it is for each of `TARGETS`. */
export function buildAndroidHosts() {
  const { bin } = androidClang('arm64');
  const targets = Object.values(TARGETS);
  // rustc links through these scripts of the NDK, which name the system and the processor.
  const linkers = targets.map((target) => [
    `CARGO_TARGET_${target.toUpperCase().replaceAll('-', '_')}_LINKER`,
    path.join(bin, `${target}${ANDROID_API}-clang${isWindows ? '.cmd' : ''}`),
  ]);
  step('rustup', ['target', 'add', ...targets], { timeout: 600_000 });
  // One command for all: cargo compiles for them side by side.
  step('cargo', ['build', '--release', '-p', 'chess-host', ...targets.flatMap((target) => ['--target', target])], {
    env: Object.fromEntries(linkers),
    timeout: 3_600_000,
  });
  return Object.fromEntries(
    Object.entries(TARGETS).map(([arch, target]) => [
      arch,
      path.join(repoRoot, 'target', target, 'release', 'chess-host'),
    ]),
  );
}
