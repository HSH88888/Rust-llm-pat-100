//! 3D 공간의 로봇 마을 — 성향·이동·친밀도·감정 전염·생활 틱 + 경제 순환(`v1.3.0`).
//!
//! * 각 펫은 고유한 이름·색·귀/꼬리 모양과 **성향 편향**(30감정 가중치)을 갖는다.
//! * 같은 말을 들어도 성향에 따라 서로 다른 감정으로 반응한다.
//! * 3D 좌표 (x, y, z) 위를 걷고, 가까워지면 서로 인식해 감정을 옮기거나 토닥인다.
//! * 마을 왼쪽 **트랙**에서 1:1 내기를 하고, 오른쪽 **상점**에서 장비와 집을 사며,
//!   돈이 마르면 알바로 종잣돈을 번다 — 돈이 마을 안에서 계속 도는 구조다.
//! * 친밀도 행렬과 최근 교류 로그, 지갑·집 단계·장비·전적을 `world_state.bin` 에
//!   원자적으로 저장한다.
//!
//! 경제 계산 자체는 [`econ`] 에 있다(이 파일은 이동·생활 틱과의 연결만 맡는다).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::brain::PetBrain;
use crate::econ::{self, Cheer, Phase, Purchase, Race, Wallet};
use crate::encoder::encode;
use crate::net::{emotion_sums, OUT};
use crate::rng::Rng;
use crate::signals::{self, Signal};
use crate::states::{state, EMOTION_COUNT, STATE_COUNT, VARIANT_COUNT};
use crate::store;
use crate::teacher;

/// 마을 로봇 수 — 심판·상인을 뺀 열 마리.
pub const PET_COUNT: usize = 10;
/// 3D 에 사는 로봇 전부 — 열 마리 + 심판 + 상인.
pub const ACTOR_COUNT: usize = PET_COUNT + 2;
/// 트랙 심판 로봇.
pub const REFEREE: usize = PET_COUNT;
/// 상점 상인 로봇.
pub const MERCHANT: usize = PET_COUNT + 1;
pub const WORLD_FILE: &str = "world_state.bin";
pub const WORLD_MAGIC: &[u8; 8] = b"RUSTWLD1";
pub const WORLD_VERSION: u32 = 3;
/// 마을 대지 반경(월드 단위) — 집 10채·공원·놀이터가 들어가는 넓이
pub const WORLD_RADIUS: f32 = 11.3;
/// 대지의 가로 반폭 — 왼쪽 트랙과 오른쪽 상점까지 들어간다.
pub const GROUND_X: f32 = 22.5;
/// 대지의 세로 반폭.
pub const GROUND_Z: f32 = 12.0;
/// 대지 모서리를 깎는 반지름.
pub const GROUND_CORNER: f32 = 6.0;
/// 집 10채가 놓이는 반경 (18° + 36°×i)
pub const HOUSE_RADIUS: f32 = 9.4;
/// 집 앞마당에서 쉬는 자리의 반경 — 현관 타일 끝
pub const HOUSE_STAND_RADIUS: f32 = 7.9;
/// 가운데 공원 잔디 반경
pub const PARK_RADIUS: f32 = 4.55;
/// 놀이터 중심 방향(라디안)과 반경 — pet3d.js 와 같은 값
pub const PLAYGROUND_ANGLE: f32 = 0.05;
pub const PLAYGROUND_RADIUS: f32 = 5.6;
/// 서로 인식하는 거리
pub const MEET_DISTANCE: f32 = 1.0;
/// 한 번의 신호 대화가 이어지는 시간(초) — 이 동안 둘은 마주 서서 움직이지 않는다.
pub const TALK_SECONDS: f32 = 4.4;
/// 동시에 벌어질 수 있는 대화 수(화면 연출 부담을 제한)
pub const MAX_TALKS: usize = 3;

/// 로봇끼리 주고받는 신호 대화 한 장면.
#[derive(Clone, Debug)]
pub struct Exchange {
    /// 신호를 먼저 보낸 로봇
    pub from: usize,
    /// 받아서 해독한 로봇
    pub to: usize,
    /// greet | comfort | spread_joy | friction (세계 사건의 종류)
    pub kind: &'static str,
    pub signal: Signal,
    pub reply: Signal,
    /// 수신 로봇이 해독한 감정(0..29)
    pub decoded: usize,
    pub started: f32,
    pub until: f32,
    pub seq: u64,
}

/// 성향 설명 + 30감정 가중치(1.0 = 보통, 높을수록 그 감정으로 잘 반응)
struct Design {
    name: &'static str,
    /// villager | referee | merchant
    role: &'static str,
    personality: &'static str,
    key: &'static str,
    color: [u8; 3],
    accent: [u8; 3],
    ear: &'static str,
    tail: &'static str,
    speed: f32,
    tweaks: &'static [(usize, f32)],
}

const DESIGNS: [Design; ACTOR_COUNT] = [
    Design {
        role: "villager", name: "모모", personality: "다정형", key: "caring",
        color: [255, 172, 196], accent: [255, 232, 240], ear: "soft", tail: "curl", speed: 0.45,
        tweaks: &[(21, 2.8), (2, 2.2), (3, 2.0), (5, 1.7), (22, 1.4), (24, 0.45), (26, 0.4)],
    },
    Design {
        role: "villager", name: "루루", personality: "활발형", key: "lively",
        color: [255, 168, 88], accent: [255, 226, 170], ear: "perk", tail: "wag", speed: 0.85,
        tweaks: &[(7, 2.8), (0, 2.2), (6, 2.0), (8, 1.7), (13, 0.30), (23, 0.4), (12, 0.35)],
    },
    Design {
        role: "villager", name: "코코", personality: "호기심형", key: "curious",
        color: [122, 196, 250], accent: [206, 236, 255], ear: "twitch", tail: "up", speed: 0.62,
        tweaks: &[(9, 3.0), (19, 2.0), (10, 1.5), (17, 1.3), (13, 0.5), (24, 0.5)],
    },
    Design {
        role: "villager", name: "보리", personality: "소심형", key: "timid",
        color: [222, 194, 154], accent: [248, 232, 210], ear: "droop", tail: "tuck", speed: 0.34,
        tweaks: &[(27, 2.8), (16, 2.2), (17, 1.8), (18, 1.5), (7, 0.4), (6, 0.5)],
    },
    Design {
        role: "villager", name: "나나", personality: "잠꾸러기", key: "sleepy",
        color: [184, 176, 232], accent: [226, 220, 252], ear: "droop", tail: "droop", speed: 0.20,
        tweaks: &[(13, 3.0), (12, 2.4), (11, 1.7), (14, 1.5), (7, 0.25), (8, 0.35)],
    },
    Design {
        role: "villager", name: "토토", personality: "장난형", key: "mischief",
        color: [140, 220, 170], accent: [212, 250, 224], ear: "twitch", tail: "swish", speed: 0.78,
        tweaks: &[(8, 2.8), (7, 1.7), (0, 1.5), (26, 1.2), (28, 0.9), (13, 0.5)],
    },
    Design {
        role: "villager", name: "깜이", personality: "깐깐형", key: "strict",
        color: [152, 166, 196], accent: [216, 224, 240], ear: "flat", tail: "swish", speed: 0.50,
        tweaks: &[(10, 2.6), (28, 2.3), (24, 1.7), (27, 1.4), (8, 0.4), (7, 0.6)],
    },
    Design {
        role: "villager", name: "별이", personality: "애교형", key: "affectionate",
        color: [255, 150, 184], accent: [255, 214, 228], ear: "soft", tail: "curl", speed: 0.55,
        tweaks: &[(2, 2.8), (16, 2.0), (1, 1.9), (5, 1.5), (23, 0.4), (24, 0.5)],
    },
    Design {
        role: "villager", name: "두두", personality: "느긋형", key: "easygoing",
        color: [172, 214, 190], accent: [226, 244, 232], ear: "soft", tail: "curl", speed: 0.24,
        tweaks: &[(11, 2.9), (20, 2.1), (12, 1.7), (14, 1.4), (7, 0.3), (24, 0.5)],
    },
    Design {
        role: "villager", name: "포포", personality: "먹보형", key: "hungry",
        color: [242, 206, 156], accent: [255, 238, 208], ear: "perk", tail: "wag", speed: 0.66,
        tweaks: &[(15, 2.9), (0, 1.6), (7, 1.4), (28, 1.3), (10, 0.6)],
    },
    // ---- 역할 로봇: 트랙 심판
    Design {
        name: "휘슬", role: "referee", personality: "심판형", key: "strict",
        color: [86, 96, 122], accent: [246, 226, 150], ear: "flat", tail: "swish", speed: 0.42,
        tweaks: &[(10, 2.8), (28, 2.4), (24, 1.6), (11, 1.4), (8, 0.5)],
    },
    // ---- 역할 로봇: 상점 상인
    Design {
        name: "장돌", role: "merchant", personality: "상인형", key: "hungry",
        color: [206, 158, 92], accent: [255, 236, 190], ear: "perk", tail: "curl", speed: 0.38,
        tweaks: &[(15, 2.4), (0, 2.0), (2, 1.5), (6, 1.4), (28, 1.2)],
    },
];

fn bias_for(tweaks: &[(usize, f32)]) -> [f32; EMOTION_COUNT] {
    let mut b = [1.0f32; EMOTION_COUNT];
    for &(e, w) in tweaks {
        if e < EMOTION_COUNT {
            b[e] = w;
        }
    }
    b
}

pub fn pet_name(id: usize) -> &'static str {
    DESIGNS[id.min(ACTOR_COUNT - 1)].name
}

pub fn personality(id: usize) -> &'static str {
    DESIGNS[id.min(ACTOR_COUNT - 1)].personality
}

pub fn role_of(id: usize) -> &'static str {
    DESIGNS[id.min(ACTOR_COUNT - 1)].role
}

/// 지금 이 로봇이 하는 일 — 상점 들르기, 알바(배달·청소), 레이스는 `World::race` 가 정한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Idle,
    /// 상점으로 걸어가는 중
    ToShop,
    /// 상점 앞에 도착 — 다음 틱에 산다
    Shop,
    /// 일감으로 걸어가는 중 (0 = 상점 배달, 1 = 공원 청소)
    ToJob(u8),
    /// 일하는 중 — `mode_until` 까지
    Job(u8),
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Mode::Idle => "idle",
            Mode::ToShop | Mode::Shop => "shop",
            Mode::ToJob(_) | Mode::Job(_) => "job",
        }
    }

    pub fn busy(self) -> bool {
        self != Mode::Idle
    }
}

#[derive(Clone)]
pub struct Pet {
    pub id: usize,
    pub name: &'static str,
    pub personality: &'static str,
    pub key: &'static str,
    pub color: [u8; 3],
    pub accent: [u8; 3],
    /// 이 펫의 기본 귀·꼬리 모양(감정 상태가 거기에 얹힌다)
    pub base_ear: &'static str,
    pub base_tail: &'static str,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub yaw: f32,
    pub target: [f32; 3],
    pub energy: f32,
    /// 이 로봇의 개인 보금자리 — 집 앞마당 좌표와 집을 바라보는 방향
    pub home_x: f32,
    pub home_z: f32,
    pub home_yaw: f32,
    /// 지금 자기 보금자리에서 쉬는 중인가(사생활)
    pub at_home: bool,
    /// 보금자리에 들어온 시각(초) — 최소 휴식 시간을 지킨다(저장하지 않음)
    home_since: f32,
    /// villager | referee | merchant
    pub role: &'static str,
    /// 보유 금액·집 단계·장비·전적
    pub wallet: Wallet,
    /// 지금 하는 일
    pub mode: Mode,
    /// 그 일이 끝나는 시각(초)
    pub mode_until: f32,
    /// 다음에 상점에 들를 수 있는 시각(초, 저장하지 않음)
    pub shop_ready: f32,
    /// 다음에 알바를 뛸 수 있는 시각(초, 저장하지 않음)
    pub job_ready: f32,
    pub mood: [f32; OUT],
    pub state_id: u16,
    pub confidence: f32,
    /// 친밀도(이 펫 → 다른 로봇)
    pub affinity: [f32; ACTOR_COUNT],
    /// 이 펫에게만 가르친 반응 (문장 → 상태)
    pub learned: Vec<(String, u16)>,
    /// 최근 교류 한 줄
    pub hint: String,
    pub bias: [f32; EMOTION_COUNT],
}

#[derive(Clone)]
pub struct LogEntry {
    pub tick: u64,
    pub a: usize,
    pub b: usize,
    pub text: String,
}

pub struct World {
    pub tick: u64,
    pub pets: Vec<Pet>,
    pub log: Vec<LogEntry>,
    pub selected: usize,
    /// 지금 벌어지고 있는 로봇 신호 대화들
    pub talks: Vec<Exchange>,
    talk_seq: u64,
    rng: Rng,
    dir: Option<PathBuf>,
    /// 쌍마다 마지막으로 마주친 틱(저장하지 않음)
    meet: [[u64; ACTOR_COUNT]; ACTOR_COUNT],
    /// 배경에서 흐른 누적 시간(초)
    pub clock: f32,
    /// 지금 벌어지고 있는 1:1 트랙 내기 (한 번에 한 판)
    pub race: Option<Race>,
    race_seq: u64,
    /// 다음 내기를 제안할 수 있는 시각(초)
    pub(crate) race_cool: f32,
    /// 시작부터 열린 경기 수
    pub races_run: u32,
    /// 상인 로봇의 매출·방문 수
    pub shop_revenue: i64,
    pub shop_visits: u32,
}

