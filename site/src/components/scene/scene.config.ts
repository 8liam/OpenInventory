import floor1440 from "../../assets/scenes/floor-1440.webp";
import floor1920 from "../../assets/scenes/floor-1920.webp";
import floor828 from "../../assets/scenes/floor-828.webp";
import hall1440 from "../../assets/scenes/hall-1440.webp";
import hall1920 from "../../assets/scenes/hall-1920.webp";
import hall828 from "../../assets/scenes/hall-828.webp";
import units1440 from "../../assets/scenes/units-1440.webp";
import units1920 from "../../assets/scenes/units-1920.webp";
import units828 from "../../assets/scenes/units-828.webp";

const widths = (small: ImageMetadata, medium: ImageMetadata, large: ImageMetadata) => ({
  src: medium.src,
  srcset: [small, medium, large].map((image) => `${image.src} ${image.width}w`).join(", "),
  width: large.width,
  height: large.height,
});

/** One place, three pictures of it. */
export const SCENES = {
  hall: widths(hall828, hall1440, hall1920),
  units: widths(units828, units1440, units1920),
  floor: widths(floor828, floor1440, floor1920),
} as const;

/** Follows scene.css. Says 828 for its 830, so that a 1x phone takes the 828 picture and not the next one up. */
export const SCENE_SIZES = "(max-width: 680px) 828px, 100vw";
