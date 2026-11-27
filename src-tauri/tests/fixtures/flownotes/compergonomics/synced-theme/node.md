---
id: synced-theme
kind: node
flow: compergonomics
title: Synced theme (active.json)
hypothesis: "One theme, chosen in one place, should recolor every surface John looks at — phone launcher, system colors, wallpaper, DayLight, the laptop."
repo_health: green
pain_health: green
status: active
surfaces_pressure: true
touches: [fokus, daylight, dayshade, colorblendr, base16changer, ferrinode]
---

# Synced theme

Contract: `~/syncthing/themes/active.json` — `{name, file, mode, updatedAt, setBy, wallpaper,
colors{background, foreground, color0..15, surface, surfaceVariant, accent, variant}}`.
Accent = the scheme's explicit `accent:`, else base0D (`~/repos/base16changer/ACCENT-COLORS.md`).

- Writers: [Fokus](../../Android/fokus/node.md) (phone, Theme from synced folder…),
  base16changer (laptop, `applyActiveJSON`).
- Readers: [DayLight](../../personal-development/mindframe/implementations/daylight/node.md)
  (Follow synced theme), ColorBlendr fork (seed + system dark mode, via Fokus hand-off),
  ferrinode / flownoter (planned).
- Device filter: local `~/.config/theme-device.toml` for screens that can't show dark.

Built and phone-smoked 2026-11-15/17. Docs: `~/repos/FokusLauncher/traverse/synced-themes.md`,
`~/repos/DayLight/traverse/base16-themes.md`, `~/repos/dz/ColorBlendr/SYNCED-THEMES.md`.