/// [`Race`] 가 걸치지 않은지 확인하기 위한 도우미.
fn invited(race: &Race, id: usize) -> bool {
    race.a == id || race.b == id
}

fn seed_mood(e: usize) -> [f32; OUT] {
    let mut m = [0.0f32; OUT];
    for v in 0..VARIANT_COUNT {
        m[e * VARIANT_COUNT + v] = 0.55 / VARIANT_COUNT as f32;
    }
    let calm = 11 * VARIANT_COUNT;
    for v in 0..VARIANT_COUNT {
        m[calm + v] += 0.08;
    }
    let sum: f32 = m.iter().sum();
    for x in m.iter_mut() {
        *x /= sum;
    }
    m
}

/// 집 i 의 방위각 — pet3d.js 의 `(18 + i*36)°` 와 같다.
pub fn home_angle(i: usize) -> f32 {
    (18.0 + 36.0 * (i.min(PET_COUNT - 1)) as f32) * std::f32::consts::PI / 180.0
}

/// 집 i 의 앞마당 좌표와, 마을 가운데를 바라보는 yaw.
/// 현관 한쪽으로 살짝 비켜 서서 문과 문 위 램프를 가리지 않는다.
/// 심판(휘슬)은 트랙 결승선 옆, 상인(장돌)은 상점 앞이 자기 자리다.
pub fn home_point(i: usize) -> ([f32; 2], f32) {
    if i == REFEREE {
        let (x, z) = econ::REF_POST;
        return ([x, z], (-z).atan2(-x) + std::f32::consts::FRAC_PI_2);
    }
    if i == MERCHANT {
        let (x, z) = econ::MERCHANT_POST;
        return ([x, z], (-z).atan2(-x) + std::f32::consts::FRAC_PI_2);
    }
    let a = home_angle(i);
    let (sa, ca) = a.sin_cos();
    let x = sa * HOUSE_STAND_RADIUS + ca * 0.62;
    let z = ca * HOUSE_STAND_RADIUS - sa * 0.62;
    let yaw = (-z).atan2(-x) + std::f32::consts::FRAC_PI_2;
    ([x, z], yaw)
}

pub fn playground_center() -> (f32, f32) {
    (
        PLAYGROUND_ANGLE.sin() * PLAYGROUND_RADIUS,
        PLAYGROUND_ANGLE.cos() * PLAYGROUND_RADIUS,
    )
}

/// 놀이터 로컬 좌표(pet3d.js 의 group 안 좌표)를 월드 좌표로.
fn playground_world(lx: f32, lz: f32) -> (f32, f32) {
    let (cx, cz) = playground_center();
    let a = PLAYGROUND_ANGLE + std::f32::consts::PI;
    let (s, c) = a.sin_cos();
    (cx + lx * c + lz * s, cz - lx * s + lz * c)
}

/// 혼자 쉬고 싶은 기분 — 나른함·졸림·시무룩·삐짐·지침.
fn solo_mood(e: usize) -> bool {
    matches!(e, 12 | 13 | 24 | 25 | 29)
}

fn push_out_circle(p: &mut [f32; 3], cx: f32, cz: f32, r: f32) {
    let dx = p[0] - cx;
    let dz = p[2] - cz;
    let d = (dx * dx + dz * dz).sqrt();
    let min = r + 0.36; // 로봇 몸 반지름
    if d < min {
        if d < 1e-4 {
            p[0] = cx + min;
        } else {
            p[0] = cx + dx / d * min;
            p[2] = cz + dz / d * min;
        }
    }
}

/// 마을 구조물(분수·나무·벤치·가로등·놀이터 기구)을 원으로 근사한 반발 목록.
fn blockers() -> &'static [(f32, f32, f32)] {
    static B: OnceLock<Vec<(f32, f32, f32)>> = OnceLock::new();
    B.get_or_init(|| {
        // 분수
        let mut v: Vec<(f32, f32, f32)> = vec![(0.0, 0.0, 1.16)];
        // 나무 — pet3d.js 의 makeTree 좌표
        const TREES: [(f32, f32, f32); 14] = [
            (3.38, 0.4, 0.62),
            (-3.32, 0.58, 0.66),
            (2.52, -2.72, 0.58),
            (-2.48, -2.78, 0.56),
            (-1.62, 3.62, 0.62),
            (-0.62, -3.52, 0.6),
            (3.14, 2.2, 0.55),
            (-3.14, -1.92, 0.57),
            (7.55, 4.6, 0.7),
            (-7.4, 5.0, 0.66),
            (5.6, -6.4, 0.64),
            (-6.2, -6.0, 0.6),
            (8.6, -3.6, 0.62),
            (-9.0, -3.0, 0.56),
        ];
        v.extend_from_slice(&TREES);
        let (tx, tz) = playground_world(2.05, -1.85);
        v.push((tx, tz, 0.34));
        // 공원 벤치 4 + 산책로 벤치 2
        for deg in [40.0f32, 140.0, 220.0, 320.0] {
            let a = deg.to_radians();
            let r = PARK_RADIUS - 0.85;
            v.push((a.sin() * r, a.cos() * r, 0.62));
        }
        for a in [1.12f32, 1.95] {
            v.push((a.sin() * 6.32, a.cos() * 6.32, 0.62));
        }
        // 가로등 — 공원 둘레 8 + 마을 둘레 5
        for k in 0..8 {
            let a = (k as f32 / 8.0) * std::f32::consts::TAU + 0.2;
            let diff = ((a - PLAYGROUND_ANGLE + std::f32::consts::TAU * 1.5)
                % std::f32::consts::TAU)
                - std::f32::consts::PI;
            if diff.abs() < 0.55 {
                continue;
            }
            let r = PARK_RADIUS + 1.98;
            v.push((a.sin() * r, a.cos() * r, 0.18));
        }
        for k in 0..5 {
            let a = (k as f32 / 5.0) * std::f32::consts::TAU + 0.55;
            v.push((a.sin() * 10.55, a.cos() * 10.55, 0.18));
        }
        // 놀이터 기구 — 미끄럼틀·시소·회전판
        for &(lx, lz, r) in &[(-1.06f32, -0.5, 0.95), (0.18, -1.42, 0.85), (1.12, 0.62, 0.85)] {
            let (x, z) = playground_world(lx, lz);
            v.push((x, z, r));
        }
        // 왼쪽 트랙 안쪽 잔디 — 지름길로 가로지르지 않게
        v.push((econ::TRACK_CX, econ::TRACK_CZ, 1.9));
        // 오른쪽 상점 건물
        v.push((econ::SHOP_CX + 0.5, econ::SHOP_CZ, 2.0));
        v
    })
}

/// 마을 구조물·집과 겹치면 밖으로 부드럽게 밀어낸다.
fn avoid(p: &mut [f32; 3]) {
    for &(cx, cz, r) in blockers() {
        push_out_circle(p, cx, cz, r);
    }
    // 개인 집 10채 — 집의 로컬 축(안쪽 u, 옆 v)으로 침투를 풀어낸다.
    for h in 0..PET_COUNT {
        let a = home_angle(h);
        let (sa, ca) = a.sin_cos();
        let (hx, hz) = (sa * HOUSE_RADIUS, ca * HOUSE_RADIUS);
        let (ux, uz) = (-sa, -ca); // 집에서 마을 중심 쪽
        let (vx, vz) = (ca, -sa); // 집 정면의 오른쪽
        let dx = p[0] - hx;
        let dz = p[2] - hz;
        let d = dx * ux + dz * uz;
        let l = dx * vx + dz * vz;
        let (hd, hl) = (1.14f32, 1.2f32);
        if d.abs() < hd && l.abs() < hl {
            if hl - l.abs() < hd - d.abs() {
                let nl = if l >= 0.0 { hl } else { -hl };
                p[0] = hx + ux * d + vx * nl;
                p[2] = hz + uz * d + vz * nl;
            } else {
                let nd = if d >= 0.0 { hd } else { -hd };
                p[0] = hx + ux * nd + vx * l;
                p[2] = hz + uz * nd + vz * l;
            }
        }
    }
    // 마을 대지 — 마을 원 + 트랙·상점까지 넓힌 둥근 사각형
    clamp_ground(p);
}

/// 대지의 세 구역 — 마을 원, 왼쪽 트랙 마당, 오른쪽 상점 마당.
/// 한 점이 어느 구역 안에 있으면 0, 밖이면 가장 가까운 구역까지의 거리를 돌려준다.
/// (돌려주는 좌표는 그 구역의 가장 가까운 안쪽 점)
fn ground_parts(x: f32, z: f32) -> [((f32, f32), f32); 3] {
    // 1) 마을 원
    let lim = WORLD_RADIUS - 0.45;
    let r = (x * x + z * z).sqrt();
    let village = if r <= lim {
        ((x, z), 0.0)
    } else if r < 1e-4 {
        ((lim, 0.0), lim)
    } else {
        ((x / r * lim, z / r * lim), r - lim)
    };

    // 2) 트랙 마당 — 타원
    let (tax, taz) = (econ::TRACK_AX + 0.72, econ::TRACK_AZ + 0.72);
    let dx = (x - econ::TRACK_CX) / tax;
    let dz = (z - econ::TRACK_CZ) / taz;
    let d = (dx * dx + dz * dz).sqrt();
    let track = if d <= 1.0 {
        ((x, z), 0.0)
    } else {
        let k = 1.0 / d;
        (
            (econ::TRACK_CX + dx * k * tax, econ::TRACK_CZ + dz * k * taz),
            (d - 1.0) * tax.min(taz),
        )
    };

    // 3) 상점 마당 — 둥근 사각형(모서리 1.4)
    let (hx, hz, rad) = (5.7, 4.0, 1.4);
    let (cx, cz) = (econ::SHOP_CX + 0.6, econ::SHOP_CZ);
    let rx = x - cx;
    let rz = z - cz;
    let ix = rx.clamp(-(hx - rad), hx - rad);
    let iz = rz.clamp(-(hz - rad), hz - rad);
    let vx = rx - ix;
    let vz = rz - iz;
    let vd = (vx * vx + vz * vz).sqrt();
    let shop = if vd <= rad {
        ((x, z), 0.0)
    } else {
        ((cx + ix + vx / vd * rad, cz + iz + vz / vd * rad), vd - rad)
    };

    [village, track, shop]
}

/// 마을 대지 안인가 — 마을 원·왼쪽 트랙·오른쪽 상점 마당 어디든.
pub fn on_ground(p: [f32; 3]) -> bool {
    ground_parts(p[0], p[2])
        .iter()
        .any(|(_, d)| *d < 1e-3)
}

/// 대지 밖으로 나가면 가장 가까운 안쪽 자리로 부드럽게 돌려 놓는다.
fn clamp_ground(p: &mut [f32; 3]) {
    if on_ground(*p) {
        return;
    }
    let mut best = ((0.0f32, 0.0f32), f32::MAX);
    for (q, d) in ground_parts(p[0], p[2]) {
        if d < best.1 {
            best = (q, d);
        }
    }
    if best.1 < f32::MAX {
        p[0] = best.0 .0;
        p[2] = best.0 .1;
    }
}

/// 대지의 세 구역 — 마을·트랙·상점. 서로는 마을을 거쳐야 이어진다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Region {
    Village,
    Track,
    Shop,
}

fn region_of(x: f32, z: f32) -> Region {
    if x * x + z * z <= WORLD_RADIUS * WORLD_RADIUS {
        return Region::Village;
    }
    let dx = (x - econ::TRACK_CX) / (econ::TRACK_AX + 0.72);
    let dz = (z - econ::TRACK_CZ) / (econ::TRACK_AZ + 0.72);
    if dx * dx + dz * dz <= 1.0 {
        return Region::Track;
    }
    Region::Shop
}

/// 마을과 트랙·상점 사이를 잇는 길목 — 집(7번·2번)을 피해 지나는 자리.
const GATE_TRACK: (f32, f32) = (-10.35, 1.55);
const GATE_SHOP: (f32, f32) = (10.25, -1.75);

/// 구역을 넘어갈 때 먼저 들러야 할 길목(가까우면 None).
fn waypoint(from: (f32, f32), to: (f32, f32)) -> Option<(f32, f32)> {
    let (ra, rb) = (region_of(from.0, from.1), region_of(to.0, to.1));
    if ra == rb {
        return None;
    }
    let gate = match (ra, rb) {
        // 트랙·상점에서 마을로, 또는 그 반대로
        (Region::Track, Region::Village) | (Region::Village, Region::Track) => GATE_TRACK,
        (Region::Shop, Region::Village) | (Region::Village, Region::Shop) => GATE_SHOP,
        // 트랙 ↔ 상점은 마을을 거쳐 간다
        (_, _) => GATE_TRACK,
    };
    let d = ((from.0 - gate.0).powi(2) + (from.1 - gate.1).powi(2)).sqrt();
    if d < 1.1 {
        None
    } else {
        Some(gate)
    }
}

