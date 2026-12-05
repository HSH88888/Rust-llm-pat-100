//! 펫 뇌의 바이너리 저장 포맷과 원자적 파일 쓰기.
//!
//! `pet_brain.bin` 하나에 가중치·최근 기분·학습 횟수를 담는다. 저장은
//! 임시 파일에 다 쓴 뒤 fsync 하고 rename 하므로, 저장 중 전원이 꺼져도
//! 반쯤 쓰인 파일이 남지 않는다. 읽을 때는 매직·차원·체크섬을 모두 확인한다.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use crate::net::{Net, CUE_DIM, HIDDEN, OUT};
use crate::encoder::DIM as IN;

pub const MAGIC: &[u8; 8] = b"RUSTPET2";
pub const VERSION: u32 = 2;
pub const FILE_NAME: &str = "pet_brain.bin";

pub struct Snapshot {
    pub net: Net,
    pub mood: [f32; OUT],
    pub learn_steps: u32,
    pub corrections: u32,
    pub praise: u32,
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

pub fn encode(snap: &Snapshot) -> Vec<u8> {
    let mut out = Vec::with_capacity(1024 + snap.net.param_count() * 4 + OUT * 4);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(IN as u32).to_le_bytes());
    out.extend_from_slice(&(HIDDEN as u32).to_le_bytes());
    out.extend_from_slice(&(OUT as u32).to_le_bytes());
    for w in snap
        .net
        .w1
        .iter()
        .chain(&snap.net.b1)
        .chain(&snap.net.w2)
        .chain(&snap.net.b2)
        .chain(&snap.net.u)
    {
        out.extend_from_slice(&w.to_le_bytes());
    }
    for m in snap.mood.iter() {
        out.extend_from_slice(&m.to_le_bytes());
    }
    out.extend_from_slice(&snap.learn_steps.to_le_bytes());
    out.extend_from_slice(&snap.corrections.to_le_bytes());
    out.extend_from_slice(&snap.praise.to_le_bytes());
    let sum = fnv1a(&out);
    out.extend_from_slice(&sum.to_le_bytes());
    out
}

pub fn decode(bytes: &[u8]) -> Option<Snapshot> {
    if bytes.len() < 8 + 16 + 12 + 8 {
        return None;
    }
    if &bytes[0..8] != MAGIC {
        return None;
    }
    let mut at = 8;
    let version = u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?);
    at += 4;
    if version != VERSION {
        return None;
    }
    let dims = [
        u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize,
        u32::from_le_bytes(bytes.get(at + 4..at + 8)?.try_into().ok()?) as usize,
        u32::from_le_bytes(bytes.get(at + 8..at + 12)?.try_into().ok()?) as usize,
    ];
    at += 12;
    if dims != [IN, HIDDEN, OUT] {
        return None;
    }

    let n_params = IN * HIDDEN + HIDDEN + OUT * HIDDEN + OUT + OUT * CUE_DIM;
    let body_end = at + n_params * 4 + OUT * 4 + 12;
    if bytes.len() != body_end + 8 {
        return None;
    }
    let want = u64::from_le_bytes(bytes[body_end..body_end + 8].try_into().ok()?);
    if fnv1a(&bytes[..body_end]) != want {
        return None;
    }

    let mut take = |n: usize| -> Vec<f32> {
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            let f = f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
            at += 4;
            v.push(f);
        }
        v
    };
    let w1 = take(IN * HIDDEN);
    let b1 = take(HIDDEN);
    let w2 = take(OUT * HIDDEN);
    let b2 = take(OUT);
    let u = take(OUT * CUE_DIM);
    let mood_v = take(OUT);
    let mut mood = [0.0f32; OUT];
    mood.copy_from_slice(&mood_v);
    let learn_steps = u32::from_le_bytes(bytes[at..at + 4].try_into().ok()?);
    at += 4;
    let corrections = u32::from_le_bytes(bytes[at..at + 4].try_into().ok()?);
    at += 4;
    let praise = u32::from_le_bytes(bytes[at..at + 4].try_into().ok()?);

    if w1
        .iter()
        .chain(&b1)
        .chain(&w2)
        .chain(&b2)
        .chain(&u)
        .any(|v| !v.is_finite())
    {
        return None;
    }

    Some(Snapshot {
        net: Net { w1, b1, w2, b2, u },
        mood,
        learn_steps,
        corrections,
        praise,
    })
}

/// 임시 파일 → fsync → rename. 같은 디렉터리에서만 rename 하므로 원자적이다.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".{}.tmp", FILE_NAME));
    {
        let mut f = File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(e) => {
            // 아주 오래된 파일시스템/윈도우는 덮어쓰기 rename 을 거부한다.
            let _ = fs::remove_file(path);
            match fs::rename(&tmp, path) {
                Ok(()) => Ok(()),
                Err(e2) => {
                    let _ = fs::remove_file(&tmp);
                    Err(if e.kind() == io::ErrorKind::PermissionDenied { e2 } else { e })
                }
            }
        }
    }
}

pub fn load_file(path: &Path) -> Option<Snapshot> {
    let bytes = fs::read(path).ok()?;
    decode(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap() -> Snapshot {
        let mut net = Net::seeded(11);
        net.b2[5] = 0.25;
        let mut mood = [0.0f32; OUT];
        mood[40] = 1.0;
        Snapshot {
            net,
            mood,
            learn_steps: 7,
            corrections: 3,
            praise: 2,
        }
    }

    #[test]
    fn round_trip_keeps_every_weight() {
        let a = snap();
        let bytes = encode(&a);
        let b = decode(&bytes).expect("decode");
        assert_eq!(a.net.w1, b.net.w1);
        assert_eq!(a.net.b1, b.net.b1);
        assert_eq!(a.net.w2, b.net.w2);
        assert_eq!(a.net.b2, b.net.b2);
        assert_eq!(a.mood, b.mood);
        assert_eq!(b.learn_steps, 7);
        assert_eq!(b.corrections, 3);
        assert_eq!(b.praise, 2);
        assert_eq!(bytes.len(), 8 + 16 + 36_596 * 4 + 400 + 12 + 8);
    }

    #[test]
    fn corrupted_bytes_are_rejected() {
        let a = snap();
        let mut bytes = encode(&a);
        let mid = bytes.len() / 2;
        bytes[mid] ^= 0x40;
        assert!(decode(&bytes).is_none(), "checksum should reject");
        bytes[mid] ^= 0x40;
        assert!(decode(&bytes).is_some());
    }

    #[test]
    fn wrong_magic_and_truncation_are_rejected() {
        let a = snap();
        let mut bytes = encode(&a);
        bytes[0] = b'X';
        assert!(decode(&bytes).is_none());
        let bytes = encode(&a);
        assert!(decode(&bytes[..100]).is_none());
        assert!(decode(&[]).is_none());
    }

    #[test]
    fn atomic_write_replaces_existing_file() {
        let dir = std::env::temp_dir().join(format!("rustpet-store-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(FILE_NAME);
        atomic_write(&path, b"first").unwrap();
        atomic_write(&path, b"second").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert!(!dir.join(format!(".{}.tmp", FILE_NAME)).exists());
        fs::remove_dir_all(&dir).ok();
    }
}
