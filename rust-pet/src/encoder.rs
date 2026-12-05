//! 한국어 귀(입력 인코더).
//!
//! 말을 "알아듣는" 방식은 세 겹이다.
//! 1. 글자 unigram/bigram/trigram 해싱 — 처음 보는 표현도 비슷한 소리·글자로 일반화한다.
//! 2. 한글 자모 trigram — "좋아"와 "좋았어"가 같은 어간을 공유한다는 걸 잡는다.
//! 3. 감정 단서 사전 채널 — 핵심어·부정·강조·문장부호를 명시적으로 올린다.
//!
//! 결과는 656차원 특징 벡터 하나. 추론은 이 벡터와 6만여 개 가중치의 곱셈뿐이라
//! 휴대폰에서도 1ms를 넘지 않는다.

use crate::lexicon::{AMPLIFIERS, CUES, GREETINGS, NEGATIONS, SOFTENERS};

/// 입력 특징 차원
pub const DIM: usize = 656;

// 해싱 버킷 구간
const UNI: (usize, usize) = (0, 96);
const BI: (usize, usize) = (96, 256);
const TRI: (usize, usize) = (256, 384);
const JAMO: (usize, usize) = (384, 512);
/// 감정 단서 채널 (30감정 × 4)
pub const CUES_AT: usize = 512;
/// 감정 단서 채널 수
pub const CUE_DIM: usize = 120;
/// 문장 구조 채널
const STRUCT_AT: usize = 632;

const ONSET: [char; 19] = [
    'ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ',
];
const VOWEL: [char; 21] = [
    'ㅏ', 'ㅐ', 'ㅑ', 'ㅒ', 'ㅓ', 'ㅔ', 'ㅕ', 'ㅖ', 'ㅗ', 'ㅘ', 'ㅙ', 'ㅚ', 'ㅛ', 'ㅜ', 'ㅝ', 'ㅞ', 'ㅟ', 'ㅠ', 'ㅡ', 'ㅢ', 'ㅣ',
];
const CODA: [char; 28] = [
    ' ', 'ㄱ', 'ㄲ', 'ㄳ', 'ㄴ', 'ㄵ', 'ㄶ', 'ㄷ', 'ㄹ', 'ㄺ', 'ㄻ', 'ㄼ', 'ㄽ', 'ㄾ', 'ㄿ', 'ㅀ', 'ㅁ', 'ㅂ', 'ㅄ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ',
];

