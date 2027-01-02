// Puts the app for macOS together on Windows, where electron-builder will not: Electron's own app for
// a Mac, with our name, icon, code and resources, signed and packed into a .zip that keeps the modes
// and links a bundle needs. On a Mac electron-builder makes a .dmg with the same content.
//
// The signature is "ad hoc": it says that nothing was changed since, which macOS asks of every
// program on Apple's processors, but not who made it, which takes a paid account with Apple. So
// macOS warns when the app is opened for the first time (README.md says how to go on).
import crypto from 'node:crypto';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { ensureRcodesign, step } from './cross.mjs';
import { fetchVerified, intact } from './download.mjs';
import { repoRoot } from './proc.mjs';
import { readZip, unzipWithLinks, zipFolder } from './zip.mjs';

const appDir = path.join(repoRoot, 'app');
// The modules of electron-builder, as the app has them installed.
const builder = createRequire(path.join(appDir, 'package.json'));

const MACH_O = new Set(['cffaedfe', 'cafebabe']);

/** 0755 for programs, libraries and scripts, 0644 for everything else: Windows keeps no Unix file modes. */
function modeOf(file) {
  const head = Buffer.alloc(4);
  const fd = fs.openSync(file, 'r');
  try {
    fs.readSync(fd, head, 0, 4, 0);
  } finally {
    fs.closeSync(fd);
  }
  return MACH_O.has(head.toString('hex')) || head.toString('latin1', 0, 2) === '#!' ? 0o755 : 0o644;
}

/** The archive of Electron for a Mac with the processor `arch`, checked by the list in its npm package. */
async function electronFor(arch) {
  const { version } = builder('electron/package.json');
  const name = `electron-v${version}-darwin-${arch}.zip`;
  const sha256 = builder('electron/checksums.json')[name];
  const archive = path.join(repoRoot, 'target', 'downloads', name);
  if (!intact(archive, sha256)) {
    const url = `https://github.com/electron/electron/releases/download/v${version}/${name}`;
    console.log(`> download ${url}`);
    await fetchVerified(url, sha256, archive, 900_000);
  }
  return archive;
}

function editPlist(file, edit) {
  const plist = builder('plist');
  const content = plist.parse(fs.readFileSync(file, 'utf8'));
  edit(content);
  fs.writeFileSync(file, plist.build(content));
}

/** Gives Electron's app and its four helpers the name of ours, inside and out. */
function rename(folder, { config, meta }) {
  const name = config.productName;
  const app = path.join(folder, `${name}.app`);
  fs.renameSync(path.join(folder, 'Electron.app'), app);
  const contents = path.join(app, 'Contents');
  editPlist(path.join(contents, 'Info.plist'), (content) => {
    // It names an archive of Electron's own that does not go with the app.
    delete content.ElectronAsarIntegrity;
    Object.assign(content, {
      CFBundleDisplayName: name,
      CFBundleExecutable: name,
      CFBundleIconFile: 'icon.icns',
      CFBundleIdentifier: config.appId,
      CFBundleName: name,
      CFBundleShortVersionString: meta.version,
      CFBundleVersion: meta.version,
      LSApplicationCategoryType: config.mac.category,
      NSHumanReadableCopyright: config.copyright,
    });
  });
  fs.renameSync(path.join(contents, 'MacOS', 'Electron'), path.join(contents, 'MacOS', name));

  const frameworks = path.join(contents, 'Frameworks');
  const helpers = fs.readdirSync(frameworks).filter((entry) => entry.startsWith('Electron Helper'));
  if (helpers.length === 0) throw new Error('the app of Electron has no helpers');
  for (const old of helpers) {
    const suffix = old.slice('Electron Helper'.length, -'.app'.length);
    const helper = `${name} Helper${suffix}`;
    const inside = path.join(frameworks, `${helper}.app`, 'Contents');
    fs.renameSync(path.join(frameworks, old), path.join(frameworks, `${helper}.app`));
    fs.renameSync(path.join(inside, 'MacOS', `Electron Helper${suffix}`), path.join(inside, 'MacOS', helper));
    editPlist(path.join(inside, 'Info.plist'), (content) => {
      // Electron leaves the program out; without it rcodesign takes the folder for no bundle at all.
      content.CFBundleExecutable = helper;
      content.CFBundleDisplayName = helper;
      content.CFBundleIdentifier = `${config.appId}.helper${suffix.replace(/[^A-Za-z]+/g, '.').replace(/\.$/, '')}`;
      content.CFBundleVersion = meta.version;
    });
  }
  return app;
}

