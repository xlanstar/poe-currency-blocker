#!/usr/bin/env bash
# Usage: render-template.sh <template> <os> <suffix>
# Substitutes @VERSION@ from $VERSION, @SHA256_<ARCH>@ of dist/poe-currency-blocker-<os>-<arch><suffix>
# and @SHA256_LICENSE@ of LICENSE.
set -euo pipefail

template=$1 os=$2 suffix=$3
sha() { sha256sum "$1" | cut -d' ' -f1; }

sed -e "s/@VERSION@/${VERSION#v}/g" \
    -e "s/@SHA256_AARCH64@/$(sha "dist/poe-currency-blocker-$os-aarch64$suffix")/" \
    -e "s/@SHA256_X86_64@/$(sha "dist/poe-currency-blocker-$os-x86_64$suffix")/" \
    -e "s/@SHA256_LICENSE@/$(sha LICENSE)/" \
    "$template"
