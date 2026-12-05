//! 100개 상태/행동 공간.
//!
//! 10가지 핵심 감정 × 10가지 강도·행동 변주 = 100개 고유 상태(0..100).
//! 각 상태는 이름, 색(RGB 3종), 표정 파라미터, 움직임 파라미터를 갖는다.
//! 이 표가 안드로이드 화면에 그대로 내려가므로, 숫자를 바꾸면 펫의 얼굴이 바뀐다.

use std::sync::OnceLock;

/// 감정 이름 10종 (상태 id = 감정 * 10 + 변주)
pub const EMOTIONS: [&str; 10] = [
    "기쁨", "설렘", "장난", "호기심", "평온", "졸림", "놀람", "삐짐", "위로", "경계",
];

/// 영어 이름(로그·README·테스트용)
pub const EMOTION_KEYS: [&str; 10] = [
    "joy", "flutter", "playful", "curious", "calm", "sleepy", "surprise", "sulky", "comfort", "wary",
];

/// 강도·행동 변주 10종
pub const VARIANTS: [&str; 10] = [
    "반짝임", "점프", "고개갸웃", "하트", "파동", "부르르", "웅크림", "느린눈", "둥실", "빙글",
];

pub const VARIANT_KEYS: [&str; 10] = [
    "sparkle", "jump", "tilt", "heart", "ripple", "shiver", "curl", "slowblink", "float", "spin",
];

pub const STATE_COUNT: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// 눈 모양: round | happy_arc | wink | closed | wide | half | squint | cross | spiral |
    /// star | crescent | dot | tear
    pub eye: &'static str,
    pub eye_size: f32,
    /// 눈 기울기(도). 음수면 바깥쪽이 올라간 반달.
    pub eye_tilt: f32,
    pub eye_gap: f32,
    /// 입 모양: smile | open_smile | grin | small_o | gasp | wavy | flat | pout | frown |
    /// cat | tongue
    pub mouth: &'static str,
    pub mouth_open: f32,
    pub mouth_width: f32,
    /// 볼: none | blush | sweat | anger | shadow | tear
    pub cheek: &'static str,
    /// 이펙트: none | heart | note | question | bolt | zzz | sparkle | star | drop | anger | cloud
    pub effect: &'static str,
    pub effect_count: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// 세로 바운스 진폭(0..1)
    pub bounce: f32,
    /// 고주파 떨림(0..1)
    pub tremor: f32,
    /// 호흡(숨쉬기) 속도 Hz
    pub breath_hz: f32,
    /// 배경 글로우 파동 진폭(0..1)
    pub ripple: f32,
    /// 머리 기울기(도)
    pub tilt: f32,
    /// 이펙트 회전(0..1)
    pub spin: f32,
    /// 깜빡임 빈도 배율
    pub blink_rate: f32,
}

#[derive(Clone, Debug)]
pub struct State {
    pub id: u16,
    pub emotion: u8,
    pub variant: u8,
    pub name: String,
    pub emotion_name: &'static str,
    pub variant_name: &'static str,
    pub emotion_key: &'static str,
    pub variant_key: &'static str,
    pub color: [u8; 3],
    pub accent: [u8; 3],
    pub bg: [u8; 3],
    pub face: Face,
    pub motion: Motion,
}

struct Base {
    color: [u8; 3],
    accent: [u8; 3],
    bg: [u8; 3],
    face: Face,
    motion: Motion,
}

const fn base(
    color: [u8; 3],
    accent: [u8; 3],
    bg: [u8; 3],
    eye: &'static str,
    eye_size: f32,
    eye_tilt: f32,
    eye_gap: f32,
    mouth: &'static str,
    mouth_open: f32,
    cheek: &'static str,
    effect: &'static str,
    effect_count: u8,
    bounce: f32,
    tremor: f32,
    breath_hz: f32,
    ripple: f32,
    tilt: f32,
    blink_rate: f32,
) -> Base {
    Base {
        color,
        accent,
        bg,
        face: Face {
            eye,
            eye_size,
            eye_tilt,
            eye_gap,
            mouth,
            mouth_open,
            mouth_width: 1.0,
            cheek,
            effect,
            effect_count,
        },
        motion: Motion {
            bounce,
            tremor,
            breath_hz,
            ripple,
            tilt,
            spin: 0.0,
            blink_rate,
        },
    }
}

