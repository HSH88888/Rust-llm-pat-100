//! 3D 공간의 10마리 펫 — 성향·이동·친밀도·감정 전염·생활 틱.
//!
//! * 각 펫은 고유한 이름·색·귀/꼬리 모양과 **성향 편향**(30감정 가중치)을 갖는다.
//! * 같은 말을 들어도 성향에 따라 서로 다른 감정으로 반응한다.
//! * 3D 좌표 (x, y, z) 위를 걷고, 가까워지면 서로 인식해 감정을 옮기거나 토닥인다.
//! * 10×10 친밀도 행렬과 최근 교류 로그를 기억하고 `world_state.bin` 에 원자적으로 저장한다.

use std::path::{Path, PathBuf};

use crate::brain::PetBrain;
use crate::encoder::encode;
use crate::net::{emotion_sums, OUT};
use crate::rng::Rng;
use crate::states::{state, EMOTION_COUNT, STATE_COUNT, VARIANT_COUNT};
use crate::store;
use crate::teacher;

pub const PET_COUNT: usize = 10;
pub const WORLD_FILE: &str = "world_state.bin";
pub const WORLD_MAGIC: &[u8; 8] = b"RUSTWLD1";
pub const WORLD_VERSION: u32 = 1;
/// 펫이 돌아다니는 바닥 반경(월드 단위)
pub const WORLD_RADIUS: f32 = 2.4;
/// 서로 인식하는 거리
pub const MEET_DISTANCE: f32 = 0.95;

/// 성향 설명 + 30감정 가중치(1.0 = 보통, 높을수록 그 감정으로 잘 반응)
struct Design {
    name: &'static str,
    personality: &'static str,
    key: &'static str,
    color: [u8; 3],
    accent: [u8; 3],
    ear: &'static str,
    tail: &'static str,
    speed: f32,
    tweaks: &'static [(usize, f32)],
}

const DESIGNS: [Design; PET_COUNT] = [
    Design {
        name: "모모", personality: "다정형", key: "caring",
        color: [255, 172, 196], accent: [255, 232, 240], ear: "soft", tail: "curl", speed: 0.45,
        tweaks: &[(21, 2.8), (2, 2.2), (3, 2.0), (5, 1.7), (22, 1.4), (24, 0.45), (26, 0.4)],
    },
    Design {
        name: "루루", personality: "활발형", key: "lively",
        color: [255, 168, 88], accent: [255, 226, 170], ear: "perk", tail: "wag", speed: 0.85,
        tweaks: &[(7, 2.8), (0, 2.2), (6, 2.0), (8, 1.7), (13, 0.30), (23, 0.4), (12, 0.35)],
    },
    Design {
        name: "코코", personality: "호기심형", key: "curious",
        color: [122, 196, 250], accent: [206, 236, 255], ear: "twitch", tail: "up", speed: 0.62,
        tweaks: &[(9, 3.0), (19, 2.0), (10, 1.5), (17, 1.3), (13, 0.5), (24, 0.5)],
    },
    Design {
        name: "보리", personality: "소심형", key: "timid",
        color: [222, 194, 154], accent: [248, 232, 210], ear: "droop", tail: "tuck", speed: 0.34,
        tweaks: &[(27, 2.8), (16, 2.2), (17, 1.8), (18, 1.5), (7, 0.4), (6, 0.5)],
    },
    Design {
        name: "나나", personality: "잠꾸러기", key: "sleepy",
        color: [184, 176, 232], accent: [226, 220, 252], ear: "droop", tail: "droop", speed: 0.20,
        tweaks: &[(13, 3.0), (12, 2.4), (11, 1.7), (14, 1.5), (7, 0.25), (8, 0.35)],
    },
    Design {
        name: "토토", personality: "장난형", key: "mischief",
        color: [140, 220, 170], accent: [212, 250, 224], ear: "twitch", tail: "swish", speed: 0.78,
        tweaks: &[(8, 2.8), (7, 1.7), (0, 1.5), (26, 1.2), (28, 0.9), (13, 0.5)],
    },
    Design {
        name: "깜이", personality: "깐깐형", key: "strict",
        color: [152, 166, 196], accent: [216, 224, 240], ear: "flat", tail: "swish", speed: 0.50,
        tweaks: &[(10, 2.6), (28, 2.3), (24, 1.7), (27, 1.4), (8, 0.4), (7, 0.6)],
    },
    Design {
        name: "별이", personality: "애교형", key: "affectionate",
        color: [255, 150, 184], accent: [255, 214, 228], ear: "soft", tail: "curl", speed: 0.55,
        tweaks: &[(2, 2.8), (16, 2.0), (1, 1.9), (5, 1.5), (23, 0.4), (24, 0.5)],
    },
    Design {
        name: "두두", personality: "느긋형", key: "easygoing",
        color: [172, 214, 190], accent: [226, 244, 232], ear: "soft", tail: "curl", speed: 0.24,
        tweaks: &[(11, 2.9), (20, 2.1), (12, 1.7), (14, 1.4), (7, 0.3), (24, 0.5)],
    },
    Design {
        name: "포포", personality: "먹보형", key: "hungry",
        color: [242, 206, 156], accent: [255, 238, 208], ear: "perk", tail: "wag", speed: 0.66,
        tweaks: &[(15, 2.9), (0, 1.6), (7, 1.4), (28, 1.3), (10, 0.6)],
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
    DESIGNS[id.min(PET_COUNT - 1)].name
}

pub fn personality(id: usize) -> &'static str {
    DESIGNS[id.min(PET_COUNT - 1)].personality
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
    pub mood: [f32; OUT],
    pub state_id: u16,
    pub confidence: f32,
    /// 10×10 친밀도(이 펫 → 다른 펫)
    pub affinity: [f32; PET_COUNT],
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
    rng: Rng,
    dir: Option<PathBuf>,
    /// 쌍마다 마지막으로 마주친 틱(저장하지 않음)
    meet: [[u64; PET_COUNT]; PET_COUNT],
    /// 배경에서 흐른 누적 시간(초)
    pub clock: f32,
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

fn new_pet(id: usize, rng: &mut Rng) -> Pet {
    let d = &DESIGNS[id];
    let angle = id as f32 / PET_COUNT as f32 * std::f32::consts::TAU;
    let radius = 1.35 + rng.f32() * 0.75;
    let pos = [angle.cos() * radius, 0.0, angle.sin() * radius];
    let favorite = d
        .tweaks
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|&(e, _)| e)
        .unwrap_or(11);
    let mut affinity = [0.25f32; PET_COUNT];
    affinity[id] = 0.0;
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
        yaw: angle + std::f32::consts::PI,
        target: pos,
        energy: 0.65 + rng.f32() * 0.3,
        mood: seed_mood(favorite),
        state_id: (favorite * VARIANT_COUNT + 1) as u16,
        confidence: 0.5,
        affinity,
        learned: Vec::new(),
        hint: format!("{}는 {}예요", d.name, d.personality),
        bias: bias_for(d.tweaks),
    }
}

