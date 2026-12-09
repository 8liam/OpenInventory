/** Helpers injected into the app window; each interaction is timed inside the page. */
import { PERF } from "./perf.config.ts";

const QUIET_MS = 200;

export const PAGE_HELPERS = `
window.bench ??= (() => {
  const frame = () => new Promise((r) => requestAnimationFrame(r));
  const nap = (ms) => new Promise((r) => setTimeout(r, ms));
  const ready = (path) => {
    const main = document.querySelector("main");
    if (location.pathname !== path || !main || !main.querySelector("h1")) return false;
    if (main.querySelector('[aria-busy="true"]')) return false;
    if (path === "/items") return !!main.querySelector('[role="gridcell"]');
    if (path === "/") return main.textContent.includes("$");
    return true;
  };
  const waitFor = async (path) => {
    const end = performance.now() + ${PERF.timeoutMs};
    while (!ready(path)) {
      if (performance.now() > end) throw new Error("Not ready: " + path);
      await nap(${PERF.pollMs});
    }
  };
  const settle = async (act) => {
    let last = 0;
    const observer = new MutationObserver(() => (last = performance.now()));
    observer.observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true });
    const start = performance.now();
    act();
    await frame();
    const painted = performance.now();
    let quietSince = performance.now();
    let seen = last;
    while (performance.now() - quietSince < ${QUIET_MS}) {
      await nap(${PERF.pollMs});
      if (last !== seen) { seen = last; quietSince = performance.now(); }
    }
    observer.disconnect();
    return Math.max(painted, last) - start;
  };
  const go = async (path) => {
    const link = document.querySelector('aside a[href="' + path + '"]');
    const start = performance.now();
    link.click();
    await waitFor(path);
    await frame(); await frame();
    return performance.now() - start;
  };
  const type = async (text) => {
    const input = document.querySelector('main input:not([type="checkbox"])');
    const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
    const times = [];
    for (const value of [...[...text].map((_, i) => text.slice(0, i + 1)), ""]) {
      times.push(await settle(() => {
        set.call(input, value);
        input.dispatchEvent(new Event("input", { bubbles: true }));
      }));
    }
    return times;
  };
  const scroll = async () => {
    const scroller = [...document.querySelectorAll("main *")]
      .filter((el) => el.scrollHeight > el.clientHeight + 200 && /auto|scroll/.test(getComputedStyle(el).overflowY))
      .sort((a, b) => b.clientHeight - a.clientHeight)[0];
    if (!scroller) throw new Error("No scroll container");
    const times = [];
    let before = await frame();
    for (let i = 0; i < ${PERF.scrollFrames}; i++) {
      scroller.scrollTop += ${PERF.scrollStepPx};
      const now = await frame();
      times.push(now - before);
      before = now;
    }
    scroller.scrollTop = 0;
    return times;
  };
  return { waitFor, go, type, scroll };
})();
`;
