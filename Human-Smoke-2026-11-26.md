# Human Smoke — 2026-11-26

## What John ran

- `tauri dev` on the desktop through 11-24..26.
- The phone-sized graph: in his words, "as close as any tauri app I've seen to actually nailing what
  I want it to look like".
- Asks that came out of it, all landed: 10% padding, In progress wraps, no hypothesis band on the
  phone, the open note follows the focus.
- The 9a, build 11-26e, installed via adb: "Smokes clear as far as the stuff I'm worried about".

## Still open

- **Launch without the loading screen.** The only open ask from John. Landed in code afterwards
  (last focus + depth-2 neighborhood cached in localStorage, painted at mount, replaced by the full
  scan), together with the three approved card changes (In progress lights, the "lists N · to-test
  has 0" note, captures shown by frontmatter title). John has not run any of these yet; the build is
  `flownoter-11-26f.apk`. Agent-via-adb results are in `~/syncthing/flownoter-smoke-tests.md`.
- What John should look at on the 9a: force-stop, relaunch, does the graph show at once?
