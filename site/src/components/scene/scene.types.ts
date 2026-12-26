import type { SCENES } from "./scene.config";

export type SceneName = keyof typeof SCENES;

export interface SceneProps {
  name: SceneName;
  /** The first picture on the page. The others load when they come near. */
  first?: boolean;
}