/// 한 걸음 걸어 목표에 닿았는지 돌려준다. `speed` 는 초당 거리.
/// 목표가 다른 구역이면 길목을 먼저 거친다.
fn step_toward(pet: &mut Pet, tx: f32, tz: f32, speed: f32, dt: f32) -> bool {
    let (mx, mz) = waypoint((pet.pos[0], pet.pos[2]), (tx, tz)).unwrap_or((tx, tz));
    let dx = tx - pet.pos[0];
    let dz = tz - pet.pos[2];
    let d = (dx * dx + dz * dz).sqrt();
    pet.target = [tx, 0.0, tz];
    if d < 0.16 {
        pet.vel = [0.0; 3];
        pet.pos[0] = tx;
        pet.pos[2] = tz;
        return true;
    }
    let sx = mx - pet.pos[0];
    let sz = mz - pet.pos[2];
    let sd = (sx * sx + sz * sz).sqrt();
    if sd < 1e-4 {
        return false;
    }
    let step = (speed * dt).min(sd);
    pet.pos[0] += sx / sd * step;
    pet.pos[2] += sz / sd * step;
    pet.vel[0] = sx / sd * speed;
    pet.vel[2] = sz / sd * speed;
    pet.yaw = sz.atan2(sx) + std::f32::consts::FRAC_PI_2;
    avoid(&mut pet.pos);
    false
}

/// 일감이 있는 자리 — 0 = 상점 배달, 1 = 공원 청소.
pub fn job_point(kind: u8) -> (f32, f32) {
    if kind == 0 {
        (econ::SHOP_COUNTER.0 + 1.4, econ::SHOP_COUNTER.1 - 1.3)
    } else {
        (2.05, 3.75)
    }
}

pub fn job_name(kind: u8) -> &'static str {
    if kind == 0 {
        "상점 배달 알바"
    } else {
        "공원 정리 알바"
    }
}

fn new_pet(id: usize, rng: &mut Rng) -> Pet {
    let d = &DESIGNS[id];
    let ([home_x, home_z], home_yaw) = home_point(id);
    // 첫 장면부터 마을이 살아 보이도록 — 분수 옆·산책로·나무 아래·놀이터·집 앞에
    // 10마리를 나눠 세운다(시안의 배치와 같은 자리).
    // 심판은 트랙 결승선 옆, 상인은 상점 앞에 선다.
    let (pos, at_home) = if id == REFEREE || id == MERCHANT {
        ([home_x, 0.0, home_z], false)
    } else {
        match id {
            0 => ([1.66, 0.0, 1.30], false),
            1 => ([2.52, 0.0, 1.94], false),
            2 => ([4.62, 0.0, 2.56], false),
            3 => ([-4.70, 0.0, 2.48], false),
            4 => ([-2.10, 0.0, -2.10], false),
            5 => ([-3.05, 0.0, 1.66], false),
            6 => {
                let (px, pz) = playground_world(-0.05, -1.12);
                ([px, 0.0, pz], false)
            }
            7 => {
                let (px, pz) = playground_world(-1.55, 0.42);
                ([px, 0.0, pz], false)
            }
            _ => ([home_x, 0.0, home_z], true),
        }
    };
    let favorite = d
        .tweaks
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|&(e, _)| e)
        .unwrap_or(11);
    let mut affinity = [0.25f32; ACTOR_COUNT];
    affinity[id] = 0.0;
    let wallet = match d.role {
        "referee" => Wallet::new(econ::REFEREE_START),
        "merchant" => Wallet::new(econ::MERCHANT_START),
        _ => Wallet::new(econ::START_MONEY),
    };
    Pet {
        id,
        name: d.name,
        personality: d.personality,
        key: d.key,
        color: d.color,
        accent: d.accent,
        base_ear: d.ear,
        base_tail: d.tail,
        pos,
        vel: [0.0; 3],
        yaw: (-pos[2]).atan2(-pos[0]) + std::f32::consts::FRAC_PI_2,
        target: pos,
        energy: if id == REFEREE || id == MERCHANT {
            0.85
        } else if at_home {
            0.32
        } else {
            0.65 + rng.f32() * 0.3
        },
        home_x,
        home_z,
        home_yaw,
        at_home,
        home_since: 0.0,
        role: d.role,
        wallet,
        mode: Mode::Idle,
        mode_until: 0.0,
        shop_ready: 0.0,
        job_ready: 0.0,
        mood: seed_mood(favorite),
        state_id: (favorite * VARIANT_COUNT + 1) as u16,
        confidence: 0.5,
        affinity,
        learned: Vec::new(),
        hint: if at_home {
            format!("{}는 보금자리에서 쉬는 중이에요", d.name)
        } else {
            format!("{}는 {}예요", d.name, d.personality)
        },
        bias: bias_for(d.tweaks),
    }
}

impl World {
    pub fn new() -> Self {
        let mut rng = Rng::new(0x5EED_2026);
        let pets = (0..ACTOR_COUNT).map(|i| new_pet(i, &mut rng)).collect();
        World {
            tick: 0,
            pets,
            log: Vec::new(),
            selected: 0,
            talks: Vec::new(),
            talk_seq: 0,
            rng,
            dir: None,
            meet: [[0; ACTOR_COUNT]; ACTOR_COUNT],
            clock: 0.0,
            race: None,
            race_seq: 0,
            race_cool: 12.0,
            races_run: 0,
            shop_revenue: 0,
            shop_visits: 0,
        }
    }

    pub fn in_memory() -> Self {
        Self::new()
    }

    pub fn open(dir: &Path) -> Self {
        if let Some(w) = store::load_world(&dir.join(WORLD_FILE)) {
            let mut w = w;
            w.dir = Some(dir.to_path_buf());
            return w;
        }
        let mut w = Self::new();
        w.dir = Some(dir.to_path_buf());
        w
    }

    pub fn attached(mut self, dir: &Path) -> Self {
        self.dir = Some(dir.to_path_buf());
        self
    }

