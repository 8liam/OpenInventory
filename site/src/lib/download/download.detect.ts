import { APPLE_SILICON_RENDERER } from "./download.config";
import type { MacPlatformId } from "./download.types";

interface UserAgentData {
  getHighEntropyValues?: (hints: string[]) => Promise<{ architecture?: string }>;
}

declare global {
  interface Navigator {
    /** Chromium only. */
    userAgentData?: UserAgentData;
  }
}

const hasAppleSiliconGpu = (): boolean => {
  const gl = document.createElement("canvas").getContext("webgl");
  const info = gl?.getExtension("WEBGL_debug_renderer_info");
  return Boolean(
    gl && info && APPLE_SILICON_RENDERER.test(String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL))),
  );
};

/** Which macOS build fits this computer, or null when it is not a Mac. */
export async function detectMac(): Promise<MacPlatformId | null> {
  // iPads call themselves Macs, but have a touch screen.
  if (!/macintosh/i.test(navigator.userAgent) || navigator.maxTouchPoints > 1) return null;
  const hints = await navigator.userAgentData
    ?.getHighEntropyValues?.(["architecture"])
    .catch(() => undefined);
  if (hints?.architecture) return hints.architecture === "arm" ? "mac-arm64" : "mac-x64";
  // Safari and Firefox always say "Intel", so ask the graphics chip.
  return hasAppleSiliconGpu() ? "mac-arm64" : "mac-x64";
}