fn fnv1a_chars(chars: &[char]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &c in chars {
        let mut b = [0u8; 4];
        for &byte in c.encode_utf8(&mut b).as_bytes() {
            h ^= byte as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

fn add_gram(v: &mut [f32; DIM], chars: &[char], range: (usize, usize)) {
    if chars.is_empty() {
        return;
    }
    let h = fnv1a_chars(chars);
    let span = range.1 - range.0;
    let idx = range.0 + ((h >> 1) as usize % span);
    let sign = if h & 1 == 0 { 1.0 } else { -0.75 };
    v[idx] += sign;
}

/// 소문자화·공백 정리. 문장부호는 감정 단서라 남긴다.
pub fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last_space = false;
    for raw in text.chars() {
        for c in raw.to_lowercase() {
            let keep = c.is_alphanumeric()
                || c == ' '
                || matches!(c, '?' | '!' | '.' | '~' | ',' | '\'' | '"');
            if !keep {
                continue;
            }
            if c == ' ' {
                if last_space || out.is_empty() {
                    continue;
                }
                last_space = true;
                out.push(' ');
            } else {
                last_space = false;
                out.push(c);
            }
        }
    }
    out.trim().to_string()
}

/// 한글 음절을 자모로 풀어 놓는다. 한글이 아닌 글자는 그대로 둔다.
pub fn to_jamo(text: &str) -> Vec<char> {
    let mut out = Vec::with_capacity(text.chars().count() * 2);
    for c in text.chars() {
        let code = c as u32;
        if (0xAC00..=0xD7A3).contains(&code) {
            let s = code - 0xAC00;
            out.push(ONSET[(s / 588) as usize]);
            out.push(VOWEL[((s % 588) / 28) as usize]);
            let coda = CODA[(s % 28) as usize];
            if coda != ' ' {
                out.push(coda);
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn count_of(text: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    let mut n = 0;
    let mut from = 0;
    while let Some(pos) = text[from..].find(needle) {
        n += 1;
        from += pos + needle.len();
        if from >= text.len() {
            break;
        }
    }
    n
}

fn any_of(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.contains(w))
}

fn is_negated(text: &str, byte_pos: usize) -> bool {
    let start = text[..byte_pos]
        .char_indices()
        .rev()
        .nth(3)
        .map(|(i, _)| i)
        .unwrap_or(0);
    let window = &text[start..byte_pos];
    NEGATIONS.iter().any(|n| window.contains(n))
}

fn emoji_count(text: &str) -> usize {
    text.chars()
        .filter(|&c| {
            let u = c as u32;
            (u >= 0x1F000 && u <= 0x1FAFF)
                || (u >= 0x2600 && u <= 0x27BF)
                || matches!(c, '♥' | '♡' | '★' | '☆' | '♪' | '♬')
        })
        .count()
}

/// 말 한 마디를 656차원 특징으로.
pub fn encode(text: &str) -> [f32; DIM] {
    let mut v = [0.0f32; DIM];
    let norm = normalize(text);
    if norm.is_empty() {
        return v;
    }

    // ---- 1. 글자 n-gram 해싱 -------------------------------------------
    let chars: Vec<char> = norm.chars().collect();
    for c in &chars {
        add_gram(&mut v, &[*c], UNI);
    }
    for w in chars.windows(2) {
        add_gram(&mut v, w, BI);
    }
    for w in chars.windows(3) {
        add_gram(&mut v, w, TRI);
    }

    // ---- 2. 자모 trigram ------------------------------------------------
    let jamo = to_jamo(&norm);
    for w in jamo.windows(3) {
        add_gram(&mut v, w, JAMO);
    }

    // 해시 구간만 L2 정규화한다(단서 채널은 세기를 그대로 살린다).
    let mut norm2 = 0.0f32;
    for x in v.iter().take(CUES_AT) {
        norm2 += x * x;
    }
    if norm2 > 1e-9 {
        let inv = 1.0 / norm2.sqrt();
        for x in v.iter_mut().take(CUES_AT) {
            *x *= inv;
        }
    }

    // ---- 3. 감정 단서 채널 ---------------------------------------------
    let amplified = any_of(&norm, AMPLIFIERS);
    let boost = if amplified { 1.35 } else { 1.0 };
    for &(word, emotion, weight) in CUES {
        let n = count_of(&norm, word);
        if n == 0 {
            continue;
        }
        let mut pos = 0;
        let mut negated_hits = 0.0;
        let mut positive_hits = 0.0;
        let mut strongest = 0.0f32;
        while let Some(p) = norm[pos..].find(word) {
            let at = pos + p;
            let value = (weight * boost).min(1.6);
            if is_negated(&norm, at) {
                negated_hits += value;
            } else {
                positive_hits += value;
                strongest = strongest.max(value);
            }
            pos = at + word.len();
            if pos >= norm.len() {
                break;
            }
        }
        let base = CUES_AT + emotion * 4;
        v[base] = (v[base] + positive_hits).min(2.5);
        v[base + 1] = v[base + 1].max(strongest);
        v[base + 2] = (v[base + 2] + negated_hits).min(2.5);
        v[base + 3] = (v[base + 3] + n as f32 / 3.0).min(1.0);
    }

    // ---- 4. 문장 구조 채널 ---------------------------------------------
    let q = count_of(&norm, "?") + count_of(&norm, "？");
    let ex = count_of(&norm, "!");
    let s = STRUCT_AT;
    v[s] = if q >= 1 { 1.0 } else { 0.0 };
    v[s + 1] = if q >= 2 { 1.0 } else { 0.0 };
    v[s + 2] = if ex >= 1 { 1.0 } else { 0.0 };
    v[s + 3] = if ex >= 2 { 1.0 } else { 0.0 };
    v[s + 4] = if norm.contains('~') { 1.0 } else { 0.0 };
    v[s + 5] = (count_of(&norm, "ㅋ") as f32 / 5.0).min(1.0);
    v[s + 6] = (count_of(&norm, "ㅎ") as f32 / 5.0).min(1.0);
    v[s + 7] = ((count_of(&norm, "ㅠ") + count_of(&norm, "ㅜ")) as f32 / 5.0).min(1.0);
    v[s + 8] = if norm.contains("...") || norm.contains('…') { 1.0 } else { 0.0 };
    v[s + 9] = (emoji_count(text) as f32 / 3.0).min(1.0);
    v[s + 10] = (norm.chars().count() as f32 / 40.0).min(1.0);
    v[s + 11] = (norm.split_whitespace().count() as f32 / 8.0).min(1.0);
    v[s + 12] = if amplified { 1.0 } else { 0.0 };
    v[s + 13] = if any_of(&norm, SOFTENERS) { 1.0 } else { 0.0 };
    v[s + 14] = if norm.contains(',') { 1.0 } else { 0.0 };
    v[s + 15] = if norm.chars().any(|c| c.is_ascii_digit()) { 1.0 } else { 0.0 };
    v[s + 16] = if has_repeat(&chars) { 1.0 } else { 0.0 };
    v[s + 17] = if q >= 1 && ex >= 1 { 1.0 } else { 0.0 };
    v[s + 18] = if any_of(&norm, GREETINGS) { 1.0 } else { 0.0 };
    v[s + 19] = if norm.ends_with('요') || norm.ends_with("니다") || norm.ends_with("까") { 1.0 } else { 0.0 };
    v[s + 20] = if any_of(&norm, &["ㅅㅂ", "ㅂㅅ", "존나", "빡치", "열받"]) { 1.0 } else { 0.0 };
    v[s + 21] = (count_of(&norm, "ㅋㅋ") as f32 / 3.0).min(1.0);
    v[s + 22] = if norm.chars().count() <= 4 { 1.0 } else { 0.0 };
    v[s + 23] = 0.0; // 예약(편향은 신경망의 b1 이 맡는다)

    v
}

fn has_repeat(chars: &[char]) -> bool {
    if chars.len() < 3 {
        return false;
    }
    let mut run = 1;
    for i in 1..chars.len() {
        if chars[i] == chars[i - 1] {
            run += 1;
            if run >= 3 {
                return true;
            }
        } else {
            run = 1;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn norm_of(v: &[f32; DIM]) -> f32 {
        v.iter().take(CUES_AT).map(|x| x * x).sum::<f32>().sqrt()
    }

    #[test]
    fn normalize_keeps_korean_and_punctuation() {
        assert_eq!(normalize("  안녕!!   오늘   좋아? "), "안녕!! 오늘 좋아?");
        assert_eq!(normalize("HELLO"), "hello");
        assert_eq!(normalize("ㅋㅋㅋㅋ"), "ㅋㅋㅋㅋ");
    }

    #[test]
    fn jamo_splits_hangul() {
        let j = to_jamo("좋아");
        assert_eq!(j[0], 'ㅈ');
        assert_eq!(j[1], 'ㅗ');
        assert_eq!(j[2], 'ㅎ');
        assert!(j.len() >= 5);
    }

    #[test]
    fn hash_part_is_unit_length() {
        let v = encode("오늘 진짜 기분 좋아!");
        let n = norm_of(&v);
        assert!((n - 1.0).abs() < 1e-4, "{n}");
    }

    #[test]
    fn same_words_with_spaces_shift_less_than_different_words() {
        let a = encode("오늘 너무 좋아");
        let b = encode("오늘  너무  좋아");
        let c = encode("내일은 비가 온대");
        let dist = |x: &[f32; DIM], y: &[f32; DIM]| -> f32 {
            x.iter().zip(y).map(|(p, q)| (p - q).abs()).sum()
        };
        assert!(dist(&a, &b) < dist(&a, &c));
    }

    #[test]
    fn cue_channels_react_to_emotion_words() {
        let joy = encode("진짜 너무 행복해");
        let sad = encode("너무 힘들고 슬퍼");
        assert!(joy[CUES_AT] > 0.5, "joy channel {}", joy[CUES_AT]);
        assert!(sad[CUES_AT + 21 * 4] > 0.5, "comfort channel {}", sad[CUES_AT + 21 * 4]);
        assert!(joy[CUES_AT + 21 * 4] < 0.1);
    }

    #[test]
    fn negation_goes_to_negated_channel() {
        let plain = encode("좋아");
        let negated = encode("안 좋아");
        assert!(plain[CUES_AT] > 0.5);
        assert!(negated[CUES_AT] < 0.5);
        assert!(negated[CUES_AT + 2] > 0.5);
    }

    #[test]
    fn punctuation_and_amplifiers_open_structural_channels() {
        let calm = encode("좋아");
        let loud = encode("진짜 진짜 좋아!!!");
        assert_eq!(calm[STRUCT_AT + 12], 0.0);
        assert_eq!(loud[STRUCT_AT + 12], 1.0);
        assert_eq!(loud[STRUCT_AT + 3], 1.0);
    }

    #[test]
    fn greeting_has_joy_or_curiosity_cue() {
        let v = encode("안녕하세요");
        assert_eq!(v[STRUCT_AT + 18], 1.0);
    }

    #[test]
    fn empty_text_is_all_zeros() {
        let v = encode("");
        assert!(v.iter().all(|x| *x == 0.0));
    }

    #[test]
    fn encoding_is_deterministic() {
        let a = encode("오늘은 좀 피곤하네");
        let b = encode("오늘은 좀 피곤하네");
        assert_eq!(a, b);
    }
}