fn bases() -> [Base; 10] {
    [
        // 0 기쁨 — 햇살 노랑, 반달 눈, 크게 웃음
        base(
            [255, 196, 64], [255, 236, 150], [255, 247, 222],
            "happy_arc", 1.05, -4.0, 1.0, "open_smile", 0.55, "blush", "note", 3,
            0.45, 0.02, 1.6, 0.30, 0.0, 1.1,
        ),
        // 1 설렘 — 분홍, 반짝이는 눈, 작은 오, 하트
        base(
            [255, 120, 170], [255, 200, 220], [255, 235, 243],
            "sparkle", 1.15, 0.0, 1.02, "small_o", 0.35, "blush", "heart", 4,
            0.35, 0.03, 1.9, 0.45, 0.0, 1.5,
        ),
        // 2 장난 — 초록, 윙크, 혀 내밀기
        base(
            [110, 215, 130], [200, 255, 190], [232, 250, 228],
            "wink", 1.0, 6.0, 1.0, "tongue", 0.50, "none", "note", 3,
            0.60, 0.06, 1.5, 0.25, 0.0, 0.9,
        ),
        // 3 호기심 — 하늘색, 동그란 눈, 물음표
        base(
            [86, 186, 255], [190, 230, 255], [228, 244, 255],
            "round", 1.25, 0.0, 1.05, "small_o", 0.45, "none", "question", 1,
            0.18, 0.0, 1.0, 0.20, 8.0, 0.8,
        ),
        // 4 평온 — 세이지, 초승달 눈, 잔잔한 숨
        base(
            [128, 198, 175], [205, 240, 225], [234, 247, 241],
            "crescent", 0.95, 0.0, 1.0, "smile", 0.15, "none", "none", 0,
            0.06, 0.0, 0.45, 0.25, 0.0, 0.45,
        ),
        // 5 졸림 — 라벤더, 반쯤 감긴 눈, zzz
        base(
            [150, 150, 210], [215, 212, 250], [238, 236, 252],
            "half", 0.85, 0.0, 1.0, "wavy", 0.12, "shadow", "zzz", 2,
            0.04, 0.0, 0.28, 0.15, 0.0, 0.22,
        ),
        // 6 놀람 — 주황, 크게 뜬 눈, 벌린 입, 번개
        base(
            [255, 152, 58], [255, 220, 160], [255, 240, 224],
            "wide", 1.45, 0.0, 1.10, "gasp", 0.80, "sweat", "bolt", 2,
            0.55, 0.25, 2.0, 0.50, 0.0, 0.25,
        ),
        // 7 삐짐 — 빨강, >< 눈, 삐죽 입, 화남 표시
        base(
            [232, 104, 116], [255, 190, 190], [255, 232, 232],
            "cross", 1.0, -8.0, 1.0, "pout", 0.30, "anger", "anger", 1,
            0.12, 0.15, 1.35, 0.20, -7.0, 0.7,
        ),
        // 8 위로 — 복숭아, 감은 눈, 따뜻한 미소
        base(
            [255, 176, 132], [255, 225, 200], [255, 243, 234],
            "closed", 1.0, 0.0, 1.0, "smile", 0.20, "blush", "heart", 2,
            0.10, 0.0, 0.65, 0.35, 0.0, 0.35,
        ),
        // 9 경계 — 슬레이트, 가는 눈, 굳은 입, 먹구름
        base(
            [108, 128, 164], [190, 205, 225], [233, 238, 246],
            "squint", 0.95, 4.0, 1.0, "flat", 0.08, "sweat", "cloud", 1,
            0.08, 0.12, 1.1, 0.18, -4.0, 1.3,
        ),
    ]
}

