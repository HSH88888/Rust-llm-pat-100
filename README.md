# 🐾 Rust-llm-pat-100

**말은 하지 않고, 듣고, 표정으로 답하는 순수 러스트 100-상태 감정 펫.**

거대한 언어 모델이 문장을 뱉는 대신, 이 펫은 **귀**로 말을 알아듣고 **100개의 표정·색·움직임** 중
하나로 즉시 반응한다. 마음에 들지 않으면 그 자리에서 "이 말엔 이 반응이야" 하고 가르칠 수 있고,
가르친 것은 폰 안의 작은 뇌에 바로 저장된다.

- 두뇌: **순수 러스트, 외부 크레이트 0개** (`rust-pet/Cargo.toml` 의 `[dependencies]` 가 비어 있음)
- 표정: 10감정 × 10행동 변주 = **100개 고유 상태** (id 0..99)
- 판단: 한국어 글자/자모 n-gram 576차원 → 은닉 48(tanh) → 100(softmax) + 감정 단어 직결(wide)
- 크기: 파라미터 **36,596개(f32 146KB)**, 추론 **약 0.02ms**(release, 이 컨테이너 기준)
- 앱: 표준 Java + `Canvas` 만으로 만든 **60fps 2D 펫**, arm64-v8a APK **약 0.66MB**

> LLM 은 쓰지 않는다. 문장을 생성하지 않는다. 대신 귀(인코더)와 100-상태 판단 신경망, 그리고
> 즉석 학습만으로 "듣는 느낌"을 만든다.

---

## 1. 무엇을 하는가

| 사용자가 하는 일 | 펫이 하는 일 |
|---|---|
| "오늘 진짜 기분 좋아!" | 기쁨·점프 — 노란 몸이 두 번 튀고 별이 떠오름 |
| "너무 슬프고 힘들어" | 위로·반짝임 — 복숭아색으로 가라앉고 하트가 천천히 떠오름 |
| "이게 뭐야?" | 호기심·고개갸웃 — 머리를 14° 기울이고 물음표가 뜸 |
| "졸려 죽겠어..." | 졸림·느린눈 — 반쯤 감긴 눈, 느린 호흡, zzz |
| "나 화났어" | 삐짐·부르르 — 붉은 몸이 부르르 떨고 >< 눈 |
| 가르치기에서 "삐짐·하트" 선택 | 그 말에 대한 반응이 즉시 바뀌고 `pet_brain.bin` 에 저장 |

말풍선은 없다. **색, 표정, 깜빡임, 바운스, 떨림, 호흡, 배경 파동, 이펙트**가 전부다.

---

## 2. 100개 상태

| 감정(10) | 행동 변주(10) |
|---|---|
| 기쁨 · 설렘 · 장난 · 호기심 · 평온 · 졸림 · 놀람 · 삐짐 · 위로 · 경계 | 반짝임 · 점프 · 고개갸웃 · 하트 · 파동 · 부르르 · 웅크림 · 느린눈 · 둥실 · 빙글 |

상태 id = `감정 × 10 + 변주`. 각 상태는 다음을 구조화해서 돌려준다.

```json
{
  "id": 0, "name": "기쁨·반짝임", "emotion": "기쁨", "variant": "반짝임",
  "color": [255,196,64], "accent": [255,239,168], "bg": [255,247,222],
  "face":  {"eye":"happy_arc","eyeSize":1.05,"eyeTilt":-4,"eyeGap":1,
            "mouth":"open_smile","mouthOpen":0.55,"mouthWidth":1,
            "cheek":"blush","effect":"sparkle","effectCount":4},
  "motion":{"bounce":0.45,"tremor":0.02,"breathHz":1.6,"ripple":0.55,
            "tilt":0,"spin":0,"blinkRate":1.1}
}
```

100개 전체 표: [`docs/states.md`](docs/states.md)

---

## 3. 구조

