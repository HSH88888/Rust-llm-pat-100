# 🐾 Rust-llm-pat-100

**말은 하지 않고, 듣고, 표정으로 답하는 순수 러스트 120-상태 감정 펫 10마리.**

거대한 언어 모델이 문장을 뱉는 대신, 이 펫들은 **귀**로 말을 알아듣고 **30가지 감정 × 4가지 강도 = 120개의
표정·색·귀/꼬리·움직임** 중 하나로 즉시 반응한다. 10마리는 3D 공간에서 각자 성격대로 살아가고,
마음에 들지 않으면 그 자리에서 "이 말엔 이 반응이야" 하고 가르칠 수 있다. 가르친 것은 폰 안의 작은 뇌에
바로 저장된다.

- 두뇌: **순수 러스트, 외부 크레이트 0개** (`rust-pet/Cargo.toml` 의 `[dependencies]` 가 비어 있음)
- 표정: 30감정 × 4강도 = **120개 고유 상태** (id 0..119)
- 판단: 한국어 글자/자모 n-gram 656차원 → 은닉 64(tanh) → 120(softmax) + 감정 단어 직결(wide)
- 크기: 파라미터 **64,248개(f32 257KB)**, 추론 **약 0.02ms**(release, 이 컨테이너 기준)
- 월드: **10마리**, 3D 좌표·이동·친밀도 10×10·감정 전염·생활 틱, `world_state.bin` 원자적 저장
- 앱: 표준 Java + `Canvas` 만으로 만든 **60fps 2D 동물 펫 + 직접 투영한 3D 공간**, arm64-v8a APK **약 0.89MB**
- 백그라운드: 화면을 꺼도 **24시간** 10마리가 계속 생활(포그라운드 서비스 + 알림)

> LLM 은 쓰지 않는다. 문장을 생성하지 않는다. 대신 귀(인코더)와 120-상태 판단 신경망, 10마리 월드,
> 그리고 즉석 학습만으로 "듣는 느낌"을 만든다.

---

## 1. 무엇을 하는가

| 사용자가 하는 일 | 펫이 하는 일 |
|---|---|
| "오늘 진짜 기분 좋아!" | 기쁨·많이 — 노란 몸이 두 번 튀고 음표가 떠오름 |
| "너무 슬프고 힘들어" | 위로·많이 — 복숭아색으로 가라앉고 다정형 모모가 다가와 토닥임 |
| "이게 뭐야?" | 호기심·조금 — 머리를 갸웃하고 물음표가 뜸, 코코가 귀를 까딱 |
| "졸려 죽겠어..." | 졸림·살짝 — 반쯤 감긴 눈, 축 처진 귀, zzz, 잠꾸러기 나나는 같이 졸음 |
| "나 화났어" | 삐짐·많이 — 붉은 몸이 부르르, `><` 눈, 귀가 뒤로 눕고 꼬리가 거세게 흔들림 |
| "배고파" | 배고픔 — 먹보형 포포가 제일 먼저 반응, 닭다리 이펙트 |
| 가르치기에서 "삐짐·조금" 선택 | 그 펫(또는 모두)의 반응이 즉시 바뀌고 `pet_brain.bin` 에 저장 |
| 펫을 콕 탭 | 그 펫이 선택되고 이름·성향·지금 감정·단짝이 보임. 그 펫에게만 가르칠 수 있음 |
| 24시간 백그라운드 켜기 | 화면을 꺼도 8초마다 생활 틱, 알림에 "🐾 10마리 생활 중 · 가장 신난 펫: 루루" |

말풍선은 없다. **색, 표정, 귀/꼬리 각도, 깜빡임, 바운스, 떨림, 호흡, 배경 파동, 이펙트**가 전부다.

---

## 2. 120개 상태 — 30감정 × 4강도

