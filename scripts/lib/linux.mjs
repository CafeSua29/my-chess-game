// What the two Linux packages (appimage.mjs, deb.mjs) have in common: the Unix mode of a file, the icons
// of the app and the entry of the desktop's menu.
import fs from 'node:fs';
import path from 'node:path';
import { repoRoot } from './proc.mjs';

const ELF = Buffer.from([0x7f, 0x45, 0x4c, 0x46]);

/** 0755 for programs, libraries and scripts, 0644 for everything else: Windows keeps no Unix file modes. */
export function modeOf(file) {
  const head = Buffer.alloc(4);
  const fd = fs.openSync(file, 'r');
  try {
    fs.readSync(fd, head, 0, 4, 0);
  } finally {
    fs.closeSync(fd);
  }
  return head.equals(ELF) || head.toString('latin1', 0, 2) === '#!' ? 0o755 : 0o644;
}

/** The icons of the app (app/build/icons/NxN.png), the smallest first. */
export function appIcons() {
  const dir = path.join(repoRoot, 'app', 'build', 'icons');
  const icons = fs
    .readdirSync(dir)
    .map((name) => /^(\d+)x\1\.png$/.exec(name))
    .filter(Boolean)
    .map((found) => ({ size: Number(found[1]), file: path.join(dir, found[0]) }))
    .sort((a, b) => a.size - b.size);
  if (icons.length === 0) throw new Error(`no icons in ${dir}`);
  return icons;
}

/** The text of the .desktop file: `exec` starts the app, `more` holds further lines. */
export function desktopEntry({ config, meta, exec, more = [] }) {
  return [
    '[Desktop Entry]',
    `Name=${config.productName}`,
    `Exec=${exec}`,
    'Terminal=false',
    'Type=Application',
    `Icon=${config.linux.executableName}`,
    `StartupWMClass=${config.productName}`,
    ...more,
    `Comment=${meta.description}`,
    `Categories=${config.linux?.category ?? 'Utility'};`,
    '',
  ].join('\n');
}
