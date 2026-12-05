//! 교사 규칙 — 시드 학습의 정답을 만든다.
//!
//! 사람이 쓴 감정 규칙으로 120-클래스 목표 분포를 만들고, 신경망이 그 규칙을 따라 하도록
//! 미리 학습한다. 그래서 앱을 처음 켜도 "안녕"에 기쁨, "너무 힘들어"에 위로가 나온다.
//! 사용자가 가르치면 신경망은 이 규칙을 넘어 자기만의 해석을 갖게 된다(규칙은 런타임에
//! 쓰이지 않고, 오직 시드 가중치 안에만 남는다).

use std::sync::OnceLock;

use crate::encoder::{encode, DIM};
use crate::net::OUT;
use crate::states::{EMOTION_COUNT, STATE_COUNT, VARIANT_COUNT};

/// 감정끼리 얼마나 가까운지. 헷갈려도 자연스러운 이웃에만 확률을 나눠 준다.
/// (a, b, 가까움 0~1) — 방향은 자동으로 양쪽에 적용된다.
const NEAR_PAIRS: &[(usize, usize, f32)] = &[
    (0, 1, 0.45), (0, 4, 0.40), (0, 5, 0.40), (0, 6, 0.50), (0, 7, 0.50), (0, 8, 0.40), (0, 2, 0.30),
    (1, 2, 0.50), (1, 7, 0.45), (1, 16, 0.35), (1, 6, 0.30),
    (2, 3, 0.45), (2, 5, 0.35), (2, 16, 0.30), (2, 21, 0.30),
    (3, 5, 0.45), (3, 21, 0.45), (3, 20, 0.30),
    (4, 5, 0.40), (4, 6, 0.45), (4, 7, 0.35),
    (5, 0, 0.40), (5, 20, 0.30), (5, 3, 0.35),
    (6, 7, 0.50), (6, 0, 0.45), (6, 4, 0.40),
    (7, 8, 0.45), (7, 15, 0.20),
    (8, 9, 0.40), (8, 0, 0.30),
    (9, 19, 0.45), (9, 10, 0.30), (9, 17, 0.25),
    (10, 11, 0.30), (10, 27, 0.20), (10, 12, 0.15),
    (11, 12, 0.55), (11, 20, 0.50), (11, 14, 0.30), (11, 21, 0.25),
    (12, 13, 0.55), (12, 29, 0.40), (12, 11, 0.50),
    (13, 14, 0.40), (13, 12, 0.50), (13, 29, 0.30),
    (14, 19, 0.35), (14, 11, 0.35), (14, 13, 0.35),
    (15, 28, 0.25), (15, 7, 0.20), (15, 23, 0.20),
    (16, 2, 0.30), (16, 1, 0.35), (16, 22, 0.30), (16, 20, 0.20),
    (17, 18, 0.50), (17, 19, 0.45), (17, 27, 0.30),
    (18, 19, 0.50), (18, 22, 0.35), (18, 25, 0.30),
    (19, 9, 0.45), (19, 14, 0.35), (19, 17, 0.40),
    (20, 11, 0.50), (20, 21, 0.30), (20, 3, 0.25),
    (21, 23, 0.45), (21, 22, 0.30), (21, 25, 0.30), (21, 3, 0.40),
    (22, 23, 0.35), (22, 21, 0.30), (22, 24, 0.30),
    (23, 24, 0.45), (23, 29, 0.35), (23, 25, 0.30),
    (24, 28, 0.50), (24, 26, 0.35), (24, 25, 0.35), (24, 23, 0.45),
    (25, 23, 0.30), (25, 21, 0.30), (25, 24, 0.35),
    (26, 24, 0.35), (26, 28, 0.30), (26, 8, 0.20),
    (27, 17, 0.30), (27, 28, 0.20), (27, 10, 0.20),
    (28, 29, 0.35), (28, 23, 0.30), (28, 24, 0.50),
    (29, 12, 0.40), (29, 23, 0.35), (29, 28, 0.35),
];

fn near_table() -> &'static [[f32; EMOTION_COUNT]; EMOTION_COUNT] {
    static NEAR: OnceLock<[[f32; EMOTION_COUNT]; EMOTION_COUNT]> = OnceLock::new();
    NEAR.get_or_init(|| {
        let mut t = [[0.0f32; EMOTION_COUNT]; EMOTION_COUNT];
        for &(a, b, w) in NEAR_PAIRS {
            if a < EMOTION_COUNT && b < EMOTION_COUNT && a != b {
                t[a][b] = t[a][b].max(w);
                t[b][a] = t[b][a].max(w);
            }
        }
        t
    })
}

