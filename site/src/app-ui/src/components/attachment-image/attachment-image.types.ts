export type AttachmentImageProps = {
  readonly src: string;
  /** Names the image, and its placeholder if it fails to load. */
  readonly name: string;
  /** Square side in px. */
  readonly size: number;
  readonly className?: string;
};
