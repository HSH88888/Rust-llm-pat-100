//! 로봇 신호 언어 — 10마리가 서로 주고받는 짧은 기계 신호(비프) 사전.
//!
//! 펫은 사람 말을 하지 않는다. 대신 지금 자기 감정과 에너지를 **4~6음절 기계 신호**로
//! 부호화해 안테나로 쏘고, 받은 쪽은 자기 성향 가중치로 그 신호를 해독해 답신을 돌려준다.
//! 이 파일은 그 사전(신호 종류·표기·톤·리듬·비프 패턴)만 담당하고,
//! 실제 대화 흐름(누가 누구에게, 언제)은 `world.rs` 가 맡는다.

use crate::states::EMOTION_COUNT;

/// 한 음 — 기준 주파수에 대한 배수(ratio)와 길이(초).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    pub ratio: f32,
    pub dur: f32,
}

const fn tone(ratio: f32, dur: f32) -> Tone {
    Tone { ratio, dur }
}

const SILENT: Tone = tone(1.0, 0.0);

/// 신호 한 종류의 고정 사전 항목.
pub struct SignalDef {
    /// 신호 종류 키 — greet | comfort | joy | question | alert | sleepy | agree | bump
    pub kind: &'static str,
    /// 화면에 뜨는 기계 신호 표기 (예: "삐-뽀♪")
    pub code: &'static str,
    /// 머리 위에 살짝 뜨는 기호 (사람 말풍선 대신)
    pub glyph: &'static str,
    /// 리듬 설명 — 짧게-짧게-길게
    pub rhythm: &'static str,
    /// 사용하는 음 수(4~6)
    pub len: usize,
    /// 비프 패턴 (최대 6음)
    pub pattern: [Tone; 6],
}

const fn def(
    kind: &'static str,
    code: &'static str,
    glyph: &'static str,
    rhythm: &'static str,
    len: usize,
    pattern: [Tone; 6],
) -> SignalDef {
    SignalDef {
        kind,
        code,
        glyph,
        rhythm,
        len,
        pattern,
    }
}

/// 로봇 신호 사전 — 8종. 전부 짧은 기계음으로 합성된다(음원 파일 없음).
pub const SIGNALS: [SignalDef; 8] = [
    def(
        "greet",
        "삐-뽀♪",
        "♪",
        "짧게-짧게-길게",
        4,
        [tone(1.00, 0.07), tone(1.35, 0.07), tone(1.12, 0.05), tone(1.12, 0.14), SILENT, SILENT],
    ),
    def(
        "comfort",
        "둥실~",
        "♥",
        "길게-부드럽게",
        4,
        [tone(0.90, 0.16), tone(1.00, 0.10), tone(1.12, 0.12), tone(1.12, 0.20), SILENT, SILENT],
    ),
    def(
        "joy",
        "띠리링~",
        "✨",
        "올라가는 트릴",
        5,
        [tone(1.00, 0.05), tone(1.25, 0.05), tone(1.50, 0.05), tone(1.75, 0.05), tone(2.00, 0.13), SILENT],
    ),
    def(
        "question",
        "윙-?",
        "?",
        "올라가는 미끄럼",
        4,
        [tone(0.85, 0.10), tone(0.95, 0.08), tone(1.10, 0.08), tone(1.45, 0.18), SILENT, SILENT],
    ),
    def(
        "alert",
        "찌릿!",
        "⚡",
        "짧게 끊어서",
        5,
        [tone(1.90, 0.04), tone(1.20, 0.04), tone(2.10, 0.04), tone(1.20, 0.05), tone(1.60, 0.10), SILENT],
    ),
    def(
        "sleepy",
        "음-zz",
        "z",
        "내려가는 느린 파형",
        4,
        [tone(0.80, 0.20), tone(0.72, 0.14), tone(0.62, 0.14), tone(0.55, 0.26), SILENT, SILENT],
    ),
    def(
        "agree",
        "뽀-삐",
        "~",
        "짧게-길게",
        4,
        [tone(1.15, 0.07), tone(1.15, 0.06), tone(0.95, 0.07), tone(0.95, 0.16), SILENT, SILENT],
    ),
    def(
        "bump",
        "깡!",
        "!",
        "부딪힘",
        4,
        [tone(2.20, 0.05), tone(0.80, 0.05), tone(1.60, 0.04), tone(1.10, 0.09), SILENT, SILENT],
    ),
];

/// 감정(0..29) → 신호 종류. 같은 감정은 항상 같은 신호로 부호화된다.
pub fn emotion_signal(emotion: usize) -> &'static str {
    match emotion % EMOTION_COUNT {
        0 | 1 | 4 | 6 | 7 => "joy",
        2 | 3 | 5 | 20 | 21 | 22 | 23 => "comfort",
        8 | 24 | 25 => "bump",
        9 | 15 | 16 | 18 | 19 => "question",
        10 | 11 | 14 => "agree",
        12 | 13 | 29 => "sleepy",
        17 | 26 | 27 | 28 => "alert",
        _ => "greet",
    }
}

/// 신호 종류 → 수신 로봇이 기본적으로 해독하는 감정.
pub fn signal_emotion(kind: &str) -> usize {
    match kind {
        "comfort" => 21,   // 위로
        "joy" => 7,        // 신남
        "question" => 9,   // 호기심
        "alert" => 17,     // 놀람
        "sleepy" => 13,    // 졸림
        "agree" => 11,     // 평온
        "bump" => 24,      // 삐짐
        _ => 8,            // 장난(인사)
    }
}

