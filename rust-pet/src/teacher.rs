//! 교사 규칙 — 시드 학습의 정답을 만든다.
//!
//! 사람이 쓴 감정 규칙으로 100-클래스 목표 분포를 만들고, 신경망이 그 규칙을 따라 하도록
//! 미리 학습한다. 그래서 앱을 처음 켜도 "안녕"에 호기심, "너무 힘들어"에 위로가 나온다.
//! 사용자가 가르치면 신경망은 이 규칙을 넘어 자기만의 해석을 갖게 된다(규칙은 런타임에
//! 쓰이지 않고, 오직 시드 가중치 안에만 남는다).

use crate::encoder::{encode, DIM};
use crate::net::OUT;
use crate::states::STATE_COUNT;

/// 감정끼리 얼마나 가까운지(0~1). 헷갈려도 자연스러운 이웃에만 확률을 나눠 준다.
const NEAR: [[f32; 10]; 10] = [
    // 기쁨 설렘 장난 호기심 평온 졸림 놀람 삐짐 위로 경계
    [0.0, 0.5, 0.3, 0.1, 0.1, 0.0, 0.0, 0.0, 0.1, 0.0], // 기쁨
    [0.5, 0.0, 0.2, 0.1, 0.0, 0.0, 0.1, 0.0, 0.1, 0.0], // 설렘
    [0.3, 0.2, 0.0, 0.2, 0.0, 0.0, 0.1, 0.1, 0.0, 0.0], // 장난
    [0.1, 0.1, 0.2, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.1], // 호기심
    [0.1, 0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.3, 0.0], // 평온
    [0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.1, 0.1, 0.0], // 졸림
    [0.0, 0.1, 0.1, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.2], // 놀람
    [0.0, 0.0, 0.1, 0.0, 0.0, 0.1, 0.0, 0.0, 0.2, 0.4], // 삐짐
    [0.1, 0.1, 0.0, 0.0, 0.3, 0.1, 0.0, 0.2, 0.0, 0.0], // 위로
    [0.0, 0.0, 0.0, 0.1, 0.0, 0.0, 0.2, 0.4, 0.0, 0.0], // 경계
];

