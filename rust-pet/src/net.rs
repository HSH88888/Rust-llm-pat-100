//! 초경량 판단 신경망 — 입력 656 → 은닉 64(tanh) → 출력 120(softmax).
//!
//! 파라미터 64,248개(f32 257KB). 외부 크레이트 없이 직접 포워드/역전파를 구현한다.
//! 한 번 추론에 곱셈-덧셈 약 6만 번이라 release 빌드에서 수십 마이크로초면 끝난다.

pub use crate::encoder::{CUES_AT, CUE_DIM};
use crate::encoder::DIM as IN;
use crate::rng::Rng;
use crate::states::{EMOTION_COUNT, STATE_COUNT, VARIANT_COUNT};

pub const HIDDEN: usize = 64;
pub const OUT: usize = STATE_COUNT;
/// 파라미터 수 = 입력·은닉 + 은닉·출력 + 편향
pub const PARAM_COUNT: usize = IN * HIDDEN + HIDDEN + OUT * HIDDEN + OUT + OUT * CUE_DIM;

#[derive(Clone)]
pub struct Net {
    /// [HIDDEN][IN] 행 우선
    pub w1: Vec<f32>,
    /// [HIDDEN]
    pub b1: Vec<f32>,
    /// [OUT][HIDDEN] 행 우선
    pub w2: Vec<f32>,
    /// [OUT]
    pub b2: Vec<f32>,
    /// 감정 단서 → 출력 직결(wide) 가중치. [OUT][CUE_DIM]
    /// 은닉층을 거치지 않아 "왜"·"싫어" 같은 단서가 즉시 감정으로 이어진다.
    pub u: Vec<f32>,
}

impl Net {
    pub fn zeros() -> Self {
        Net {
            w1: vec![0.0; HIDDEN * IN],
            b1: vec![0.0; HIDDEN],
            w2: vec![0.0; OUT * HIDDEN],
            b2: vec![0.0; OUT],
            u: vec![0.0; OUT * CUE_DIM],
        }
    }

    /// 재현 가능한 난수로 Xavier 초기화. 같은 시드면 항상 같은 신경망.
    pub fn seeded(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let l1 = (6.0 / (IN + HIDDEN) as f32).sqrt();
        let l2 = (6.0 / (HIDDEN + OUT) as f32).sqrt();
        let mut w1 = vec![0.0; HIDDEN * IN];
        for w in &mut w1 {
            *w = rng.range(-l1, l1);
        }
        let mut w2 = vec![0.0; OUT * HIDDEN];
        for w in &mut w2 {
            *w = rng.range(-l2, l2);
        }
        // 단서 → 감정 직결 가중치는 "사전 지식"으로 시작한다.
        // 단서 합/최댓값은 그 감정을 밀고, 부정 단서는 반대로 민다.
        let mut u = vec![0.0f32; OUT * CUE_DIM];
        for i in 0..OUT {
            for c in 0..CUE_DIM {
                let e = c / 4;
                let kind = c % 4;
                u[i * CUE_DIM + c] = if i / VARIANT_COUNT == e {
                    match kind {
                        0 => 4.0,
                        1 => 2.8,
                        2 => -2.2,
                        _ => 1.2,
                    }
                } else if kind == 2 {
                    -0.05
                } else {
                    0.0
                };
            }
        }
        // 출력 편향은 감정별 사전 확률이 골고루 같다고 보고 0 에서 출발한다.
        Net {
            w1,
            b1: vec![0.0; HIDDEN],
            w2,
            b2: vec![0.0; OUT],
            u,
        }
    }

    pub fn param_count(&self) -> usize {
        self.w1.len() + self.b1.len() + self.w2.len() + self.b2.len() + self.u.len()
    }

    pub fn hidden(&self, x: &[f32], h: &mut [f32; HIDDEN]) {
        for (j, hj) in h.iter_mut().enumerate() {
            let row = &self.w1[j * IN..(j + 1) * IN];
            let mut sum = self.b1[j];
            for (a, b) in row.iter().zip(x.iter()) {
                sum += a * b;
            }
            *hj = sum.tanh();
        }
    }

    pub fn logits(&self, x: &[f32], h: &[f32; HIDDEN], out: &mut [f32; OUT]) {
        for (i, oi) in out.iter_mut().enumerate() {
            let row = &self.w2[i * HIDDEN..(i + 1) * HIDDEN];
            let mut sum = self.b2[i];
            for (a, b) in row.iter().zip(h.iter()) {
                sum += a * b;
            }
            let cue = &self.u[i * CUE_DIM..(i + 1) * CUE_DIM];
            for (c, v) in cue.iter().zip(x[CUES_AT..CUES_AT + CUE_DIM].iter()) {
                sum += c * v;
            }
            *oi = sum;
        }
    }

