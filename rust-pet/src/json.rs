//! 손으로 쓰는 작은 JSON 출력기 — 외부 크레이트 없이 Java 쪽으로 상태를 넘긴다.
//!
//! 값은 모두 신뢰할 수 있는 내부 데이터(상태 표·확률)라서, 문자열만 escape 하면 된다.

use crate::brain::Reaction;
use crate::net::{top_emotions, PARAM_COUNT};
use crate::states::{state, states, State, STATE_COUNT};

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn num(v: f32) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    format!("{:.4}", v)
}

fn color(c: [u8; 3]) -> String {
    format!("[{},{},{}]", c[0], c[1], c[2])
}

pub fn face_json(s: &State) -> String {
    format!(
        "{{\"eye\":\"{}\",\"eyeSize\":{},\"eyeTilt\":{},\"eyeGap\":{},\"mouth\":\"{}\",\"mouthOpen\":{},\"mouthWidth\":{},\"cheek\":\"{}\",\"effect\":\"{}\",\"effectCount\":{}}}",
        s.face.eye,
        num(s.face.eye_size),
        num(s.face.eye_tilt),
        num(s.face.eye_gap),
        s.face.mouth,
        num(s.face.mouth_open),
        num(s.face.mouth_width),
        s.face.cheek,
        s.face.effect,
        s.face.effect_count
    )
}

pub fn motion_json(s: &State) -> String {
    format!(
        "{{\"bounce\":{},\"tremor\":{},\"breathHz\":{},\"ripple\":{},\"tilt\":{},\"spin\":{},\"blinkRate\":{}}}",
        num(s.motion.bounce),
        num(s.motion.tremor),
        num(s.motion.breath_hz),
        num(s.motion.ripple),
        num(s.motion.tilt),
        num(s.motion.spin),
        num(s.motion.blink_rate)
    )
}

pub fn state_json(s: &State) -> String {
    format!(
        "{{\"id\":{},\"name\":\"{}\",\"emotion\":\"{}\",\"variant\":\"{}\",\"emotionKey\":\"{}\",\"variantKey\":\"{}\",\"color\":{},\"accent\":{},\"bg\":{},\"face\":{},\"motion\":{}}}",
        s.id,
        esc(&s.name),
        esc(s.emotion_name),
        esc(s.variant_name),
        s.emotion_key,
        s.variant_key,
        color(s.color),
        color(s.accent),
        color(s.bg),
        face_json(s),
        motion_json(s)
    )
}

pub fn states_json() -> String {
    let table = states();
    let mut out = String::with_capacity(48_000);
    out.push('[');
    for (i, s) in table.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&state_json(s));
    }
    out.push(']');
    out
}

pub fn reaction_json(r: &Reaction) -> String {
    let s = state(r.state);
    let mood = state(r.mood_state);
    let top = top_emotions(&r.probs, 3);
    let mut tops = String::new();
    for (i, (id, p)) in top.iter().enumerate() {
        if i > 0 {
            tops.push(',');
        }
        tops.push_str(&format!(
            "{{\"id\":{},\"name\":\"{}\",\"p\":{}}}",
            id,
            esc(&state(*id).name),
            num(*p)
        ));
    }
    format!(
        "{{\"ok\":true,\"version\":\"{}\",\"state\":{},\"id\":{},\"name\":\"{}\",\"emotion\":\"{}\",\"variant\":\"{}\",\"confidence\":{},\"emotionConfidence\":{},\"color\":{},\"accent\":{},\"bg\":{},\"face\":{},\"motion\":{},\"top\":[{}],\"mood\":{},\"moodName\":\"{}\",\"learnSteps\":{},\"corrections\":{},\"praise\":{},\"learned\":{},\"inferNs\":{},\"paramCount\":{}}}",
        crate::VERSION,
        r.state,
        r.state,
        esc(&s.name),
        esc(s.emotion_name),
        esc(s.variant_name),
        num(r.confidence()),
        num(r.emotion_confidence()),
        color(s.color),
        color(s.accent),
        color(s.bg),
        face_json(s),
        motion_json(s),
        tops,
        r.mood_state,
        esc(&mood.name),
        r.learn_steps,
        r.corrections,
        r.praise,
        r.learned,
        r.infer_ns,
        PARAM_COUNT
    )
}