| 감정(30) |
|---|
| 기쁨 · 설렘 · 사랑 · 감동 · 뿌듯함 · 고마움 · 응원 · 신남 · 장난 · 호기심 |
| 집중 · 평온 · 나른함 · 졸림 · 멍때림 · 배고픔 · 부끄러움 · 놀람 · 당황 · 어리둥절 |
| 안도 · 위로 · 미안함 · 시무룩 · 삐짐 · 억울함 · 질투 · 경계 · 투덜거림 · 지침 |

| 강도(4) | 느낌 |
|---|---|
| 살짝 | 색이 옅고 움직임이 조용함 |
| 조금 | 기본 표정 |
| 많이 | 눈이 커지고 입이 벌어지며 이펙트가 늘어남 |
| 아주 | 색이 가장 짙고 귀·꼬리·앞발이 가장 활발함 |

상태 id = `감정 × 4 + 강도`. 각 상태는 다음을 구조화해서 돌려준다.

```json
{
  "id": 85, "name": "위로·조금", "emotion": "위로", "variant": "조금",
  "color": [255,176,132], "accent": [255,225,200], "bg": [255,243,234],
  "face":  {"eye":"closed","eyeSize":1.0,"eyeTilt":0,"eyeGap":1,
            "mouth":"smile","mouthOpen":0.2,"mouthWidth":1,"cheek":"blush",
            "effect":"heart","effectCount":2,
            "ear":"droop","earAngle":16,"tail":"curl","tailWag":0.3,"paw":0.15},
  "motion":{"bounce":0.1,"tremor":0,"breathHz":0.65,"ripple":0.35,
            "tilt":0,"spin":0,"blinkRate":0.35}
}
```

- 눈 15종: 초롱초롱 · 반짝임 · 반달웃음 · 초승달 · 윙크 · 감은눈 · 크게뜬눈 · 반쯤감은눈 · 가는눈 ·
  `><` · `@@`(소용돌이) · 별눈 · 하트눈 · 촉촉한눈물 · 점눈
- 입 14종: ω 고양이 입 · 미소 · 활짝 · 싱글벙글 · 작은 오 · 벌린 입 · 물결 · 일자 · 삐죽 · 찡그림 ·
  혀 · 오물오물 · 하품 · 씨익
- 귀 5종(perk/soft/twitch/droop/flat) × 각도, 꼬리 6종(up/curl/wag/swish/droop/tuck) × 흔들기,
  앞발 까딱임 — **120개 전부 서로 다른 조합**임을 테스트가 확인한다.

120개 전체 표: [`docs/states.md`](docs/states.md)

---

## 3. 10마리 3D 월드

| 이름 | 성향 | 색 | 귀 | 꼬리 | 좋아하는 결 |
|---|---|---|---|---|---|
| 모모 | 다정형 | 분홍 | soft | curl | 위로·사랑·감동·고마움 |
| 루루 | 활발형 | 주황 | perk | wag | 신남·기쁨·응원·장난 |
| 코코 | 호기심형 | 하늘 | twitch | up | 호기심·어리둥절·집중 |
| 보리 | 소심형 | 베이지 | droop | tuck | 경계·부끄러움·놀람 |
| 나나 | 잠꾸러기 | 라벤더 | droop | droop | 졸림·나른함·평온 |
| 토토 | 장난형 | 민트 | twitch | swish | 장난·신남·질투 |
| 깜이 | 깐깐형 | 슬레이트 | flat | swish | 집중·투덜거림·삐짐 |
| 별이 | 애교형 | 장미 | soft | curl | 사랑·부끄러움·설렘 |
| 두두 | 느긋형 | 세이지 | soft | curl | 평온·안도·나른함 |
| 포포 | 먹보형 | 크림 | perk | wag | 배고픔·기쁨·투덜거림 |

- **같은 말, 다른 반응**: 신경망이 그럴듯하다고 본 상위 8감정 안에서 성향 가중치가 고른다.
  "너무 졸려" → 나나는 졸림, 루루는 멍때림/신남, 두두는 나른함.