    pub fn probs(&self, x: &[f32]) -> [f32; OUT] {
        let mut h = [0.0f32; HIDDEN];
        self.hidden(x, &mut h);
        let mut out = [0.0f32; OUT];
        self.logits(x, &h, &mut out);
        softmax(&mut out);
        out
    }

    /// 한 샘플에 대한 Cross-Entropy 한 걸음. 손실을 돌려준다.
    pub fn backprop(&mut self, x: &[f32], target: &[f32; OUT], lr_out: f32, lr_hidden: f32) -> f32 {
        let mut h = [0.0f32; HIDDEN];
        self.hidden(x, &mut h);
        let mut logit = [0.0f32; OUT];
        self.logits(x, &h, &mut logit);
        let mut p = logit;
        softmax(&mut p);

        let mut loss = 0.0f32;
        for i in 0..OUT {
            if target[i] > 0.0 {
                loss -= target[i] * p[i].max(1e-9).ln();
            }
        }

        // 출력층 경사
        let mut dz2 = [0.0f32; OUT];
        for i in 0..OUT {
            dz2[i] = p[i] - target[i];
        }

        // 은닉층 경사는 **업데이트 전** 출력 가중치로 계산한다.
        let mut dh = [0.0f32; HIDDEN];
        for i in 0..OUT {
            let g = dz2[i];
            if g == 0.0 {
                continue;
            }
            let row = &self.w2[i * HIDDEN..(i + 1) * HIDDEN];
            for (d, w) in dh.iter_mut().zip(row.iter()) {
                *d += g * w;
            }
        }

        for i in 0..OUT {
            let g = dz2[i];
            {
                let row = &mut self.w2[i * HIDDEN..(i + 1) * HIDDEN];
                for (w, hv) in row.iter_mut().zip(h.iter()) {
                    *w -= lr_out * (g * hv + 1e-5 * *w);
                }
                let cue = &mut self.u[i * CUE_DIM..(i + 1) * CUE_DIM];
                for (q, v) in cue.iter_mut().zip(x[CUES_AT..CUES_AT + CUE_DIM].iter()) {
                    if *v != 0.0 {
                        *q -= lr_out * (g * v + 1e-5 * *q);
                    }
                }
            }
            self.b2[i] -= lr_out * g;
        }

        // 은닉층 경사
        let mut dz1 = [0.0f32; HIDDEN];
        for j in 0..HIDDEN {
            dz1[j] = dh[j] * (1.0 - h[j] * h[j]);
        }
        for j in 0..HIDDEN {
            let row = &mut self.w1[j * IN..(j + 1) * IN];
            let g = dz1[j];
            if g != 0.0 {
                for (w, xv) in row.iter_mut().zip(x.iter()) {
                    if *xv != 0.0 {
                        *w -= lr_hidden * (g * xv + 1e-5 * *w);
                    }
                }
            }
            self.b1[j] -= lr_hidden * g;
        }
        loss
    }
}

pub fn softmax(v: &mut [f32; OUT]) {
    let mut max = f32::NEG_INFINITY;
    for x in v.iter() {
        if *x > max {
            max = *x;
        }
    }
    let mut sum = 0.0f32;
    for x in v.iter_mut() {
        *x = (*x - max).exp();
        sum += *x;
    }
    if sum > 0.0 {
        for x in v.iter_mut() {
            *x /= sum;
        }
    }
}

pub fn argmax(v: &[f32; OUT]) -> usize {
    let mut best = 0;
    for i in 1..OUT {
        if v[i] > v[best] {
            best = i;
        }
    }
    best
}

/// 감정별 확률 합(강도 4개를 모두 더한 값)
pub fn emotion_sums(v: &[f32; OUT]) -> [f32; EMOTION_COUNT] {
    let mut s = [0.0f32; EMOTION_COUNT];
    for (i, p) in v.iter().enumerate() {
        s[i / VARIANT_COUNT] += *p;
    }
    s
}

