#!/bin/sh
# Publish target/ps5/martosloader.elf as a GitHub release of the fork, with the payloads.json that
# Payload Manager reads as a repo: https://github.com/m4rt0s/martos-loader/releases/latest/download/payloads.json
# Usage: ps5/release.sh   (tag = the Cargo version, no "v" so CI does not draft a second release;
# bump Cargo.toml, run ./ps5/build.sh and commit first. The in-app updater reads this release too.)
set -e
cd "$(dirname "$0")/.."
REPO=m4rt0s/martos-loader
BASE=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
TAG="$BASE"; VER="$BASE"
ELF=target/ps5/martosloader.elf
OUT=target/ps5/release; mkdir -p "$OUT"
cp "$ELF" "$OUT/martosloader.elf"
SUM=$(shasum -a 256 "$OUT/martosloader.elf" | cut -d' ' -f1)
# Icon for Payload Manager: ps5/icon0.png at 128 px, inlined as a data URI.
sips -z 128 128 ps5/icon0.png --out "$OUT/icon128.png" >/dev/null
python3 ps5/quantize_icon.py "$OUT/icon128.png" "$OUT/icon.png"
printf '{\n  "icons": {\n    "martosloader": "data:image/png;base64,%s"\n  }\n}\n' "$(base64 < "$OUT/icon.png" | tr -d '\n')" > "$OUT/icons.json"
cat > "$OUT/payloads.json" <<J
{
  "name": "Martos Loader",
  "icons_url": "icons.json",
  "payloads": [
    {
      "id": "martosloader",
      "name": "Martos Loader",
      "filename": "martosloader.elf",
      "url": "https://github.com/$REPO/releases/download/$TAG/martosloader.elf",
      "version": "$VER",
      "last_update": "$(date +%Y-%m-%d)",
      "checksum": "$SUM",
      "category": "Games",
      "author": "m4rt0s",
      "description": "Browse a NAS over SMB, see a cover library and install PS5 packages. Based on Kraken Mount.",
      "source": "https://github.com/$REPO",
      "icon_key": "martosloader"
    }
  ]
}
J
git push -q fork HEAD:main
# Release notes: ps5/release-notes/<version>.md, Spanish first and then English (always), listing the changes.
NOTES="ps5/release-notes/$TAG.md"
[ -f "$NOTES" ] || { echo "missing $NOTES (write the changes in Spanish, then English)"; exit 1; }
cp "$NOTES" "$OUT/notes.md"; printf '\nsha256 `%s`\n' "$SUM" >> "$OUT/notes.md"
FILES="$OUT/martosloader.elf $OUT/payloads.json $OUT/icons.json"
if gh release view "$TAG" --repo $REPO >/dev/null 2>&1; then
  gh release upload "$TAG" $FILES --repo $REPO --clobber
  gh release edit "$TAG" --repo $REPO --notes-file "$OUT/notes.md"
else
  gh release create "$TAG" $FILES --repo $REPO --target "$(git rev-parse HEAD)" \
    --title "Martos Loader $VER" --notes-file "$OUT/notes.md"
fi
echo "payloads.json: https://github.com/$REPO/releases/latest/download/payloads.json"
