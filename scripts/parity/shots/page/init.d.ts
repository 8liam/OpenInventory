export function initPage(options: {
  readonly stream: "live" | "dropped" | "down";
  readonly storage: Readonly<Record<string, string>>;
}): void;
