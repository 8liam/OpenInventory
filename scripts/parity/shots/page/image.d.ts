export function encodeWebp(png: string): Promise<string>;

export function diffImages(pair: { readonly a: string; readonly b: string }): Promise<{
  readonly differing: number;
  readonly total: number;
  readonly overlay?: string;
}>;
