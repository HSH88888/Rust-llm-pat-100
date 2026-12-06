#!/usr/bin/env bash
# 순수 러스트 펫 뇌 → 안드로이드 arm64-v8a JNI .so
#
# 결과: android/app/src/main/jniLibs/arm64-v8a/librust_pet.so
#
# 요구:
#   rustup target add aarch64-linux-android
#   ANDROID_NDK_HOME — 완전한 NDK 면 clang 으로 링크하고,
#   C 컴파일러가 없는 부분 NDK 면 rust-lld 로 링크한다(tools/lld-linker.py).
#
# 사용:
#   ANDROID_NDK_HOME=/path/to/ndk ./android/build-native.sh
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/.." && pwd)
OUT="$HERE/app/src/main/jniLibs/arm64-v8a/librust_pet.so"
API="${ANDROID_API:-26}"
TARGET=aarch64-linux-android

if [ -z "${ANDROID_NDK_HOME:-}" ]; then
  for cand in "$HOME/Android/Sdk/ndk/"* /workspace/_scratch/ndk-mini /workspace/_scratch/ndk/android-ndk-r27c; do
    [ -d "$cand" ] && ANDROID_NDK_HOME="$cand" && break
  done
fi
[ -d "${ANDROID_NDK_HOME:-}" ] || { echo "ANDROID_NDK_HOME 를 지정하세요" >&2; exit 1; }

PRE="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt"
for h in linux-x86_64 darwin-x86_64 darwin-arm64; do
  [ -d "$PRE/$h" ] && HOSTDIR="$PRE/$h" && break
done
[ -n "${HOSTDIR:-}" ] || { echo "NDK prebuilt 툴체인을 찾지 못했습니다" >&2; exit 1; }
SYS="$HOSTDIR/sysroot"
CRT="$SYS/usr/lib/aarch64-linux-android/$API"
CLANG="$HOSTDIR/bin/aarch64-linux-android$API-clang"

mkdir -p "$(dirname "$OUT")"
cd "$ROOT/rust-pet"

if [ -x "$CLANG" ]; then
  echo "링커: $CLANG"
  CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CLANG" \
  RUSTFLAGS="-C strip=symbols" \
    cargo build --release --lib --target "$TARGET"
else
  echo "NDK C 컴파일러 없음 → rust-lld 로 링크 (tools/lld-linker.py, panic=abort)"
  # 부분 NDK 에는 libunwind.a 가 없어 빈 스텁으로 채운다(panic=abort 라 실제로 쓰지 않음).
  STUB="$ROOT/rust-pet/target/ndk-stub"
  mkdir -p "$STUB"
  # `ar` 가 없는 환경도 있어 빈 아카이브를 직접 만든다(panic=abort 라 실제로 쓰이지 않음).
  [ -f "$STUB/libunwind.a" ] || printf '!<arch>\n' > "$STUB/libunwind.a"
  CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ROOT/tools/lld-linker.py" \
  RUSTFLAGS="-C panic=abort -C strip=symbols \
    -C link-arg=-L$STUB \
    -C link-arg=-L$CRT \
    -C link-arg=-L$SYS/usr/lib/aarch64-linux-android \
    -C link-arg=$CRT/crtbegin_so.o \
    -C link-arg=$CRT/crtend_so.o" \
    cargo build --release --lib --target "$TARGET"
fi

cp "$ROOT/rust-pet/target/$TARGET/release/librust_pet.so" "$OUT"
echo "생성: $OUT"
ls -l "$OUT"
