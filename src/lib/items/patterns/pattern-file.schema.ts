import * as z from "zod/mini";
import { PATTERN_FILE } from "./pattern-file.config.ts";

const seed = z.number().check(z.int(), z.minimum(0), z.maximum(PATTERN_FILE.maxSeed));
const nonEmpty = z.string().check(z.minLength(1));
const index = z.number().check(z.int(), z.minimum(0));
const rank = z.number().check(z.int(), z.minimum(1));

const tier = z.object({
  /** Overrides the group's label for seeds in this tier (e.g. "Sapphire"). */
  label: z.optional(nonEmpty),
  seeds: z.array(seed),
});

const group = z
  .object({
    label: nonEmpty,
    /** Where this group's tiers came from. */
    source: z.optional(nonEmpty),
    /** When set, the group only applies to these paint kits (Doppler and Gamma Doppler phases). */
    paintIndexes: z.optional(z.array(index)),
    /** `tiers[0]` is T1, the most valuable. */
    tiers: z.array(tier).check(z.minLength(1)),
  })
  .check(
    z.superRefine((value, ctx) => {
      const seen = new Set<number>();
      for (const [tierIndex, { seeds }] of value.tiers.entries()) {
        for (const s of seeds) {
          if (seen.has(s))
            ctx.addIssue({
              code: "custom",
              message: `seed ${s} is listed more than once in "${value.label}" (second time in tier ${tierIndex + 1})`,
            });
          seen.add(s);
        }
      }
    }),
  );

const phases = z
  .object({
    tierCount: rank,
    entries: z.array(
      z.object({
        paintIndex: index,
        label: nonEmpty,
        tier: rank,
      }),
    ),
  })
  .check(
    z.superRefine((value, ctx) => {
      const seen = new Set<number>();
      for (const entry of value.entries) {
        if (entry.tier > value.tierCount)
          ctx.addIssue({
            code: "custom",
            message: `phase "${entry.label}" has tier ${entry.tier}, above tierCount ${value.tierCount}`,
          });
        if (seen.has(entry.paintIndex))
          ctx.addIssue({
            code: "custom",
            message: `paintIndex ${entry.paintIndex} is listed twice`,
          });
        seen.add(entry.paintIndex);
      }
    }),
  );

/**
 * One weapon + finish. The file lives at `data/patterns/<weapon>/<finish>.json` (lowercase, dashes)
 * and holds seed tiers (`groups`), Doppler-style phases (`phases`), or both.
 */
export const patternFileSchema = z
  .object({
    $schema: z.optional(z.string()),
    /** As in the catalog name "★ Karambit | Fade": the weapon is "Karambit". */
    weapon: nonEmpty,
    /** The finish is "Fade". */
    finish: nonEmpty,
    /** When the sources were last checked, `YYYY-MM-DD`. */
    retrieved: z.string().check(z.regex(PATTERN_FILE.retrievedPattern)),
    sources: z.array(nonEmpty).check(z.minLength(1)),
    /** Human notes on how the tiers were chosen. */
    notes: z._default(z.array(nonEmpty), []),
    phases: z.optional(phases),
    groups: z.optional(z.array(group)),
  })
  .check(
    z.refine((value) => value.phases !== undefined || (value.groups?.length ?? 0) > 0, {
      message: "a pattern file needs `groups`, `phases`, or both",
    }),
  );

export type PatternFile = z.infer<typeof patternFileSchema>;