/// 계층적 해석: 먼저 감정(30개 합)을 고르고, 그 안에서 강도를 고른다.
/// 한 감정의 변주들이 확률을 나눠 가져도 다른 감정의 한 변주가 이기지 않게 한다.
pub fn decode(v: &[f32; OUT]) -> (usize, f32) {
    let sums = emotion_sums(v);
    let mut e = 0;
    for i in 1..EMOTION_COUNT {
        if sums[i] > sums[e] {
            e = i;
        }
    }
    let mut best = e * VARIANT_COUNT;
    for i in e * VARIANT_COUNT + 1..e * VARIANT_COUNT + VARIANT_COUNT {
        if v[i] > v[best] {
            best = i;
        }
    }
    (best, sums[e])
}

/// 감정 단위 상위 k개 — 변주 확률을 합쳐서. 화면의 "다음 후보"는 감정으로 보여 준다.
pub fn top_emotions(v: &[f32; OUT], k: usize) -> Vec<(usize, f32)> {
    let sums = emotion_sums(v);
    let mut pairs: Vec<(usize, f32)> = sums.iter().copied().enumerate().collect();
    pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    pairs.truncate(k);
    // 각 감정 안에서 가장 확률 높은 변주 id 로 바꾼다.
    pairs
        .into_iter()
        .map(|(e, p)| {
            let mut best = e * VARIANT_COUNT;
            for i in e * VARIANT_COUNT + 1..e * VARIANT_COUNT + VARIANT_COUNT {
                if v[i] > v[best] {
                    best = i;
                }
            }
            (best, p)
        })
        .collect()
}

/// 상위 k개 (확률 내림차순)
pub fn top_k(v: &[f32; OUT], k: usize) -> Vec<(usize, f32)> {
    let mut pairs: Vec<(usize, f32)> = v.iter().copied().enumerate().collect();
    pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    pairs.truncate(k);
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parameter_count_is_as_documented() {
        let net = Net::seeded(1);
        assert_eq!(net.param_count(), 656 * 64 + 64 + 120 * 64 + 120 + 120 * 120);
        assert_eq!(net.param_count(), 64_248);
    }

    #[test]
    fn probabilities_sum_to_one() {
        let net = Net::seeded(2);
        let x = crate::encoder::encode("오늘 기분이 좋아");
        let p = net.probs(&x);
        let sum: f32 = p.iter().sum();
        assert!((sum - 1.0).abs() < 1e-4, "{sum}");
        assert!(p.iter().all(|v| *v >= 0.0));
    }

    #[test]
    fn same_seed_same_net() {
        let a = Net::seeded(9);
        let b = Net::seeded(9);
        assert_eq!(a.w1, b.w1);
        assert_eq!(a.w2, b.w2);
    }

    #[test]
    fn softmax_is_stable_for_large_logits() {
        let mut v = [0.0f32; OUT];
        v[0] = 10_000.0;
        v[1] = -10_000.0;
        softmax(&mut v);
        assert!(v[0] > 0.99);
        assert!(v.iter().all(|x| x.is_finite()));
    }

    #[test]
    fn one_step_training_moves_toward_target() {
        let mut net = Net::seeded(3);
        let x = crate::encoder::encode("블루베리 파이");
        let before = net.probs(&x)[77];
        let mut target = [0.0f32; OUT];
        target[77] = 1.0;
        for _ in 0..5 {
            net.backprop(&x, &target, 0.6, 0.12);
        }
        let after = net.probs(&x)[77];
        assert!(after > before, "{before} -> {after}");
        assert_eq!(argmax(&net.probs(&x)), 77);
    }

    #[test]
    fn decode_prefers_the_emotion_whose_variants_add_up() {
        let mut p = [0.0f32; OUT];
        for v in 0..VARIANT_COUNT {
            p[9 * VARIANT_COUNT + v] = 0.15; // 호기심 전체 0.60
        }
        p[24 * VARIANT_COUNT + 2] = 0.35; // 삐짐 한 강도(많이)만 0.35
        p[0] = 0.05;
        assert_eq!(argmax(&p), 24 * VARIANT_COUNT + 2);
        let (state, conf) = decode(&p);
        assert_eq!(state / VARIANT_COUNT, 9);
        assert!((conf - 0.60).abs() < 1e-5);
    }

    #[test]
    fn emotion_sums_cover_every_class() {
        let p = Net::seeded(5).probs(&crate::encoder::encode("안녕"));
        let s = emotion_sums(&p);
        assert!((s.iter().sum::<f32>() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn hidden_layer_is_bounded_by_tanh() {
        let net = Net::seeded(4);
        let x = crate::encoder::encode("ㅋㅋㅋㅋㅋ");
        let mut h = [0.0f32; HIDDEN];
        net.hidden(&x, &mut h);
        assert!(h.iter().all(|v| v.abs() <= 1.0));
    }
}
