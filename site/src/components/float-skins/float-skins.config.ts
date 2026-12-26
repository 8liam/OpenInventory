import ak from "../../assets/skins/ak.webp";
import awp from "../../assets/skins/awp.webp";
import butterfly from "../../assets/skins/butterfly.webp";
import falchion from "../../assets/skins/falchion.webp";
import gloves from "../../assets/skins/gloves.webp";
import karambit from "../../assets/skins/karambit.webp";
import temukau from "../../assets/skins/temukau.webp";
import type { FloatSkin } from "./float-skins.types";

/** Far to near: later ones lie on top. */
export const FLOAT_SKINS: readonly FloatSkin[] = [
  { name: "falchion", picture: falchion },
  { name: "temukau", picture: temukau },
  { name: "butterfly", picture: butterfly },
  { name: "gloves", picture: gloves },
  { name: "ak", picture: ak },
  { name: "karambit", picture: karambit },
  { name: "awp", picture: awp },
];
