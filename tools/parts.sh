#!/bin/zsh
# Builds everything that File Converter needs beside the program, and puts it into src-tauri/parts, where the
# bundle takes it from.
# Use: tools/parts.sh <arm64|x86_64|universal>
set -e
here=${0:A:h}
out=$here/../src-tauri/parts
archs=($1)
[ $1 = universal ] && archs=(arm64 x86_64)
work=$(mktemp -d)
trap "rm -rf $work" EXIT
mkdir -p $out
# The compiler writes the places of all code into the program, as in tools/tauri.mjs.
flags=(--remap-path-prefix=${here:h}=. --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=${RUSTUP_HOME:-$HOME/.rustup}=rust)
export CARGO_ENCODED_RUSTFLAGS=${(pj:\x1f:)flags}
for arch in $archs; do
  $here/converter.sh $arch $work/$arch
  target=${arch/arm64/aarch64}-apple-darwin
  (cd $here/../src-tauri && cargo build -p converter --features program --release --locked --target $target)
  cp $here/../src-tauri/target/$target/release/converter $work/$arch
  grep -qaE "$HOME" $work/$arch/converter && { echo "The converter names a folder of this computer"; exit 1 }
done
for part in converter ffmpeg libpdfium.dylib; do
  lipo -create $work/*/$part -output $out/$part
  codesign --force --sign ${APPLE_SIGNING_IDENTITY:--} $out/$part
done
ls -l $out
