#!/bin/sh
# Usage: ./check.sh [+toolchain]
# Extra compiler flags: RUSTFLAGS=-Zshare-generics=yes ./check.sh +nightly
set -e
cd "$(dirname "$0")"
export RUSTFLAGS="$RUSTFLAGS -Csymbol-mangling-version=v0"
rustc "$@" --version
cargo "$@" clean --quiet --target-dir target
cargo "$@" build --release --quiet --target-dir target
./target/release/app
symbols=$(nm target/release/app)
echo "sync_method: $(echo "$symbols" | grep -c ' [tT] _*RNv.*sync_method')"
echo "async_method: $(echo "$symbols" | grep -c ' [tT] _*RNC.*async_method')"
