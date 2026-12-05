//! 120개 상태/행동 공간.
//!
//! 30가지 구체적인 감정 × 4가지 강도(살짝·조금·많이·아주) = 120개 고유 상태(0..120).
//! 각 상태는 이름, 색(RGB 3종), 표정 파라미터, 귀·꼬리·앞발 각도, 움직임 파라미터를 갖는다.
//! 이 표가 안드로이드 화면에 그대로 내려가므로, 숫자를 바꾸면 펫의 얼굴이 바뀐다.

use std::sync::OnceLock;

/// 감정 이름 30종 (상태 id = 감정 * 4 + 강도)
pub const EMOTIONS: [&str; 30] = [
    "기쁨", "설렘", "사랑", "감동", "뿌듯함", "고마움", "응원", "신남", "장난", "호기심",
    "집중", "평온", "나른함", "졸림", "멍때림", "배고픔", "부끄러움", "놀람", "당황", "어리둥절",
    "안도", "위로", "미안함", "시무룩", "삐짐", "억울함", "질투", "경계", "투덜거림", "지침",
];

/// 영어 이름(로그·README·테스트용)
pub const EMOTION_KEYS: [&str; 30] = [
    "joy", "flutter", "love", "touched", "proud", "grateful", "cheer", "excited", "playful",
    "curious", "focus", "calm", "languid", "sleepy", "spacedout", "hungry", "shy", "surprise",
    "flustered", "bewildered", "relief", "comfort", "sorry", "gloomy", "sulky", "wronged",
    "jealous", "wary", "grumble", "exhausted",
];

/// 강도·행동 변주 4종 (약 → 강)
pub const VARIANTS: [&str; 4] = ["살짝", "조금", "많이", "아주"];

pub const VARIANT_KEYS: [&str; 4] = ["soft", "mild", "strong", "max"];

pub const EMOTION_COUNT: usize = 30;
pub const VARIANT_COUNT: usize = 4;
pub const STATE_COUNT: usize = 120;

/// 귀 모양 — perk(쫑긋) | soft(살짝 접힘) | twitch(까딱) | droop(축 처짐) | flat(뒤로 눌림)
pub const EARS: [&str; 5] = ["perk", "soft", "twitch", "droop", "flat"];

