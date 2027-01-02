// Building the Linux and the macOS packages on Windows ("npm run dist -- --linux --mac",
// docs/dev/environment.md). chess-host is compiled for them by cargo-zigbuild, which links with Zig:
// for Linux against an old glibc, so that the binary starts on every Ubuntu still in use. The tools
// are downloaded into target/tools/ (ignored by git), each checked against a pinned hash; nothing is
// installed system-wide.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fetchVerified, unzip } from './download.mjs';
import { repoRoot, toolEnv } from './proc.mjs';

export const toolsDir = path.join(repoRoot, 'target', 'tools');

const ZIG_VERSION = '0.17.1';
const ZIG = {
  folder: `zig-x86_64-windows-${ZIG_VERSION}`,
  url: `https://ziglang.org/download/${ZIG_VERSION}/zig-x86_64-windows-${ZIG_VERSION}.zip`,
  sha256: 'b03f477a1943673e02aca0f570e8030dffd536ce1f45cbc4d3326ec31159562e',
};
const ZIGBUILD_VERSION = '0.25.1';
const SQUASHFS = {
  folder: 'squashfs-tools-ng-1.3.2-mingw64',
  url: 'https://infraroot.at/pub/squashfs/windows/squashfs-tools-ng-1.3.2-mingw64.zip',
  sha256: '891b1ed46dd856d05e429b01de2c7d86175a4c22478b5a6770f94b9c2100d0f6',
};
const RCODESIGN = {
  folder: 'apple-codesign-0.29.0-x86_64-pc-windows-msvc',
  url: 'https://github.com/indygreg/apple-platform-rs/releases/download/apple-codesign%2F0.29.0/apple-codesign-0.29.0-x86_64-pc-windows-msvc.zip',
  sha256: '54bb500e2da7a8de02fcae0f331d1cac6e6d7173b4281042ff9c528ba3159aaa',
};

/** The Rust target of the Linux package, and the oldest glibc its host may meet (that of Rust itself). */
export const LINUX_TARGET = 'x86_64-unknown-linux-gnu';
const GLIBC = '2.17';

const zigExe = path.join(toolsDir, ZIG.folder, 'zig.exe');
const zigbuildRoot = path.join(toolsDir, `cargo-zigbuild-${ZIGBUILD_VERSION}`);
const zigbuildExe = path.join(zigbuildRoot, 'bin', 'cargo-zigbuild.exe');
const squashfsBin = path.join(toolsDir, SQUASHFS.folder, 'bin');

export function step(command, args, options = {}) {
  console.log(`> ${path.basename(command)} ${args.join(' ')}`);
  // Real executables: no shell, arguments as an array.
  const res = spawnSync(command, args, {
    cwd: options.cwd ?? repoRoot,
    env: toolEnv(options.env),
    stdio: 'inherit',
    windowsHide: true,
    timeout: options.timeout,
  });
  if (res.error) throw new Error(`could not run ${command}: ${res.error.message}`);
  if (res.status !== 0) throw new Error(`${path.basename(command)} failed with exit code ${res.status}`);
}

async function ensureUnzipped(tool, proof) {
  if (fs.existsSync(proof)) return;
  const archive = path.join(toolsDir, `${tool.folder}.zip`);
  console.log(`> download ${tool.url}`);
  await fetchVerified(tool.url, tool.sha256, archive, 600_000);
  // A folder left by an unpacking that was cut short would pass for a whole one.
  fs.rmSync(path.join(toolsDir, tool.folder), { recursive: true, force: true });
  unzip(archive, toolsDir);
  fs.rmSync(archive, { force: true });
  if (!fs.existsSync(proof)) throw new Error(`${tool.url} does not hold ${path.relative(toolsDir, proof)}`);
}

/** gensquashfs and rdsquashfs for Windows (squashfs-tools-ng): they write and read the image inside an AppImage. */
export async function ensureSquashfsTools() {
  await ensureUnzipped(SQUASHFS, path.join(squashfsBin, 'gensquashfs.exe'));
  return {
    gensquashfs: path.join(squashfsBin, 'gensquashfs.exe'),
    rdsquashfs: path.join(squashfsBin, 'rdsquashfs.exe'),
  };
}

/** Zig for Windows: it is also a C++ compiler for macOS (fsf-build.mjs). */
export async function ensureZig() {
  await ensureUnzipped(ZIG, zigExe);
  return zigExe;
}

/** rcodesign for Windows: signs an app of macOS without a Mac. */
export async function ensureRcodesign() {
  const program = path.join(toolsDir, RCODESIGN.folder, 'rcodesign.exe');
  await ensureUnzipped(RCODESIGN, program);
  return program;
}

/** Compiles the release chess-host for the Rust target `target` and returns the path of the binary. */
async function zigbuildHost(target, suffix, env) {
  await ensureZig();
  if (!fs.existsSync(zigbuildExe)) {
    step('cargo', ['install', 'cargo-zigbuild', '--locked', '--version', ZIGBUILD_VERSION, '--root', zigbuildRoot], {
      timeout: 1_800_000,
    });
  }
  step('rustup', ['target', 'add', target], { timeout: 600_000 });
  step(zigbuildExe, ['zigbuild', '--release', '-p', 'chess-host', '--target', `${target}${suffix}`], {
    env: { CARGO_ZIGBUILD_ZIG_PATH: zigExe, ...env },
    timeout: 3_600_000,
  });
  return path.join(repoRoot, 'target', target, 'release', 'chess-host');
}

/** Compiles the release chess-host for Linux and returns the path of the binary. Throws when it fails. */
export const buildLinuxHost = () => zigbuildHost(LINUX_TARGET, `.${GLIBC}`, {});

/** The same for a Mac with the processor `arch` ("arm64" or "x64"). */
export const buildMacHost = (arch) =>
  zigbuildHost(`${arch === 'arm64' ? 'aarch64' : 'x86_64'}-apple-darwin`, '', { MACOSX_DEPLOYMENT_TARGET: '13.0' });