/** Copies the code of the app, the data and the staged programs to where electron-builder.yml has them. */
async function fill(resources, { stage, config, work }) {
  fs.rmSync(path.join(resources, 'default_app.asar'));
  fs.rmSync(path.join(resources, 'electron.icns'));
  fs.copyFileSync(path.join(appDir, config.mac.icon), path.join(resources, 'icon.icns'));
  const code = path.join(work, 'code');
  for (const part of ['main', 'preload', 'renderer'])
    fs.cpSync(path.join(appDir, 'out', part), path.join(code, 'out', part), { recursive: true });
  fs.copyFileSync(path.join(appDir, 'package.json'), path.join(code, 'package.json'));
  await builder('@electron/asar').createPackage(code, path.join(resources, 'app.asar'));
  for (const { from, to } of config.extraResources) {
    const source = from.startsWith('../target/dist-stage/')
      ? path.join(stage, from.slice(from.lastIndexOf('/') + 1))
      : path.join(appDir, from);
    fs.cpSync(source, path.join(resources, to), { recursive: true });
  }
}

/** Reads the package back: what must be there, as a program where it is one, under one signature. */
function checkPackage(output, name) {
  const entries = new Map(readZip(output).map((entry) => [entry.name, entry]));
  const contents = `${name}.app/Contents`;
  const programs = [
    `MacOS/${name}`,
    ...['', ' (GPU)', ' (Plugin)', ' (Renderer)'].map(
      (kind) => `Frameworks/${name} Helper${kind}.app/Contents/MacOS/${name} Helper${kind}`,
    ),
    'Resources/bin/chess-host',
    'Resources/engines/fairy-stockfish/fairy-stockfish',
    'Resources/engines/stockfish/stockfish',
    'Resources/engines/pikafish/pikafish',
  ];
  for (const inside of programs) {
    const program = entries.get(`${contents}/${inside}`);
    if (program?.mode !== 0o755) throw new Error(`${output} has no program ${inside}`);
  }
  const texts = [
    'Info.plist',
    'Resources/app.asar',
    'Resources/icon.icns',
    'Resources/engines/fairy-stockfish/Copying.txt',
    'Resources/engines/fairy-stockfish/SOURCE.txt',
    'Resources/engines/stockfish/Copying.txt',
    'Resources/engines/pikafish/pikafish.nnue',
    'Resources/engines/pikafish/NNUE-License.md',
    'Resources/LICENSE.electron.txt',
    'Resources/LICENSES.chromium.html',
  ];
  const sealed = builder('plist').parse(entries.get(`${contents}/_CodeSignature/CodeResources`).data().toString());
  for (const inside of texts) {
    const text = entries.get(`${contents}/${inside}`);
    if (text?.mode !== 0o644) throw new Error(`${output} has no file ${inside}`);
    // Info.plist is sealed in the signature of the program itself.
    if (inside === 'Info.plist') continue;
    const hash = crypto.createHash('sha256').update(text.data()).digest('base64');
    const seal = sealed.files2[inside];
    if (Buffer.from(seal?.hash2 ?? seal).toString('base64') !== hash)
      throw new Error(`the signature of ${output} does not hold for ${inside}`);
  }
  const framework = `${contents}/Frameworks/Electron Framework.framework`;
  if (entries.get(`${framework}/Versions/Current`)?.link !== 'A')
    throw new Error(`${output} lost the links of its frameworks`);
  return entries.size;
}

/**
 * Builds the .zip `output` for a Mac with the processor `arch` out of the built app and the staged
 * programs in `stage`. `config` is the electron-builder configuration, `meta` the package.json of
 * the app. Returns how many files are in it.
 */
export async function buildMacZip({ arch, stage, output, config, meta }) {
  const archive = await electronFor(arch);
  const rcodesign = await ensureRcodesign();
  const work = path.join(repoRoot, 'target', `mac-${arch}`);
  fs.rmSync(work, { recursive: true, force: true });
  const folder = path.join(work, 'electron');
  unzipWithLinks(archive, folder);
  const app = rename(folder, { config, meta });
  const resources = path.join(app, 'Contents', 'Resources');
  await fill(resources, { stage, config, work });
  fs.renameSync(path.join(folder, 'LICENSE'), path.join(resources, 'LICENSE.electron.txt'));
  fs.renameSync(path.join(folder, 'LICENSES.chromium.html'), path.join(resources, 'LICENSES.chromium.html'));
  step(rcodesign, ['sign', app], { timeout: 600_000 });
  console.log(`> zip ${path.basename(output)}`);
  zipFolder(app, output, modeOf);
  const files = checkPackage(output, config.productName);
  fs.rmSync(work, { recursive: true, force: true });
  return files;
}