```
rust-pet/                 순수 러스트 두뇌 (crate-type = rlib + cdylib)
  src/states.rs           100개 상태 표: 이름·RGB·표정·움직임
  src/lexicon.rs          한국어 감정 단서 사전 (핵심어·부정어·강조어)
  src/encoder.rs          귀: 정규화 + 자모 분해 + uni/bi/trigram 해싱 + 단서 채널 = 576차원
  src/net.rs             576→48(tanh)→100(softmax) + 단서→감정 직결(wide), 36,596 파라미터
  src/teacher.rs         시드 학습용 교사 규칙 + 변주 사전확률
  src/corpus.rs          한국어 일상 대화 175문장(+증강 158) = 333개
  src/brain.rs           반응·기분 관성·즉석 학습·저장/복원
  src/store.rs           RUSTPET2 바이너리 포맷 + tmp→fsync→rename 원자적 저장
  src/jni.rs             JNI 경계 (JNIEnv 함수 테이블 직접 호출, jni 크레이트 없음)
  src/bin/train_seed.rs  assets/seed.bin 생성기 (재현 가능)
  src/bin/pet.rs         PC CLI (--demo, --why, --teach, --repl, --table)
  assets/seed.bin        미리 학습한 시드 가중치 (146,828B)
  tests/independent_test.rs  "외부 크레이트 0개" 규약·새 문장 정확도 검사
  tests/jni_host/        실제 JDK JVM 에 .so 를 올려 JNI 경계를 시험하는 하네스

android/                  안드로이드 앱 (표준 Java + Canvas, 외부 라이브러리 없음)
  app/src/main/java/com/hsh88888/rustpet/
    MainActivity.java     원형/사각형 토글, 음성(ko-KR), 텍스트, 가르치기, 칭찬, 초기화
    PetView.java          60fps 캔버스: 프레임·배경 파동·몸·눈·입·볼·이펙트·귀 기울임
    NativePet.java        JNI 선언 (librust_pet.so)
    PetState.java         상태 JSON → 화면 파라미터
    Reaction.java         반응 JSON 파서
    MiniJson.java         외부 라이브러리 없는 작은 JSON 파서
    PetMath.java          애니메이션 수학 (단위 테스트 대상)
  app/src/main/jniLibs/arm64-v8a/librust_pet.so   618,888B
  app-debug.apk           빌드된 APK (R8 축소 + 디버그 키 서명)
tools/lld-linker.py       rust-lld 를 clang 드라이버처럼 보이게 하는 래퍼
android/build-native.sh   arm64-v8a .so 빌드
```

---

## 4. 어떻게 "알아듣는가"

1. **정규화** — 소문자화, 공백 정리, 문장부호(`? ! . ~ ,`)와 ㅋㅋ/ㅠㅠ 보존
2. **자모 분해** — `좋아` → `ㅈㅗㅎㅇㅏ` 로 풀어 `좋았어`·`좋네`와 어간을 공유
3. **해싱 n-gram** — 글자 uni/bi/trigram + 자모 trigram 을 512 버킷에 부호 해시(L2 정규화)
4. **감정 단서 채널** — 10감정 × 4(합·최댓값·부정·횟수) = 40차원.
   `안 좋아`는 `좋아`의 부정 채널로 들어가고, `진짜`·`너무`는 세기를 올린다.
5. **판단** — 576 → 48(tanh) → 100(softmax). 여기에 **단서 채널 → 감정 직결(wide) 경로**를 더해
   처음 보는 표현이라도 사전에 있는 단어는 즉시 감정으로 이어진다.
6. **해석** — 감정 10개의 확률을 먼저 합쳐 감정을 고르고, 그 안에서 변주를 고른다(계층적 디코딩).
   신경망이 확신하지 못하면(감정 확률 < 35%) 귀의 사전 분포를 절반 섞어 엉뚱한 표정을 막는다.
7. **기분 관성** — 직전 기분을 14% 섞어 반응이 툭툭 끊기지 않게 한다. 기분도 같이 저장된다.

### 시드 학습

`cargo run --release --bin train_seed` 로 333문장을 교사 규칙에 320 epoch 학습한다.
해시 특징 35%를 무작위로 지우는 dropout 으로 문장 암기를 막아, **처음 보는 문장 감정 정확도 100%**
(18문장 held-out, 평가 기준: 계층적 감정 선택)를 얻었다. 결과는 `assets/seed.bin` 에 커밋되어
앱을 처음 켜도 "안녕"에 기쁨, "슬퍼"에 위로로 반응한다.

### 즉석 학습

```rust
brain.learn_reaction("블루베리 파이", 73);  // 삐짐·하트
```

- Cross-Entropy 역전파 3걸음 (출력 lr 0.55, 은닉 0.10)
- 기분도 목표 쪽으로 절반 이동
- `pet_brain.bin` 에 **tmp → fsync → rename** 으로 저장 (저장 중 전원이 꺼져도 반쯤 쓰인 파일 없음)
- 다음 실행에서 가중치·기분·학습 횟수·교정·칭찬 횟수를 복원
- `reset()` 은 시드 뇌로 되돌리고 파일을 지운다

---

## 5. 빌드

### 두뇌 (PC)

```bash
cd rust-pet
cargo test                 # 65개
cargo test --release       # 1ms 추론 예산 포함
cargo run --release --bin train_seed          # assets/seed.bin 재생성
cargo run --release --bin pet -- "오늘 기분 좋아"
cargo run --release --bin pet -- --why "심심해"
cargo run --release --bin pet -- --teach 73 "블루베리 파이"
cargo run --release --bin pet -- --repl
```

