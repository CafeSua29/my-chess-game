// Reads and writes .zip files with what a Mac keeps in them and the unpackers of Windows drop: the
// Unix mode of a file and symbolic links. A bundle of macOS is made of both (lib/mac.mjs).
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';

const FILE = 0o100000;
const LINK = 0o120000;
const KIND = 0o170000;
const LOCAL = 0x04034b50;
const CENTRAL = 0x02014b50;
const END = 0x06054b50;
const DEFLATE = 8;
/** The names are UTF-8. */
const UTF8 = 0x0800;
/** "Made by" Unix, so that the mode is read. */
const UNIX = (3 << 8) | 20;

/**
 * The entries of `archive`: { name, mode, link, data() }. `link` is where a symbolic link leads;
 * folders are left out.
 */
export function readZip(archive) {
  const bytes = fs.readFileSync(archive);
  let end = bytes.length - 22;
  while (end >= 0 && bytes.readUInt32LE(end) !== END) end -= 1;
  if (end < 0) throw new Error(`${archive} is not a zip file`);
  const entries = [];
  let at = bytes.readUInt32LE(end + 16);
  for (let left = bytes.readUInt16LE(end + 10); left > 0; left -= 1) {
    if (bytes.readUInt32LE(at) !== CENTRAL) throw new Error(`${archive} is damaged`);
    const method = bytes.readUInt16LE(at + 10);
    const crc = bytes.readUInt32LE(at + 16);
    const size = bytes.readUInt32LE(at + 20);
    const nameLength = bytes.readUInt16LE(at + 28);
    const mode = bytes.readUInt32LE(at + 38) >>> 16;
    const local = bytes.readUInt32LE(at + 42);
    const name = bytes.toString('utf8', at + 46, at + 46 + nameLength);
    at += 46 + nameLength + bytes.readUInt16LE(at + 30) + bytes.readUInt16LE(at + 32);
    if (name.endsWith('/')) continue;
    if (path.isAbsolute(name) || name.split(/[\\/]/).includes('..')) throw new Error(`${archive} names ${name}`);
    const start = local + 30 + bytes.readUInt16LE(local + 26) + bytes.readUInt16LE(local + 28);
    const data = () => {
      const packed = bytes.subarray(start, start + size);
      const plain = method === DEFLATE ? zlib.inflateRawSync(packed) : packed;
      if (zlib.crc32(plain) !== crc) throw new Error(`${name} in ${archive} is damaged`);
      return plain;
    };
    entries.push({
      name,
      mode: mode & 0o777,
      link: (mode & KIND) === LINK ? data().toString('utf8') : undefined,
      data,
    });
  }
  return entries;
}

/** Unpacks `archive` into `into`, links as links. Windows makes them for a developer or an
 * administrator only. Returns the names of the files a Mac may run. */
export function unzipWithLinks(archive, into) {
  const entries = readZip(archive);
  const links = entries.filter((entry) => entry.link !== undefined);
  const isFolder = (name) => entries.some((entry) => entry.name.startsWith(`${name}/`));
  const leadsTo = (name, link) => path.posix.join(path.posix.dirname(name), link);
  for (const entry of entries) {
    const file = path.join(into, entry.name);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    if (entry.link === undefined) fs.writeFileSync(file, entry.data());
  }
  for (const { name, link } of links) {
    // Windows wants to know what a link leads to, which may be through another link.
    let target = leadsTo(name, link);
    for (const other of links)
      if (target === other.name || target.startsWith(`${other.name}/`))
        target = leadsTo(other.name, other.link) + target.slice(other.name.length);
    try {
      fs.symlinkSync(link, path.join(into, name), isFolder(target) ? 'dir' : 'file');
    } catch (error) {
      if (error.code !== 'EPERM') throw error;
      throw new Error('Windows did not let this make a symbolic link: turn on Developer Mode in its settings');
    }
  }
  return entries.filter((entry) => entry.link === undefined && entry.mode & 0o111).map((entry) => entry.name);
}

/** Writes the folder `folder` (with its own name) into the zip `output`. `modeOf(file)` gives the
 * mode of a file. */
export function zipFolder(folder, output, modeOf) {
  const out = fs.openSync(output, 'w');
  const central = [];
  let offset = 0;
  const write = (...parts) => {
    for (const part of parts) {
      fs.writeSync(out, part);
      offset += part.length;
    }
  };
  // One time for everything (2027-01-01 00:00, in the way of MS-DOS): the same app, the same file.
  const time = 0;
  const date = ((2027 - 1980) << 9) | (1 << 5) | 1;
  const add = (name, mode, plain) => {
    const label = Buffer.from(name, 'utf8');
    const packed = zlib.deflateRawSync(plain);
    const start = offset;
    // From "version needed" to the length of the extra field: the same in both headers.
    const about = Buffer.alloc(26);
    about.writeUInt16LE(20, 0);
    about.writeUInt16LE(UTF8, 2);
    about.writeUInt16LE(DEFLATE, 4);
    about.writeUInt16LE(time, 6);
    about.writeUInt16LE(date, 8);
    about.writeUInt32LE(zlib.crc32(plain), 10);
    about.writeUInt32LE(packed.length, 14);
    about.writeUInt32LE(plain.length, 18);
    about.writeUInt16LE(label.length, 22);
    const local = Buffer.alloc(4);
    local.writeUInt32LE(LOCAL);
    write(local, about, label, packed);
    const head = Buffer.alloc(6);
    head.writeUInt32LE(CENTRAL, 0);
    head.writeUInt16LE(UNIX, 4);
    const tail = Buffer.alloc(14);
    tail.writeUInt32LE((mode << 16) >>> 0, 6);
    tail.writeUInt32LE(start, 10);
    central.push(Buffer.concat([head, about, tail, label]));
  };
  const walk = (from, inside) => {
    for (const entry of fs.readdirSync(from, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
      const file = path.join(from, entry.name);
      const name = `${inside}/${entry.name}`;
      if (entry.isSymbolicLink()) add(name, LINK | 0o755, Buffer.from(fs.readlinkSync(file).replaceAll('\\', '/')));
      else if (entry.isDirectory()) walk(file, name);
      else add(name, FILE | modeOf(file), fs.readFileSync(file));
    }
  };
  try {
    walk(folder, path.basename(folder));
    const start = offset;
    write(...central);
    const end = Buffer.alloc(22);
    end.writeUInt32LE(END, 0);
    end.writeUInt16LE(central.length, 8);
    end.writeUInt16LE(central.length, 10);
    end.writeUInt32LE(offset - start, 12);
    end.writeUInt32LE(start, 16);
    write(end);
  } finally {
    fs.closeSync(out);
  }
}
