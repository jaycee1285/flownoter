# Current GTK CSS Headaches

Ferrinode runs in Tauri/WebKitGTK on Linux. Some visible control states are not fully controlled by our component CSS, even when the app uses explicit theme tokens. Keep this file current so agents do not rediscover the same GTK/WebKit behavior.

## Confirmed Symptoms

- Native form controls can pull colors from the WebKitGTK/user-agent path.
- The path input focus outline and text-selection background are computed from user-agent/native control styling.
- The theme `<select>` dropdown also leaks user-agent/native styling.
- Some selected/hover states can appear to follow the active GTK theme rather than ferrinode component CSS.
- In Ayu Dark, white backgrounds appeared anywhere we used `--color-surface-50` / `--color-surface-100`; those tokens are intentionally light in the dark theme ramp.

## Current Findings

- `--theme-selection-bg` controls at least one visible selected-row/background path for markdown file rows.
- `--color-surface-50` and `--color-surface-100` are not safe generic card/control backgrounds in dark themes.
- `--color-hover-bg`, `--color-hover-bg-strong`, `--body-background-color`, and `--body-text-color` are safer semantic app-surface tokens.
- `color-scheme: light dark` gives WebKitGTK more room to negotiate with system state. Ferrinode now sets `color-scheme` per app theme.

## Current Mitigations

- `src/app.css` hard-owns base `html`, `body`, and Svelte body wrapper background/color.
- `src/app.css` sets explicit `color-scheme` for each `data-theme`.
- `button`, `input`, `textarea`, and `select` inherit app font/color.
- Buttons use `appearance: none` / `-webkit-appearance: none`.
- Generic controls/cards/chips/badges now use app semantic tokens instead of `surface-50`.
- Walker and smoke-shell cards no longer use `surface-50` / `surface-100` for dark-sensitive backgrounds.

## Likely Next Fixes

- Add dedicated semantic tokens for Walker active state:
  - `--walker-active-bg`
  - `--walker-active-border`
  - `--walker-active-fg`
- Stop using text-selection tokens for row selection unless that is intentionally desired.
- Wrap path input in an app-owned focus container and draw the visible focus ring with `:focus-within`; let the native input only handle text editing.
- Replace native theme `<select>` with an app-owned popover/menu if it keeps leaking GTK styling.
- Consider bundled fonts only if WebKitGTK font weight differences become a real issue.

## Local Debug Escape Hatch

For local diagnosis only, launching with a constrained GTK theme can isolate whether a symptom is GTK-theme-driven:

```sh
GTK_THEME=Adwaita:light nix develop -c bun run tauri dev
GTK_THEME=Adwaita nix develop -c bun run tauri dev
```

Do not treat this as a distribution strategy.

## Agent Notes

- Do not assume a color bug is caused by Tailwind/Skeleton until checking whether the CSS uses `surface-50` or native form styling.
- For interaction-critical UI, prefer app-owned classes/data attributes over native `:focus` or browser default selection paint.
- If a control must remain native, make the surrounding wrapper carry the visual state.
