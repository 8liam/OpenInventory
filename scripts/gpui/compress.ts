/**
 * Packs the web build's hashed files with Brotli, as `<file>.br` beside each. The server sends
 * those copies to browsers that take them.
 *
 *   node scripts/gpui/compress.ts <dist folder>
 */
import { readdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";
import { brotliCompress, constants } from "node:zlib";

const PACKED = /\.(?:wasm|js|css)$/;
const [dist] = process.argv.slice(2);
if (!dist) throw new Error("Name the dist folder");
const assets = join(dist, "assets");
const pack = promisify(brotliCompress);

for (const name of (await readdir(assets)).filter((file) => PACKED.test(file))) {
  const plain = await readFile(join(assets, name));
  const packed = await pack(plain, {
    params: {
      [constants.BROTLI_PARAM_QUALITY]: constants.BROTLI_MAX_QUALITY,
      [constants.BROTLI_PARAM_LGWIN]: constants.BROTLI_MAX_WINDOW_BITS,
      [constants.BROTLI_PARAM_SIZE_HINT]: plain.length,
    },
  });
  await writeFile(join(assets, `${name}.br`), packed);
  console.log(`${name}: ${plain.length} bytes, ${packed.length} packed`);
}