/// (감정, 강도) → 120차원 목표 확률 분포
pub fn target(emotion: usize, variant: usize) -> [f32; OUT] {
    let mut t = [0.0f32; OUT];
    let exact = emotion * VARIANT_COUNT + variant;
    t[exact] = 0.70;

    // 같은 감정의 다른 강도: 가까운 강도일수록 조금 더
    let mut wsum = 0.0f32;
    let mut w = [0.0f32; VARIANT_COUNT];
    for v in 0..VARIANT_COUNT {
        if v == variant {
            continue;
        }
        let d = v.abs_diff(variant) as f32;
        w[v] = 1.0 / (1.0 + d);
        wsum += w[v];
    }
    for v in 0..VARIANT_COUNT {
        if v != variant && wsum > 0.0 {
            t[emotion * VARIANT_COUNT + v] = 0.22 * w[v] / wsum;
        }
    }

    // 가까운 감정의 모든 강도
    let near = near_table();
    let mut rsum = 0.0f32;
    for e in 0..EMOTION_COUNT {
        if e != emotion {
            rsum += near[emotion][e];
        }
    }
    for e in 0..EMOTION_COUNT {
        if e == emotion || rsum <= 0.0 {
            continue;
        }
        let share = 0.08 * near[emotion][e] / rsum;
        for v in 0..VARIANT_COUNT {
            t[e * VARIANT_COUNT + v] += share / VARIANT_COUNT as f32;
        }
    }

    // 합이 정확히 1이 되게 정리
    let sum: f32 = t.iter().sum();
    if sum > 0.0 {
        for x in t.iter_mut() {
            *x /= sum;
        }
    }
    t
}

/// 문장에서 교사 규칙이 고르는 (감정, 강도). 사전 채널과 문장부호만 본다.
pub fn guess(text: &str) -> (usize, usize) {
    let v = encode(text);
    let mut best_e = 11usize; // 평온
    let mut best = 0.0f32;
    for e in 0..EMOTION_COUNT {
        let base = 512 + e * 4;
        let score = v[base] * 1.0 + v[base + 1] * 0.6 - v[base + 2] * 0.7;
        if score > best {
            best = score;
            best_e = e;
        }
    }
    if best <= 0.0 {
        // 단서가 없으면 물음표는 호기심, 인사는 기쁨, 나머지는 평온
        if text.contains('?') {
            best_e = 9;
        } else if text.contains("안녕") || text.contains("반가") {
            best_e = 0;
        } else {
            best_e = 11;
        }
    }
    let variant = variant_hint(&v);
    (best_e, variant)
}

/// 문장 단서로 "얼마나 센 강도가 자연스러운지"에 대한 작은 사전 확률.
/// 신경망이 고른 감정 안에서 강도를 고를 때 곱해진다(학습된 취향을 덮지는 않는다).
pub fn variant_prior(v: &[f32; DIM]) -> [f32; VARIANT_COUNT] {
    let s = 632;
    let mut p = [1.0f32; VARIANT_COUNT];
    p[1] = 1.25; // 조금이 기본값
    if v[s] > 0.0 {
        p[0] += 0.2; // 물음표 → 살짝(갸웃)
    }
    if v[s + 2] > 0.0 {
        p[2] += 0.8; // 느낌표 → 많이
        p[3] += 0.2;
    }
    if v[s + 3] > 0.0 {
        p[3] += 1.1; // !! → 아주
        p[2] += 0.4;
    }
    if v[s + 8] > 0.0 {
        p[0] += 0.9; // ... → 살짝(가라앉음)
    }
    if v[s + 12] > 0.0 {
        p[3] += 0.8; // 강조어 → 아주
        p[2] += 0.5;
    }
    if v[s + 5] > 0.0 || v[s + 21] > 0.0 {
        p[2] += 0.6; // ㅋㅋ → 많이
        p[3] += 0.3;
    }
    if v[s + 7] > 0.0 {
        p[0] += 0.5; // ㅠㅜ → 살짝
        p[2] += 0.3;
    }
    if v[s + 13] > 0.0 {
        p[0] += 0.4; // 완곡어 → 살짝
    }
    if v[s + 16] > 0.0 {
        p[3] += 0.3; // 반복 글자
    }
    p
}