    pub fn save(&self) -> std::io::Result<bool> {
        match &self.dir {
            Some(d) => {
                let bytes = store::encode_world(self);
                store::atomic_write(&d.join(WORLD_FILE), &bytes)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    pub fn reset(&mut self) {
        let dir = self.dir.clone();
        *self = World::new();
        self.dir = dir;
        if let Some(d) = &self.dir {
            let _ = std::fs::remove_file(d.join(WORLD_FILE));
            let _ = std::fs::remove_file(d.join(format!(".{}.tmp", WORLD_FILE)));
        }
    }

    pub fn pet(&self, i: usize) -> &Pet {
        &self.pets[i.min(ACTOR_COUNT - 1)]
    }

    /// 마을 전체 자산(집·장비 값 포함).
    pub fn total_worth(&self) -> i64 {
        self.pets.iter().map(|p| p.wallet.worth()).sum()
    }

    /// 마을 전체 현금 — 사고팔아도 이 합은 변하지 않는다(돈이 새지 않는지 검사용).
    pub fn total_money(&self) -> i64 {
        self.pets.iter().map(|p| p.wallet.money).sum()
    }

    /// 가장 부유한 로봇과 그 자산.
    pub fn richest(&self) -> (usize, i64) {
        let mut best = 0;
        let mut worth = -1;
        for p in &self.pets {
            if p.wallet.worth() > worth {
                worth = p.wallet.worth();
                best = p.id;
            }
        }
        (best, worth)
    }

    /// 지금 가장 신난(기쁨 계열 확률이 큰) 펫
    pub fn happiest(&self) -> usize {
        const POSITIVE: [usize; 8] = [0, 1, 2, 3, 4, 6, 7, 8];
        let mut best = 0;
        let mut best_score = -1.0f32;
        for p in &self.pets {
            let mut s = 0.0f32;
            for &e in &POSITIVE {
                for v in 0..VARIANT_COUNT {
                    s += p.mood[e * VARIANT_COUNT + v];
                }
            }
            if s > best_score {
                best_score = s;
                best = p.id;
            }
        }
        best
    }

    pub fn summary(&self) -> String {
        let h = self.happiest();
        let (rich, worth) = self.richest();
        let race = match &self.race {
            Some(r) if r.phase == Phase::Done => format!(" · 방금 {} 승", self.pets[r.racer(r.winner.unwrap_or(0) as usize)].name),
            Some(_) => " · 트랙 내기 중".to_string(),
            None => String::new(),
        };
        format!(
            "{}마리 생활 중 · 가장 신난 펫: {} · 1위 {} {}{}",
            self.pets.len(),
            self.pets[h].name,
            self.pets[rich].name,
            econ::short_money(worth),
            race
        )
    }

    // ------------------------------------------------------------ 반응

    /// 말을 듣고 10마리가 각자 성향대로 반응한다. 반환값은 반응한 펫 수.
    pub fn hear(&mut self, brain: &PetBrain, text: &str) -> usize {
        let mut ns = 0u64;
        let probs = brain.predict(text, &mut ns);
        let sums = emotion_sums(&probs);
        let x = encode(text);
        let prior = teacher::variant_prior(&x);
        let needle = crate::encoder::normalize(text);
        let target_override = self
            .pets
            .iter()
            .map(|p| {
                p.learned
                    .iter()
                    .find(|(t, _)| *t == needle)
                    .map(|&(_, id)| id as usize)
            })
            .collect::<Vec<_>>();

        for i in 0..self.pets.len() {
            let pet = &mut self.pets[i];
            if let Some(id) = target_override[i] {
                // 이 펫에게 직접 가르친 반응이 있으면 그것을 따른다.
                pet.state_id = id as u16;
                pet.confidence = 0.97;
                let mut one = [0.0f32; OUT];
                one[id] = 1.0;
                blend(&mut pet.mood, &one, 0.45);
                pet.hint = format!("{}에게 배운 반응이에요", pet.name);
                continue;
            }

            // 성향은 '말이 닿는 범위' 안에서만 고른다 — 신경망이 그럴듯하다고 본
            // 상위 8감정 중에서 성향이 끌리는 쪽으로. 그래야 기쁜 말에 위로가 튀지 않는다.
            let mut ranked: Vec<(usize, f32)> = sums.iter().copied().enumerate().collect();
            ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            let cutoff = ranked
                .get(EMOTION_COUNT.min(8) - 1)
                .map(|(_, p)| *p)
                .unwrap_or(0.0);
            let mut biased = [0.0f32; EMOTION_COUNT];
            let mut total = 0.0f32;
            for e in 0..EMOTION_COUNT {
                if sums[e] + 1e-9 < cutoff {
                    continue;
                }
                biased[e] = (sums[e] + 0.0005).powf(0.20) * pet.bias[e].powf(1.4);
                total += biased[e];
            }
            if total <= 0.0 {
                for e in 0..EMOTION_COUNT {
                    biased[e] = (sums[e] + 0.0005).powf(0.20) * pet.bias[e].powf(1.4);
                    total += biased[e];
                }
            }
            if total <= 0.0 {
                continue;
            }
            let mut best_e = 0;
            for e in 1..EMOTION_COUNT {
                if biased[e] > biased[best_e] {
                    best_e = e;
                }
            }
            // 강도는 문장 단서 + 이 펫의 기분을 함께 본다.
            let mut best_v = 1;
            let mut best_score = -1.0f32;
            for v in 0..VARIANT_COUNT {
                let score = biased[best_e] * prior[v] + 0.25 * pet.mood[best_e * VARIANT_COUNT + v];
                if score > best_score {
                    best_score = score;
                    best_v = v;
                }
            }
            let id = best_e * VARIANT_COUNT + best_v;
            pet.state_id = id as u16;
            pet.confidence = (biased[best_e] / total).clamp(0.0, 1.0);

            let mut one = [0.0f32; OUT];
            one[id] = 0.7;
            for v in 0..VARIANT_COUNT {
                one[best_e * VARIANT_COUNT + v] += 0.3 / VARIANT_COUNT as f32;
            }
            blend(&mut pet.mood, &one, 0.28);
            pet.hint = format!("{}는 {}예요", pet.name, state(id).name);
        }
        self.save().ok();
        self.pets.len()
    }

    /// 특정 펫(또는 전체)에게 감정을 가르친다.
    pub fn teach(&mut self, brain: &mut PetBrain, text: &str, pet: Option<usize>, state_id: usize) -> usize {
        let id = state_id.min(STATE_COUNT - 1) as u16;
        let needle = crate::encoder::normalize(text);
        match pet {
            Some(i) if i < PET_COUNT => {
                let p = &mut self.pets[i];
                if let Some(slot) = p.learned.iter_mut().find(|(t, _)| *t == needle) {
                    slot.1 = id;
                } else {
                    p.learned.push((needle, id));
                    if p.learned.len() > 64 {
                        p.learned.remove(0);
                    }
                }
                p.state_id = id;
                p.confidence = 0.97;
                let mut one = [0.0f32; OUT];
                one[id as usize] = 1.0;
                blend(&mut p.mood, &one, 0.5);
                p.hint = format!("{}에게 직접 가르쳤어요", p.name);
                id as usize
            }
            _ => {
                brain.learn_reaction(text, id as usize);
                for p in self.pets.iter_mut() {
                    let mut one = [0.0f32; OUT];
                    one[id as usize] = 1.0;
                    blend(&mut p.mood, &one, 0.35);
                    p.state_id = id;
                    p.confidence = 0.9;
                    p.hint = format!("모두에게 가르친 반응이에요");
                }
                id as usize
            }
        }
    }

    // ------------------------------------------------------------ 생활 틱

    /// dt초 동안의 생활(이동·에너지·상호작용·경제)을 진행한다.
    pub fn tick(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 600.0);
        if dt <= 0.0 {
            return;
        }
        self.clock += dt;
        self.tick += 1;

        self.end_talks();
        for i in 0..self.pets.len() {
            if !self.talking(i) {
                self.walk(i, dt);
            }
        }
        self.separate();
        for i in 0..self.pets.len() {
            if !self.pets[i].at_home && !self.racing(i) {
                avoid(&mut self.pets[i].pos);
            }
        }
        self.interact();
        self.economy(dt);
        self.face_partners();
        self.drift(dt);
    }

    /// 지금 트랙 내기에 끼어 있는가(제안을 받아들인 뒤부터 결과가 끝날 때까지).
    pub fn racing(&self, i: usize) -> bool {
        self.race.as_ref().map(|r| invited(r, i)).unwrap_or(false)
    }

    /// 이 로봇이 지금 신호 대화 중인가.
    pub fn talking(&self, i: usize) -> bool {
        self.talks.iter().any(|t| t.from == i || t.to == i)
    }

    /// 이 로봇의 지금 대화(있으면).
    pub fn talk_of(&self, i: usize) -> Option<&Exchange> {
        self.talks.iter().find(|t| t.from == i || t.to == i)
    }

    /// 끝난 대화를 걷어 내고, 남은 대화의 두 로봇을 마주 보게 고정한다.
    fn end_talks(&mut self) {
        let now = self.clock;
        let before = self.talks.len();
        self.talks.retain(|t| t.until > now);
        if self.talks.len() != before {
            // 대화가 끝나면 잠시 뒤 다시 걸어간다.
            for p in self.pets.iter_mut() {
                p.vel = [0.0; 3];
            }
        }
        self.face_partners();
    }

    /// 대화 중인 두 로봇이 서로를 향해 몸을 돌리고, 그 자리에 멈춰 서게 한다.
    fn face_partners(&mut self) {
        let pairs: Vec<(usize, usize)> = self.talks.iter().map(|t| (t.from, t.to)).collect();
        for (a, b) in pairs {
            if a >= self.pets.len() || b >= self.pets.len() {
                continue;
            }
            let pa = self.pets[a].pos;
            let pb = self.pets[b].pos;
            let angle = (pb[2] - pa[2]).atan2(pb[0] - pa[0]);
            // yaw = 방향각 + 90도 (걸을 때와 같은 규약). 서로 반대 방향을 본다.
            let ya = angle + std::f32::consts::FRAC_PI_2;
            let yb = ya + std::f32::consts::PI;
            for (i, yaw) in [(a, ya), (b, yb)] {
                let p = &mut self.pets[i];
                p.yaw = yaw;
                p.target = p.pos;
                p.vel = [0.0; 3];
            }
        }
    }

    fn walk(&mut self, i: usize, dt: f32) {
        let clock = self.clock;

        // ---- 1:1 내기 — 두 주자는 트랙이 데리고 간다.
        let race_hint = self
            .race
            .as_ref()
            .and_then(|r| r.slot_of(i).map(|slot| (slot, r.phase, r.progress[slot].min(1.0))));
        if let Some((slot, phase, progress)) = race_hint {
            let p = &mut self.pets[i];
            let lane = if slot == 0 { 1.0 } else { -1.0 };
            match phase {
                Phase::Run | Phase::Done => {
                    let (x, z) = econ::track_point(progress, lane);
                    p.pos[0] = x;
                    p.pos[2] = z;
                    p.pos[1] = ((clock * 5.2 + i as f32).sin().abs()) * 0.06;
                    p.yaw = econ::track_yaw(progress);
                    p.target = [x, 0.0, z];
                    p.vel = [0.0; 3];
                    p.energy = (p.energy - dt * 0.0012).clamp(0.0, 1.0);
                    p.hint = format!("{}는 트랙을 달리는 중이에요", p.name);
                }
                Phase::Call => {
                    let (sx, sz) = econ::start_point(slot);
                    let name = p.name;
                    if step_toward(p, sx, sz, 1.85, dt) {
                        p.hint = format!("{}는 출발선에 섰어요", name);
                    } else {
                        p.hint = format!("{}는 트랙으로 달려가는 중이에요", name);
                    }
                    p.energy = (p.energy - dt * 0.0008).clamp(0.0, 1.0);
                }
            }
            return;
        }

        // ---- 하는 일(상점 들르기·알바)이 있으면 그 자리로 간다.
        match self.pets[i].mode {
            Mode::ToShop => {
                let (tx, tz) = econ::SHOP_COUNTER;
                let name = self.pets[i].name;
                if step_toward(&mut self.pets[i], tx, tz, 1.0, dt) {
                    let p = &mut self.pets[i];
                    p.mode = Mode::Shop;
                    p.mode_until = clock + 0.4;
                    p.hint = format!("{}는 상점 앞에 섰어요", name);
                } else {
                    self.pets[i].hint = format!("{}는 상점으로 가는 중이에요", name);
                }
                return;
            }
            Mode::Shop => {
                let p = &mut self.pets[i];
                p.vel = [0.0; 3];
                p.pos[1] = ((clock * 1.6 + i as f32).sin().abs()) * 0.015;
                p.yaw = (-p.home_z + 0.0).atan2(-p.home_x) + std::f32::consts::FRAC_PI_2;
                return;
            }
            Mode::ToJob(kind) => {
                let (tx, tz) = job_point(kind);
                let name = self.pets[i].name;
                if step_toward(&mut self.pets[i], tx, tz, 1.0, dt) {
                    let p = &mut self.pets[i];
                    p.mode = Mode::Job(kind);
                    p.mode_until = clock + 5.0;
                    p.hint = format!("{}는 {} 중이에요", name, job_name(kind));
                } else {
                    self.pets[i].hint = format!("{}는 {}하러 가는 중이에요", name, job_name(kind));
                }
                return;
            }
            Mode::Job(_) => {
                let p = &mut self.pets[i];
                p.vel = [0.0; 3];
                p.pos[1] = ((clock * 2.4 + i as f32).sin().abs()) * 0.03;
                return;
            }
            Mode::Idle => {}
        }

        // ---- 심판·상인은 자기 자리를 지킨다.
        if self.pets[i].role != "villager" {
            let (tx, tz) = (self.pets[i].home_x, self.pets[i].home_z);
            let name = self.pets[i].name;
            if step_toward(&mut self.pets[i], tx, tz, 1.4, dt) {
                let p = &mut self.pets[i];
                p.vel = [0.0; 3];
                p.pos[1] = ((clock * 1.2 + i as f32).sin().abs()) * 0.012;
                p.yaw = (-p.home_z).atan2(-p.home_x) + std::f32::consts::FRAC_PI_2;
                p.energy = (p.energy + dt * 0.01).min(1.0);
            } else {
                self.pets[i].hint = format!("{}는 제자리로 돌아가는 중이에요", name);
            }
            return;
        }

        // ---- 자기 보금자리에서 쉬는 중: 그 자리에 머물며 에너지를 채운다.
        if self.pets[i].at_home {
            let (since, energy) = {
                let p = &mut self.pets[i];
                p.pos[0] = p.home_x;
                p.pos[2] = p.home_z;
                p.pos[1] = (self.clock * 1.1).sin().abs() * 0.012;
                p.target = [p.home_x, 0.0, p.home_z];
                p.vel = [0.0; 3];
                p.yaw = p.home_yaw;
                p.energy = (p.energy + dt * 0.018).min(1.0);
                (self.clock - p.home_since, p.energy)
            };
            // 기운이 차거나 너무 오래 혼자 있으면 다시 마을로 나온다.
            if since > 10.0 && (energy >= 0.92 || since > 75.0) {
                let target = self.pick_target(i);
                let name = self.pets[i].name;
                let p = &mut self.pets[i];
                p.at_home = false;
                p.target = target;
                p.energy = energy.min(0.98);
                // 쉬고 났으니 평온한 기분으로 — 다시 곧바로 집으로 돌아가지 않게.
                set_state(p, 11 * VARIANT_COUNT + 1, 0.6);
                p.hint = format!("{}는 기운을 차려 마을로 나왔어요", name);
                self.push_log(i, i, format!("{}가 보금자리에서 나와 놀러 나왔어요", name));
            }
            return;
        }

        let mut energy = (self.pets[i].energy - dt * 0.0016).clamp(0.0, 1.0);
        let (hx, hz, hpos) = (self.pets[i].home_x, self.pets[i].home_z, self.pets[i].pos);
        // 에너지가 낮거나 혼자 쉬고 싶은 기분이면 자기 집으로 돌아간다.
        let wants_home = energy < 0.34 || solo_mood(dominant(&self.pets[i].mood));
        let hdx = hx - hpos[0];
        let hdz = hz - hpos[2];
        let home_dist = (hdx * hdx + hdz * hdz).sqrt();
        if wants_home {
            if home_dist < 0.3 {
                let name = self.pets[i].name;
                let p = &mut self.pets[i];
                p.at_home = true;
                p.home_since = self.clock;
                p.pos = [hx, 0.0, hz];
                p.target = [hx, 0.0, hz];
                p.vel = [0.0; 3];
                p.yaw = p.home_yaw;
                p.energy = energy.max(0.1);
                p.hint = format!("{}는 보금자리에서 쉬는 중이에요", name);
                self.push_log(i, i, format!("{}가 보금자리로 돌아가 쉬기 시작했어요", name));
                return;
            }
            self.pets[i].target = [hx, 0.0, hz];
            self.pets[i].hint = format!("{}는 보금자리로 돌아가는 중이에요", self.pets[i].name);
        }
        energy = self.pets[i].energy;
        let tired = energy < 0.18;
        let speed = DESIGNS[i].speed * if tired { 0.55 } else { 1.0 };

        let pos = self.pets[i].pos;
        let target = self.pets[i].target;
        let dx = target[0] - pos[0];
        let dz = target[2] - pos[2];
        let dist = (dx * dx + dz * dz).sqrt();
        if dist < 0.18 && !wants_home {
            let next = self.pick_target(i);
            self.pets[i].target = next;
        }

        let target = self.pets[i].target;
        let dx = target[0] - pos[0];
        let dz = target[2] - pos[2];
        let dist = (dx * dx + dz * dz).sqrt();
        let pet = &mut self.pets[i];
        if dist >= 0.18 {
            // 구역을 넘어가야 하면 길목(포탈)을 먼저 거친다.
            step_toward(pet, target[0], target[2], speed, dt);
        } else {
            pet.vel = [0.0; 3];
        }
        // 통통 튀는 높이(감정의 바운스에 비례)
        let b = state(pet.state_id as usize).motion.bounce;
        pet.pos[1] = ((self.clock * (1.4 + b * 2.2) + i as f32).sin().abs()) * (0.02 + 0.06 * b);
        // 분수·나무·집·놀이터 기구와 겹치지 않게 밀어낸다.
        avoid(&mut pet.pos);
        pet.energy = energy;
    }

    /// 공원·분수·벤치·놀이터·다른 로봇 곁 중 한 곳을 새 목표로 고른다.
    fn pick_target(&mut self, i: usize) -> [f32; 3] {
        let roll = self.rng.f32();
        if roll < 0.20 {
            let other = self.rng.below(PET_COUNT);
            if other != i && !self.pets[other].at_home {
                let base = self.pets[other].pos;
                let a = self.rng.range(0.0, std::f32::consts::TAU);
                let r = self.rng.range(0.95, 1.4);
                return [base[0] + a.cos() * r, 0.0, base[2] + a.sin() * r];
            }
        }
        if roll < 0.36 {
            // 놀이터 모래판 — 기구를 피한 자리
            const SPOTS: [(f32, f32); 5] = [
                (0.0, 1.55),
                (-1.45, 0.75),
                (1.4, -0.5),
                (0.05, -0.35),
                (1.2, 1.35),
            ];
            let s = SPOTS[self.rng.below(SPOTS.len())];
            let (x, z) = playground_world(s.0, s.1);
            return [x, 0.0, z];
        }
        if roll < 0.55 {
            // 분수 광장 둘레
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let r = self.rng.range(1.95, 2.95);
            return [a.sin() * r, 0.0, a.cos() * r];
        }
        if roll < 0.72 {
            // 벤치 앞
            const BENCH: [(f32, f32); 6] = [
                (40.0, PARK_RADIUS - 0.85),
                (140.0, PARK_RADIUS - 0.85),
                (220.0, PARK_RADIUS - 0.85),
                (320.0, PARK_RADIUS - 0.85),
                (64.17, 6.3),
                (111.73, 6.35),
            ];
            let b = BENCH[self.rng.below(BENCH.len())];
            let a = b.0.to_radians();
            let r = b.1 - 0.7;
            return [a.sin() * r, 0.0, a.cos() * r];
        }
        // 공원 잔디·산책로
        let a = self.rng.range(0.0, std::f32::consts::TAU);
        let r = self.rng.range(3.1, PARK_RADIUS + 0.9);
        let (x, z) = (a.sin() * r, a.cos() * r);
        let (px, pz) = playground_center();
        if ((x - px) * (x - px) + (z - pz) * (z - pz)).sqrt() < 2.3 {
            return [a.sin() * 3.2, 0.0, a.cos() * 3.2];
        }
        [x, 0.0, z]
    }

    fn push_log(&mut self, a: usize, b: usize, text: String) {
        self.log.push(LogEntry {
            tick: self.tick,
            a,
            b,
            text,
        });
        if self.log.len() > 24 {
            self.log.remove(0);
        }
    }

    /// 서로 겹치지 않게 살짝 밀어낸다(집에서 쉬는 로봇·트랙을 달리는 로봇은 그 자리에).
    fn separate(&mut self) {
        for a in 0..self.pets.len() {
            for b in a + 1..self.pets.len() {
                if self.pets[a].at_home || self.pets[b].at_home {
                    continue;
                }
                if self.racing(a) || self.racing(b) {
                    continue;
                }
                let dx = self.pets[b].pos[0] - self.pets[a].pos[0];
                let dz = self.pets[b].pos[2] - self.pets[a].pos[2];
                let d2 = dx * dx + dz * dz;
                if d2 > 0.0001 && d2 < 1.0 {
                    let d = d2.sqrt();
                    let push = (1.0 - d) * 0.5;
                    let ux = dx / d;
                    let uz = dz / d;
                    self.pets[a].pos[0] -= ux * push;
                    self.pets[a].pos[2] -= uz * push;
                    self.pets[b].pos[0] += ux * push;
                    self.pets[b].pos[2] += uz * push;
                }
            }
        }
    }

    fn interact(&mut self) {
        let now = self.tick;
        for a in 0..self.pets.len() {
            for b in a + 1..self.pets.len() {
                // 집에서 쉬는 로봇·트랙을 달리는 로봇에게는 말을 걸지 않는다.
                if self.pets[a].at_home || self.pets[b].at_home {
                    continue;
                }
                if self.racing(a) || self.racing(b) {
                    continue;
                }
                if self.pets[a].mode.busy() || self.pets[b].mode.busy() {
                    continue;
                }
                if self.talking(a) || self.talking(b) {
                    continue;
                }
                if self.meet[a][b] != 0 && now.saturating_sub(self.meet[a][b]) < 6 {
                    continue;
                }
                let dx = self.pets[b].pos[0] - self.pets[a].pos[0];
                let dz = self.pets[b].pos[2] - self.pets[a].pos[2];
                if dx * dx + dz * dz > MEET_DISTANCE * MEET_DISTANCE {
                    continue;
                }
                if self.rng.f32() > 0.75 {
                    continue;
                }
                self.meet[a][b] = now;
                self.meet[b][a] = now;
                self.meet_once(a, b);
            }
        }
    }

    pub(crate) fn meet_once(&mut self, a: usize, b: usize) {
        // ---- 만나서 먼저 "트랙 내기 한 판 할래?" 를 꺼낼 수 있다.
        if self.try_race_proposal(a, b) {
            return;
        }
        let ea = dominant(&self.pets[a].mood);
        let eb = dominant(&self.pets[b].mood);
        let sad = |e: usize| matches!(e, 21 | 22 | 23 | 24 | 25 | 29);
        let caring = |e: usize| matches!(e, 2 | 3 | 5 | 21);
        let lively = |e: usize| matches!(e, 0 | 6 | 7 | 8);
        let angry = |e: usize| matches!(e, 24 | 25 | 26 | 28);

        // 누가 누구에게 무엇을 하는지 정한다.
        let (from, to, kind) = if caring(ea) && sad(eb) {
            (a, b, "comfort")
        } else if caring(eb) && sad(ea) {
            (b, a, "comfort")
        } else if lively(ea) && !lively(eb) {
            (a, b, "spread_joy")
        } else if lively(eb) && !lively(ea) {
            (b, a, "spread_joy")
        } else if angry(ea) && angry(eb) {
            (a, b, "friction")
        } else {
            (a, b, "greet")
        };

        // ---- 로봇 신호 언어: 보낸 쪽이 자기 감정·에너지를 짧은 기계 신호로 부호화한다.
        let from_emotion = dominant(&self.pets[from].mood);
        let hint = match kind {
            "comfort" => Some("comfort"),
            "spread_joy" => Some("joy"),
            "friction" => Some("bump"),
            _ => None, // 인사는 보낸 로봇의 지금 감정 신호를 그대로 쓴다.
        };
        let sig = signals::encode(from_emotion, self.pets[from].energy, hint);

        // ---- 받은 쪽은 자기 성향 가중치로 해독한다. 사이가 가까울수록 보낸 뜻대로.
        let affinity = self.pets[to].affinity[from];
        let roll = self.rng.f32();
        let pick = self.rng.f32();
        let decoded = signals::decode(&sig, &self.pets[to].bias, affinity, roll, pick);
        let heard_clearly = decoded == signals::signal_emotion(sig.kind);
        let rk = signals::reply_kind(decoded, heard_clearly, self.rng.f32());
        let reply = signals::encode(decoded, self.pets[to].energy, Some(rk));

        // 해독한 감정이 그대로 (조금씩) 옮는다 — 소리 없이도 얼굴이 바뀐다.
        let variant = ((reply.tone * 2.4) as usize).min(VARIANT_COUNT - 1);
        if kind != "friction" {
            set_state(
                &mut self.pets[to],
                decoded * VARIANT_COUNT + variant,
                0.55,
            );
            // 답신이 보낸 쪽에도 살짝 되돌아온다(쌍방 전염).
            let mut echo = [0.0f32; OUT];
            let back = ((sig.tone * 2.4) as usize).min(VARIANT_COUNT - 1);
            echo[decoded * VARIANT_COUNT + back] = 0.55;
            for v in 0..VARIANT_COUNT {
                echo[decoded * VARIANT_COUNT + v] += 0.45 / VARIANT_COUNT as f32;
            }
            blend(&mut self.pets[from].mood, &echo, 0.10);
        }

        self.pets[to].hint = format!(
            "{}에게서 '{}' 신호를 받았어요",
            self.pets[from].name, sig.code
        );
        self.pets[from].hint = format!(
            "{}에게 '{}' 신호를 보냈어요",
            self.pets[to].name, sig.code
        );

        let text = match kind {
            "comfort" => {
                self.pets[from].affinity[to] = (self.pets[from].affinity[to] + 0.09).min(1.0);
                self.pets[to].affinity[from] = (self.pets[to].affinity[from] + 0.12).min(1.0);
                format!(
                    "{}{} {}{} 토닥여 줬어요",
                    self.pets[from].name,
                    subject_particle(self.pets[from].name),
                    self.pets[to].name,
                    object_particle(self.pets[to].name)
                )
            }
            "spread_joy" => {
                self.pets[from].affinity[to] = (self.pets[from].affinity[to] + 0.05).min(1.0);
                self.pets[to].affinity[from] = (self.pets[to].affinity[from] + 0.05).min(1.0);
                format!(
                    "{}의 신남이 {}에게 옮았어요",
                    self.pets[from].name, self.pets[to].name
                )
            }
            "friction" => {
                self.pets[from].affinity[to] = (self.pets[from].affinity[to] - 0.06).max(0.0);
                self.pets[to].affinity[from] = (self.pets[to].affinity[from] - 0.06).max(0.0);
                format!(
                    "{}와 {}{} 살짝 부딪혔어요",
                    self.pets[from].name,
                    self.pets[to].name,
                    subject_particle(self.pets[to].name)
                )
            }
            _ => {
                self.pets[from].affinity[to] = (self.pets[from].affinity[to] + 0.03).min(1.0);
                self.pets[to].affinity[from] = (self.pets[to].affinity[from] + 0.03).min(1.0);
                format!(
                    "{}와 {}{} 코를 마주 대고 인사했어요",
                    self.pets[from].name,
                    self.pets[to].name,
                    subject_particle(self.pets[to].name)
                )
            }
        };
        let text = format!("{text} · 신호 '{}'", sig.code);

        self.log.push(LogEntry {
            tick: self.tick,
            a: from,
            b: to,
            text,
        });
        if self.log.len() > 24 {
            self.log.remove(0);
        }

        // ---- 마주 선 채로 몇 초 동안 신호를 주고받는 장면을 남긴다.
        self.talk_seq += 1;
        let span = 3.6 + 0.18 * sig.len as f32;
        self.talks.push(Exchange {
            from,
            to,
            kind,
            signal: sig,
            reply,
            decoded,
            started: self.clock,
            until: self.clock + span,
            seq: self.talk_seq,
        });
        if self.talks.len() > MAX_TALKS {
            self.talks.remove(0);
        }
        self.face_partners();
    }

    // ------------------------------------------------------------ 경제 순환

    /// 만난 두 로봇이 트랙 내기를 꺼내는지 — 꺼내서 실제로 시작됐으면 true.
    ///
    /// 제안은 성격이 정하고(활발·장난형은 자주), 받는 쪽은 순수 Rust 판단으로
    /// 체력·잔고·최근 승률·친밀도를 보고 `수락 / 거절` 을 스스로 고른다.
    pub(crate) fn try_race_proposal(&mut self, a: usize, b: usize) -> bool {
        if self.race.is_some() || self.clock < self.race_cool {
            return false;
        }
        if a >= PET_COUNT || b >= PET_COUNT {
            return false;
        }
        if self.pets[a].mode.busy() || self.pets[b].mode.busy() {
            return false;
        }
        let stake = econ::stake_for(self.pets[a].wallet.money.min(self.pets[b].wallet.money));
        for i in [a, b] {
            if self.pets[i].energy < 0.3 || self.pets[i].wallet.money < stake + econ::RESERVE {
                return false;
            }
        }

        let (prop, other) = if self.rng.f32() < 0.5 { (a, b) } else { (b, a) };
        let urge = econ::race_urge(self.pets[prop].key);
        if self.rng.f32() > 0.45 * urge {
            return false;
        }

        let score = econ::accept_score(
            self.pets[other].wallet.win_rate(),
            self.pets[prop].wallet.win_rate(),
            self.pets[other].energy,
            self.pets[other].wallet.money,
            stake,
            self.pets[other].affinity[prop],
            self.pets[other].key,
        );
        let accepted = self.rng.f32() < score;

        let prop_name = self.pets[prop].name;
        let other_name = self.pets[other].name;
        self.push_log(
            prop,
            other,
            format!(
                "{}: 트랙 내기 한 판 할래? (판돈 {})",
                prop_name,
                econ::short_money(stake)
            ),
        );
        if !accepted {
            self.push_log(
                other,
                prop,
                format!("{}: 지금은 좀… 다음에 하자", other_name),
            );
            self.pets[other].hint = format!("{}는 내기 제안을 정중히 거절했어요", other_name);
            self.race_cool = self.clock + 5.0;
            return false;
        }

        // ---- 두 로봇이 트랙으로 향한다. 관전 로봇들은 응원 투자를 건다.
        let speed = [
            econ::race_speed(DESIGNS[a].speed, self.pets[a].wallet.gear, self.pets[a].energy),
            econ::race_speed(DESIGNS[b].speed, self.pets[b].wallet.gear, self.pets[b].energy),
        ];
        let bets = self.decide_cheers(a, b, speed);
        self.race_seq += 1;
        let mut race = Race::new(
            self.race_seq,
            a,
            b,
            stake,
            if prop == a { 0 } else { 1 },
        );
        race.speed = speed;
        race.bets = bets;
        race.note = format!("{} vs {}", self.pets[a].name, self.pets[b].name);
        let cheer_line = if race.bets.is_empty() {
            String::new()
        } else {
            let total: i64 = race.bets.iter().map(|c| c.amount).sum();
            format!(
                " · 관전 {}마리가 응원 {}를 걸었어요",
                race.bets.len(),
                econ::short_money(total)
            )
        };
        self.push_log(
            other,
            prop,
            format!(
                "{}: 콜! 둘이 트랙으로 달려가요 (판돈 {}){}",
                other_name,
                econ::short_money(stake),
                cheer_line
            ),
        );
        for (i, slot) in [(a, 0usize), (b, 1usize)] {
            let p = &mut self.pets[i];
            p.mode = Mode::Idle;
            p.at_home = false;
            p.hint = format!("{}는 트랙 내기를 하러 가요", p.name);
            let _ = slot;
        }
        self.race = Some(race);
        true
    }

    /// 관전 로봇들의 응원 투자 — 이길 것 같은 쪽에 소액을 건다.
    fn decide_cheers(&mut self, a: usize, b: usize, speed: [f32; 2]) -> Vec<Cheer> {
        let mut bets = Vec::new();
        for i in 0..PET_COUNT {
            if i == a || i == b {
                continue;
            }
            let (money, aff, key, busy, home) = {
                let p = &self.pets[i];
                (
                    p.wallet.money,
                    p.affinity[a].max(p.affinity[b]),
                    p.key,
                    p.mode.busy(),
                    p.at_home,
                )
            };
            if busy || home || money < econ::CHEER_MIN * 4 {
                continue;
            }
            let urge = 0.35 + aff * 0.4 + econ::race_urge(key) * 0.3;
            let noise_a = self.rng.range(-0.3, 0.3);
            let noise_b = self.rng.range(-0.3, 0.3);
            if self.rng.f32() > urge * 0.55 {
                continue;
            }
            let fa = econ::form_score(speed[0], self.pets[a].wallet.win_rate(), noise_a);
            let fb = econ::form_score(speed[1], self.pets[b].wallet.win_rate(), noise_b);
            let on = if fa >= fb { 0u8 } else { 1u8 };
            bets.push(Cheer {
                who: i,
                on,
                amount: econ::cheer_for(money),
            });
        }
        bets
    }

    /// 경제 틱 — 경기 진행, 상점 구매, 알바, 새 일거리 판단.
    fn economy(&mut self, dt: f32) {
        if let Some(mut race) = self.race.take() {
            // 결과를 보여 주는 시간이 끝나면 경기를 놓아 준다.
            if self.advance_race(&mut race, dt) {
                self.race = Some(race);
            }
        }

        // ---- 하던 일 마무리
        for i in 0..ACTOR_COUNT {
            match self.pets[i].mode {
                Mode::Shop if self.clock >= self.pets[i].mode_until => self.finish_shopping(i),
                Mode::Job(kind) if self.clock >= self.pets[i].mode_until => self.finish_job(i, kind),
                _ => {}
            }
        }

        // ---- 새 일거리: 알바가 급하면 알바부터, 아니면 상점에 들를까 판단한다.
        let chance = dt.min(6.0);
        for i in 0..PET_COUNT {
            let (busy, home, money, key, job_ready, shop_ready) = {
                let p = &self.pets[i];
                (
                    p.mode.busy(),
                    p.at_home && p.energy < 0.85,
                    p.wallet.money,
                    p.key,
                    p.job_ready,
                    p.shop_ready,
                )
            };
            if busy || self.racing(i) || self.talking(i) {
                continue;
            }
            if econ::needs_job(money) && self.clock >= job_ready {
                self.start_job(i);
                continue;
            }
            if home || self.clock < shop_ready {
                continue;
            }
            if econ::plan_purchase(&self.pets[i].wallet, econ::RESERVE).is_none() {
                continue;
            }
            if self.rng.f32() < 0.004 * econ::shop_urge(key) * chance {
                self.pets[i].mode = Mode::ToShop;
                self.pets[i].at_home = false;
                self.pets[i].hint = format!("{}는 상점에 들를 생각이에요", self.pets[i].name);
            }
        }
    }

    /// 잔고가 마르면 소소한 알바를 뛴다 — 영구 교착 없이 경제가 계속 돌게.
    fn start_job(&mut self, i: usize) {
        let kind = if self.rng.f32() < 0.5 { 0u8 } else { 1u8 };
        let name = self.pets[i].name;
        let money = self.pets[i].wallet.money;
        let p = &mut self.pets[i];
        p.mode = Mode::ToJob(kind);
        p.at_home = false;
        p.hint = format!("{}는 {}를 하러 가요", name, job_name(kind));
        self.push_log(
            i,
            i,
            format!(
                "{}가 잔고 {}라 {}를 시작했어요",
                name,
                econ::short_money(money),
                job_name(kind)
            ),
        );
    }

    /// 알바 품삯.
    fn finish_job(&mut self, i: usize, kind: u8) {
        let name = self.pets[i].name;
        let p = &mut self.pets[i];
        p.wallet.money += econ::JOB_PAY;
        p.wallet.jobs += 1;
        p.mode = Mode::Idle;
        p.job_ready = self.clock + 7.0;
        p.hint = format!("{}는 {}로 {}을 벌었어요", name, job_name(kind), econ::short_money(econ::JOB_PAY));
        set_state(p, 7 * VARIANT_COUNT + 1, 0.55);
        let money = p.wallet.money;
        self.push_log(
            i,
            i,
            format!(
                "{}가 {}로 {}을 벌었어요 · 잔고 {}",
                name,
                job_name(kind),
                econ::short_money(econ::JOB_PAY),
                econ::short_money(money)
            ),
        );
    }

    /// 상점 구매 — 상인 매출이 쌓이고 로봇의 장비·집이 한 단계 오른다.
    fn finish_shopping(&mut self, i: usize) {
        let Some(purchase) = econ::plan_purchase(&self.pets[i].wallet, econ::RESERVE) else {
            self.pets[i].mode = Mode::Idle;
            self.pets[i].shop_ready = self.clock + 30.0;
            return;
        };
        let price = purchase.price();
        let name = self.pets[i].name;
        {
            let w = &mut self.pets[i].wallet;
            w.money -= price;
            match purchase {
                Purchase::Gear(g) => w.gear = g,
                Purchase::House(h) => w.house = h,
            }
        }
        self.pets[MERCHANT].wallet.money += price;
        self.shop_revenue += price;
        self.shop_visits += 1;

        let p = &mut self.pets[i];
        p.mode = Mode::Idle;
        p.shop_ready = self.clock + 45.0 + self.rng.range(0.0, 90.0);
        set_state(p, 7 * VARIANT_COUNT + 2, 0.62);
        p.hint = format!("{}는 상점에서 '{}'을 샀어요", name, purchase.name());
        self.push_log(
            i,
            MERCHANT,
            format!(
                "{}가 상점에서 '{}'을 샀어요 · {} (상인 매출 {})",
                name,
                purchase.name(),
                econ::short_money(price),
                econ::short_money(self.shop_revenue)
            ),
        );
    }

    /// 경기 한 판의 단계를 진행한다. 계속 볼 경기면 true, 끝났으면 false.
    fn advance_race(&mut self, race: &mut Race, dt: f32) -> bool {
        race.t += dt;
        let a_name = self.pets[race.a].name;
        let b_name = self.pets[race.b].name;
        match race.phase {
            Phase::Call => {
                let (ax, az) = econ::start_point(0);
                let (bx, bz) = econ::start_point(1);
                let ready = {
                    let pa = self.pets[race.a].pos;
                    let pb = self.pets[race.b].pos;
                    let da = ((pa[0] - ax).powi(2) + (pa[2] - az).powi(2)).sqrt();
                    let db = ((pb[0] - bx).powi(2) + (pb[2] - bz).powi(2)).sqrt();
                    da < 0.65 && db < 0.65
                };
                if ready || race.t > 26.0 {
                    race.phase = Phase::Run;
                    race.t = 0.0;
                    race.note = format!("{} vs {} · 출발!", a_name, b_name);
                    for i in [race.a, race.b] {
                        self.pets[i].hint = format!("{}는 전력으로 달려요", self.pets[i].name);
                    }
                    self.push_log(
                        REFEREE,
                        REFEREE,
                        format!(
                            "심판 {}: 출발! {} vs {} (판돈 {})",
                            self.pets[REFEREE].name,
                            a_name,
                            b_name,
                            econ::short_money(race.stake)
                        ),
                    );
                } else if race.note.is_empty() {
                    race.note = format!("{} vs {}", a_name, b_name);
                }
            }
            Phase::Run => {
                for s in 0..2 {
                    race.progress[s] += race.speed[s] * dt;
                }
                let finished = race.progress[0] >= 1.0 || race.progress[1] >= 1.0;
                if finished || race.t > 60.0 {
                    let win = if race.progress[0] >= race.progress[1] { 0u8 } else { 1u8 };
                    race.winner = Some(win);
                    self.settle_race(race);
                    race.phase = Phase::Done;
                    race.t = 0.0;
                } else {
                    race.note = format!(
                        "{} {}% · {} {}%",
                        a_name,
                        (race.progress[0] * 100.0).min(100.0) as i32,
                        b_name,
                        (race.progress[1] * 100.0).min(100.0) as i32
                    );
                }
            }
            Phase::Done => {
                if race.t > 7.0 {
                    self.race_cool = self.clock + 24.0 + self.rng.range(0.0, 30.0);
                    for i in [race.a, race.b] {
                        self.pets[i].mode = Mode::Idle;
                        self.pets[i].target = self.pets[i].pos;
                    }
                    return false;
                }
            }
        }
        true
    }

    /// 심판 정산 — 판돈·응원 배당·수수료를 실제 지갑에 반영한다.
    fn settle_race(&mut self, race: &mut Race) {
        let win = race.winner.unwrap_or(0);
        let s = econ::settle(race.stake, win, &race.bets);
        let win_id = race.racer(win as usize);
        let lose_id = race.racer(1 - win as usize);

        // 판돈: 둘 다 판돈을 내고, 이긴 쪽이 상금(판돈 전부 - 수수료)을 받는다.
        self.pets[win_id].wallet.money += s.prize - s.stake;
        self.pets[lose_id].wallet.money -= s.stake;
        self.pets[REFEREE].wallet.money += s.fee + s.cheer_fee;

        // 응원금: 건 돈을 빼고, 돌려받는 몫을 더한다(파리뮤추얼).
        let mut cheer_total = 0i64;
        for bet in &race.bets {
            if bet.who < ACTOR_COUNT {
                self.pets[bet.who].wallet.money -= bet.amount;
                cheer_total += bet.amount;
            }
        }
        let mut winners = 0;
        for (who, amount) in &s.payouts {
            if *who < ACTOR_COUNT {
                self.pets[*who].wallet.money += *amount;
                winners += 1;
            }
        }
        if cheer_total > 0 {
            self.shop_revenue += 0;
        }

        // 전적
        self.pets[win_id].wallet.races += 1;
        self.pets[win_id].wallet.wins += 1;
        self.pets[lose_id].wallet.races += 1;
        self.races_run += 1;

        let win_name = self.pets[win_id].name;
        let lose_name = self.pets[lose_id].name;
        set_state(&mut self.pets[win_id], 7 * VARIANT_COUNT + 2, 0.7);
        set_state(&mut self.pets[lose_id], 24 * VARIANT_COUNT + 1, 0.5);
        self.pets[win_id].hint = format!("{}는 트랙에서 이겼어요!", win_name);
        self.pets[lose_id].hint = format!("{}는 아쉽게 졌어요", lose_name);

        let cheer_line = if race.bets.is_empty() {
            "관전 응원 없음".to_string()
        } else {
            format!(
                "관전 {}명 응원 · 맞힌 {}명 배당 {}",
                race.bets.len(),
                winners,
                econ::short_money(cheer_total - s.cheer_fee)
            )
        };
        race.note = format!(
            "{} 승! 상금 {} · 수수료 {}",
            win_name,
            econ::short_money(s.prize),
            econ::short_money(s.fee)
        );
        self.push_log(
            REFEREE,
            win_id,
            format!(
                "심판 {} 판정: {} 승! 상금 {} · 심판 수수료 {} · {}",
                self.pets[REFEREE].name,
                win_name,
                econ::short_money(s.prize),
                econ::short_money(s.fee + s.cheer_fee),
                cheer_line
            ),
        );
        let _ = lose_name;
    }

    /// 에너지가 떨어지거나 오래 가만히 있으면 감정이 자연스럽게 흐른다.
    fn drift(&mut self, dt: f32) {
        for i in 0..self.pets.len() {
            let e = dominant(&self.pets[i].mood);
            let roll = self.rng.f32();
            if self.pets[i].energy < 0.2 && e != 13 && e != 12 && roll < dt * 0.05 {
                let id = 13 * VARIANT_COUNT + 1;
                set_state(&mut self.pets[i], id, 0.4);
            } else if self.pets[i].energy > 0.8 && matches!(e, 13 | 12) && roll < dt * 0.04 {
                let id = 11 * VARIANT_COUNT + 1;
                set_state(&mut self.pets[i], id, 0.4);
            }
        }
    }

    /// 지난 시간을 한 번에 보정한다(앱 복귀·백그라운드 틱).
    pub fn catch_up(&mut self, seconds: f32) {
        let seconds = seconds.clamp(0.0, 86_400.0);
        if seconds <= 0.0 {
            return;
        }
        // 하루까지도 한 번에 보정한다. 10초 단위로 쪼개되 최대 3000스텝.
        let steps = ((seconds / 10.0).ceil() as usize).clamp(1, 3000);
        let dt = (seconds / steps as f32).clamp(0.05, 60.0);
        for _ in 0..steps {
            self.tick(dt);
        }
    }
}

fn dominant(mood: &[f32; OUT]) -> usize {
    let mut sums = [0.0f32; EMOTION_COUNT];
    for (i, p) in mood.iter().enumerate() {
        sums[i / VARIANT_COUNT] += *p;
    }
    let mut best = 0;
    for e in 1..EMOTION_COUNT {
        if sums[e] > sums[best] {
            best = e;
        }
    }
    best
}

fn blend(mood: &mut [f32; OUT], add: &[f32; OUT], k: f32) {
    for i in 0..OUT {
        mood[i] = mood[i] * (1.0 - k) + add[i] * k;
    }
    let sum: f32 = mood.iter().sum();
    if sum > 0.0 {
        for m in mood.iter_mut() {
            *m /= sum;
        }
    }
}

fn set_state(p: &mut Pet, id: usize, confidence: f32) {
    p.state_id = id.min(STATE_COUNT - 1) as u16;
    p.confidence = confidence;
    let mut one = [0.0f32; OUT];
    one[p.state_id as usize] = 0.8;
    for v in 0..VARIANT_COUNT {
        one[(p.state_id as usize / VARIANT_COUNT) * VARIANT_COUNT + v] += 0.2 / VARIANT_COUNT as f32;
    }
    blend(&mut p.mood, &one, 0.3);
}

/// 받침 유무로 주격 조사를 고른다.
pub fn subject_particle(name: &str) -> &'static str {
    if has_coda(name) {
        "이"
    } else {
        "가"
    }
}

pub fn object_particle(name: &str) -> &'static str {
    if has_coda(name) {
        "을"
    } else {
        "를"
    }
}

