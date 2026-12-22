export function initPage(options: {
  readonly stream: "live" | "dropped" | "down";
  /** The first frame of the event stream will come, so nothing is ready before it. */
  readonly expectsStream: boolean;
  readonly storage: Readonly<Record<string, string>>;
}): void;