- **3D 공간**: 좌표 (x, y, z), 속도·방향(yaw), 에너지, 통통 튀는 높이(감정 바운스에 비례).
- **친밀도**: 10×10 행렬. 다정형이 슬픈 펫을 만나면 토닥이고 +0.12, 삐진 펫끼리 부딪히면 −0.06.
- **감정 전염**: 활발형의 신남이 주변에 옮고, 다정형이 울적한 펫에게 위로를 건넨다.
- **교류 로그**: "모모가 코코를 토닥여 줬어요", "루루의 신남이 별이에게 옮았어요" …
  조사(이/가, 을/를)는 받침을 보고 고른다.
- **저장**: `world_state.bin`(RUSTWLD1) — 위치·기분·친밀도·펫별 가르침·로그. tmp→fsync→rename.

```bash
cargo run --release --bin pet -- --world "너무 졸려 죽겠어"
```

---

## 4. 구조

```
rust-pet/                 순수 러스트 두뇌 (crate-type = rlib + cdylib)
  src/states.rs           120개 상태 표: 이름·RGB·표정·귀/꼬리·움직임
  src/lexicon.rs          한국어 감정 단서 사전 (30감정, 330여 단어)
  src/encoder.rs          귀: 정규화 + 자모 분해 + uni/bi/trigram 해싱 + 단서 120채널 = 656차원
  src/net.rs              656→64(tanh)→120(softmax) + 단서→감정 직결(wide), 64,248 파라미터
  src/teacher.rs          시드 학습용 교사 규칙(30감정 이웃) + 강도 사전확률
  src/corpus.rs           한국어 일상 대화 240문장(+증강 227) = 467개
  src/brain.rs            반응·기분 관성·즉석 학습·정확히 가르친 문장 기억·저장/복원
  src/world.rs            10마리 3D 월드: 성향·이동·친밀도·감정 전염·생활 틱·교류 로그
  src/store.rs            RUSTPET2/RUSTWLD1 바이너리 포맷 + tmp→fsync→rename 원자적 저장
  src/jni.rs              JNI 경계 (JNIEnv 함수 테이블 직접 호출, jni 크레이트 없음)
  src/bin/train_seed.rs   assets/seed.bin 생성기 (재현 가능)
  src/bin/pet.rs          PC CLI (--demo, --world, --why, --teach, --repl, --table)
  assets/seed.bin         미리 학습한 시드 가중치 (257,520B)
  tests/independent_test.rs  "외부 크레이트 0개" 규약·새 문장 정확도 검사
  tests/jni_host/         실제 JDK JVM 에 .so 를 올려 54개 확인을 수행하는 하네스

android/                  안드로이드 앱 (표준 Java + Canvas, 외부 라이브러리 없음)
  app/src/main/java/com/hsh88888/rustpet/
    MainActivity.java     원형/사각형, 3D 월드, 음성(ko-KR), 30감정 가르치기, 24시간 토글
    PetView.java          직접 투영한 3D 월드: 드래그 회전·핀치 줌·탭 선택·집중 보기·깊이 정렬
    PetArt.java           귀여운 동물 펫 그리기: 머리·몸통·귀·꼬리·앞발·큰 눈·삼각 코·ω 입·이펙트
    PetWorldService.java  24시간 포그라운드 서비스(8초 틱) + 알림 월드 요약
    WorldPet.java         월드 펫 JSON 파서
    WorldSnapshot.java    월드 한 장면 파서
    NativePet.java        JNI 선언 (librust_pet.so) — 단일 펫 API + 월드 API
    PetState.java         상태 JSON → 화면 파라미터
    Reaction.java         반응 JSON 파서
    MiniJson.java         외부 라이브러리 없는 작은 JSON 파서
    PetMath.java          애니메이션 수학 (단위 테스트 대상)
  app/src/main/jniLibs/arm64-v8a/librust_pet.so   829,648B
  app-debug.apk           빌드된 APK (R8 축소 + 디버그 키 서명)
tools/lld-linker.py       rust-lld 를 clang 드라이버처럼 보이게 하는 래퍼
android/build-native.sh   arm64-v8a .so 빌드
```

