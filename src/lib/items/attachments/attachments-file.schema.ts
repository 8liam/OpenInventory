import * as z from "zod/mini";
import { PATTERN_FILE } from "../patterns/pattern-file.config.ts";
import { ATTACHMENT_KINDS } from "./attachments-file.config.ts";

/** Stickers and charms that make a craft or an item notable. Edited in `data/attachments.json`. */
export const attachmentsFileSchema = z.object({
  $schema: z.optional(z.string()),
  retrieved: z.string().check(z.regex(PATTERN_FILE.retrievedPattern)),
  notes: z._default(z.array(z.string().check(z.minLength(1))), []),
  entries: z.array(
    z.object({
      /** An attachment matches when its name contains this, ignoring case. */
      name: z.string().check(z.minLength(1)),
      kind: z.enum(ATTACHMENT_KINDS),
      note: z.optional(z.string().check(z.minLength(1))),
    }),
  ),
});

export type AttachmentsFile = z.infer<typeof attachmentsFileSchema>;
