import { Cog, Palette } from "lucide-react";
import { ColorSchemePicker } from "~/components/color-scheme-picker/color-scheme-picker.component";
import { SchemePreview } from "~/components/scheme-preview/scheme-preview.component";
import { SettingsNav } from "~/components/settings-nav/settings-nav.component";
import { ThemePicker } from "~/components/theme-picker/theme-picker.component";
import { COPY } from "~/lib/copy/copy.config";
import { getPalette } from "~/lib/theme/theme";
import type { GoldenCase, GoldenCases } from "./cases.types";

const noop = () => {};
const palette = getPalette("default");

function preview(mode: "light" | "dark" | "split"): GoldenCase {
  return { server: true, ui: <SchemePreview variants={palette} mode={mode} /> };
}

export const SETTINGS_CASES: GoldenCases = {
  "settings nav": {
    ui: (
      <SettingsNav
        ariaLabel="Settings"
        items={[
          { id: "general", label: "General", icon: Cog },
          { id: "look", label: "Look", icon: Palette },
        ]}
        value="look"
        onChange={noop}
      />
    ),
  },
  "preview light": preview("light"),
  "preview dark": preview("dark"),
  "preview split": preview("split"),
  "color scheme picker": {
    server: true,
    ui: (
      <ColorSchemePicker
        ariaLabel="Scheme"
        value="dark"
        palette={palette}
        labels={COPY.settings.appearance.colorSchemes}
        onChange={noop}
      />
    ),
  },
  "theme picker": {
    server: true,
    ui: <ThemePicker ariaLabel="Theme" scheme="light" value="default" onChange={noop} />,
  },
};
