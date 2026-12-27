// Puts the AppImage together on Windows, where electron-builder cannot: its mksquashfs only runs on
// Linux and macOS. The result has the parts electron-builder would have put in on Linux: the same
// start script (taken from its code), the same runtime (the pinned toolset it downloads), a desktop
// entry and icons. Windows keeps no Unix file modes, so every file gets its mode here, by what it is.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { ensureSquashfsTools } from './cross.mjs';
import { repoRoot } from './proc.mjs';

const appDir = path.join(repoRoot, 'app');
// The modules of electron-builder, as the app has them installed.
const builder = createRequire(path.join(appDir, 'package.json'));

const ELF = Buffer.from([0x7f, 0x45, 0x4c, 0x46]);

/** 0755 for programs, libraries and scripts, 0644 for everything else. */
function modeOf(file) {
  const head = Buffer.alloc(4);
  const fd = fs.openSync(file, 'r');
  try {
    fs.readSync(fd, head, 0, 4, 0);
  } finally {
    fs.closeSync(fd);
  }
  return head.equals(ELF) || head.toString('latin1', 0, 2) === '#!' ? '0755' : '0644';
}

/** A path inside the image, the way a pack file of gensquashfs wants it. */
function quoted(inside) {
  return `"/${inside.replace(/[\\"]/g, '\\$&')}"`;
}