pub fn lookup(kind: &str) -> &'static SignalDef {
    SIGNALS
        .iter()
        .find(|d| d.kind == kind)
        .unwrap_or(&SIGNALS[0])
}

/// 신호 하나 — 사전 항목 + 지금 목소리 높이(0..1).
#[derive(Clone, Copy, Debug)]
pub struct Signal {
    pub kind: &'static str,
    pub code: &'static str,
    pub glyph: &'static str,
    pub rhythm: &'static str,
    pub tone: f32,
    pub len: usize,
    pub pattern: [Tone; 6],
}

/// 감정 + 에너지 → 신호. 에너지가 높으면 높고 빠른 목소리, 낮으면 낮고 느린 목소리.
pub fn encode(emotion: usize, energy: f32, kind_hint: Option<&str>) -> Signal {
    let kind = kind_hint.unwrap_or_else(|| emotion_signal(emotion));
    let d = lookup(kind);
    let e = energy.clamp(0.0, 1.0);
    let tint = ((emotion % 5) as f32 - 2.0) / 8.0; // -0.25..0.25
    let tone = (0.32 + 0.52 * e + tint).clamp(0.05, 0.98);
    Signal {
        kind: d.kind,
        code: d.code,
        glyph: d.glyph,
        rhythm: d.rhythm,
        tone,
        len: d.len.min(6),
        pattern: d.pattern,
    }
}

/// 수신 로봇의 해독 — 친밀도가 높으면 보낸 뜻 그대로, 낮으면 자기 성향 쪽으로 비튼다.
pub fn decode(sig: &Signal, bias: &[f32; EMOTION_COUNT], affinity: f32, roll: f32, pick: f32) -> usize {
    let intended = signal_emotion(sig.kind);
    let faithful = 0.58 + 0.34 * affinity.clamp(0.0, 1.0);
    if roll < faithful {
        return intended;
    }
    // 자기 성향이 강하게 끌리는 감정으로 알아듣는다.
    let mut best = intended;
    let mut best_score = -1.0f32;
    for e in 0..EMOTION_COUNT {
        let w = bias[e] * (0.55 + 0.9 * ((pick + e as f32 * 0.137) % 1.0));
        if w > best_score {
            best_score = w;
            best = e;
        }
    }
    best
}

/// 답신 신호의 종류 — 해독한 감정에서 나오고, 못 알아들었으면 되묻는다.
pub fn reply_kind(decoded: usize, heard_clearly: bool, roll: f32) -> &'static str {
    if !heard_clearly && roll < 0.55 {
        "question"
    } else {
        emotion_signal(decoded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_emotion_maps_to_a_known_signal() {
        let kinds: HashSet<&str> = SIGNALS.iter().map(|d| d.kind).collect();
        for e in 0..EMOTION_COUNT {
            assert!(kinds.contains(emotion_signal(e)), "emotion {e}");
        }
        // 30감정이 8신호에 모두 흩어져 있다(한 신호에 몰리지 않음).
        let used: HashSet<&str> = (0..EMOTION_COUNT).map(emotion_signal).collect();
        assert!(used.len() >= 6, "used {used:?}");
    }

    #[test]
    fn every_signal_is_a_short_beep_pattern() {
        let mut codes = HashSet::new();
        for d in SIGNALS.iter() {
            assert!((4..=6).contains(&d.len), "{} len {}", d.kind, d.len);
            assert!(codes.insert(d.code), "duplicate code {}", d.code);
            assert!(!d.glyph.is_empty());
            let audible = d.pattern.iter().filter(|t| t.dur > 0.0).count();
            assert_eq!(audible, d.len, "{} pattern length", d.kind);
            for t in d.pattern.iter().filter(|t| t.dur > 0.0) {
                assert!(t.ratio > 0.3 && t.ratio < 3.0, "{} ratio {}", d.kind, t.ratio);
                assert!(t.dur >= 0.03 && t.dur <= 0.4, "{} dur {}", d.kind, t.dur);
            }
        }
    }

    #[test]
    fn tone_follows_energy() {
        let tired = encode(13, 0.05, None);
        let excited = encode(7, 0.95, None);
        assert!(excited.tone > tired.tone + 0.3, "{} vs {}", excited.tone, tired.tone);
        assert_eq!(tired.kind, "sleepy");
        assert_eq!(excited.kind, "joy");
    }

    #[test]
    fn a_stranger_misreads_more_often_than_a_friend() {
        let sig = encode(21, 0.6, Some("comfort"));
        let mut bias = [1.0f32; EMOTION_COUNT];
        bias[27] = 2.8; // 경계형 성향
        let mut stranger = 0;
        let mut friend = 0;
        for i in 0..200 {
            let roll = i as f32 / 200.0;
            if decode(&sig, &bias, 0.05, roll, 0.31) != 21 {
                stranger += 1;
            }
            if decode(&sig, &bias, 0.95, roll, 0.31) != 21 {
                friend += 1;
            }
        }
        assert!(stranger > friend, "stranger {stranger} friend {friend}");
        assert!(friend <= 25, "a close friend should usually hear it as sent: {friend}");
        assert!(stranger >= 40, "stranger {stranger}");
        // 성향이 강한 쪽(경계)으로 알아듣는 경우가 있다.
        let bent = decode(&sig, &bias, 0.0, 0.99, 0.0);
        assert_ne!(bent, 21);
    }

    #[test]
    fn unclear_signals_get_a_question_back() {
        assert_eq!(reply_kind(21, false, 0.1), "question");
        assert_eq!(reply_kind(21, true, 0.1), "comfort");
        assert_eq!(reply_kind(7, false, 0.9), "joy");
    }
}
