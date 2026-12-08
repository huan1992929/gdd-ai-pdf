#!/usr/bin/env bash
# Stage the gdd AI pdf Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.gdd-ai-pdf-nightly"
mv "$stage/bin/pdfcraft" "$stage/bin/.gdd-ai-pdf-nightly/pdfcraft"
cp "$here/nightly-arch-launch.sh" "$stage/bin/pdfcraft"
chmod 755 "$stage/bin/pdfcraft"
# Keep OCR models under share/gdd-ai-pdf-nightly so the Arch nightly package can install
# side-by-side with stable com.gdd.aipdf without file conflicts on /usr/share/gdd-ai-pdf.
if [[ -d "$stage/share/gdd-ai-pdf" ]]; then
  mv "$stage/share/gdd-ai-pdf" "$stage/share/gdd-ai-pdf-nightly"
fi
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