impl World {
    pub fn new() -> Self {
        let mut rng = Rng::new(0x5EED_2026);
        let pets = (0..PET_COUNT).map(|i| new_pet(i, &mut rng)).collect();
        World {
            tick: 0,
            pets,
            log: Vec::new(),
            selected: 0,
            rng,
            dir: None,
            meet: [[0; PET_COUNT]; PET_COUNT],
            clock: 0.0,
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
        &self.pets[i.min(PET_COUNT - 1)]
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
        format!(
            "{}마리 생활 중 · 가장 신난 펫: {}",
            self.pets.len(),
            self.pets[h].name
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

    /// dt초 동안의 생활(이동·에너지·상호작용)을 진행한다.
    pub fn tick(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 600.0);
        if dt <= 0.0 {
            return;
        }
        self.clock += dt;
        self.tick += 1;

        for i in 0..self.pets.len() {
            self.walk(i, dt);
        }
        self.separate();
        self.interact();
        self.drift(dt);
    }

    fn walk(&mut self, i: usize, dt: f32) {
        let pos = self.pets[i].pos;
        let target = self.pets[i].target;
        let energy = (self.pets[i].energy - dt * 0.0016).clamp(0.0, 1.0);
        self.pets[i].energy = energy;
        let resting = energy < 0.18;
        let speed = DESIGNS[i].speed * if resting { 0.25 } else { 1.0 };

        let dx = target[0] - pos[0];
        let dz = target[2] - pos[2];
        let dist = (dx * dx + dz * dz).sqrt();
        let mut next_target = target;
        if dist < 0.16 {
            // 새 목표: 가끔은 다른 펫 쪽으로, 가끔은 바닥 어딘가로.
            if self.rng.f32() < 0.35 {
                let other = self.rng.below(PET_COUNT);
                next_target = self.pets[other].pos;
            } else {
                let a = self.rng.range(0.0, std::f32::consts::TAU);
                let r = self.rng.range(0.4, WORLD_RADIUS);
                next_target = [a.cos() * r, 0.0, a.sin() * r];
            }
        }

        let pet = &mut self.pets[i];
        pet.target = next_target;
        if dist >= 0.16 {
            let step = (speed * dt).min(dist);
            pet.vel[0] = dx / dist * speed;
            pet.vel[2] = dz / dist * speed;
            pet.pos[0] += dx / dist * step;
            pet.pos[2] += dz / dist * step;
            pet.yaw = dz.atan2(dx) + std::f32::consts::FRAC_PI_2;
        }
        // 통통 튀는 높이(감정의 바운스에 비례)
        let b = state(pet.state_id as usize).motion.bounce;
        pet.pos[1] = ((self.clock * (1.4 + b * 2.2) + i as f32).sin().abs()) * (0.02 + 0.06 * b);

        // 바닥 밖으로 나가지 않게
        let r = (pet.pos[0] * pet.pos[0] + pet.pos[2] * pet.pos[2]).sqrt();
        if r > WORLD_RADIUS {
            pet.pos[0] *= WORLD_RADIUS / r;
            pet.pos[2] *= WORLD_RADIUS / r;
        }
        if resting {
            pet.energy = (pet.energy + dt * 0.004).min(1.0);
        }
    }

    /// 서로 겹치지 않게 살짝 밀어낸다.
    fn separate(&mut self) {
        for a in 0..self.pets.len() {
            for b in a + 1..self.pets.len() {
                let dx = self.pets[b].pos[0] - self.pets[a].pos[0];
                let dz = self.pets[b].pos[2] - self.pets[a].pos[2];
                let d2 = dx * dx + dz * dz;
                if d2 > 0.0001 && d2 < 0.36 {
                    let d = d2.sqrt();
                    let push = (0.6 - d) * 0.5;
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
                if now.saturating_sub(self.meet[a][b]) < 4 && self.meet[a][b] != 0 {
                    continue;
                }
                let dx = self.pets[b].pos[0] - self.pets[a].pos[0];
                let dz = self.pets[b].pos[2] - self.pets[a].pos[2];
                if dx * dx + dz * dz > MEET_DISTANCE * MEET_DISTANCE {
                    continue;
                }
                if self.rng.f32() > 0.65 {
                    continue;
                }
                self.meet[a][b] = now;
                self.meet[b][a] = now;
                self.meet_once(a, b);
            }
        }
    }

    fn meet_once(&mut self, a: usize, b: usize) {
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

        let text = match kind {
            "comfort" => {
                let e = if self.rng.f32() < 0.6 { 21 } else { 20 };
                let id = e * VARIANT_COUNT + 1;
                set_state(&mut self.pets[to], id, 0.55);
                self.pets[from].affinity[to] = (self.pets[from].affinity[to] + 0.09).min(1.0);
                self.pets[to].affinity[from] = (self.pets[to].affinity[from] + 0.12).min(1.0);
                let t = format!(
                    "{}{} {}{} 토닥여 줬어요",
                    self.pets[from].name,
                    subject_particle(self.pets[from].name),
                    self.pets[to].name,
                    object_particle(self.pets[to].name)
                );
                self.pets[to].hint = format!("{}가 토닥여 줬어요", self.pets[from].name);
                t
            }
            "spread_joy" => {
                let e = if self.rng.f32() < 0.5 { 7 } else { 0 };
                let id = e * VARIANT_COUNT + 1;
                set_state(&mut self.pets[to], id, 0.5);
                self.pets[from].affinity[to] = (self.pets[from].affinity[to] + 0.05).min(1.0);
                self.pets[to].affinity[from] = (self.pets[to].affinity[from] + 0.05).min(1.0);
                let t = format!(
                    "{}의 신남이 {}에게 옮았어요",
                    self.pets[from].name, self.pets[to].name
                );
                self.pets[to].hint = format!("{}의 신남이 옮았어요", self.pets[from].name);
                t
            }
            "friction" => {
                self.pets[from].affinity[to] = (self.pets[from].affinity[to] - 0.06).max(0.0);
                self.pets[to].affinity[from] = (self.pets[to].affinity[from] - 0.06).max(0.0);
                let t = format!(
                    "{}와 {}가 살짝 부딪혔어요",
                    self.pets[from].name, self.pets[to].name
                );
                self.pets[from].hint = format!("{}와 살짝 부딪혔어요", self.pets[to].name);
                t
            }
            _ => {
                self.pets[from].affinity[to] = (self.pets[from].affinity[to] + 0.03).min(1.0);
                self.pets[to].affinity[from] = (self.pets[to].affinity[from] + 0.03).min(1.0);
                let t = format!(
                    "{}와 {}가 코를 마주 대고 인사했어요",
                    self.pets[from].name, self.pets[to].name
                );
                t
            }
        };

        self.log.push(LogEntry {
            tick: self.tick,
            a: from,
            b: to,
            text,
        });
        if self.log.len() > 24 {
            self.log.remove(0);
        }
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
        assert_eq!(w.pets.len(), 10);
        let names: HashSet<&str> = w.pets.iter().map(|p| p.name).collect();
        assert_eq!(names.len(), 10);
        let colors: HashSet<[u8; 3]> = w.pets.iter().map(|p| p.color).collect();
        assert_eq!(colors.len(), 10);
        let traits: HashSet<&str> = w.pets.iter().map(|p| p.personality).collect();
        assert_eq!(traits.len(), 10);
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
            let r = (p.pos[0] * p.pos[0] + p.pos[2] * p.pos[2]).sqrt();
            assert!(r <= WORLD_RADIUS + 0.001, "pet {i} escaped: {r}");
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
        assert_eq!(w.pets.len(), 10);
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
        assert!(s.contains("10마리"));
        assert!(s.contains("가장 신난 펫"));
        assert!(w.pets.iter().any(|p| s.contains(p.name)));
    }
}
