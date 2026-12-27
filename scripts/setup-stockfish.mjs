// Downloads Stockfish into engines/stockfish/, for the "stockfish" bot and its tests.
// Usage: npm run setup:stockfish [-- --archive <stockfish-….zip or .tar.gz downloaded before>]
import path from 'node:path';
import { hasStockfish, installStockfish, release, stockfishBinary } from './lib/stockfish.mjs';

const at = process.argv.indexOf('--archive');
const archive = at < 0 ? undefined : process.argv[at + 1];
if (at >= 0 && !archive) {
  console.error('--archive needs a file');
  process.exit(2);
}
if (hasStockfish()) {
  console.log(`${release.name} is in place: ${stockfishBinary}`);
} else {
  try {
    await installStockfish(archive && path.resolve(archive));
    console.log(`${release.name} is in place: ${stockfishBinary}`);
    console.log('Licence: GPL-3. Copying.txt and AUTHORS are in the same folder.');
  } catch (error) {
    console.error(`Stockfish could not be installed: ${error.message}`);
    process.exit(1);
  }
}
