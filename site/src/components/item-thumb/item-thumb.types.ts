import type { PicturedItem } from "../../data/sample/sample.types";

export interface ItemThumbProps {
  item: Pick<PicturedItem, "picture" | "rarity">;
}
