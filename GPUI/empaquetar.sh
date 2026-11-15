#!/usr/bin/env bash
set -euo pipefail
RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SALIDA="${1:-$RAIZ/paquetes}"
TEMPORAL="$(mktemp -d)"
trap 'rm -rf "$TEMPORAL"' EXIT
cargo build --release --locked --manifest-path "$RAIZ/Cargo.toml"
rpmbuild -bb "$RAIZ/bookos-clock.spec" --define "_topdir $TEMPORAL" --define "raiz $RAIZ" --quiet
mkdir -p "$SALIDA"
cp "$TEMPORAL"/RPMS/*/*.rpm "$SALIDA/"
