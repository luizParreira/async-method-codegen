#!/bin/sh
# Usage: ./check.sh [+toolchain]
set -e
cd "$(dirname "$0")"
export RUSTFLAGS="--emit=llvm-ir -Csymbol-mangling-version=v0"
rustc "$@" --version
cargo "$@" clean --quiet --target-dir target
cargo "$@" build --release --quiet --target-dir target
find target -name '*.ll' -exec grep -HE '^(define|declare).*_RNC' {} + |
    sed -E 's/.*(defines|awaits)-[^:]*:(define|declare).*[0-9](function|method)0.*/\1: \2 \3/' |
    sort