---

## 5. 어떻게 "알아듣는가"

1. **정규화** — 소문자화, 공백 정리, 문장부호(`? ! . ~ ,`)와 ㅋㅋ/ㅠㅠ 보존
2. **자모 분해** — `좋아` → `ㅈㅗㅎㅇㅏ` 로 풀어 `좋았어`·`좋네`와 어간을 공유
3. **해싱 n-gram** — 글자 uni/bi/trigram + 자모 trigram 을 512 버킷에 부호 해시(L2 정규화)
4. **감정 단서 채널** — 30감정 × 4(합·최댓값·부정·횟수) = 120차원.
   `안 좋아`는 `좋아`의 부정 채널로 들어가고, `진짜`·`너무`는 세기를 올린다.
5. **판단** — 656 → 64(tanh) → 120(softmax). 여기에 **단서 채널 → 감정 직결(wide) 경로**를 더해
   처음 보는 표현이라도 사전에 있는 단어는 즉시 감정으로 이어진다.
6. **해석** — 감정 30개의 확률을 먼저 합쳐 감정을 고르고, 그 안에서 강도를 고른다(계층적 디코딩).
   신경망이 확신하지 못하면(감정 확률 < 35%) 귀의 사전 분포를 절반 섞어 엉뚱한 표정을 막는다.
7. **기분 관성** — 직전 기분을 14% 섞어 반응이 툭툭 끊기지 않게 한다. 기분도 같이 저장된다.
8. **성향** — 10마리는 위 결과 중 상위 8감정 안에서 자기 성향 가중치로 다시 고른다.

### 시드 학습

`cargo run --release --bin train_seed` 로 467문장을 교사 규칙에 320 epoch 학습한다.
해시 특징 35%를 무작위로 지우는 dropout 으로 문장 암기를 막아, **처음 보는 문장 감정 정확도 100%**
(30문장 held-out, 감정 30종 각 1문장)를 얻었다. 결과는 `assets/seed.bin` 에 커밋되어
앱을 처음 켜도 "안녕"에 기쁨, "슬퍼"에 위로, "배고파"에 배고픔으로 반응한다.

### 즉석 학습

```rust
brain.learn_reaction("블루베리 파이", 97);  // 삐짐·조금
```

- Cross-Entropy 역전파 3걸음 (출력 lr 0.55, 은닉 0.10)
- **정확히 가르친 문장은 따로 기억**한다 — 다른 문장을 더 가르쳐도 잊지 않는다(최대 64문장)
- 펫 한 마리에게만 가르치면 그 펫의 `learned` 목록에 저장되고, "모두에게"면 공유 뇌에 학습
- `pet_brain.bin`·`world_state.bin` 에 **tmp → fsync → rename** 으로 저장
- 다음 실행에서 가중치·기분·학습 횟수·교정·칭찬·가르친 문장을 복원
- `reset()` 은 시드 뇌로 되돌리고 파일을 지운다

---

## 6. 빌드

### 두뇌 (PC)

```bash
cd rust-pet
cargo test                     # 85개 (lib 79 + 규약/정확도 6)
cargo test --release           # 1ms 추론 예산 포함
cargo run --release --bin train_seed          # assets/seed.bin 재생성
cargo run --release --bin pet -- "오늘 기분 좋아"
cargo run --release --bin pet -- --world "너무 졸려"
cargo run --release --bin pet -- --teach 97 "블루베리 파이"
cargo run --release --bin pet -- --repl
```

### JNI 경계를 실제 JVM 에서

```bash
JAVA_HOME=/path/to/jdk17 ./rust-pet/tests/jni_host/run.sh
# → 57개 확인 통과 (한글 왕복, 120상태, 10마리 월드, 서비스 핸들, 학습/저장/복원/초기화)
```

