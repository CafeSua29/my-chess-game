// Downloads Pikafish (roadmap 47) into engines/pikafish/, for the "pikafish" bot and its tests.
// Usage: npm run setup:pikafish [-- --archive <Pikafish.….7z downloaded before>]
import path from 'node:path';
import { hasPikafish, installPikafish, pikafishBinary, release } from './lib/pikafish.mjs';

const at = process.argv.indexOf('--archive');
const archive = at < 0 ? undefined : process.argv[at + 1];
if (at >= 0 && !archive) {
  console.error('--archive needs a file');
  process.exit(2);
}
if (hasPikafish()) {
  console.log(`${release.version} is in place: ${pikafishBinary}`);
} else {
  try {
    await installPikafish(archive && path.resolve(archive));
    console.log(`${release.version} is in place: ${pikafishBinary}`);
    console.log('Engine: GPL-3. Network: not for commercial use. The licences are in the same folder.');
  } catch (error) {
    console.error(`Pikafish could not be installed: ${error.message}`);
    process.exit(1);
  }
}
