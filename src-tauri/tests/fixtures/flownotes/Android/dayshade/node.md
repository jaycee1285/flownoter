---
id: dayshade
kind: node
flow: Android
title: dayshade
hypothesis: "One tap and one sentence should create, complete, or log a task or habit without looking at the phone."
repo_health: green
pain_health: yellow
status: active
repo: ~/repos/dayshade
touches: [daylight, synced-theme, input]
---

# dayshade

Quick Settings tile: on-device Parakeet ASR → right-anchored grammar → surgical writes into the
[DayLight](../../personal-development/mindframe/implementations/daylight/node.md) vault.
Shares the voice idea with [Input](../../compergonomics/compositor-and-utilities/input/node.md)
(transcrust). Reads the [synced theme](../../compergonomics/synced-theme/node.md).

- 2026-11-17: near-miss task names never auto-lock; all vault writes atomic (`dayshade-1117.apk`).
- Idea: spoken read-back of what was captured (tiny TTS: blink-8M, Paradee-8M) so John only looks
  down when it botches.
