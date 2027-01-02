// Puts the .deb package together (for Debian, Ubuntu and what is based on them). electron-builder makes
// one with fpm, a Ruby program that does not run on Windows; the format is simple enough to write here,
// the same way on both systems: an "ar" archive of a version file and two tar archives, one with what
// dpkg has to know and one with the files. The finished file is read back before it counts as made.
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { Readable } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import zlib from 'node:zlib';
import { appIcons, desktopEntry, modeOf } from './linux.mjs';

const BLOCK = 512;
const CHUNK = 4 * 1024 * 1024;

// The packages of the libraries Electron is linked with. Ubuntu 24.04 and Debian 13 renamed some of them
// (their time_t has 64 bits); either name will do.
const DEPENDS = [
  'libc6',
  'libgcc-s1',
  'libgtk-3-0t64 | libgtk-3-0',
  'libglib2.0-0t64 | libglib2.0-0',
  'libnss3',
  'libnspr4',
  'libasound2t64 | libasound2',
  'libatk1.0-0t64 | libatk1.0-0',
  'libatk-bridge2.0-0t64 | libatk-bridge2.0-0',
  'libatspi2.0-0t64 | libatspi2.0-0',
  'libcups2t64 | libcups2',
  'libdbus-1-3',
  'libgbm1',
  'libexpat1',
  'libcairo2',
  'libpango-1.0-0',
  'libudev1',
  'libx11-6',
  'libxcb1',
  'libxcomposite1',
  'libxdamage1',
  'libxext6',
  'libxfixes3',
  'libxkbcommon0',
  'libxrandr2',
];

const COPYRIGHT = `Fog Chess comes with programs and libraries of others, each under its own licence:

* Electron, Chromium and what they contain:
  /opt/fog-chess/LICENSE.electron.txt, /opt/fog-chess/LICENSES.chromium.html
* Fairy-Stockfish (GPL-3), a program of its own that the game talks to:
  /opt/fog-chess/resources/engines/fairy-stockfish/Copying.txt, source code: SOURCE.txt next to it
* Stockfish (GPL-3), likewise:
  /opt/fog-chess/resources/engines/stockfish/Copying.txt, source code: SOURCE.txt next to it
* Pikafish (GPL-3; its network is not for commercial use), likewise:
  /opt/fog-chess/resources/engines/pikafish/Copying.txt and NNUE-License.md, source code: SOURCE.txt
  next to them
`;

/** The 512 bytes in front of an entry of a tar archive, in the GNU flavour that dpkg-deb writes too. */
function tarHeader({ name, mode, size, type, link = '', mtime }) {
  const head = Buffer.alloc(BLOCK);
  const octal = (value, offset, length) =>
    head.write(`${value.toString(8).padStart(length - 1, '0')}\0`, offset, 'latin1');
  head.write(name, 0, 100, 'utf8');
  octal(mode, 100, 8);
  octal(0, 108, 8);
  octal(0, 116, 8);
  octal(size, 124, 12);
  octal(mtime, 136, 12);
  // The sum of all bytes, with blanks where it goes itself.
  head.write('        ', 148, 'latin1');
  head.write(type, 156, 'latin1');
  head.write(link, 157, 100, 'utf8');
  head.write('ustar  \0', 257, 'latin1');
  head.write('root', 265, 'latin1');
  head.write('root', 297, 'latin1');
  head.write(`${sumOf(head).toString(8).padStart(6, '0')}\0 `, 148, 'latin1');
  return head;
}

function sumOf(head) {
  return head.reduce((sum, byte) => sum + byte, 0);
}

function padding(size) {
  return Buffer.alloc((BLOCK - (size % BLOCK)) % BLOCK);
}

function* bytesOf(file) {
  const fd = fs.openSync(file, 'r');
  try {
    for (;;) {
      const chunk = Buffer.allocUnsafe(CHUNK);
      const read = fs.readSync(fd, chunk);
      if (read === 0) return;
      yield chunk.subarray(0, read);
    }
  } finally {
    fs.closeSync(fd);
  }
}

