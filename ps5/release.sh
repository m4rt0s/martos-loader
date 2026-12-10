#!/bin/sh
# Publish target/ps5/kraken-mount.elf as a GitHub release of the fork, with the payloads.json that
# Payload Manager reads as a repo: https://github.com/m4rt0s/martos-loader/releases/latest/download/payloads.json
# Usage: ps5/release.sh   (tag = the Cargo version, no "v" so CI does not draft a second release;
# bump Cargo.toml, run ./ps5/build.sh and commit first. The in-app updater reads this release too.)
set -e
cd "$(dirname "$0")/.."
REPO=m4rt0s/martos-loader
BASE=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
TAG="$BASE"; VER="$BASE"
ELF=target/ps5/kraken-mount.elf
OUT=target/ps5/release; mkdir -p "$OUT"
cp "$ELF" "$OUT/martosloader.elf"
SUM=$(shasum -a 256 "$OUT/martosloader.elf" | cut -d' ' -f1)
cat > "$OUT/payloads.json" <<J
{
  "name": "Martos Loader",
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
      "description": "Browse a NAS over SMB, see a cover library and install PS5 packages. Fork of Kraken Mount.",
      "source": "https://github.com/$REPO"
    }
  ]
}
J
git push -q fork HEAD
gh release create "$TAG" "$OUT/martosloader.elf" "$OUT/payloads.json" --repo $REPO --target "$(git rev-parse HEAD)" \
  --title "Martos Loader $VER" --notes "Fork of Kraken Mount with the SMB library and install tabs. sha256 $SUM"
echo "payloads.json: https://github.com/$REPO/releases/latest/download/payloads.json"
