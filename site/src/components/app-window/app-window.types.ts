export interface AppWindowProps {
  /** Names the window for screen readers. */
  label: string;
  /** Fixed height, so changing the view does not move the page. */
  tall?: boolean;
  /** Runs off the right edge of the page. */
  bleed?: boolean;
}