const TYPES = { dir: '5', file: '0', link: '2' };

/** The bytes of a tar archive of `entries`: `{ name, type: 'dir' | 'file' | 'link', mode, data | source | link }`. */
function* tarOf(entries, mtime) {
  for (const entry of entries) {
    const name = entry.type === 'dir' ? `${entry.name}/` : entry.name;
    // A name too long for the header goes in front, as an entry of its own.
    for (const [text, type] of [
      [entry.link ?? '', 'K'],
      [name, 'L'],
    ]) {
      if (Buffer.byteLength(text) < 100) continue;
      const long = Buffer.from(`${text}\0`, 'utf8');
      yield tarHeader({ name: '././@LongLink', mode: 0o644, size: long.length, type, mtime: 0 });
      yield long;
      yield padding(long.length);
    }
    const size = entry.source ? fs.statSync(entry.source).size : (entry.data?.length ?? 0);
    yield tarHeader({ name, mode: entry.mode, size, type: TYPES[entry.type], link: entry.link, mtime });
    let written = 0;
    for (const chunk of entry.source ? bytesOf(entry.source) : [entry.data ?? Buffer.alloc(0)]) {
      written += chunk.length;
      yield chunk;
    }
    if (written !== size) throw new Error(`${entry.name} changed while it was packed`);
    yield padding(size);
  }
  yield Buffer.alloc(2 * BLOCK);
}

