import { ImageOff } from "lucide-react";
import { useState } from "react";
import { cn } from "~/utils/cn";
import { ATTACHMENT_IMAGE } from "./attachment-image.config";
import type { AttachmentImageProps } from "./attachment-image.types";

/**
 * A sticker, charm or item picture. A failed load keeps the same box and name instead of the
 * browser's broken glyph. An empty name marks it as decorative.
 */
export function AttachmentImage({ src, name, size, className }: AttachmentImageProps) {
  const [failedSrc, setFailedSrc] = useState<string>();
  if (failedSrc === src) {
    return (
      <span
        role={name ? "img" : undefined}
        aria-label={name || undefined}
        aria-hidden={name ? undefined : true}
        className={cn(ATTACHMENT_IMAGE.fallbackClass, className)}
        style={{ width: size, height: size }}
      >
        <ImageOff size={Math.round(size * ATTACHMENT_IMAGE.iconRatio)} aria-hidden />
      </span>
    );
  }
  return (
    <img
      src={src}
      alt={name}
      loading="lazy"
      decoding="async"
      width={size}
      height={size}
      className={className}
      onError={() => setFailedSrc(src)}
    />
  );
}