pub fn state_by_id_json(id: usize) -> String {
    state_json(state(id))
}

pub fn names_json() -> String {
    let mut out = String::with_capacity(3000);
    out.push('[');
    for i in 0..STATE_COUNT {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!("{{\"id\":{},\"name\":\"{}\"}}", i, esc(&state(i).name)));
    }
    out.push(']');
    out
}

pub fn error_json(msg: &str) -> String {
    format!("{{\"ok\":false,\"error\":\"{}\"}}", esc(msg))
}

pub fn stats_json(learn_steps: u32, corrections: u32, praise: u32, mood: usize, learned: bool) -> String {
    format!(
        "{{\"ok\":true,\"learnSteps\":{},\"corrections\":{},\"praise\":{},\"mood\":{},\"moodName\":\"{}\",\"learned\":{},\"states\":{},\"paramCount\":{},\"version\":\"{}\"}}",
        learn_steps,
        corrections,
        praise,
        mood,
        esc(&state(mood).name),
        learned,
        STATE_COUNT,
        PARAM_COUNT,
        crate::VERSION
    )
}

pub fn version_json() -> String {
    format!(
        "{{\"ok\":true,\"name\":\"rust-pet\",\"version\":\"{}\",\"states\":{},\"inputs\":{},\"hidden\":{},\"outputs\":{},\"params\":{}}}",
        crate::VERSION,
        STATE_COUNT,
        crate::brain::INPUT_DIM,
        crate::net::HIDDEN,
        crate::net::OUT,
        PARAM_COUNT
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_quotes_and_controls() {
        assert_eq!(esc("a\"b"), "a\\\"b");
        assert_eq!(esc("a\\b"), "a\\\\b");
        assert_eq!(esc("줄\n바꿈"), "줄\\n바꿈");
        assert_eq!(esc("\u{1}"), "\\u0001");
    }

    #[test]
    fn state_json_has_every_parameter_group() {
        let j = state_json(state(0));
        for key in [
            "\"id\":0",
            "\"name\":\"기쁨·반짝임\"",
            "\"color\":[255,196,64]",
            "\"face\":{",
            "\"eye\":\"happy_arc\"",
            "\"motion\":{",
            "\"breathHz\"",
        ] {
            assert!(j.contains(key), "missing {key} in {j}");
        }
    }

    #[test]
    fn all_100_states_are_in_the_list() {
        let j = states_json();
        assert!(j.starts_with('['));
        assert!(j.ends_with(']'));
        for id in 0..100 {
            assert!(j.contains(&format!("\"id\":{id},")), "id {id}");
        }
        // 대략적인 크기 — 앱이 한 번에 받아도 부담 없음
        assert!(j.len() < 60_000, "{}", j.len());
    }

    #[test]
    fn reaction_json_is_wellformed_enough_for_the_app() {
        let mut b = crate::brain::PetBrain::in_memory();
        let r = b.react("오늘 너무 좋아!");
        let j = reaction_json(&r);
        assert!(j.contains("\"ok\":true"));
        assert!(j.contains("\"face\":{"));
        assert!(j.contains("\"top\":["));
        assert!(j.contains("\"learned\":false"));
        assert!(j.contains("\"paramCount\":36596"));
        // 중괄호 짝이 맞는지
        let mut depth = 0i32;
        let mut in_str = false;
        let mut esc = false;
        for c in j.chars() {
            if in_str {
                if esc {
                    esc = false;
                } else if c == '\\' {
                    esc = true;
                } else if c == '"' {
                    in_str = false;
                }
                continue;
            }
            match c {
                '"' => in_str = true,
                '{' | '[' => depth += 1,
                '}' | ']' => depth -= 1,
                _ => {}
            }
            assert!(depth >= 0, "unbalanced: {j}");
        }
        assert_eq!(depth, 0);
    }

    #[test]
    fn version_json_reports_shape() {
        let j = version_json();
        assert!(j.contains("\"states\":100"));
        assert!(j.contains("\"inputs\":576"));
        assert!(j.contains("\"hidden\":48"));
        assert!(j.contains("\"params\":36596"));
    }
}
