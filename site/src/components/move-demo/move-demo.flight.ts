import { FLIGHT } from "./move-demo.config";

const lessMotion = matchMedia("(prefers-reduced-motion: reduce)");

/** Flies a copy of the item's picture to the unit. Resolves when it lands. */
export async function fly(thumb: HTMLElement, to: HTMLElement, layer: HTMLElement): Promise<void> {
  if (lessMotion.matches) {
    await new Promise((done) => setTimeout(done, FLIGHT.still));
    return;
  }
  const from = thumb.getBoundingClientRect();
  const end = to.getBoundingClientRect();
  const copy = document.createElement("i");
  copy.className = `${thumb.className} move-demo__flying`;
  copy.style.cssText = thumb.style.cssText;
  copy.style.width = `${from.width}px`;
  copy.style.height = `${from.height}px`;
  layer.append(copy);
  const middle = `${(from.left + end.left) / 2}px, ${Math.min(from.top, end.top) - FLIGHT.arc}px`;
  const flight = copy.animate(
    [
      { transform: `translate(${from.left}px, ${from.top}px)` },
      { transform: `translate(${middle}) scale(${FLIGHT.arcScale})`, offset: 0.5 },
      {
        transform: `translate(${end.left}px, ${end.top}px) scale(${end.height / from.height})`,
        opacity: FLIGHT.endOpacity,
      },
    ],
    { duration: FLIGHT.duration, easing: FLIGHT.easing },
  );
  await flight.finished.catch(() => undefined);
  copy.remove();
}