fn clamp_u8(v: f32) -> u8 {
    if v <= 0.0 {
        0
    } else if v >= 255.0 {
        255
    } else {
        v as u8
    }
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [
        clamp_u8(a[0] as f32 + (b[0] as f32 - a[0] as f32) * t),
        clamp_u8(a[1] as f32 + (b[1] as f32 - a[1] as f32) * t),
        clamp_u8(a[2] as f32 + (b[2] as f32 - a[2] as f32) * t),
    ]
}

/// 감정·변주 하나를 실제 상태로 조립한다. 변주가 표정과 움직임을 조금씩 비튼다.
fn combine(emotion: usize, variant: usize, base: &Base) -> State {
    let mut face = base.face;
    let mut motion = base.motion;
    let mut color = base.color;
    let mut accent = base.accent;

    match variant {
        // 반짝임 — 잔잔하게 빛나는 기본형
        0 => {
            face.effect = "sparkle";
            face.effect_count = 4;
            motion.ripple += 0.25;
            accent = mix(accent, [255, 255, 255], 0.18);
        }
        // 점프 — 크게 튄다
        1 => {
            motion.bounce += 0.45;
            face.effect = "star";
            face.effect_count = 3;
            face.mouth_open = (face.mouth_open + 0.20).min(1.0);
            face.mouth_width *= 1.1;
        }
        // 고개갸웃 — 머리를 기울이고 궁금한 얼굴
        2 => {
            motion.tilt += 14.0;
            face.effect = "question";
            face.effect_count = 1;
            face.eye_size *= 1.06;
            face.mouth = if face.mouth == "flat" { "small_o" } else { face.mouth };
        }
        // 하트 — 볼이 붉어지고 하트가 뜬다
        3 => {
            face.effect = "heart";
            face.effect_count = 4;
            face.cheek = "blush";
            accent = mix(accent, [255, 120, 160], 0.35);
            motion.ripple += 0.2;
        }
        // 파동 — 배경이 크게 물결친다
        4 => {
            motion.ripple += 0.70;
            face.effect = "note";
            face.effect_count = 3;
            motion.bounce += 0.12;
        }
        // 부르르 — 떨림, 강한 감정
        5 => {
            motion.tremor += 0.80;
            face.effect = "bolt";
            face.effect_count = 2;
            face.eye_size *= 0.92;
            if face.eye == "happy_arc" || face.eye == "crescent" {
                face.eye = "round";
            }
        }
        // 웅크림 — 작아지고 어두워진다
        6 => {
            motion.bounce *= 0.35;
            motion.breath_hz *= 0.72;
            face.eye_size *= 0.72;
            face.mouth_open *= 0.45;
            face.effect = "drop";
            face.effect_count = 2;
            color = mix(color, [70, 70, 90], 0.18);
        }
        // 느린눈 — 반쯤 감고 천천히 깜빡인다
        7 => {
            face.eye = "half";
            face.effect = "sparkle";
            face.effect_count = 1;
            motion.blink_rate *= 0.35;
            motion.breath_hz *= 0.8;
        }
        // 둥실 — 붕 뜨는 느낌
        8 => {
            motion.bounce += 0.22;
            motion.tilt += -6.0;
            motion.breath_hz *= 0.85;
            face.effect = if emotion == 5 { "zzz" } else { "sparkle" };
            face.effect_count = 2;
            accent = mix(accent, [255, 255, 255], 0.25);
        }
        // 빙글 — 회전. 기쁨·설렘·장난·호기심·놀람은 별 눈, 가라앉은 감정은 어지러운 눈.
        9 => {
            motion.spin = 1.0;
            motion.ripple += 0.3;
            face.effect = "star";
            face.effect_count = 2;
            face.eye = match emotion {
                0 | 1 | 2 | 3 | 6 => "star",
                4 | 5 | 8 => "closed",
                _ => "spiral",
            };
        }
        _ => {}
    }

    // 변주 번호가 커질수록 표정이 조금씩 강해진다.
    let k = variant as f32;
    face.eye_size = (face.eye_size * (1.0 + 0.025 * k)).clamp(0.5, 1.9);
    face.mouth_open = (face.mouth_open + 0.03 * k).clamp(0.0, 1.0);
    motion.bounce = motion.bounce.clamp(0.0, 1.0);
    motion.tremor = motion.tremor.clamp(0.0, 1.0);
    motion.ripple = motion.ripple.clamp(0.0, 1.0);
    motion.breath_hz = motion.breath_hz.clamp(0.15, 2.4);

    State {
        id: (emotion * 10 + variant) as u16,
        emotion: emotion as u8,
        variant: variant as u8,
        name: format!("{}·{}", EMOTIONS[emotion], VARIANTS[variant]),
        emotion_name: EMOTIONS[emotion],
        variant_name: VARIANTS[variant],
        emotion_key: EMOTION_KEYS[emotion],
        variant_key: VARIANT_KEYS[variant],
        color,
        accent,
        bg: base.bg,
        face,
        motion,
    }
}

