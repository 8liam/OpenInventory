/** Both run in a blank page; each has to be self-contained, because only its source is sent. */

/** Base64 PNG in, base64 lossless WebP out (Chromium encodes losslessly at quality 1). */
export async function encodeWebp(png) {
  const blob = await (await fetch(`data:image/png;base64,${png}`)).blob();
  const bitmap = await createImageBitmap(blob);
  const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
  canvas.getContext("2d").drawImage(bitmap, 0, 0);
  const webp = await canvas.convertToBlob({ type: "image/webp", quality: 1 });
  return new Uint8Array(await webp.arrayBuffer()).toBase64();
}

export async function diffImages({ a, b }) {
  const pixels = async (base64) => {
    const bytes = Uint8Array.fromBase64(base64);
    const bitmap = await createImageBitmap(new Blob([bytes]));
    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
    const context = canvas.getContext("2d");
    context.drawImage(bitmap, 0, 0);
    return context.getImageData(0, 0, bitmap.width, bitmap.height);
  };
  const [reference, candidate] = [await pixels(a), await pixels(b)];
  const { width, height } = candidate;
  const total = Math.max(width * height, reference.width * reference.height);
  // Another size is another page: nothing lines up, so all of it counts.
  if (reference.width !== width || reference.height !== height) return { differing: total, total };
  const out = new ImageData(width, height);
  let differing = 0;
  for (let at = 0; at < out.data.length; at += 4) {
    const same = [0, 1, 2, 3].every(
      (channel) => reference.data[at + channel] === candidate.data[at + channel],
    );
    if (!same) differing += 1;
    const fade = (channel) => 200 + Math.round(candidate.data[at + channel] * 0.2);
    out.data.set(same ? [fade(0), fade(1), fade(2), 255] : [230, 0, 0, 255], at);
  }
  if (differing === 0) return { differing, total };
  const canvas = new OffscreenCanvas(width, height);
  canvas.getContext("2d").putImageData(out, 0, 0);
  const webp = await canvas.convertToBlob({ type: "image/webp", quality: 0.8 });
  return {
    differing,
    total,
    overlay: new Uint8Array(await webp.arrayBuffer()).toBase64(),
  };
}