### 안드로이드 `.so`

```bash
ANDROID_NDK_HOME=/path/to/ndk ./android/build-native.sh
# 결과: android/app/src/main/jniLibs/arm64-v8a/librust_pet.so
```

NDK C 컴파일러가 없는 환경에서는 `tools/lld-linker.py`(rust-lld 래퍼)로 링크한다.
NEEDED 는 `libdl.so`, `libm.so`, `libc.so` 뿐이다.

### APK

```bash
cd android
# SDK 경로: ANDROID_HOME 환경변수 또는 android/local.properties 에 sdk.dir=...
./gradlew testDebugUnitTest      # 38개
./gradlew assembleRelease        # R8 + 리소스 축소, 디버그 키 서명 → app-release.apk
```

`android/app-debug.apk` 는 위 `assembleRelease` 산출물을 그대로 담은 것이다(886,846B, v2 서명).

---

## 7. 앱 사용법

1. **3D 월드** — 10마리가 바닥 위를 걸어 다니고 서로 만나 인사하고 토닥인다.
   손가락으로 드래그해 공간을 돌리고, 두 손가락으로 확대/축소한다.
2. **펫 탭** — 펫을 콕 누르면 선택되고 아래에 이름·성향·지금 감정·단짝이 뜬다. 그 펫에게만 가르칠 수 있다.
3. **집중 / 월드** — 상단 버튼으로 선택한 한 마리를 크게 보거나 10마리 월드로 돌아간다.
4. **원형 / 사각형** — 스마트워치·다마고치 느낌의 원형 ↔ 모니터 느낌의 사각형 전환
5. **🎤 말하기** — 마이크 권한을 허용하면 `ko-KR` 음성 인식으로 듣는다. 듣는 동안 파형 링이 퍼진다.
6. **텍스트** — 아래 입력창에 적고 보내기. 10마리가 각자 성격대로 반응한다.
7. **다른 반응 가르치기** — 30감정 그리드 + 강도 4개를 고르면 미리보기 펫이 바로 뜨고,
   "모모에게 / 모두에게" 중 골라 가르치면 그 자리에서 학습·저장된다.
8. **칭찬** — 지금 반응을 조금 더 강하게.
9. **24시간 백그라운드** — 켜면 화면을 꺼도 8초마다 생활 틱. 알림에 월드 요약이 뜨고 탭하면 앱으로 온다.
10. **초기화** — 가르친 내용과 월드 기록을 지우고 처음으로.

---

## 8. 검증 결과

| 항목 | 결과 |
|---|---|
| `cargo test` | **85개 통과** (lib 79 + 규약/정확도 6), 실패 0 |
| `cargo test --release` | 통과 — 200회 추론 평균 < 1ms (실측 약 0.02ms) |
| 시드 학습 | 학습 467문장 100%, held-out 30문장 감정 **100%** |
| `./gradlew testDebugUnitTest` | **38개 통과** (PetMath 16 · MiniJson 8 · Reaction 8 · WorldSnapshot 6) |
| PC JVM JNI | 실제 JDK 17 에 `System.load` 후 native 22개 함수 호출, **57개 확인 통과** |
| APK | `android/app-debug.apk` **886,846B**, `apksigner verify` v2 통과 |
| APK 구성 | `classes.dex` 65,156B · `lib/arm64-v8a/librust_pet.so` 829,648B · 리소스 약 6.4KB |
| `.so` | JNI 심볼 22개, NEEDED `libdl`·`libm`·`libc` 만, 120상태 이름·`RUSTPET2` 시드 포함 |
| 상태 | 120개 전부 서로 다른 색·표정·귀/꼬리·움직임 조합임을 테스트가 확인 |
| 월드 | 10마리 저장/복원, 성향별 다른 반응, 근접 상호작용·친밀도 변화 테스트 통과 |

---

## 9. 라이선스

MIT