fn build() -> [State; STATE_COUNT] {
    let b = bases();
    std::array::from_fn(|i| combine(i / 10, i % 10, &b[i / 10]))
}

pub fn states() -> &'static [State; STATE_COUNT] {
    static TABLE: OnceLock<[State; STATE_COUNT]> = OnceLock::new();
    TABLE.get_or_init(build)
}

pub fn state(id: usize) -> &'static State {
    let table = states();
    &table[id.min(STATE_COUNT - 1)]
}

/// 새 펫이 처음 켜졌을 때의 기분 — 평온·반짝임.
pub fn default_state() -> usize {
    40
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn has_exactly_one_hundred_unique_states() {
        let table = states();
        assert_eq!(table.len(), 100);
        let ids: HashSet<u16> = table.iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), 100);
        assert_eq!(table[0].id, 0);
        assert_eq!(table[99].id, 99);
        for (i, s) in table.iter().enumerate() {
            assert_eq!(s.id as usize, i);
            assert_eq!(s.emotion as usize, i / 10);
            assert_eq!(s.variant as usize, i % 10);
        }
    }

    #[test]
    fn every_emotion_has_ten_variants() {
        for e in 0..10 {
            for v in 0..10 {
                let s = state(e * 10 + v);
                assert_eq!(s.emotion_name, EMOTIONS[e]);
                assert_eq!(s.variant_name, VARIANTS[v]);
                assert!(s.name.contains('·'));
            }
        }
    }

    #[test]
    fn names_are_korean_and_unique() {
        let names: HashSet<&str> = states().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names.len(), 100);
        assert!(states()[40].name == "평온·반짝임");
        assert_eq!(state(99).name, "경계·빙글");
    }

    #[test]
    fn parameters_stay_in_usable_ranges() {
        for s in states() {
            assert!(s.face.eye_size >= 0.5 && s.face.eye_size <= 1.9, "{}", s.name);
            assert!(s.face.eye_gap >= 0.8 && s.face.eye_gap <= 1.3);
            assert!((0.0..=1.0).contains(&s.face.mouth_open));
            assert!((0.0..=1.0).contains(&s.motion.bounce));
            assert!((0.0..=1.0).contains(&s.motion.tremor));
            assert!((0.0..=1.0).contains(&s.motion.ripple));
            assert!(s.motion.breath_hz >= 0.15 && s.motion.breath_hz <= 2.4);
            assert!(s.motion.blink_rate > 0.0);
        }
    }

    #[test]
    fn variants_really_change_the_look() {
        assert_eq!(state(11).face.effect, "star"); // 기쁨·점프
        assert_eq!(state(23).face.effect, "heart"); // 장난·하트
        assert_eq!(state(56).face.effect, "drop"); // 놀람·웅크림
        assert_eq!(state(99).face.eye, "spiral"); // 경계·빙글
        assert_eq!(state(9).face.eye, "star"); // 기쁨·빙글
        assert!(state(50).motion.breath_hz < state(10).motion.breath_hz); // 졸림은 느리다
        assert!(state(11).motion.bounce > state(10).motion.bounce);
    }
}
