import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import QRCode from "qrcode";
import { QR_HASHED_CHALLENGES, QR_HASHED_MIXTURES, QR_TEXTS } from "./steam.config.ts";

const require = createRequire(import.meta.url);

/** The module matrix (rows of 0 and 1) and the SVG text the server sends for each input. */
export function recordQrCodes(): Promise<unknown[]> {
  return Promise.all(
    QR_TEXTS.map(async (text) => {
      const { size, data } = QRCode.create(text).modules;
      const cells = Array.from(data, Number).join("");
      const rows = Array.from({ length: size }, (_, row) =>
        cells.slice(row * size, (row + 1) * size),
      );
      return { text, rows, svg: await QRCode.toString(text, { type: "svg", margin: 1 }) };
    }),
  );
}

/** A challenge URL with made-up numbers, the same on every run. */
function challengeUrl(index: number): string {
  const digits = createHash("sha256").update(`challenge ${index}`).digest().readBigUInt64BE();
  return `https://s.team/q/1/${digits}`;
}

/** Short runs of digits, capitals and other text in turn, where the split is hard to choose. */
function mixture(index: number): string {
  const runs = [...createHash("sha256").update(`mixture ${index}`).digest()].slice(0, 12);
  return runs.map((byte) => (["7", "K", "k"][byte % 3] ?? "").repeat(1 + (byte >> 4))).join("");
}

/** SHA-1 of the SVG for many more texts, because few of them make a difference between masks. */
export function recordQrHashes(): Promise<unknown[]> {
  const texts = [
    ...Array.from({ length: QR_HASHED_CHALLENGES }, (_, index) => challengeUrl(index)),
    ...Array.from({ length: QR_HASHED_MIXTURES }, (_, index) => mixture(index)),
  ];
  return Promise.all(
    texts.map(async (text) => {
      const svg = await QRCode.toString(text, { type: "svg", margin: 1 });
      return { text, sha1: createHash("sha1").update(svg).digest("hex") };
    }),
  );
}

/** EResult names by number, from the enum steam-user builds its error messages with. */
export function recordEresults(): Record<string, string> {
  const names = require("steam-user/enums/EResult.js") as Record<string, string | number>;
  return Object.fromEntries(
    Object.entries(names).filter(
      (entry): entry is [string, string] => typeof entry[1] === "string",
    ),
  );
}