### JNI 경계를 실제 JVM 에서

```bash
JAVA_HOME=/path/to/jdk17 ./rust-pet/tests/jni_host/run.sh
# → 32개 확인 통과 (한글 문자열, 100상태 직렬화, 학습/저장/복원/초기화)
```

### 안드로이드 `.so`

```bash
ANDROID_NDK_HOME=/path/to/ndk ./android/build-native.sh
# 결과: android/app/src/main/jniLibs/arm64-v8a/librust_pet.so
```

NDK C 컴파일러가 없는 환경에서는 `tools/lld-linker.py`(rust-lld 래퍼)로 링크한다.
이 저장소의 `.so` 는 부분 NDK(r27c sysroot, API 26)로 그렇게 빌드했다.
NEEDED 는 `libdl.so`, `libm.so`, `libc.so` 뿐이다.

### APK

```bash
cd android
# SDK 경로: ANDROID_HOME 환경변수 또는 android/local.properties 에 sdk.dir=...
./gradlew testDebugUnitTest      # 32개
./gradlew assembleRelease        # R8 + 리소스 축소, 디버그 키 서명 → app-release.apk
```

`android/app-debug.apk` 는 위 `assembleRelease` 산출물을 그대로 담은 것이다(약 0.66MB, v2 서명).

---

## 6. 앱 사용법

1. **원형 / 사각형** — 상단 버튼으로 스마트워치·다마고치 느낌의 원형 ↔ 모니터 느낌의 사각형 전환
2. **🎤 말하기** — 마이크 권한을 허용하면 `ko-KR` 음성 인식으로 듣는다. 듣는 동안 귀가 커지고
   파형 링이 퍼진다. 말하는 중간 결과에도 표정이 실시간으로 바뀐다.
3. **텍스트** — 아래 입력창에 적고 보내기
4. **다른 반응 가르치기** — 감정 10개 × 행동 변주 10개를 고르면 미리보기 표정이 바로 뜨고,
   "가르치기"를 누르면 그 자리에서 학습·저장된다
5. **칭찬** — 지금 반응을 조금 더 강하게
6. **초기화** — 가르친 내용을 지우고 시드 뇌로

---

## 7. 검증 결과

| 항목 | 결과 |
|---|---|
| `cargo test` | **65개 통과** (lib 59 + 규약/정확도 6), 실패 0 |
| `cargo test --release` | 통과 — 200회 추론 평균 < 1ms (실측 약 0.02ms) |
| 시드 학습 | 학습 333문장 100%, held-out 18문장 감정 100% |
| `./gradlew testDebugUnitTest` | **32개 통과** (PetMath 16 · MiniJson 8 · Reaction 8) |
| PC JVM JNI | 실제 JDK 17 에 `System.load` 후 native 13+1개 함수 호출, **32개 확인 통과** |
| APK | `android/app-debug.apk` **658,882B**, `apksigner verify` v2 통과 |
| APK 구성 | `classes.dex` 45,988B · `lib/arm64-v8a/librust_pet.so` 618,888B · 리소스 1,452B |
| `.so` | JNI 심볼 14개, NEEDED `libdl`·`libm`·`libc` 만, 상태 이름·`RUSTPET2` 시드 포함 |
| dex | `NativePet` 의 native 메서드 14개가 R8 후에도 원래 이름으로 유지 |

APK SHA-256: `c27648b6ca7dcbd75451fef735b08e954843cf98dd22f16ffc4cd49b553b1552`

---

## 8. 한계 / 알아 둘 점

- **실기기 실행은 확인하지 못했다.** 빌드·유닛테스트·호스트 JVM JNI·APK 정적 검증까지다.
  이 컨테이너에는 연결된 안드로이드 기기나 에뮬레이터가 없다.
- 음성 인식은 기기의 `RecognitionService`(예: Google 앱)에 의존한다. 서비스가 없으면
  텍스트 입력으로 안내한다. 한국어 인식 품질은 그 서비스의 몫이다.
- APK 는 **arm64-v8a 전용**이다(32비트 기기·x86 에뮬레이터 설치 불가).
- 시드는 사람이 쓴 감정 규칙을 따라 하도록 학습한 것이다. 풍자·반어·긴 문맥은 이해하지 못한다.
  대신 가르치면 즉시 바뀐다.
- `pet_brain.bin` 은 앱 전용 저장소(`getFilesDir()`)에 있다. 앱을 삭제하면 함께 사라진다.
- 변주(variant)는 문장부호·강조어·애정 표현에서 고르는 규칙이 강하다. 같은 감정이라도
  `!`가 붙으면 점프, `?`면 고개갸웃, `...`면 느린눈 쪽으로 간다.

---

## 9. 라이선스

MIT