fn has_coda(name: &str) -> bool {
    match name.chars().last() {
        Some(c) => {
            let code = c as u32;
            if (0xAC00..=0xD7A3).contains(&code) {
                (code - 0xAC00) % 28 != 0
            } else {
                false
            }
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ten_pets_have_distinct_identity() {
        let w = World::new();
        // 열 마리 + 심판 + 상인
        assert_eq!(w.pets.len(), ACTOR_COUNT);
        let names: HashSet<&str> = w.pets.iter().map(|p| p.name).collect();
        assert_eq!(names.len(), ACTOR_COUNT);
        let colors: HashSet<[u8; 3]> = w.pets.iter().map(|p| p.color).collect();
        assert_eq!(colors.len(), ACTOR_COUNT);
        let traits: HashSet<&str> = w.pets.iter().map(|p| p.personality).collect();
        assert_eq!(traits.len(), ACTOR_COUNT);
        assert_eq!(w.pets[REFEREE].role, "referee");
        assert_eq!(w.pets[MERCHANT].role, "merchant");
    }

    #[test]
    fn personality_changes_the_reaction_to_the_same_words() {
        let brain = PetBrain::in_memory();
        let mut w = World::new();
        w.hear(&brain, "너무 졸려 죽겠어");
        // 잠꾸러기 나나는 졸림, 활발형 루루는 다른 결로 반응한다.
        let nana = &w.pets[4];
        let lulu = &w.pets[1];
        assert_eq!(nana.state_id as usize / VARIANT_COUNT, 13, "{}", state(nana.state_id as usize).name);
        assert_ne!(lulu.state_id as usize / VARIANT_COUNT, 13, "{}", state(lulu.state_id as usize).name);
    }

    #[test]
    fn each_pet_reacts_with_its_own_face() {
        let brain = PetBrain::in_memory();
        let mut w = World::new();
        w.hear(&brain, "그냥 그래");
        let states: HashSet<u16> = w.pets.iter().map(|p| p.state_id).collect();
        assert!(states.len() >= 3, "all pets chose the same state");
    }

    #[test]
    fn walking_stays_inside_the_floor_and_moves() {
        let mut w = World::new();
        let start: Vec<[f32; 3]> = w.pets.iter().map(|p| p.pos).collect();
        for _ in 0..60 {
            w.tick(0.5);
        }
        for (i, p) in w.pets.iter().enumerate() {
            assert!(on_ground(p.pos), "pet {i} escaped: {:?}", p.pos);
            assert!(p.pos[1] >= 0.0);
        }
        let moved = w.pets.iter().zip(start.iter()).filter(|(p, s)| p.pos[0] != s[0]).count();
        assert!(moved >= 6, "only {moved} pets moved");
    }

    #[test]
    fn close_pets_interact_and_build_affinity() {
        let mut w = World::new();
        w.pets[0].pos = [0.0, 0.0, 0.0];
        w.pets[1].pos = [0.2, 0.0, 0.1];
        // 다정형 모모가 슬픈 펫을 만나면 위로한다.
        for _ in 0..8 {
            w.tick(0.5);
            w.pets[0].pos = [0.0, 0.0, 0.0];
            w.pets[1].pos = [0.2, 0.0, 0.1];
        }
        assert!(!w.log.is_empty(), "no interaction logged");
        assert!(w.pets[0].affinity[1] > 0.25);
        assert!(w.log.iter().any(|l| l.text.contains("토닥") || l.text.contains("옮았") || l.text.contains("인사")));
    }

    #[test]
    fn teaching_one_pet_does_not_touch_the_others() {
        let mut brain = PetBrain::in_memory();
        let mut w = World::new();
        w.teach(&mut brain, "블루베리 파이", Some(3), 97);
        assert_eq!(w.pets[3].learned.len(), 1);
        assert!(w.pets[0].learned.is_empty());
        w.hear(&brain, "블루베리 파이");
        assert_eq!(w.pets[3].state_id, 97);
    }

    #[test]
    fn teaching_everyone_reaches_every_pet() {
        let mut brain = PetBrain::in_memory();
        let mut w = World::new();
        w.teach(&mut brain, "우주선이 착륙했어", None, 70);
        assert!(w.pets.iter().all(|p| p.state_id == 70));
        assert_eq!(brain.counts().1, 1);
    }

    #[test]
    fn world_survives_save_and_reload() {
        let dir = std::env::temp_dir().join(format!("rustpet-world-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        {
            let mut w = World::open(&dir);
            w.pets[2].pos = [0.5, 0.0, -0.5];
            w.pets[2].learned.push(("테스트".to_string(), 70));
            for _ in 0..10 {
                w.tick(0.5);
            }
            w.save().unwrap();
        }
        let w = World::open(&dir);
        assert!(w.tick > 0);
        assert!(w.pets[2].learned.iter().any(|(t, id)| t == "테스트" && *id == 70));
        assert_eq!(w.pets.len(), ACTOR_COUNT);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn particles_follow_korean_final_consonants() {
        assert_eq!(subject_particle("모모"), "가");
        assert_eq!(subject_particle("곰"), "이");
        assert_eq!(object_particle("루루"), "를");
        assert_eq!(object_particle("밥"), "을");
    }

    #[test]
    fn catch_up_covers_a_long_absence() {
        let mut w = World::new();
        w.catch_up(3600.0);
        assert!((w.clock - 3600.0).abs() < 120.0, "clock {}", w.clock);
        w.catch_up(86_400.0);
        assert!(w.clock > 80_000.0, "clock {}", w.clock);
    }

    #[test]
    fn summary_names_a_pet() {
        let w = World::new();
        let s = w.summary();
        assert!(s.contains("마리 생활 중"));
        assert!(s.contains("가장 신난 펫"));
        assert!(w.pets.iter().any(|p| s.contains(p.name)));
    }

    #[test]
    fn meeting_sends_and_answers_a_robot_signal() {
        let mut w = World::new();
        w.pets[0].pos = [0.0, 0.0, 0.0];
        w.pets[1].pos = [0.4, 0.0, 0.0];
        w.pets[0].energy = 0.9;
        w.meet_once(0, 1);
        assert_eq!(w.talks.len(), 1, "one exchange should be running");
        let t = &w.talks[0];
        assert!(
            (t.from == 0 && t.to == 1) || (t.from == 1 && t.to == 0),
            "{} -> {}",
            t.from,
            t.to
        );
        // 보낸 신호와 답신이 둘 다 있다.
        assert!(!t.signal.code.is_empty() && !t.reply.code.is_empty());
        assert_eq!(t.signal.kind, "joy", "{} {}", t.signal.kind, t.kind);
        assert!(t.signal.tone > 0.5, "에너지가 높으면 높은 목소리: {}", t.signal.tone);
        assert!(t.signal.len >= 4);
        assert!(t.until > t.started);
        // 대화 기록에 신호 표기가 남는다.
        let last = w.log.last().expect("log");
        assert!(last.text.contains("신호 '"), "{}", last.text);
        assert!(last.text.contains(t.signal.code), "{}", last.text);
        // 받은 쪽의 얼굴이 해독한 감정으로 바뀐다.
        assert_eq!(
            w.pets[t.to].state_id as usize / VARIANT_COUNT,
            t.decoded
        );
    }

    #[test]
    fn talking_pets_turn_to_face_each_other() {
        let mut w = World::new();
        w.pets[2].pos = [-0.5, 0.0, 0.2];
        w.pets[5].pos = [0.5, 0.0, 0.2];
        w.meet_once(2, 5);
        w.tick(0.2);
        assert!(w.talk_of(2).is_some(), "2번 로봇이 대화 중이어야 한다");
        let facing = |p: &Pet| {
            let a = p.yaw - std::f32::consts::FRAC_PI_2;
            (a.cos(), a.sin())
        };
        let fa = facing(&w.pets[2]);
        let fb = facing(&w.pets[5]);
        let dot = fa.0 * fb.0 + fa.1 * fb.1;
        assert!(dot < -0.9, "서로 마주 봐야 한다: dot {dot}");
        // 둘 다 그 자리에 멈춰 있다.
        assert_eq!(w.pets[2].target, w.pets[2].pos);
        assert_eq!(w.pets[5].target, w.pets[5].pos);
    }

    #[test]
    fn a_signal_exchange_ends_after_a_few_seconds() {
        let mut w = World::new();
        w.pets[3].pos = [3.0, 0.0, -1.5];
        w.pets[4].pos = [3.4, 0.0, -1.5];
        w.meet_once(3, 4);
        let seq = w.talks[0].seq;
        assert_eq!(w.talks.len(), 1);
        // 서로 멀어지면 새 대화 없이 기존 대화만 끝난다.
        w.pets[4].pos = [7.5, 0.0, -1.5];
        w.tick(TALK_SECONDS + 0.5);
        assert!(
            !w.talks
                .iter()
                .any(|t| (t.from == 3 && t.to == 4) || (t.from == 4 && t.to == 3)),
            "멀어진 둘의 대화가 끝나야 한다"
        );
        assert!(w.talks.iter().all(|t| t.seq != seq), "같은 대화가 남아 있다");
    }

    #[test]
    fn ten_homes_sit_in_a_ring_around_the_park() {
        let mut seen: Vec<(i32, i32)> = Vec::new();
        for i in 0..PET_COUNT {
            let ([x, z], yaw) = home_point(i);
            let r = (x * x + z * z).sqrt();
            assert!(
                (r - HOUSE_STAND_RADIUS).abs() < 0.8,
                "{i}번 집 반경 {r}"
            );
            assert!(r > PARK_RADIUS + 2.0, "집이 공원 안에 있다");
            // 마을 가운데를 바라본다.
            let fx = (yaw - std::f32::consts::FRAC_PI_2).cos();
            let fz = (yaw - std::f32::consts::FRAC_PI_2).sin();
            let dot = (fx * -x + fz * -z) / r;
            assert!(dot > 0.999, "{i}번 집이 밖을 본다: {dot}");
            let key = ((x * 10.0) as i32, (z * 10.0) as i32);
            assert!(!seen.contains(&key), "{i}번 집이 겹친다");
            seen.push(key);
        }
        assert_eq!(seen.len(), PET_COUNT);
        assert_eq!(WORLD_RADIUS, 11.3);
    }

    #[test]
    fn tired_robot_walks_home_and_rests_without_being_disturbed() {
        let mut w = World::new();
        w.pets[0].pos = [w.pets[0].home_x, 0.0, w.pets[0].home_z];
        w.pets[0].energy = 0.12;
        w.tick(0.5);
        assert!(w.pets[0].at_home, "에너지가 바닥이면 집으로 돌아가 쉬어야 한다");
        let start = w.pets[0].energy;
        // 옆에 다른 로봇을 붙여도 집에서 쉬는 로봇에게는 말을 걸지 않는다.
        w.pets[1].pos = [w.pets[0].pos[0] + 0.3, 0.0, w.pets[0].pos[2]];
        for _ in 0..6 {
            w.tick(1.0);
        }
        assert!(w.pets[0].at_home);
        assert!(w.pets[0].energy > start + 0.05, "집에서 에너지가 회복돼야 한다");
        assert!(
            w.talks.iter().all(|t| t.from != 0 && t.to != 0),
            "집에서 쉬는 로봇에게 말이 걸렸다"
        );
        assert!(w.pets[0].hint.contains("보금자리"));
    }

    #[test]
    fn rested_robot_comes_back_out_to_the_village() {
        let mut w = World::new();
        w.pets[2].pos = [w.pets[2].home_x, 0.0, w.pets[2].home_z];
        w.pets[2].energy = 0.1;
        w.tick(0.5);
        assert!(w.pets[2].at_home);
        w.pets[2].energy = 0.99;
        for _ in 0..12 {
            w.tick(1.0);
        }
        assert!(!w.pets[2].at_home, "기운이 차면 다시 나와야 한다");
        assert!(!solo_mood(dominant(&w.pets[2].mood)), "나올 때는 평온한 기분");
        assert!(w.log.iter().any(|l| l.text.contains("놀러 나왔")));
    }

    #[test]
    fn ten_minutes_of_village_life_stays_inside_and_alive() {
        let mut w = World::new();
        let mut rested = 0usize;
        let mut moved = vec![0.0f32; PET_COUNT];
        let start: Vec<[f32; 3]> = w.pets.iter().map(|p| p.pos).collect();
        for _ in 0..600 {
            w.tick(1.0);
            if w.pets.iter().any(|p| p.at_home) {
                rested += 1;
            }
            for (i, p) in w.pets.iter().enumerate() {
                assert!(on_ground(p.pos), "{i}번이 마을 밖으로: {:?}", p.pos);
                // 어떤 집의 몸통 안에도 들어가 있지 않다.
                for h in 0..PET_COUNT {
                    let a = home_angle(h);
                    let (sa, ca) = a.sin_cos();
                    let (hx, hz) = (sa * HOUSE_RADIUS, ca * HOUSE_RADIUS);
                    let dx = p.pos[0] - hx;
                    let dz = p.pos[2] - hz;
                    let d = dx * -sa + dz * -ca;
                    let l = dx * ca + dz * -sa;
                    let inside = d.abs() < 1.1 && l.abs() < 1.16;
                    assert!(!inside, "{i}번이 {h}번 집 안에 있다");
                }
                if i < PET_COUNT {
                    moved[i] += ((p.pos[0] - start[i][0]).powi(2)
                        + (p.pos[2] - start[i][2]).powi(2))
                        .sqrt();
                }
            }
        }
        assert!(rested > 20, "집에서 쉬는 장면이 {rested}번뿐");
        assert!(
            moved.iter().filter(|d| **d > 1.0).count() >= 6,
            "로봇들이 거의 움직이지 않았다: {moved:?}"
        );
        assert!(!w.log.is_empty(), "교류 로그가 없다");
    }

    #[test]
    fn robots_do_not_walk_through_the_fountain() {
        let mut w = World::new();
        w.pets[5].pos = [0.0, 0.0, 0.0];
        w.pets[5].energy = 0.9;
        w.tick(0.2);
        let r = (w.pets[5].pos[0] * w.pets[5].pos[0] + w.pets[5].pos[2] * w.pets[5].pos[2]).sqrt();
        assert!(r > 1.4, "분수 안으로 들어갔다: {r}");
    }

    #[test]
    fn signals_from_close_pairs_move_emotions() {
        let mut w = World::new();
        // 두 로봇을 가까이 놓고 오래 생활시킨다.
        for _ in 0..40 {
            w.pets[0].pos = [0.0, 0.0, 0.0];
            w.pets[1].pos = [0.35, 0.0, 0.0];
            w.tick(0.5);
        }
        assert!(w.pets[0].affinity[1] > 0.25, "친밀도가 쌓여야 한다");
        assert!(w.log.iter().filter(|l| l.text.contains("신호 '")).count() >= 2);
    }

    // ---------------------------------------------------------------- v1.3.0 경제

    /// 내기가 확실히 열리도록 두 로봇의 기운·친밀도를 올리고 제안을 반복한다.
    fn forced_race(w: &mut World) -> bool {
        for i in 0..PET_COUNT {
            w.pets[i].energy = 1.0;
            w.pets[i].mode = Mode::Idle;
            w.pets[i].at_home = false;
            for j in 0..PET_COUNT {
                w.pets[i].affinity[j] = 0.9;
            }
        }
        for _ in 0..400 {
            w.race_cool = 0.0;
            if w.try_race_proposal(1, 5) {
                return true;
            }
        }
        false
    }

    #[test]
    fn every_robot_starts_with_ten_million_won() {
        let w = World::new();
        for p in w.pets.iter().take(PET_COUNT) {
            assert_eq!(p.wallet.money, 10_000_000, "{}", p.name);
            assert_eq!(p.role, "villager");
            assert_eq!(p.wallet.house, 1);
            assert_eq!(p.wallet.gear, 0);
            assert_eq!(p.wallet.house_name(), "오두막");
        }
        let ref_bot = &w.pets[REFEREE];
        let shop_bot = &w.pets[MERCHANT];
        assert_eq!(ref_bot.role, "referee");
        assert_eq!(shop_bot.role, "merchant");
        assert!(ref_bot.wallet.money > 0 && shop_bot.wallet.money > 0);
        // 심판은 트랙, 상인은 상점 앞에 산다.
        let (rx, rz) = econ::REF_POST;
        assert!((ref_bot.home_x - rx).abs() < 1e-4 && (ref_bot.home_z - rz).abs() < 1e-4);
        let (sx, sz) = econ::MERCHANT_POST;
        assert!((shop_bot.home_x - sx).abs() < 1e-4 && (shop_bot.home_z - sz).abs() < 1e-4);
        assert!(w.total_worth() >= 100_000_000);
    }

    #[test]
    fn a_challenge_is_accepted_and_the_referee_settles_the_pot() {
        let mut w = World::new();
        assert!(forced_race(&mut w), "내기가 받아들여져야 한다");
        let race = w.race.clone().expect("race");
        let (a, b) = (race.a, race.b);
        let stake = race.stake;
        assert!(stake >= econ::STAKE_MIN);
        let before = [w.pets[a].wallet.money, w.pets[b].wallet.money];
        let ref_before = w.pets[REFEREE].wallet.money;
        let total_before = w.total_money();

        // 트랙으로 걸어가 달리고, 심판이 판정할 때까지
        let mut guard = 0;
        while w.race.as_ref().map(|r| r.phase) != Some(Phase::Done) {
            w.tick(0.5);
            guard += 1;
            assert!(guard < 1200, "경기가 끝나지 않았다");
        }
        let done = w.race.clone().expect("race");
        let win = done.winner.expect("winner") as usize;
        let win_id = done.racer(win);
        let lose_id = done.racer(1 - win);

        // 전적
        assert_eq!(w.pets[win_id].wallet.races, 1);
        assert_eq!(w.pets[win_id].wallet.wins, 1);
        assert_eq!(w.pets[lose_id].wallet.races, 1);
        assert_eq!(w.pets[lose_id].wallet.wins, 0);
        assert_eq!(w.races_run, 1);

        // 돈: 이긴 쪽 +상금, 진 쪽 -판돈, 심판 +수수료
        let prize = econ::settle(done.stake, win as u8, &done.bets).prize;
        assert_eq!(w.pets[win_id].wallet.money, before[win] + prize - stake);
        assert_eq!(w.pets[lose_id].wallet.money, before[1 - win] - stake);
        assert!(w.pets[REFEREE].wallet.money > ref_before, "심판 수수료가 쌓여야 한다");
        // 마을 밖으로 돈이 새지 않는다(반올림 먼지 < 1000원).
        assert!((w.total_money() - total_before).abs() < 1000, "{} -> {}", total_before, w.total_money());
        // 중계 로그에 판정이 남는다.
        assert!(
            w.log.iter().any(|l| l.text.contains("판정") && l.text.contains("승")),
            "판정 로그가 없다: {:?}",
            w.log.iter().map(|l| l.text.clone()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_robot_who_cannot_afford_the_stake_refuses() {
        let mut w = World::new();
        w.pets[1].wallet.money = 150_000; // 판돈보다 적다
        w.pets[1].energy = 1.0;
        w.race_cool = 0.0;
        for _ in 0..200 {
            w.race_cool = 0.0;
            assert!(!w.try_race_proposal(1, 5), "돈이 없으면 받지 않는다");
        }
        assert!(w.race.is_none());
        // 기운이 바닥이어도 받지 않는다.
        w.pets[1].wallet.money = 10_000_000;
        w.pets[5].energy = 0.05;
        for _ in 0..200 {
            w.race_cool = 0.0;
            assert!(!w.try_race_proposal(1, 5));
        }
        assert!(w.race.is_none());
    }

    #[test]
    fn spectators_invest_in_the_likely_winner() {
        let mut w = World::new();
        for p in w.pets.iter_mut() {
            for a in 0..PET_COUNT {
                p.affinity[a] = 0.95;
            }
        }
        // 2번 로봇이 부스터를 끼고 훨씬 빨라 보인다.
        w.pets[2].wallet.gear = 3;
        let speed = [
            econ::race_speed(0.34, 0, 0.9),
            econ::race_speed(0.34, 3, 0.9),
        ];
        let bets = w.decide_cheers(3, 2, speed);
        assert!(!bets.is_empty(), "관전 로봇이 응원을 걸어야 한다");
        assert!(bets.iter().all(|b| b.who != 2 && b.who != 3));
        assert!(bets
            .iter()
            .all(|b| b.amount >= econ::CHEER_MIN && b.amount <= econ::CHEER_MAX));
        let fast = bets.iter().filter(|b| b.on == 1).count();
        assert!(fast * 2 > bets.len(), "빠른 쪽에 더 건다: {bets:?}");
    }

    #[test]
    fn a_broke_robot_works_a_job_and_recovers() {
        let mut w = World::new();
        w.pets[0].wallet.money = 120_000;
        w.pets[0].energy = 0.9;
        // 첫 틱에 다른 로봇과 대화 중일 수 있으니 몇 초 안에 알바를 시작한다.
        let mut started = false;
        for _ in 0..12 {
            w.tick(1.0);
            if matches!(w.pets[0].mode, Mode::ToJob(_) | Mode::Job(_)) {
                started = true;
                break;
            }
        }
        assert!(started, "잔고 12만 원이면 알바를 시작해야 한다: {:?}", w.pets[0].mode);
        for _ in 0..600 {
            w.tick(1.0);
        }
        assert!(w.pets[0].wallet.money >= econ::POOR_LINE, "{}", w.pets[0].wallet.money);
        assert!(w.pets[0].wallet.jobs >= 2);
        assert!(!econ::needs_job(w.pets[0].wallet.money));
        assert!(w.pets[0].wallet.jobs >= 2);
        assert!(on_ground(w.pets[0].pos));
    }

    #[test]
    fn shopping_raises_gear_or_house_and_pays_the_merchant() {
        let mut w = World::new();
        for _ in 0..2400 {
            w.tick(1.0);
            if w.shop_visits >= 2 {
                break;
            }
        }
        assert!(w.shop_visits >= 2, "상점 방문 {}", w.shop_visits);
        assert!(w.shop_revenue > 0);
        assert_eq!(
            w.pets[MERCHANT].wallet.money - econ::MERCHANT_START,
            w.shop_revenue,
            "상인 금고가 곧 매출이다"
        );
        assert!(w
            .pets
            .iter()
            .take(PET_COUNT)
            .any(|p| p.wallet.house > 1 || p.wallet.gear > 0));
        assert!(w
            .log
            .iter()
            .any(|l| l.text.contains("상점에서") && l.text.contains("샀어요")));
    }

    #[test]
    fn economy_state_survives_save_and_reload() {
        let dir = std::env::temp_dir().join(format!("rustpet-econ-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (money, house, gear, wins, shop_revenue);
        {
            let mut w = World::open(&dir);
            w.pets[6].wallet.money = 8_120_000;
            w.pets[6].wallet.house = 3;
            w.pets[6].wallet.gear = 2;
            w.pets[6].wallet.wins = 3;
            w.pets[6].wallet.races = 4;
            w.shop_revenue = 2_100_000;
            w.save().unwrap();
            money = w.pets[6].wallet.money;
            house = w.pets[6].wallet.house;
            gear = w.pets[6].wallet.gear;
            wins = w.pets[6].wallet.wins;
            shop_revenue = w.shop_revenue;
        }
        let back = World::open(&dir);
        assert_eq!(back.pets.len(), ACTOR_COUNT);
        assert_eq!(back.pets[6].wallet.money, money);
        assert_eq!(back.pets[6].wallet.house, house);
        assert_eq!(back.pets[6].wallet.gear, gear);
        assert_eq!(back.pets[6].wallet.wins, wins);
        assert_eq!(back.shop_revenue, shop_revenue);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn thirty_minutes_of_village_economy_keeps_circulating() {
        let mut w = World::new();
        let total_before = w.total_money();
        for _ in 0..1800 {
            w.tick(1.0);
        }
        assert!(w.races_run >= 1, "경기가 열려야 한다");
        assert!(w.shop_visits >= 1, "상점에서 사야 한다");
        assert!(w.shop_revenue > 0);
        // 돈은 마을 안에서만 돈다 — 밖으로 새지 않는다.
        assert!(
            (w.total_money() - total_before).abs() <= econ::JOB_PAY * 4,
            "돈이 새면 안 된다: {} -> {}",
            total_before,
            w.total_money()
        );
        // 아무도 영구 교착에 빠지지 않는다.
        for p in w.pets.iter().take(PET_COUNT) {
            assert!(p.wallet.money > 0, "{}가 파산했다", p.name);
            assert!(on_ground(p.pos), "{}가 대지 밖", p.name);
        }
        // 저택·부스터까지 간 로봇이 하나는 있다.
        assert!(w
            .pets
            .iter()
            .take(PET_COUNT)
            .any(|p| p.wallet.house >= 3 || p.wallet.gear >= 2));
        assert!(w.log.iter().any(|l| l.text.contains("판정")));
        assert!(!w.summary().is_empty());
    }
}
