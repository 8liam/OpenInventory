import type { LineDiff } from "./diff.ts";

export type ShotResult = {
  readonly name: string;
  readonly missing?: boolean;
  readonly dom: readonly LineDiff[];
  /** Share of pixels that differ, 0 to 1. */
  readonly pixels: number;
  readonly failed: boolean;
  /** The two pictures were copied next to the report. */
  readonly images?: boolean;
  readonly overlay?: boolean;
};

const MAX_LINES = 60;
const STYLE = `body{font:14px system-ui;margin:24px;background:#fff;color:#111}
section{border-top:1px solid #ccc;padding:16px 0}h2{font-size:15px;margin:0 0 8px}
.shots{display:flex;gap:12px}figure{margin:0;flex:1;min-width:0}img{width:100%;border:1px solid #ccc}
pre{white-space:pre-wrap;word-break:break-word;font-size:12px}
.reference{background:#fde8e8}.candidate{background:#e3f6e5}`;

const escape = (text: string) =>
  text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll('"', "&quot;");

function shotSection({ name, missing, dom, pixels, images, overlay }: ShotResult): string {
  if (missing) return `<section><h2>${name}</h2><p>Not in the candidate.</p></section>`;
  const kinds = ["reference", "candidate", ...(overlay ? ["diff"] : [])];
  const figures = kinds
    .map(
      (kind) =>
        `<figure><a href="${name}.${kind}.webp"><img loading="lazy" src="${name}.${kind}.webp" alt="${kind}"></a><figcaption>${kind}</figcaption></figure>`,
    )
    .join("");
  const lines = dom
    .slice(0, MAX_LINES)
    .map(
      ({ side, text }) =>
        `<span class="${side}">${side === "reference" ? "-" : "+"} ${escape(text)}</span>`,
    )
    .join("\n");
  const more = dom.length > MAX_LINES ? `\n${dom.length - MAX_LINES} more lines` : "";
  return `<section><h2>${name}</h2><p>${(pixels * 100).toFixed(3)}% of pixels, ${dom.length} DOM lines</p>${
    images ? `<div class="shots">${figures}</div>` : ""
  }${dom.length > 0 ? `<pre>${lines}${more}</pre>` : ""}</section>`;
}

export function reportHtml(
  results: readonly ShotResult[],
  dirs: { readonly reference: string; readonly candidate: string },
): string {
  const failed = results
    .filter((result) => result.failed)
    .sort((a, b) => b.pixels - a.pixels || b.dom.length - a.dom.length);
  return `<!doctype html><html lang="en"><meta charset="utf-8"><title>Parity report</title><style>${STYLE}</style>
<h1>${failed.length} of ${results.length} shots differ</h1>
<p>Reference: ${escape(dirs.reference)}<br>Candidate: ${escape(dirs.candidate)}</p>
${failed.map(shotSection).join("\n")}</html>
`;
}