/** Lines of the pack file for everything under `from`, placed at `inside` of the image. */
function linesFor(from, inside, packDir, lines) {
  for (const entry of fs.readdirSync(from, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
    const source = path.join(from, entry.name);
    const target = inside ? `${inside}/${entry.name}` : entry.name;
    if (entry.isSymbolicLink()) {
      lines.push(`slink ${quoted(target)} 0777 0 0 ${fs.readlinkSync(source).replaceAll('\\', '/')}`);
    } else if (entry.isDirectory()) {
      lines.push(`dir ${quoted(target)} 0755 0 0`);
      linesFor(source, target, packDir, lines);
    } else {
      const location = path.relative(packDir, source).replaceAll('\\', '/');
      // The location is the rest of the line as it stands; a line break in it would start another entry.
      if (/[\r\n]/.test(location) || location !== location.trim()) throw new Error(`cannot pack a file with this name: ${source}`);
      lines.push(`file ${quoted(target)} ${modeOf(source)} 0 0 ${location}`);
    }
  }
}

function tool(command, args) {
  const res = spawnSync(command, args, { encoding: 'utf8', windowsHide: true, timeout: 900_000, maxBuffer: 64 * 1024 * 1024 });
  if (res.error) throw new Error(`could not run ${command}: ${res.error.message}`);
  if (res.status !== 0) throw new Error(`${path.basename(command)} failed with exit code ${res.status}: ${res.stderr}`);
  return res.stdout;
}

/**
 * Builds `output` from the unpacked Linux app in `unpacked` (what "electron-builder --linux dir"
 * leaves). `config` is the electron-builder configuration, `meta` the package.json of the app.
 */
export async function buildAppImage({ unpacked, output, config, meta }) {
  const { getAppImageTools } = builder('app-builder-lib/out/toolsets/linux');
  const { generateAppRunScript } = builder('app-builder-lib/out/targets/appimage/appImageUtil');
  const { Arch } = builder('builder-util');

  const executable = config.linux?.executableName;
  const toolset = config.toolsets?.appimage;
  if (!executable) throw new Error('electron-builder.yml must name linux.executableName');
  if (!toolset || toolset === '0.0.0') throw new Error('electron-builder.yml must name toolsets.appimage (the runtime that needs no libfuse2)');
  if (!fs.existsSync(path.join(unpacked, executable))) throw new Error(`${unpacked} has no program "${executable}"`);

  // Generated files go next to the unpacked app; the pack file names both by paths relative to here.
  const packDir = path.dirname(unpacked);
  const stage = path.join(packDir, 'linux-appimage');
  fs.rmSync(stage, { recursive: true, force: true });
  fs.mkdirSync(stage, { recursive: true });

  const lines = [];
  const add = (inside, mode, text) => {
    const file = path.join(stage, ...inside.split('/'));
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, text);
    lines.push(`file ${quoted(inside)} ${mode} 0 0 ${path.relative(packDir, file).replaceAll('\\', '/')}`);
  };

  const desktopFile = `${executable}.desktop`;
  add('AppRun', '0755', generateAppRunScript({
    DesktopFileName: desktopFile,
    ExecutableName: executable,
    ProductName: config.productName,
    ProductFilename: config.productName,
    ResourceName: `appimagekit-${executable}`,
  }));
  add(desktopFile, '0644', [
    '[Desktop Entry]',
    `Name=${config.productName}`,
    'Exec=AppRun %U',
    'Terminal=false',
    'Type=Application',
    `Icon=${executable}`,
    `StartupWMClass=${config.productName}`,
    `X-AppImage-Version=${meta.version}`,
    `Comment=${meta.description}`,
    `Categories=${config.linux?.category ?? 'Utility'};`,
    '',
  ].join('\n'));

  // electron-builder's own icons, as it uses them when the app brings none.
  const iconDir = path.join(path.dirname(builder.resolve('app-builder-lib/package.json')), 'templates', 'icons', 'electron-linux');
  const sizes = fs.readdirSync(iconDir).map((name) => /^(\d+)x\1\.png$/.exec(name)).filter(Boolean).map((found) => Number(found[1])).sort((a, b) => a - b);
  if (sizes.length === 0) throw new Error(`no icons in ${iconDir}`);
  const iconAt = (size) => `usr/share/icons/hicolor/${size}x${size}/apps/${executable}.png`;
  for (const size of sizes) add(iconAt(size), '0644', fs.readFileSync(path.join(iconDir, `${size}x${size}.png`)));
  const largest = iconAt(sizes[sizes.length - 1]);
  lines.push(`slink ${quoted(`${executable}.png`)} 0777 0 0 ${largest}`, `slink ${quoted('.DirIcon')} 0777 0 0 ${largest}`);

  const { runtime, runtimeLibraries } = await getAppImageTools(toolset, Arch.x64);
  for (const name of fs.readdirSync(runtimeLibraries).sort()) {
    const source = path.join(runtimeLibraries, name);
    // "libX.so.1" is a link to "libX.so.1.0.0": kept as one, also where Windows unpacked it as a copy.
    const full = fs.readdirSync(runtimeLibraries).find((other) => other !== name && other.startsWith(`${name}.`));
    if (fs.lstatSync(source).isSymbolicLink() || full) lines.push(`slink ${quoted(`usr/lib/${name}`)} 0777 0 0 ${full ?? fs.readlinkSync(source)}`);
    else add(`usr/lib/${name}`, '0755', fs.readFileSync(source));
  }

  linesFor(unpacked, '', packDir, lines);
  // The sandbox helper only works when root owns it with the setuid bit, which no AppImage can give
  // it. AppRun starts the app without that sandbox where the other one (user namespaces) is closed.
  const packFile = path.join(stage, 'pack.txt');
  fs.writeFileSync(packFile, `${lines.join('\n')}\n`);

  const { gensquashfs, rdsquashfs } = await ensureSquashfsTools();
  const image = path.join(stage, 'image.squashfs');
  const now = Math.floor(Date.now() / 1000);
  console.log(`> gensquashfs (${lines.length} entries)`);
  tool(gensquashfs, ['--pack-file', packFile, '--pack-dir', packDir, '--compressor', 'zstd', '--defaults', `mtime=${now}`, '--all-root', '--force', '--quiet', image]);

  // Read it back with the other program: what must be there, with the modes Linux needs to start it.
  const listing = tool(rdsquashfs, ['--describe', image]);
  const packed = new Map(listing.split(/\r?\n/).map((line) => /^(\w+) "?\/?(.*?)"? (0\d{3}) \d+ \d+/.exec(line)).filter(Boolean).map((found) => [found[2], { kind: found[1], mode: found[3] }]));
  const must = [
    ['AppRun', '0755'],
    [executable, '0755'],
    ['resources/bin/chess-host', '0755'],
    ['resources/engines/fairy-stockfish/fairy-stockfish', '0755'],
    ['resources/engines/fairy-stockfish/Copying.txt', '0644'],
    ['resources/engines/stockfish/stockfish', '0755'],
    ['resources/engines/stockfish/Copying.txt', '0644'],
    ['resources/engines/pikafish/pikafish', '0755'],
    ['resources/engines/pikafish/pikafish.nnue', '0644'],
    ['resources/engines/pikafish/NNUE-License.md', '0644'],
    ['resources/app.asar', '0644'],
    [desktopFile, '0644'],
  ];
  for (const [inside, mode] of must) {
    const found = packed.get(inside);
    if (!found || found.kind !== 'file' || found.mode !== mode) throw new Error(`the image has ${inside} as ${JSON.stringify(found)}, expected a file with mode ${mode}`);
  }
  if (packed.get('.DirIcon')?.kind !== 'slink') throw new Error('the image has no .DirIcon link');

  // An AppImage is the runtime (an ELF program that mounts what follows it) and then the image.
  const out = fs.openSync(output, 'w');
  try {
    fs.writeSync(out, fs.readFileSync(runtime));
    const input = fs.openSync(image, 'r');
    try {
      const chunk = Buffer.alloc(8 * 1024 * 1024);
      for (let read = fs.readSync(input, chunk); read > 0; read = fs.readSync(input, chunk)) fs.writeSync(out, chunk, 0, read);
    } finally {
      fs.closeSync(input);
    }
  } finally {
    fs.closeSync(out);
  }
  fs.rmSync(stage, { recursive: true, force: true });
  return { entries: packed.size };
}