/// (감정, 변주) → 100차원 목표 확률 분포
pub fn target(emotion: usize, variant: usize) -> [f32; OUT] {
    let mut t = [0.0f32; OUT];
    let exact = emotion * 10 + variant;
    t[exact] = 0.70;

    // 같은 감정의 다른 변주: 가까운 변주일수록 조금 더
    let mut wsum = 0.0f32;
    let mut w = [0.0f32; 10];
    for v in 0..10 {
        if v == variant {
            continue;
        }
        let d = v.abs_diff(variant) as f32;
        w[v] = 1.0 / (1.0 + d);
        wsum += w[v];
    }
    for v in 0..10 {
        if v != variant && wsum > 0.0 {
            t[emotion * 10 + v] = 0.22 * w[v] / wsum;
        }
    }

    // 가까운 감정의 모든 변주
    let mut rsum = 0.0f32;
    for e in 0..10 {
        if e != emotion {
            rsum += NEAR[emotion][e];
        }
    }
    for e in 0..10 {
        if e == emotion || rsum <= 0.0 {
            continue;
        }
        let share = 0.08 * NEAR[emotion][e] / rsum;
        for v in 0..10 {
            t[e * 10 + v] += share / 10.0;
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

/// 문장에서 교사 규칙이 고르는 (감정, 변주). 사전 채널과 문장부호만 본다.
pub fn guess(text: &str) -> (usize, usize) {
    let v = encode(text);
    let mut best_e = 4usize;
    let mut best = 0.0f32;
    for e in 0..10 {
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
            best_e = 3;
        } else if text.contains("안녕") || text.contains("반가") {
            best_e = 0;
        } else {
            best_e = 4;
        }
    }
    let variant = variant_hint(&v);
    (best_e, variant)
}

/// 문장 단서로 "어떤 행동 변주가 자연스러운지"에 대한 작은 사전 확률.
/// 신경망이 고른 감정 안에서 변주를 고를 때 곱해진다(학습된 취향을 덮지는 않는다).
pub fn variant_prior(v: &[f32; DIM]) -> [f32; 10] {
    let s = 552;
    let mut p = [1.0f32; 10];
    p[0] = 1.15; // 반짝임은 기본값
    if v[s] > 0.0 {
        p[2] += 0.8; // 물음표 → 고개갸웃
    }
    if v[s + 2] > 0.0 {
        p[1] += 0.5; // 느낌표 → 점프
    }
    if v[s + 3] > 0.0 {
        p[5] += 0.7; // !! → 부르르
        p[1] += 0.3;
    }
    if v[s + 8] > 0.0 {
        p[7] += 0.9; // ... → 느린눈
    }
    if v[s + 5] > 0.0 || v[s + 21] > 0.0 {
        p[4] += 0.7; // ㅋㅋ → 파동
    }
    if v[s + 7] > 0.0 {
        p[6] += 0.7; // ㅠㅜ → 웅크림
    }
    if v[s + 12] > 0.0 {
        p[5] += 0.6; // 강조어 → 부르르
        p[1] += 0.25;
    }
    if v[s + 13] > 0.0 {
        p[6] += 0.4; // 완곡어 → 웅크림
    }
    // 애정 표현은 하트 변주
    let heart: f32 = v[512 + 4] + v[512 + 5];
    if heart > 0.3 {
        p[3] += 1.2;
    }
    if v[s + 10] > 0.5 {
        p[8] += 0.3; // 긴 문장 → 둥실
    }
    p
}

/// 세기 단서(느낌표·강조어·반복·길이)로 변주를 고른다.
pub fn variant_hint(v: &[f32; DIM]) -> usize {
    let s = 552;
    let mut score = 0.0f32;
    score += v[s + 12] * 0.30; // 강조어
    score += v[s + 3] * 0.25; // !! 
    score += v[s + 2] * 0.10;
    score += v[s + 16] * 0.12; // 반복 글자
    score += v[s + 21] * 0.15; // ㅋㅋ
    score += v[s + 10] * 0.10; // 길이
    score += v[s + 13] * -0.15; // 완곡어
    score -= v[s + 22] * 0.10; // 아주 짧은 말
    score += 0.12; // 기본
    let idx = (score.clamp(0.0, 0.999) * 10.0) as usize;
    idx.min(9)
}

/// 사전 단서만으로 만든 감정 분포. 신경망이 확신하지 못할 때(처음 보는 표현)
/// 귀가 들은 단어를 근거로 반응이 엉뚱해지지 않도록 받쳐 준다.
pub fn cue_distribution(v: &[f32; DIM]) -> Option<[f32; OUT]> {
    let mut score = [0.0f32; 10];
    let mut any = false;
    for e in 0..10 {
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
    // 감정별 softmax → 변주 10개에 고르게
    let max = score.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0f32;
    for s in score.iter_mut() {
        *s = ((*s - max) / 0.6).exp();
        sum += *s;
    }
    let prior = variant_prior(v);
    let mut out = [0.0f32; OUT];
    for e in 0..10 {
        let p = score[e] / sum;
        let total: f32 = (0..10).map(|k| prior[k]).sum();
        for k in 0..10 {
            out[e * 10 + k] = p * prior[k] / total;
        }
    }
    Some(out)
}

/// 100개 상태 전체의 교사 정답표
pub fn all_targets() -> Vec<(usize, [f32; OUT])> {
    (0..STATE_COUNT).map(|id| (id, target(id / 10, id % 10))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_are_distributions() {
        for id in 0..STATE_COUNT {
            let t = target(id / 10, id % 10);
            let sum: f32 = t.iter().sum();
            assert!((sum - 1.0).abs() < 1e-5, "id {id}: {sum}");
            assert!(t.iter().all(|x| *x >= 0.0));
            assert!(t[id] > 0.6);
        }
    }

    #[test]
    fn nearby_emotions_get_some_mass() {
        let t = target(0, 0);
        assert!(t[0] > 0.6);
        assert!(t[10] < t[0]);
        // 기쁨·반짝임 → 설렘 쪽에도 조금
        let flutter: f32 = (10..20).map(|i| t[i]).sum();
        assert!(flutter > 0.01, "{flutter}");
    }

    #[test]
    fn teacher_guesses_obvious_sentences() {
        assert_eq!(guess("너무 슬프고 힘들어").0, 8);
        assert_eq!(guess("헐 대박 진짜?").0, 6);
        assert_eq!(guess("안녕! 반가워").0, 0);
        assert_eq!(guess("졸려 죽겠어").0, 5);
    }

    #[test]
    fn louder_sentences_get_higher_variants() {
        let quiet = encode("좋아");
        let loud = encode("진짜!!! 너무 좋아!!!");
        assert!(variant_hint(&loud) > variant_hint(&quiet));
    }
}