/** Adds an entry for everything under the folder `from`, placed at `inside` of the package. */
function addFolder(from, inside, entries) {
  for (const item of fs.readdirSync(from, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
    const source = path.join(from, item.name);
    const name = `${inside}/${item.name}`;
    if (item.isSymbolicLink()) {
      entries.push({ name, type: 'link', mode: 0o777, link: fs.readlinkSync(source).replaceAll('\\', '/') });
    } else if (item.isDirectory()) {
      entries.push({ name, type: 'dir', mode: 0o755 });
      addFolder(source, name, entries);
    } else {
      entries.push({ name, type: 'file', mode: modeOf(source), source });
    }
  }
}

function md5Of(entry) {
  const hash = createHash('md5');
  for (const chunk of entry.source ? bytesOf(entry.source) : [entry.data]) hash.update(chunk);
  return hash.digest('hex');
}

/** The entries of a tar archive in memory, by their names: `{ type, mode, link, data }`. */
function readTar(tar) {
  const found = new Map();
  let long = null;
  for (let at = 0; at + BLOCK <= tar.length && tar[at] !== 0;) {
    const head = Buffer.from(tar.subarray(at, at + BLOCK));
    const text = (offset, length) => head.toString('utf8', offset, offset + length).split('\0')[0];
    const [sum, size, type] = [Number.parseInt(text(148, 8), 8), Number.parseInt(text(124, 12), 8), text(156, 1)];
    head.write('        ', 148, 'latin1');
    if (sumOf(head) !== sum) throw new Error(`the tar entry at ${at} is damaged`);
    const data = tar.subarray(at + BLOCK, at + BLOCK + size);
    at += BLOCK + size + padding(size).length;
    if (type === 'L') {
      long = data.toString('utf8').split('\0')[0];
      continue;
    }
    found.set(long ?? text(0, 100), { type, mode: Number.parseInt(text(100, 8), 8), link: text(157, 100), data });
    long = null;
  }
  return found;
}

/** Reads a .deb: the entries of its two archives. */
export function readDeb(file) {
  const whole = fs.readFileSync(file);
  if (whole.toString('latin1', 0, 8) !== '!<arch>\n') throw new Error(`${file} is not an ar archive`);
  const members = new Map();
  for (let at = 8; at + 60 <= whole.length;) {
    const size = Number(whole.toString('latin1', at + 48, at + 58));
    if (whole.toString('latin1', at + 58, at + 60) !== '`\n') throw new Error(`${file} is damaged at ${at}`);
    members.set(whole.toString('latin1', at, at + 16).trim(), whole.subarray(at + 60, at + 60 + size));
    at += 60 + size + (size % 2);
  }
  const names = [...members.keys()].join(' ');
  if (names !== 'debian-binary control.tar.gz data.tar.gz') throw new Error(`${file} holds "${names}"`);
  const [control, data] = ['control.tar.gz', 'data.tar.gz'].map((name) => readTar(zlib.gunzipSync(members.get(name))));
  return { control, data };
}

/**
 * Builds `output` from the unpacked Linux app in `unpacked` (what "electron-builder --linux dir"
 * leaves). `config` is the electron-builder configuration, `meta` the package.json of the app.
 */
export async function buildDeb({ unpacked, output, config, meta }) {
  const name = config.linux?.executableName;
  if (!name) throw new Error('electron-builder.yml must name linux.executableName');
  if (!fs.existsSync(path.join(unpacked, name))) throw new Error(`${unpacked} has no program "${name}"`);
  const mtime = Math.floor(Date.now() / 1000);
  const home = `./opt/${name}`;

  const entries = [];
  const file = (inside, data) => entries.push({ name: inside, type: 'file', mode: 0o644, data: Buffer.from(data) });
  const dirs = (inside) => {
    const parts = inside.split('/');
    for (let count = 2; count <= parts.length; count++) {
      const dir = parts.slice(0, count).join('/');
      if (!entries.some((entry) => entry.name === dir)) entries.push({ name: dir, type: 'dir', mode: 0o755 });
    }
  };
  entries.push({ name: '.', type: 'dir', mode: 0o755 });
  dirs(home);
  addFolder(unpacked, home, entries);
  // Chromium's sandbox helper belongs to root with the setuid bit: where the system closes the other
  // way (user namespaces, as Ubuntu does since 23.10), the app would not start without it.
  const helper = entries.find((entry) => entry.name === `${home}/chrome-sandbox`);
  if (!helper) throw new Error(`${unpacked} has no chrome-sandbox`);
  helper.mode = 0o4755;
  dirs('./usr/bin');
  entries.push({ name: `./usr/bin/${name}`, type: 'link', mode: 0o777, link: `/opt/${name}/${name}` });
  dirs('./usr/share/applications');
  file(`./usr/share/applications/${name}.desktop`, desktopEntry({ config, meta, exec: `/opt/${name}/${name} %U` }));
  for (const icon of appIcons()) {
    const dir = `./usr/share/icons/hicolor/${icon.size}x${icon.size}/apps`;
    dirs(dir);
    file(`${dir}/${name}.png`, fs.readFileSync(icon.file));
  }
  dirs(`./usr/share/doc/${name}`);
  file(`./usr/share/doc/${name}/copyright`, COPYRIGHT);

  const files = entries.filter((entry) => entry.type === 'file');
  const size = files.reduce(
    (sum, entry) => sum + Math.ceil((entry.source ? fs.statSync(entry.source).size : entry.data.length) / 1024),
    entries.length,
  );
  const control = [
    `Package: ${name}`,
    `Version: ${meta.version}`,
    'Architecture: amd64',
    // dpkg wants an address; the game has none.
    `Maintainer: ${config.productName} <noreply@fogchess.invalid>`,
    `Installed-Size: ${size}`,
    `Depends: ${DEPENDS.join(', ')}`,
    'Section: games',
    'Priority: optional',
    `Description: ${meta.description.replace(/\.$/, '')}`,
    '',
  ].join('\n');
  const sums = files.map((entry) => `${md5Of(entry)}  ${entry.name.slice(2)}\n`).join('');

  // The archive of the files goes to the disk first: its size stands in front of it in the package.
  const packed = `${output}.data`;
  try {
    await pipeline(Readable.from(tarOf(entries, mtime)), zlib.createGzip({ level: 6 }), fs.createWriteStream(packed));
    const about = [
      { name: '.', type: 'dir', mode: 0o755 },
      { name: './control', type: 'file', mode: 0o644, data: Buffer.from(control) },
      { name: './md5sums', type: 'file', mode: 0o644, data: Buffer.from(sums) },
    ];
    const members = [
      ['debian-binary', Buffer.from('2.0\n')],
      ['control.tar.gz', zlib.gzipSync(Buffer.concat([...tarOf(about, mtime)]))],
      ['data.tar.gz', null],
    ];
    const out = fs.openSync(output, 'w');
    try {
      fs.writeSync(out, '!<arch>\n');
      for (const [member, data] of members) {
        const length = data ? data.length : fs.statSync(packed).size;
        const head = [
          member.padEnd(16),
          String(mtime).padEnd(12),
          '0'.padEnd(6),
          '0'.padEnd(6),
          '100644'.padEnd(8),
          String(length).padEnd(10),
          '`\n',
        ];
        fs.writeSync(out, head.join(''), null, 'latin1');
        for (const chunk of data ? [data] : bytesOf(packed)) {
          for (let done = 0; done < chunk.length;) done += fs.writeSync(out, chunk, done);
        }
        if (length % 2 === 1) fs.writeSync(out, '\n');
      }
    } finally {
      fs.closeSync(out);
    }
  } finally {
    fs.rmSync(packed, { force: true });
  }

  check(output, name, entries, sums);
  return { entries: entries.length };
}

/** Reads the package back: every file with the bytes it should have, and what must be there with the modes Linux needs. */
function check(output, name, entries, sums) {
  const { control, data } = readDeb(output);
  if (control.get('./md5sums')?.data.toString() !== sums)
    throw new Error('the package has other checksums than it was given');
  if (data.size !== entries.length) throw new Error(`the package has ${data.size} entries, expected ${entries.length}`);
  for (const line of sums.trimEnd().split('\n')) {
    const [sum, inside] = [line.slice(0, 32), `./${line.slice(34)}`];
    const found = data.get(inside);
    if (!found || createHash('md5').update(found.data).digest('hex') !== sum)
      throw new Error(`the package has another ${inside} than it was given`);
  }
  const home = `./opt/${name}`;
  const must = [
    [`${home}/${name}`, 0o755],
    [`${home}/chrome-sandbox`, 0o4755],
    [`${home}/resources/bin/chess-host`, 0o755],
    [`${home}/resources/engines/fairy-stockfish/fairy-stockfish`, 0o755],
    [`${home}/resources/engines/fairy-stockfish/Copying.txt`, 0o644],
    [`${home}/resources/engines/stockfish/stockfish`, 0o755],
    [`${home}/resources/engines/stockfish/Copying.txt`, 0o644],
    [`${home}/resources/engines/pikafish/pikafish`, 0o755],
    [`${home}/resources/engines/pikafish/pikafish.nnue`, 0o644],
    [`${home}/resources/engines/pikafish/NNUE-License.md`, 0o644],
    [`${home}/resources/app.asar`, 0o644],
    [`./usr/share/applications/${name}.desktop`, 0o644],
    [`./usr/share/icons/hicolor/256x256/apps/${name}.png`, 0o644],
  ];
  for (const [inside, mode] of must) {
    const found = data.get(inside);
    if (found?.type !== TYPES.file || found.mode !== mode) {
      throw new Error(
        `the package has ${inside} with mode ${found?.mode.toString(8)}, expected a file with mode ${mode.toString(8)}`,
      );
    }
  }
  const link = data.get(`./usr/bin/${name}`);
  if (link?.type !== TYPES.link || link.link !== `/opt/${name}/${name}`)
    throw new Error(`the package has no link /usr/bin/${name}`);
}
