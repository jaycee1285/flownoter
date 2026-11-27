#!/usr/bin/env bash
# Build, zipalign, sign and copy the phone APK into ~/syncthing (no install).
# Usage: scripts/android-apk.sh [name]   (default name: flownoter-<MM-DD>x.apk, pass e.g. 11-26f)
# Signing key: ~/.android/flownoter.keystore alias flownoter (password android), so updates install over each other.
set -euo pipefail
cd "$(dirname "$0")/.."
name="${1:-flownoter-$(date +%m-%d)}"
out="$HOME/syncthing/${name%.apk}.apk"
nix develop "path:$PWD" -c bash -c '
  set -euo pipefail
  bun run tauri android build --apk --target aarch64
  unsigned=$(find src-tauri/gen/android -name "*-unsigned.apk" -printf "%T@ %p\n" | sort -n | tail -1 | cut -d" " -f2-)
  [ -n "$unsigned" ] || { echo "no unsigned apk found" >&2; exit 1; }
  bt=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
  tmp=$(mktemp -d)
  "$bt/zipalign" -f -p 4 "$unsigned" "$tmp/aligned.apk"
  "$bt/apksigner" sign --ks "$HOME/.android/flownoter.keystore" --ks-key-alias flownoter --ks-pass pass:android --key-pass pass:android --out "$0" "$tmp/aligned.apk"
  "$bt/apksigner" verify "$0" && echo "signed: $0"
' "$out"
sha256sum "$out"
