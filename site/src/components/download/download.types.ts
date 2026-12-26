import type { SystemId } from "../../lib/download/download.types";
import type { IconName } from "../icon/icon.types";

export interface DownloadSystem {
  id: SystemId;
  icon: IconName;
  name: string;
  needs: string;
  file: string;
  launchTitle: string;
  launch: string;
}
