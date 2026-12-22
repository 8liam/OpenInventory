/**
 * Runs in the page before any of the app's code. Plain JavaScript that only a browser executes,
 * so it stays out of the TypeScript project (which has no DOM types here).
 *
 * `options.stream` is what happens to the event stream: "live", "dropped" (one frame, then the
 * connection is lost) or "down" (it never opens).
 */
export function initPage(options) {
  let seed = 1;
  // A small linear congruential generator: the same sequence on every load.
  const next = () => (seed = (seed * 48271) % 2147483647);
  Math.random = () => next() / 2147483647;
  crypto.getRandomValues = (array) => {
    const bytes = new Uint8Array(array.buffer, array.byteOffset, array.byteLength);
    for (let index = 0; index < bytes.length; index++) bytes[index] = next() & 255;
    return array;
  };

  for (const [key, value] of Object.entries(options.storage))
    if (localStorage.getItem(key) === null) localStorage.setItem(key, value);

  // Counted in timer ticks: the frozen clock also stops `performance.now()`.
  const TICK_MS = 20;
  let quietTicks = 0;
  const touch = () => (quietTicks = 0);

  // Until the first frame the app shows a loading shell that holds still, so wait for the frame.
  let streaming = !options.expectsStream;
  const RealEventSource = class extends window.EventSource {
    constructor(url) {
      super(url);
      this.addEventListener("message", () => {
        streaming = true;
        touch();
      });
    }
  };
  window.EventSource = RealEventSource;
  let opened = false;
  if (options.stream !== "live") {
    window.EventSource = class extends EventTarget {
      static CLOSED = 2;
      constructor(url) {
        super();
        this.readyState = 0;
        const lose = () => {
          this.readyState = 0;
          this.onerror?.(new Event("error"));
        };
        if (options.stream === "down" || opened) {
          setTimeout(lose, 0);
          return;
        }
        opened = true;
        const real = new RealEventSource(url);
        real.onmessage = (event) => {
          real.close();
          this.onmessage?.(event);
          setTimeout(lose, 0);
        };
      }
      close() {
        this.readyState = 2;
      }
    };
  }

  const observe = () =>
    new MutationObserver(touch).observe(document, {
      subtree: true,
      childList: true,
      attributes: true,
      characterData: true,
    });
  observe();

  window.parity = {
    /** Resolves once nothing has changed for `quietMs`, and every image is in. */
    async settled({ quietMs, timeoutMs }) {
      await document.fonts.ready;
      for (let ticks = 0; ; ticks++) {
        const images = [...document.images].every((image) => image.complete);
        const quiet = quietTicks * TICK_MS >= quietMs;
        if (quiet && images && streaming) break;
        if (ticks * TICK_MS > timeoutMs)
          throw new Error(`The page did not settle (images: ${images}, stream: ${streaming})`);
        await new Promise((resolve) => setTimeout(resolve, TICK_MS));
        quietTicks += 1;
      }
      await Promise.all([...document.images].map((image) => image.decode().catch(() => undefined)));
      await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    },
  };
}