/// 세기 단서(느낌표·강조어·반복·길이)로 강도를 고른다.
pub fn variant_hint(v: &[f32; DIM]) -> usize {
    let s = 632;
    let mut score = 0.0f32;
    score += v[s + 12] * 0.30; // 강조어
    score += v[s + 3] * 0.30; // !!
    score += v[s + 2] * 0.12;
    score += v[s + 16] * 0.12; // 반복 글자
    score += v[s + 21] * 0.15; // ㅋㅋ
    score += v[s + 10] * 0.10; // 길이
    score += v[s + 13] * -0.15; // 완곡어
    score -= v[s + 22] * 0.10; // 아주 짧은 말
    score += 0.09; // 기본
    let idx = (score.clamp(0.0, 0.999) * VARIANT_COUNT as f32) as usize;
    idx.min(VARIANT_COUNT - 1)
}

/// 사전 단서만으로 만든 감정 분포. 신경망이 확신하지 못할 때(처음 보는 표현)
/// 귀가 들은 단어를 근거로 반응이 엉뚱해지지 않도록 받쳐 준다.
pub fn cue_distribution(v: &[f32; DIM]) -> Option<[f32; OUT]> {
    let mut score = [0.0f32; EMOTION_COUNT];
    let mut any = false;
    for e in 0..EMOTION_COUNT {
        let b = 512 + e * 4;
        let s = v[b] * 0.9 + v[b + 1] * 0.6 - v[b + 2] * 0.8 + v[b + 3] * 0.3;
        score[e] = s;
        if s > 0.05 {
            any = true;
        }
    }
    if !any {
        return None;
    }
    // 감정별 softmax → 강도 4개에 고르게
    let max = score.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0f32;
    for s in score.iter_mut() {
        *s = ((*s - max) / 0.6).exp();
        sum += *s;
    }
    let prior = variant_prior(v);
    let total: f32 = prior.iter().sum();
    let mut out = [0.0f32; OUT];
    for e in 0..EMOTION_COUNT {
        let p = score[e] / sum;
        for k in 0..VARIANT_COUNT {
            out[e * VARIANT_COUNT + k] = p * prior[k] / total;
        }
    }
    Some(out)
}

/// 120개 상태 전체의 교사 정답표
pub fn all_targets() -> Vec<(usize, [f32; OUT])> {
    (0..STATE_COUNT)
        .map(|id| (id, target(id / VARIANT_COUNT, id % VARIANT_COUNT)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_are_distributions() {
        for id in 0..STATE_COUNT {
            let t = target(id / VARIANT_COUNT, id % VARIANT_COUNT);
            let sum: f32 = t.iter().sum();
            assert!((sum - 1.0).abs() < 1e-5, "id {id}: {sum}");
            assert!(t.iter().all(|x| *x >= 0.0));
            assert!(t[id] > 0.6);
        }
    }

    #[test]
    fn nearby_emotions_get_some_mass() {
        let t = target(0, 0); // 기쁨
        assert!(t[0] > 0.6);
        assert!(t[4] < t[0]);
        // 기쁨 → 신남 쪽에도 조금
        let excited: f32 = (7 * VARIANT_COUNT..8 * VARIANT_COUNT).map(|i| t[i]).sum();
        assert!(excited > 0.01, "{excited}");
    }

    #[test]
    fn teacher_guesses_obvious_sentences() {
        assert_eq!(guess("너무 슬프고 힘들어").0, 21); // 위로
        assert_eq!(guess("헐 대박 진짜?").0, 17); // 놀람
        assert_eq!(guess("안녕! 반가워").0, 0); // 기쁨
        assert_eq!(guess("졸려 죽겠어").0, 13); // 졸림
        assert_eq!(guess("배고파 죽겠어").0, 15); // 배고픔
        assert_eq!(guess("고마워 정말").0, 5); // 고마움
        assert_eq!(guess("나 지금 화났어").0, 24); // 삐짐
    }

    #[test]
    fn loud_sentences_get_stronger_variants() {
        let quiet = encode("좋아");
        let loud = encode("진짜!!! 너무 좋아!!!");
        assert!(variant_hint(&loud) > variant_hint(&quiet));
        assert!(variant_hint(&loud) <= VARIANT_COUNT - 1);
    }
}
