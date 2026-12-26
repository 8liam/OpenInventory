# OpenInventory site: design notes

One place: a storage hall at night, lit green from under the shutters. The page starts in the hall, stops at one open unit and ends in the hall again. Skins float in front of it. The app window is the only bright, exact thing in the picture.

## Rules

- **Colour.** Ground `#020403`, text `#f2f6f1`, quiet text `#b9c4bb`, lime `#a0ff69` for the one thing to press or the one that is chosen. Tokens are in `src/styles/base.css`. The app windows use the app's own greys.
- **Type.** Geist for everything, Geist Mono for numbers in the app views. Both files are cut down to basic Latin and the few signs the site uses. Only the star comes from a system font.
- **Titles.** Large, tight and short. No line may hold one word alone.
- **Skins.** No skin touches the title, the text under it or the buttons, at any width. Measure this after any change to the hero.
- **Text on a scene.** 4.5:1 for text and 3:1 for titles, measured against the picture behind the letters. Keep the bright horizon away from small text. Use `--halo` where letters cross a thin light.
- **Motion.** The hero rises once and the skins drift. With reduced motion set, nothing moves.
- **App views.** They look and count like the app: totals add up, the trade-up numbers are calculated, and the sample account is the same in every view.

## Layers

CSS is in the layers `base`, `parts`, `sections` and `state`, in that order. The order is written in the head by `base-layout`, because the build may put the component files in any order.

## Limits

Measured on the build at 1440x900 with an empty cache: at most 20 requests, under 300 KB, under 15 KB of script (Brotli), no blocking time at 4x CPU slowdown, layout shift under 0.01.
