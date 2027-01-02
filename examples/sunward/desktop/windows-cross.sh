#!/usr/bin/env bash
# macOS / Linux host with an unpacked UCRT LLVM-MinGW distribution.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${LLVM_MINGW_PREFIX:?Set LLVM_MINGW_PREFIX to the LLVM-MinGW directory}"
export PATH="$LLVM_MINGW_PREFIX/bin:$PATH"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
if [[ -d levels ]]; then export RNKIT_BAKE_LEVELS="${RNKIT_BAKE_LEVELS:-$PWD/levels}"; fi
base="${CARGO_TARGET_DIR:-$PWD/target}"
static="$base/windows-static"
mkdir -p "$static"
cp "$LLVM_MINGW_PREFIX/x86_64-w64-mingw32/lib/libunwind.a" "$static/"
cargo rustc --locked --profile play --target x86_64-pc-windows-gnullvm \
    -p rnkit-gallery --bin rnkit-gallery -- -L "native=$static" -l static=unwind -C strip=symbols
out="$base/windows-x64"
mkdir -p "$out"
cp "$base/x86_64-pc-windows-gnullvm/play/rnkit-gallery.exe" "$out/Sunward.exe"
cp "$LLVM_MINGW_PREFIX/LICENSE.TXT" "$out/LLVM-LICENSE.txt"
cp desktop/check-windows.cmd "$out/"
llvm-objdump -p "$out/Sunward.exe" > "$static/imports.txt"
if grep -Ei 'DLL Name: (libunwind|libc\+\+|libgcc)' "$static/imports.txt"; then
    echo 'Unexpected external LLVM runtime dependency' >&2
    exit 1
fi
echo "$out/Sunward.exe"
