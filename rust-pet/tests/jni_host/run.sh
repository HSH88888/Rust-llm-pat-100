#!/usr/bin/env bash
# PC JVM 에서 JNI 경계를 실제로 시험한다.
#   1) 호스트용 cdylib 을 --features jni-host 로 빌드
#   2) NativePet.java + JniSmoke.java 를 javac 로 컴파일
#   3) java -Djava.library.path=... 로 실행 (JNIEnv 함수 테이블 인덱스 검증)
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
PET=$(cd "$HERE/../.." && pwd)
ROOT=$(cd "$PET/.." && pwd)
OUT="$PET/target/jni-host"
JAVA="${JAVA_HOME:+$JAVA_HOME/bin/}java"
JAVAC="${JAVA_HOME:+$JAVA_HOME/bin/}javac"

cd "$PET"
cargo build --release --features jni-host

rm -rf "$OUT"
mkdir -p "$OUT"
"$JAVAC" -encoding UTF-8 -d "$OUT" \
  "$ROOT/android/app/src/main/java/com/hsh88888/rustpet/NativePet.java" \
  "$HERE/JniSmoke.java"

"$JAVA" -Dfile.encoding=UTF-8 -Djava.library.path="$PET/target/release" -cp "$OUT" JniSmoke