/// 꼬리 모양 — up(세움) | curl(말림) | wag(흔들) | swish(살랑) | droop(늘어짐) | tuck(감춤)
pub const TAILS: [&str; 6] = ["up", "curl", "wag", "swish", "droop", "tuck"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// 눈 모양: round | sparkle | happy_arc | crescent | wink | closed | wide | half | squint |
    /// cross | spiral | star | heart | tear | dot
    pub eye: &'static str,
    pub eye_size: f32,
    /// 눈 기울기(도). 음수면 바깥쪽이 올라간 반달.
    pub eye_tilt: f32,
    pub eye_gap: f32,
    /// 입 모양: smile | open_smile | grin | small_o | gasp | wavy | flat | pout | frown |
    /// cat | tongue | munch | yawn | smirk
    pub mouth: &'static str,
    pub mouth_open: f32,
    pub mouth_width: f32,
    /// 볼: none | blush | sweat | anger | shadow | tear
    pub cheek: &'static str,
    /// 이펙트: none | heart | note | question | bolt | zzz | sparkle | star | drop | anger |
    /// cloud | exclaim | dots | food | steam
    pub effect: &'static str,
    pub effect_count: u8,
    /// 귀 모양(EARS)과 벌어진 각도(도)
    pub ear: &'static str,
    pub ear_angle: f32,
    /// 꼬리 모양(TAILS)과 흔드는 세기(0..1)
    pub tail: &'static str,
    pub tail_wag: f32,
    /// 앞발 까딱이는 세기(0..1)
    pub paw: f32,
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

macro_rules! base {
    (
        $color:expr, $accent:expr, $bg:expr;
        eye $eye:expr, $eye_size:expr, $eye_tilt:expr, $eye_gap:expr;
        mouth $mouth:expr, $open:expr, $mw:expr;
        cheek $cheek:expr;
        fx $fx:expr, $fxn:expr;
        ear $ear:expr, $ear_angle:expr;
        tail $tail:expr, $wag:expr;
        paw $paw:expr;
        move $bounce:expr, $tremor:expr, $hz:expr, $ripple:expr, $tilt:expr, $blink:expr
    ) => {
        Base {
            color: $color,
            accent: $accent,
            bg: $bg,
            face: Face {
                eye: $eye,
                eye_size: $eye_size,
                eye_tilt: $eye_tilt,
                eye_gap: $eye_gap,
                mouth: $mouth,
                mouth_open: $open,
                mouth_width: $mw,
                cheek: $cheek,
                effect: $fx,
                effect_count: $fxn,
                ear: $ear,
                ear_angle: $ear_angle,
                tail: $tail,
                tail_wag: $wag,
                paw: $paw,
            },
            motion: Motion {
                bounce: $bounce,
                tremor: $tremor,
                breath_hz: $hz,
                ripple: $ripple,
                tilt: $tilt,
                spin: 0.0,
                blink_rate: $blink,
            },
        }
    };
}

fn bases() -> [Base; EMOTION_COUNT] {
    [
        // 0 기쁨 — 햇살 노랑, 반달 눈, 활짝 웃는 ω 입, 쫑긋 귀, 흔드는 꼬리
        base!([255, 196, 64], [255, 236, 150], [255, 247, 222];
            eye "happy_arc", 1.05, -4.0, 1.00;
            mouth "open_smile", 0.55, 1.05;
            cheek "blush"; fx "note", 3;
            ear "perk", 22.0; tail "wag", 0.75; paw 0.45;
            move 0.45, 0.02, 1.60, 0.30, 0.0, 1.10),
        // 1 설렘 — 분홍, 반짝이는 눈, 작은 오, 까딱 귀, 살랑 꼬리
        base!([255, 120, 170], [255, 200, 220], [255, 235, 243];
            eye "sparkle", 1.15, 0.0, 1.02;
            mouth "small_o", 0.35, 1.00;
            cheek "blush"; fx "heart", 4;
            ear "twitch", 26.0; tail "swish", 0.85; paw 0.35;
            move 0.35, 0.03, 1.90, 0.45, 0.0, 1.50),
        // 2 사랑 — 장밋빛, 하트 눈, 고양이 입, 살짝 접힌 귀, 말린 꼬리
        base!([255, 92, 132], [255, 180, 200], [255, 232, 238];
            eye "heart", 1.18, 0.0, 1.00;
            mouth "cat", 0.20, 1.10;
            cheek "blush"; fx "heart", 5;
            ear "soft", 20.0; tail "curl", 0.55; paw 0.30;
            move 0.28, 0.02, 1.75, 0.45, 0.0, 1.30),
        // 3 감동 — 따뜻한 산호, 촉촉한 눈, 물결 입, 처진 귀, 감긴 꼬리
        base!([255, 158, 148], [255, 214, 200], [255, 242, 236];
            eye "tear", 1.10, 0.0, 1.00;
            mouth "wavy", 0.18, 0.95;
            cheek "tear"; fx "drop", 2;
            ear "droop", 16.0; tail "curl", 0.25; paw 0.20;
            move 0.10, 0.01, 0.70, 0.40, 0.0, 0.50),
        // 4 뿌듯함 — 금빛, 초승달 눈, 씩 웃음, 당당한 귀, 세운 꼬리
        base!([244, 204, 88], [255, 235, 170], [255, 249, 226];
            eye "crescent", 1.02, -2.0, 1.00;
            mouth "grin", 0.40, 1.10;
            cheek "blush"; fx "sparkle", 4;
            ear "perk", 30.0; tail "up", 0.45; paw 0.30;
            move 0.30, 0.01, 1.30, 0.35, -2.0, 0.80),
        // 5 고마움 — 복숭아, 반달 눈, 미소, 부드러운 귀, 흔드는 꼬리
        base!([255, 178, 118], [255, 220, 180], [255, 243, 229];
            eye "happy_arc", 1.00, -3.0, 1.00;
            mouth "smile", 0.22, 1.00;
            cheek "blush"; fx "heart", 3;
            ear "soft", 24.0; tail "wag", 0.60; paw 0.25;
            move 0.22, 0.01, 1.20, 0.30, 0.0, 0.90),
        // 6 응원 — 주황, 별 눈, 크게 웃음, 쫑긋 귀, 힘찬 꼬리, 앞발 까딱
        base!([255, 148, 52], [255, 214, 150], [255, 240, 220];
            eye "star", 1.20, 0.0, 1.03;
            mouth "open_smile", 0.60, 1.10;
            cheek "blush"; fx "sparkle", 4;
            ear "perk", 32.0; tail "up", 0.70; paw 0.85;
            move 0.58, 0.03, 1.85, 0.40, 0.0, 1.20),
        // 7 신남 — 연두, 크게 뜬 눈, 싱글벙글, 파닥이는 귀, 세차게 흔드는 꼬리
        base!([190, 222, 72], [240, 250, 180], [246, 252, 226];
            eye "wide", 1.35, 0.0, 1.06;
            mouth "grin", 0.65, 1.15;
            cheek "blush"; fx "note", 5;
            ear "twitch", 34.0; tail "wag", 1.00; paw 1.00;
            move 0.80, 0.06, 2.10, 0.55, 0.0, 1.60),
        // 8 장난 — 민트, 윙크, 혀 내밀기, 까딱 귀, 살랑 꼬리
        base!([108, 214, 128], [196, 255, 186], [232, 250, 228];
            eye "wink", 1.00, 6.0, 1.00;
            mouth "tongue", 0.50, 1.05;
            cheek "none"; fx "note", 3;
            ear "twitch", 28.0; tail "swish", 0.90; paw 0.55;
            move 0.60, 0.06, 1.55, 0.25, 0.0, 0.90),
        // 9 호기심 — 하늘색, 초롱초롱, 작은 오, 갸웃한 귀, 세운 꼬리
        base!([84, 184, 252], [190, 230, 255], [228, 244, 255];
            eye "round", 1.28, 0.0, 1.06;
            mouth "small_o", 0.45, 1.00;
            cheek "none"; fx "question", 1;
            ear "perk", 30.0; tail "up", 0.40; paw 0.15;
            move 0.18, 0.00, 1.05, 0.20, 9.0, 0.80),
        // 10 집중 — 남색, 가는 눈, 굳은 입, 앞으로 모은 귀, 조용한 꼬리
        base!([88, 138, 228], [170, 200, 250], [230, 238, 252];
            eye "squint", 0.92, 2.0, 0.98;
            mouth "flat", 0.06, 0.90;
            cheek "none"; fx "sparkle", 1;
            ear "perk", 14.0; tail "up", 0.10; paw 0.00;
            move 0.03, 0.02, 0.90, 0.12, -3.0, 1.30),
        // 11 평온 — 세이지, 초승달, 고양이 입, 부드러운 귀, 감긴 꼬리
        base!([128, 198, 172], [205, 240, 222], [234, 247, 240];
            eye "crescent", 0.95, 0.0, 1.00;
            mouth "cat", 0.12, 1.00;
            cheek "none"; fx "none", 0;
            ear "soft", 22.0; tail "curl", 0.20; paw 0.00;
            move 0.06, 0.00, 0.45, 0.25, 0.0, 0.45),
        // 12 나른함 — 옥빛, 반쯤 감긴 눈, 늘어진 입, 처진 귀, 늘어진 꼬리
        base!([146, 196, 186], [208, 232, 222], [238, 246, 242];
            eye "half", 0.88, 0.0, 1.00;
            mouth "wavy", 0.10, 0.95;
            cheek "none"; fx "dots", 2;
            ear "droop", 18.0; tail "droop", 0.15; paw 0.00;
            move 0.04, 0.00, 0.35, 0.18, 2.0, 0.30),
        // 13 졸림 — 라벤더, 반쯤 감긴 눈, 하품 입, 축 처진 귀, 감춘 꼬리
        base!([150, 150, 210], [215, 212, 250], [238, 236, 252];
            eye "half", 0.82, 0.0, 1.00;
            mouth "yawn", 0.30, 0.90;
            cheek "shadow"; fx "zzz", 2;
            ear "droop", 14.0; tail "tuck", 0.10; paw 0.00;
            move 0.03, 0.00, 0.28, 0.15, 3.0, 0.22),
        // 14 멍때림 — 회청, 점 눈, 일자 입, 힘없는 귀, 멈춘 꼬리
        base!([172, 184, 202], [224, 230, 240], [242, 245, 250];
            eye "dot", 0.90, 0.0, 1.05;
            mouth "flat", 0.04, 0.90;
            cheek "none"; fx "dots", 3;
            ear "soft", 12.0; tail "droop", 0.05; paw 0.00;
            move 0.02, 0.00, 0.50, 0.10, 0.0, 0.60),
        // 15 배고픔 — 크림 갈색, 반짝이는 눈, 오물오물 입, 쫑긋 귀, 살랑 꼬리
        base!([232, 168, 104], [255, 214, 160], [250, 238, 220];
            eye "sparkle", 1.18, 0.0, 1.04;
            mouth "munch", 0.42, 1.05;
            cheek "blush"; fx "food", 3;
            ear "perk", 26.0; tail "swish", 0.50; paw 0.35;
            move 0.22, 0.02, 1.40, 0.25, 0.0, 0.95),
        // 16 부끄러움 — 연분홍, 감은 눈, 쭈뼛 입, 접힌 귀, 감춘 꼬리
        base!([255, 154, 186], [255, 206, 222], [255, 238, 244];
            eye "closed", 0.96, -2.0, 0.98;
            mouth "wavy", 0.14, 0.90;
            cheek "blush"; fx "sparkle", 2;
            ear "droop", 20.0; tail "tuck", 0.30; paw 0.20;
            move 0.10, 0.02, 1.10, 0.25, -4.0, 0.70),
        // 17 놀람 — 주황, 크게 뜬 눈, 벌린 입, 곤두선 귀, 부푼 꼬리
        base!([255, 150, 58], [255, 220, 160], [255, 240, 224];
            eye "wide", 1.45, 0.0, 1.10;
            mouth "gasp", 0.80, 1.00;
            cheek "sweat"; fx "exclaim", 2;
            ear "perk", 38.0; tail "up", 0.35; paw 0.10;
            move 0.55, 0.25, 2.00, 0.50, 0.0, 0.25),
        // 18 당황 — 연어색, 흔들리는 눈, 물결 입, 뒤로 눌린 귀, 떠는 꼬리
        base!([255, 136, 126], [255, 196, 186], [255, 236, 232];
            eye "wide", 1.30, 4.0, 1.06;
            mouth "wavy", 0.28, 0.95;
            cheek "sweat"; fx "exclaim", 1;
            ear "flat", 10.0; tail "swish", 0.60; paw 0.30;
            move 0.20, 0.35, 1.70, 0.40, -3.0, 0.40),
        // 19 어리둥절 — 연보라, 소용돌이 눈, 동그란 입, 까딱 귀, 갸웃 꼬리
        base!([190, 174, 232], [226, 214, 250], [240, 234, 252];
            eye "spiral", 1.10, 0.0, 1.05;
            mouth "small_o", 0.35, 0.95;
            cheek "none"; fx "question", 2;
            ear "twitch", 20.0; tail "swish", 0.35; paw 0.10;
            move 0.12, 0.03, 1.15, 0.20, 11.0, 0.70),
        // 20 안도 — 물빛 초록, 감은 눈, 미소, 힘 뺀 귀, 늘어진 꼬리
        base!([158, 214, 198], [206, 240, 230], [234, 248, 244];
            eye "closed", 1.00, -3.0, 1.00;
            mouth "smile", 0.25, 1.00;
            cheek "blush"; fx "sparkle", 2;
            ear "droop", 18.0; tail "droop", 0.15; paw 0.05;
            move 0.08, 0.00, 0.55, 0.30, 0.0, 0.40),
        // 21 위로 — 복숭아, 감은 눈, 미소, 포근한 귀, 감긴 꼬리
        base!([255, 176, 132], [255, 225, 200], [255, 243, 234];
            eye "closed", 1.00, 0.0, 1.00;
            mouth "smile", 0.20, 1.00;
            cheek "blush"; fx "heart", 2;
            ear "droop", 16.0; tail "curl", 0.30; paw 0.15;
            move 0.10, 0.00, 0.65, 0.35, 0.0, 0.35),
        // 22 미안함 — 흐린 장미, 내리깐 눈, 쭈글 입, 처진 귀, 감춘 꼬리
        base!([214, 168, 178], [244, 214, 220], [250, 238, 242];
            eye "half", 0.94, -6.0, 0.98;
            mouth "wavy", 0.16, 0.90;
            cheek "sweat"; fx "drop", 1;
            ear "droop", 12.0; tail "tuck", 0.20; paw 0.05;
            move 0.05, 0.02, 0.85, 0.20, -5.0, 0.60),
        // 23 시무룩 — 회청, 내리깐 눈, 삐죽 입, 축 처진 귀, 늘어진 꼬리
        base!([148, 164, 196], [206, 216, 236], [234, 239, 248];
            eye "half", 0.90, -8.0, 0.96;
            mouth "frown", 0.10, 0.90;
            cheek "shadow"; fx "cloud", 1;
            ear "droop", 10.0; tail "droop", 0.10; paw 0.00;
            move 0.03, 0.02, 0.60, 0.15, -6.0, 0.55),
        // 24 삐짐 — 빨강, >< 눈, 삐죽 입, 뒤로 눌린 귀, 세차게 흔드는 꼬리
        base!([232, 104, 116], [255, 190, 190], [255, 232, 232];
            eye "cross", 1.00, -8.0, 1.00;
            mouth "pout", 0.30, 1.00;
            cheek "anger"; fx "anger", 2;
            ear "flat", 12.0; tail "swish", 0.85; paw 0.35;
            move 0.12, 0.18, 1.35, 0.20, -7.0, 0.70),
        // 25 억울함 — 자주, 눈물 글썽, 물결 입, 처진 귀, 감춘 꼬리
        base!([204, 128, 188], [246, 196, 236], [250, 234, 246];
            eye "tear", 1.12, -4.0, 1.00;
            mouth "wavy", 0.24, 0.95;
            cheek "tear"; fx "drop", 3;
            ear "droop", 8.0; tail "tuck", 0.25; paw 0.15;
            move 0.08, 0.10, 1.25, 0.20, -4.0, 0.45),
        // 26 질투 — 들풀 초록, 가는 눈, 삐죽 입, 뒤로 눌린 귀, 거세게 흔드는 꼬리
        base!([118, 178, 118], [190, 230, 180], [234, 246, 230];
            eye "squint", 0.96, 4.0, 0.98;
            mouth "pout", 0.22, 0.95;
            cheek "anger"; fx "anger", 1;
            ear "flat", 14.0; tail "swish", 0.95; paw 0.20;
            move 0.10, 0.12, 1.45, 0.20, -5.0, 0.85),
        // 27 경계 — 슬레이트, 가는 눈, 굳은 입, 곤두선 귀, 곧추선 꼬리
        base!([108, 128, 164], [190, 205, 225], [233, 238, 246];
            eye "squint", 0.94, 5.0, 0.98;
            mouth "flat", 0.06, 0.90;
            cheek "sweat"; fx "cloud", 1;
            ear "perk", 36.0; tail "up", 0.20; paw 0.00;
            move 0.08, 0.12, 1.10, 0.18, -4.0, 1.30),
        // 28 투덜거림 — 회갈색, 가는 눈, 삐죽 입, 접힌 귀, 흔드는 꼬리
        base!([178, 158, 138], [222, 208, 192], [244, 238, 230];
            eye "squint", 0.90, 2.0, 0.97;
            mouth "pout", 0.18, 0.95;
            cheek "none"; fx "steam", 2;
            ear "flat", 16.0; tail "swish", 0.65; paw 0.15;
            move 0.06, 0.08, 1.25, 0.18, -3.0, 0.80),
        // 29 지침 — 잿빛, 반쯤 감긴 눈, 물결 입, 축 처진 귀, 늘어진 꼬리
        base!([148, 148, 158], [206, 206, 216], [236, 236, 242];
            eye "half", 0.84, 0.0, 1.00;
            mouth "wavy", 0.12, 0.90;
            cheek "sweat"; fx "steam", 1;
            ear "droop", 6.0; tail "droop", 0.05; paw 0.00;
            move 0.02, 0.05, 0.40, 0.12, 1.0, 0.25),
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

/// 감정·강도 하나를 실제 상태로 조립한다. 강도가 올라갈수록 표정·귀·꼬리·앞발이 살아난다.
fn combine(emotion: usize, variant: usize, base: &Base) -> State {
    let mut face = base.face;
    let mut motion = base.motion;
    let k = variant as f32; // 0..3

    // ---- 색: 약하면 배경 쪽으로 옅게, 강하면 액센트 쪽으로 진하게 ----
    let color = match variant {
        0 => mix(base.color, base.bg, 0.22),
        1 => base.color,
        2 => mix(base.color, base.accent, 0.12),
        _ => mix(base.color, base.accent, 0.24),
    };
    let accent = match variant {
        0 => mix(base.accent, [255, 255, 255], 0.30),
        1 => mix(base.accent, [255, 255, 255], 0.12),
        2 => base.accent,
        _ => mix(base.accent, base.color, 0.18),
    };

    // ---- 표정: 강도가 오르면 눈이 커지고 입이 벌어지며 이펙트가 늘어난다 ----
    face.eye_size = (base.face.eye_size * (0.92 + 0.11 * k)).clamp(0.5, 1.9);
    face.eye_gap = (base.face.eye_gap * (0.98 + 0.02 * k)).clamp(0.8, 1.3);
    face.mouth_open = (base.face.mouth_open * (0.70 + 0.17 * k) + 0.02 * k).clamp(0.0, 1.0);
    face.mouth_width = (base.face.mouth_width * (0.96 + 0.03 * k)).clamp(0.6, 1.6);
    if base.face.effect_count > 0 {
        let n = (base.face.effect_count as f32 * (0.55 + 0.38 * k)).round() as u8;
        face.effect_count = n.clamp(1, 8);
    }

    // ---- 귀·꼬리·앞발: 강도가 오르면 더 쫑긋하고 더 세차게 흔든다 ----
    face.ear_angle = (base.face.ear_angle * (0.80 + 0.10 * k)).clamp(0.0, 60.0);
    if variant == 3 && (base.face.ear == "droop" || base.face.ear == "flat") {
        // 아주 강한 부정 감정은 귀가 더 납작해진다.
        face.ear = "flat";
        face.ear_angle = (face.ear_angle * 0.8).max(4.0);
    }
    if variant == 3 && (base.face.ear == "perk" || base.face.ear == "twitch") {
        face.ear = "twitch";
    }
    face.tail_wag = (base.face.tail_wag * (0.45 + 0.36 * k)).clamp(0.0, 1.0);
    if variant == 3 && (base.face.tail == "wag" || base.face.tail == "swish") {
        face.tail_wag = face.tail_wag.max(0.85);
    }
    if base.face.tail == "droop" || base.face.tail == "tuck" {
        // 가라앉은 감정은 강해져도 꼬리는 힘없이 내려가 있다.
        face.tail_wag = (face.tail_wag * 0.7).clamp(0.0, 1.0);
    }
    face.paw = (base.face.paw * (0.35 + 0.45 * k)).clamp(0.0, 1.0);

    // ---- 움직임 ----
    motion.bounce = (base.motion.bounce * (0.45 + 0.30 * k)).clamp(0.0, 1.0);
    motion.tremor = (base.motion.tremor * (0.60 + 0.30 * k) + if variant == 3 { 0.04 } else { 0.0 })
        .clamp(0.0, 1.0);
    motion.ripple = (base.motion.ripple + 0.10 * k).clamp(0.0, 1.0);
    motion.breath_hz = (base.motion.breath_hz * (0.94 + 0.05 * k)).clamp(0.15, 2.4);
    motion.tilt = (base.motion.tilt + if variant == 3 { -1.5 } else { 0.0 }).clamp(-14.0, 14.0);
    motion.blink_rate = (base.motion.blink_rate * (1.0 + 0.06 * k)).clamp(0.05, 3.0);
    // 아주 강한 설렘·신남은 한 바퀴 돈다.
    if variant == 3 && (emotion == 1 || emotion == 7) {
        motion.spin = 0.55;
    }

    State {
        id: (emotion * VARIANT_COUNT + variant) as u16,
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
    std::array::from_fn(|i| combine(i / VARIANT_COUNT, i % VARIANT_COUNT, &b[i / VARIANT_COUNT]))
}

pub fn states() -> &'static [State; STATE_COUNT] {
    static TABLE: OnceLock<[State; STATE_COUNT]> = OnceLock::new();
    TABLE.get_or_init(build)
}

pub fn state(id: usize) -> &'static State {
    let table = states();
    &table[id.min(STATE_COUNT - 1)]
}

/// 새 펫이 처음 켜졌을 때의 기분 — 평온·조금.
pub fn default_state() -> usize {
    11 * VARIANT_COUNT + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn has_exactly_one_hundred_twenty_unique_states() {
        let table = states();
        assert_eq!(table.len(), 120);
        let ids: HashSet<u16> = table.iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), 120);
        assert_eq!(table[0].id, 0);
        assert_eq!(table[119].id, 119);
        for (i, s) in table.iter().enumerate() {
            assert_eq!(s.id as usize, i);
            assert_eq!(s.emotion as usize, i / VARIANT_COUNT);
            assert_eq!(s.variant as usize, i % VARIANT_COUNT);
        }
    }

    #[test]
    fn thirty_emotions_have_four_levels_each() {
        for e in 0..EMOTION_COUNT {
            for v in 0..VARIANT_COUNT {
                let s = state(e * VARIANT_COUNT + v);
                assert_eq!(s.emotion_name, EMOTIONS[e]);
                assert_eq!(s.variant_name, VARIANTS[v]);
                assert!(s.name.contains('·'));
            }
        }
    }

    #[test]
    fn names_are_korean_and_unique() {
        let names: HashSet<&str> = states().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names.len(), 120);
        assert_eq!(states()[45].name, "평온·조금");
        assert_eq!(state(119).name, "지침·아주");
        assert_eq!(state(96).name, "삐짐·살짝");
    }

    #[test]
    fn every_state_looks_different() {
        // 색·눈크기·귀각도·꼬리흔들기·바운스가 모두 같을 수는 없다.
        let mut seen = HashSet::new();
        for s in states() {
            let key = (
                s.color,
                s.accent,
                (s.face.eye_size * 100.0) as i32,
                (s.face.mouth_open * 100.0) as i32,
                (s.face.ear_angle * 10.0) as i32,
                (s.face.tail_wag * 100.0) as i32,
                (s.motion.bounce * 100.0) as i32,
            );
            assert!(seen.insert(key), "duplicate look: {}", s.name);
        }
        assert_eq!(seen.len(), 120);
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
            assert!((0.0..=1.0).contains(&s.face.tail_wag));
            assert!((0.0..=1.0).contains(&s.face.paw));
            assert!(s.face.ear_angle >= 0.0 && s.face.ear_angle <= 60.0);
            assert!(EARS.contains(&s.face.ear), "{}: {}", s.name, s.face.ear);
            assert!(TAILS.contains(&s.face.tail), "{}: {}", s.name, s.face.tail);
        }
    }

    #[test]
    fn intensity_really_gets_stronger() {
        let soft = state(0); // 기쁨·살짝
        let mild = state(1);
        let strong = state(2);
        let max = state(3); // 기쁨·아주
        assert!(mild.motion.bounce < strong.motion.bounce);
        assert!(strong.motion.bounce < max.motion.bounce);
        assert!(soft.face.effect_count < max.face.effect_count);
        assert!(soft.face.paw < max.face.paw);
        assert!(soft.color != max.color);
    }

    #[test]
    fn sleepy_and_tired_are_slower_than_joy() {
        let joy = state(2);
        let sleepy = state(13 * VARIANT_COUNT + 2);
        let tired = state(29 * VARIANT_COUNT + 2);
        assert!(sleepy.motion.breath_hz < joy.motion.breath_hz);
        assert!(tired.motion.breath_hz < joy.motion.breath_hz);
        assert_eq!(sleepy.face.ear, "droop");
        assert_eq!(tired.face.tail, "droop");
    }

    #[test]
    fn each_emotion_has_its_own_face() {
        // 30감정은 눈 모양이 저마다 다르고, 같은 눈이라도 입·볼·이펙트가 다르다.
        let mut faces = HashSet::new();
        for e in 0..EMOTION_COUNT {
            let s = state(e * VARIANT_COUNT + 1);
            faces.insert((s.face.eye, s.face.mouth, s.face.cheek, s.face.effect));
        }
        assert!(faces.len() >= 26, "{} unique base faces", faces.len());
        assert_eq!(state(2 * VARIANT_COUNT + 1).face.eye, "heart"); // 사랑
        assert_eq!(state(17 * VARIANT_COUNT + 1).face.eye, "wide"); // 놀람
        assert_eq!(state(19 * VARIANT_COUNT + 1).face.eye, "spiral"); // 어리둥절
        assert_eq!(state(24 * VARIANT_COUNT + 1).face.eye, "cross"); // 삐짐
        assert_eq!(state(13 * VARIANT_COUNT + 1).face.effect, "zzz"); // 졸림
    }
}
