import { findAll } from "../../utils/dom/dom";
import { LOOKUP_MARGIN, PLATFORMS } from "./download.config";
import { detectMac } from "./download.detect";
import { fetchReleaseFiles } from "./download.releases";
import type { ReleaseFiles } from "./download.types";

/** The links found when the page was built. */
const builtFiles = (button: HTMLElement): ReleaseFiles => {
  const files: ReleaseFiles = {};
  for (const { id } of PLATFORMS) {
    const file = button.getAttribute(`data-${id}`);
    if (file) files[id] = file;
  }
  return files;
};

async function linkFiles(buttons: readonly HTMLAnchorElement[]): Promise<void> {
  const mac = await detectMac();
  const link = (button: HTMLAnchorElement, files: ReleaseFiles): void => {
    for (const { id, system } of PLATFORMS) {
      const file = files[id];
      // There are two macOS files, so that button only changes on a Mac.
      const fits = system !== "macos" || id === mac;
      if (file && fits && button.dataset.system === system) button.href = file;
    }
  };
  for (const button of buttons) link(button, builtFiles(button));
  // The page may be older than the newest release.
  const files = await fetchReleaseFiles();
  for (const button of buttons) link(button, files);
}

/** Points the download buttons straight at the files once the section comes near. */
export function startDownload(section: HTMLElement): void {
  const observer = new IntersectionObserver(
    (entries) => {
      if (!entries.some(({ isIntersecting }) => isIntersecting)) return;
      observer.disconnect();
      void linkFiles(findAll(section, "[data-system]", HTMLAnchorElement));
    },
    { rootMargin: LOOKUP_MARGIN },
  );
  observer.observe(section);
}
