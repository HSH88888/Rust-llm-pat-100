//! 마을 경제 `v1.3.0` — 지갑(보유 금액·집 단계·장비·전적), 1:1 트랙 내기와
//! 응원 배당 정산, 상점 구매 판단, 소소한 알바.
//!
//! 이 모듈은 **순수 계산만** 한다(좌표 이동·생활 틱은 `world.rs`).
//! 그래야 돈이 새거나 사라지지 않는지를 단위 테스트로 바로 확인할 수 있다.
//!
//! * 10마리 로봇은 각자 `1,000만 원`으로 시작한다. 심판·상인 로봇도 따로 잔고를 갖는다.
//! * 내기 판돈은 두 로봇이 각자 걸고, 이긴 쪽이 판돈 전부에서 심판 수수료를 뺀 상금을 받는다.
//! * 관전 로봇의 응원 투자는 **파리뮤추얼** — 이긴 쪽에 건 사람들이 진 쪽 응원금을 나눠 갖는다.
//! * 로봇은 번 돈으로 상점에서 트랙 장비(운동화→터보칩→부스터)와 집(오두막→2층집→정원집→저택)을
//!   차례로 산다. 잔고가 `50만 원` 아래로 떨어지면 알바로 종잣돈을 다시 번다.

/// 마을 로봇 한 마리의 시작 자본 — 1,000만 원.
pub const START_MONEY: i64 = 10_000_000;
/// 심판 로봇의 시작 잔고(수수료로 불어난다).
pub const REFEREE_START: i64 = 2_500_000;
/// 상인 로봇의 시작 잔고(매출이 쌓인다).
pub const MERCHANT_START: i64 = 4_000_000;
/// 이 아래로 떨어지면 알바를 뛰는 선.
pub const POOR_LINE: i64 = 500_000;
/// 상점에서 사고도 남겨 두는 생활비.
pub const RESERVE: i64 = 400_000;
/// 알바 한 번의 품삯.
pub const JOB_PAY: i64 = 180_000;
/// 판돈 하한·상한 — 잔고의 5%를 걸되 이 범위로 자른다.
pub const STAKE_MIN: i64 = 200_000;
pub const STAKE_MAX: i64 = 1_000_000;
/// 응원 투자 하한·상한 — 잔고의 2.5%.
pub const CHEER_MIN: i64 = 50_000;
pub const CHEER_MAX: i64 = 100_000;
/// 심판 수수료 4% (판돈), 응원 배당 수수료 5% (진 쪽 응원금).
pub const FEE_BPS: i64 = 400;
pub const CHEER_FEE_BPS: i64 = 500;

/// 집 단계 이름 — 1단계 오두막에서 4단계 저택까지.
pub const HOUSE_NAMES: [&str; 4] = ["오두막", "2층집", "정원집", "저택"];
/// 집을 다음 단계로 올리는 값.
pub const HOUSE_COST: [i64; 4] = [0, 1_000_000, 2_500_000, 5_000_000];
/// 트랙 장비 이름 — 없음 → 운동화 → 터보칩 → 부스터.
pub const GEAR_NAMES: [&str; 4] = ["없음", "운동화", "터보칩", "부스터"];
/// 장비 값.
pub const GEAR_COST: [i64; 4] = [0, 500_000, 1_200_000, 2_400_000];
/// 장비가 올려 주는 트랙 속도 보너스.
pub const GEAR_SPEED: [f32; 4] = [0.0, 0.06, 0.13, 0.21];

// ---------------------------------------------------------------- 트랙 좌표

/// 왼쪽 트랙(타원 경기장) 중심 — pet3d.js 와 같은 값.
pub const TRACK_CX: f32 = -16.2;
pub const TRACK_CZ: f32 = 0.0;
/// 트랙 바깥 테두리 반지름(타원의 두 반축).
pub const TRACK_AX: f32 = 4.9;
pub const TRACK_AZ: f32 = 3.4;
/// 실제로 달리는 선(주로)의 반지름.
pub const LANE_X: f32 = 3.72;
pub const LANE_Z: f32 = 2.28;
/// 두 주자가 겹치지 않게 두는 안쪽·바깥쪽 차이.
pub const LANE_OFFSET: f32 = 0.34;
/// 오른쪽 상점 건물 중심.
pub const SHOP_CX: f32 = 15.6;
pub const SHOP_CZ: f32 = 0.0;
/// 심판이 서 있는 자리(결승선 옆)와 대기 자리.
pub const REF_POST: (f32, f32) = (TRACK_CX + 5.9, 1.5);
/// 상인 로봇이 서 있는 자리(상점 앞).
pub const MERCHANT_POST: (f32, f32) = (SHOP_CX - 2.3, 1.15);
/// 손님이 물건을 받는 자리.
pub const SHOP_COUNTER: (f32, f32) = (SHOP_CX - 2.3, -1.15);

/// 트랙 위 진행도(0..1) → 좌표. 0 이 마을 쪽(동쪽) 출발선이고 반시계로 한 바퀴 돈다.
pub fn track_point(progress: f32, lane: f32) -> (f32, f32) {
    let phi = progress * std::f32::consts::TAU;
    let (s, c) = phi.sin_cos();
    let ax = LANE_X + LANE_OFFSET * lane;
    let az = LANE_Z + LANE_OFFSET * lane;
    (TRACK_CX + c * ax, TRACK_CZ + s * az)
}

/// 트랙 위 진행도 → 걷는 방향(yaw 규약: atan2(dx,dz) + 90도).
pub fn track_yaw(progress: f32) -> f32 {
    let phi = progress * std::f32::consts::TAU;
    let (s, c) = phi.sin_cos();
    let dx = -s * LANE_X;
    let dz = c * LANE_Z;
    dz.atan2(dx) + std::f32::consts::FRAC_PI_2
}

/// 두 주자의 출발 자리 — 출발선 양옆으로 살짝 비켜 선다.
pub fn start_point(slot: usize) -> (f32, f32) {
    let lane = if slot == 0 { 1.0 } else { -1.0 };
    let p = track_point(0.0, lane);
    (p.0 + 0.95, p.1 + lane * 0.12)
}

// ---------------------------------------------------------------- 지갑

/// 로봇 한 마리의 살림 — 보유 금액·집 단계·장비·전적.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wallet {
    pub money: i64,
    /// 1 = 오두막 … 4 = 저택
    pub house: u8,
    /// 0 = 없음, 1 = 운동화, 2 = 터보칩, 3 = 부스터
    pub gear: u8,
    pub wins: u16,
    pub races: u16,
    pub jobs: u16,
}

impl Wallet {
    pub fn new(money: i64) -> Self {
        Wallet {
            money,
            house: 1,
            gear: 0,
            wins: 0,
            races: 0,
            jobs: 0,
        }
    }

    pub fn house_name(&self) -> &'static str {
        HOUSE_NAMES[(self.house.clamp(1, 4) - 1) as usize]
    }

    pub fn gear_name(&self) -> &'static str {
        GEAR_NAMES[self.gear.min(3) as usize]
    }

    /// 다음 집 단계의 값(저택이면 None).
    pub fn next_house_cost(&self) -> Option<i64> {
        if self.house >= 4 {
            None
        } else {
            Some(HOUSE_COST[self.house.clamp(1, 3) as usize])
        }
    }

    /// 다음 장비의 값(부스터면 None).
    pub fn next_gear_cost(&self) -> Option<i64> {
        if self.gear >= 3 {
            None
        } else {
            Some(GEAR_COST[self.gear as usize + 1])
        }
    }

    /// 승률(0..1). 아직 경기가 없으면 0.5 로 본다.
    pub fn win_rate(&self) -> f32 {
        if self.races == 0 {
            0.5
        } else {
            self.wins as f32 / self.races as f32
        }
    }

    /// 장비가 올려 주는 트랙 속도 보너스.
    pub fn speed_bonus(&self) -> f32 {
        GEAR_SPEED[self.gear.min(3) as usize]
    }

    /// 지금까지 불린 돈(집·장비)까지 더한 자산 — 순위표에 쓴다.
    pub fn worth(&self) -> i64 {
        let mut v = self.money;
        for t in 1..self.house.clamp(1, 4) as usize {
            v += HOUSE_COST[t];
        }
        for g in 1..=self.gear.min(3) as usize {
            v += GEAR_COST[g];
        }
        v
    }
}

/// 이 로봇이 걸 판돈 — 잔고의 5%, 20만~100만 원.
pub fn stake_for(money: i64) -> i64 {
    (money / 20).clamp(STAKE_MIN, STAKE_MAX)
}

/// 응원 투자 금액 — 잔고의 2.5%, 5만~10만 원.
pub fn cheer_for(money: i64) -> i64 {
    (money / 40).clamp(CHEER_MIN, CHEER_MAX)
}

// ---------------------------------------------------------------- 내기

/// 트랙에서 벌어지는 내기 한 판의 단계.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// 제안을 받아들여 둘이 트랙으로 걸어가는 중
    Call,
    /// 출발선에서 달리는 중
    Run,
    /// 결승 — 심판 판정과 정산이 끝나 결과를 보여 주는 중
    Done,
}

impl Phase {
    pub fn key(self) -> &'static str {
        match self {
            Phase::Call => "call",
            Phase::Run => "run",
            Phase::Done => "done",
        }
    }
}

/// 관전 로봇 한 마리의 응원 투자.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cheer {
    /// 응원한 로봇
    pub who: usize,
    /// 어느 주자에게 걸었나 (0 = a, 1 = b)
    pub on: u8,
    pub amount: i64,
}

/// 1:1 내기 한 판.
#[derive(Clone, Debug)]
pub struct Race {
    pub seq: u64,
    pub a: usize,
    pub b: usize,
    pub phase: Phase,
    /// 지금 단계에서 흐른 시간(초)
    pub t: f32,
    /// 0..1 한 바퀴 진행도
    pub progress: [f32; 2],
    /// 초당 진행도
    pub speed: [f32; 2],
    /// 두 주자가 건 판돈(같은 값)
    pub stake: i64,
    pub bets: Vec<Cheer>,
    pub winner: Option<u8>,
    /// 화면·중계에 띄울 한 줄
    pub note: String,
    /// 제안한 쪽 (0 = a)
    pub proposer: u8,
}

impl Race {
    pub fn new(seq: u64, a: usize, b: usize, stake: i64, proposer: u8) -> Self {
        Race {
            seq,
            a,
            b,
            phase: Phase::Call,
            t: 0.0,
            progress: [0.0, 0.0],
            speed: [0.0; 2],
            stake,
            bets: Vec::new(),
            winner: None,
            note: String::new(),
            proposer,
        }
    }

    /// 슬롯(0/1) → 로봇 id
    pub fn racer(&self, slot: usize) -> usize {
        if slot == 0 {
            self.a
        } else {
            self.b
        }
    }

    pub fn slot_of(&self, id: usize) -> Option<usize> {
        if id == self.a {
            Some(0)
        } else if id == self.b {
            Some(1)
        } else {
            None
        }
    }
}

/// 정산 결과 — 누가 얼마를 받고 심판이 얼마를 가져가는지.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settlement {
    /// 두 주자가 건 판돈 합계
    pub pot: i64,
    /// 심판이 가져가는 판돈 수수료
    pub fee: i64,
    /// 이긴 주자가 받는 상금
    pub prize: i64,
    /// 심판이 가져가는 응원 배당 수수료
    pub cheer_fee: i64,
    /// 응원한 로봇별 돌려받는 금액
    pub payouts: Vec<(usize, i64)>,
    /// 진 주자가 잃는 돈(= 판돈)
    pub stake: i64,
}

/// 심판 정산 — 판돈에서 수수료를 떼고, 응원 배당은 파리뮤추얼로 나눈다.
///
/// * 아무도 이긴 쪽에 걸지 않았으면 응원금은 그대로 돌려준다(수수료 없음).
/// * 진 쪽 응원금이 없으면(모두 같은 편) 응원금도 그대로 돌려준다.
pub fn settle(stake: i64, winner: u8, bets: &[Cheer]) -> Settlement {
    let stake = stake.max(0);
    let pot = stake.saturating_mul(2);
    let fee = pot * FEE_BPS / 10_000;
    let prize = pot - fee;

    let total: i64 = bets.iter().map(|b| b.amount.max(0)).sum();
    let win_stake: i64 = bets
        .iter()
        .filter(|b| b.on == winner)
        .map(|b| b.amount.max(0))
        .sum();
    let lose_stake = total - win_stake;

    let mut out = Settlement {
        pot,
        fee,
        prize,
        cheer_fee: 0,
        payouts: Vec::new(),
        stake,
    };

    if win_stake > 0 && lose_stake > 0 {
        out.cheer_fee = lose_stake * CHEER_FEE_BPS / 10_000;
        let pool = lose_stake - out.cheer_fee;
        for b in bets {
            if b.on == winner && b.amount > 0 {
                // 건 돈은 돌려받고, 진 쪽 응원금을 건 비율대로 나눠 갖는다.
                out.payouts
                    .push((b.who, b.amount + pool * b.amount / win_stake));
            }
        }
    } else {
        // 맞힌 사람이 없거나 모두 같은 편 — 건 돈만 그대로 돌려준다.
        for b in bets {
            if b.amount > 0 {
                out.payouts.push((b.who, b.amount));
            }
        }
    }
    out
}

/// 내기 제안을 받아들일 확률 — 성격·기운·잔고·최근 승률·친밀도를 본다.
///
/// 상대가 훨씬 세 보이거나(승률 차) 판돈이 잔고에 비해 크면 꺼린다.
pub fn accept_score(
    my_win_rate: f32,
    rival_win_rate: f32,
    energy: f32,
    money: i64,
    stake: i64,
    affinity: f32,
    key: &str,
) -> f32 {
    let mut s = 0.26;
    s += race_urge(key) * 0.42;
    s += (energy.clamp(0.0, 1.0) - 0.45) * 0.55;
    s += (money as f32 / START_MONEY as f32).clamp(0.0, 1.0) * 0.14;
    s += affinity.clamp(0.0, 1.0) * 0.22;
    s -= (rival_win_rate - my_win_rate).max(0.0) * 1.5;
    if stake * 5 > money {
        s -= 0.45;
    }
    s.clamp(0.0, 0.97)
}

/// 성격별로 내기를 걸고 싶어 하는 정도 (0..1).
pub fn race_urge(key: &str) -> f32 {
    match key {
        "lively" => 0.95,
        "mischief" => 0.9,
        "curious" => 0.6,
        "strict" => 0.55,
        "hungry" => 0.5,
        "affectionate" => 0.4,
        "caring" => 0.34,
        "easygoing" => 0.32,
        "timid" => 0.22,
        _ => 0.15, // sleepy
    }
}

/// 성격별로 상점에 들르고 싶어 하는 정도.
pub fn shop_urge(key: &str) -> f32 {
    match key {
        "strict" => 1.35,
        "hungry" => 1.3,
        "curious" => 1.2,
        "lively" => 1.15,
        "affectionate" => 1.05,
        "caring" => 0.95,
        "mischief" => 0.9,
        "timid" => 0.85,
        "easygoing" => 0.7,
        _ => 0.6, // sleepy
    }
}

/// 상점에서 무엇을 살지 — 장비와 집을 번갈아 올린다(싼 장비부터).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purchase {
    Gear(u8),
    House(u8),
}

impl Purchase {
    pub fn name(self) -> &'static str {
        match self {
            Purchase::Gear(g) => GEAR_NAMES[g.min(3) as usize],
            Purchase::House(h) => HOUSE_NAMES[(h.clamp(1, 4) - 1) as usize],
        }
    }

    pub fn price(self) -> i64 {
        match self {
            Purchase::Gear(g) => GEAR_COST[g.min(3) as usize],
            Purchase::House(h) => HOUSE_COST[(h.clamp(1, 4) - 1) as usize],
        }
    }
}

/// 지금 살 만한 것이 있으면 고른다. 사고도 `reserve` 는 남긴다.
pub fn plan_purchase(w: &Wallet, reserve: i64) -> Option<Purchase> {
    let gear = w
        .next_gear_cost()
        .filter(|p| w.money - p >= reserve)
        .map(|_| Purchase::Gear(w.gear + 1));
    let house = w
        .next_house_cost()
        .filter(|p| w.money - p >= reserve)
        .map(|_| Purchase::House(w.house + 1));
    match (gear, house) {
        // 단계가 뒤처진 쪽을 먼저 — 오두막이 오래 남지 않게.
        (Some(g), Some(_)) if w.gear <= w.house => Some(g),
        (Some(_), Some(h)) => Some(h),
        (Some(g), None) => Some(g),
        (None, Some(h)) => Some(h),
        (None, None) => None,
    }
}

/// 잔고가 바닥에 가까워 알바가 필요한가.
pub fn needs_job(money: i64) -> bool {
    money < POOR_LINE
}

/// 트랙 속도(초당 진행도) — 성격 속도·기운·장비로 정해진다.
pub fn race_speed(design_speed: f32, gear: u8, energy: f32) -> f32 {
    let base = 0.115 + design_speed.clamp(0.0, 1.0) * 0.075;
    let gear_bonus = GEAR_SPEED[gear.min(3) as usize];
    let energy_bonus = (energy.clamp(0.0, 1.0) - 0.4).max(0.0) * 0.05;
    base + gear_bonus + energy_bonus
}

/// 이 주자가 이길 것 같은 정도(관전 로봇의 응원 판단용).
pub fn form_score(speed: f32, win_rate: f32, noise: f32) -> f32 {
    speed * 3.4 + win_rate * 0.9 + noise
}

/// 만 원 단위 짧은 표기 — "1,024만" / "82만" / "9,800원".
pub fn short_money(money: i64) -> String {
    let m = money.max(0);
    if m >= 10_000 {
        let man = (m as f64 / 10_000.0).round() as i64;
        format!("{}만", grouped(man))
    } else {
        format!("{}원", grouped(m))
    }
}

/// 천 단위 쉼표 — std 만으로(포맷 문자열은 `,` 그룹핑을 지원하지 않는다).
fn grouped(n: i64) -> String {
    let digits = n.abs().to_string();
    let bytes = digits.as_bytes();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*c as char);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_million_stake_and_cheer_are_small_share() {
        assert_eq!(stake_for(START_MONEY), 500_000);
        assert_eq!(stake_for(1_000_000), 200_000); // 하한
        assert_eq!(stake_for(200_000_000), STAKE_MAX);
        assert_eq!(cheer_for(START_MONEY), 100_000); // 상한
        assert_eq!(cheer_for(600_000), CHEER_MIN);
    }

    #[test]
    fn settlement_pays_prize_and_referee_fee_without_losing_money() {
        let s = settle(500_000, 0, &[]);
        assert_eq!(s.pot, 1_000_000);
        assert_eq!(s.fee, 40_000);
        assert_eq!(s.prize, 960_000);
        assert!(s.payouts.is_empty());
        // 이긴 쪽 순이익 = 상금 - 판돈 = 460,000, 심판 수수료 40,000 → 합이 판돈과 같다.
        assert_eq!(s.prize - s.stake + s.fee, s.stake);
    }

    #[test]
    fn cheering_on_the_winner_divides_the_loser_pool() {
        let bets = [
            Cheer { who: 3, on: 0, amount: 100_000 },
            Cheer { who: 4, on: 0, amount: 50_000 },
            Cheer { who: 5, on: 1, amount: 100_000 },
        ];
        let s = settle(500_000, 0, &bets);
        assert_eq!(s.cheer_fee, 5_000); // 진 쪽 응원금 10만의 5%
        // 이긴 편 응원금 150,000 이 95,000 을 건 비율대로 나눠 갖는다:
        // 100k → 100,000 + 63,333 = 163,333 / 50k → 50,000 + 31,666 = 81,666
        let paid = |who: usize| s.payouts.iter().find(|(w, _)| *w == who).map(|(_, v)| *v);
        assert_eq!(paid(3), Some(163_333));
        assert_eq!(paid(4), Some(81_666));
        assert_eq!(paid(5), None, "진 쪽에 건 사람은 잃는다");
    }

    #[test]
    fn cheering_money_stays_inside_the_village() {
        let bets = [
            Cheer { who: 1, on: 0, amount: 100_000 },
            Cheer { who: 2, on: 1, amount: 70_000 },
            Cheer { who: 3, on: 1, amount: 30_000 },
        ];
        let s = settle(300_000, 1, &bets);
        let refunded: i64 = s.payouts.iter().map(|(_, v)| *v).sum();
        let paid_in: i64 = bets.iter().map(|b| b.amount).sum();
        // 돌려준 돈 + 심판이 가져간 수수료 = 들어온 응원금 (반올림 먼지 < 3원)
        assert!((refunded + s.cheer_fee - paid_in).abs() <= 3, "{s:?}");
    }

    #[test]
    fn nobody_on_the_winner_makes_a_full_refund() {
        let bets = [Cheer { who: 2, on: 1, amount: 60_000 }];
        let s = settle(200_000, 0, &bets);
        assert_eq!(s.cheer_fee, 0);
        assert_eq!(s.payouts, vec![(2, 60_000)]);
    }

    #[test]
    fn rival_strength_and_thin_wallet_make_a_robot_refuse() {
        let bold = accept_score(0.5, 0.5, 0.9, START_MONEY, 500_000, 0.6, "lively");
        let scared = accept_score(0.2, 0.95, 0.9, START_MONEY, 500_000, 0.6, "lively");
        let broke = accept_score(0.5, 0.5, 0.9, 600_000, 500_000, 0.6, "lively");
        let sleepy = accept_score(0.5, 0.5, 0.2, START_MONEY, 500_000, 0.0, "sleepy");
        assert!(bold > 0.6, "{bold}");
        assert!(scared < 0.3, "{scared}");
        assert!(broke < 0.65 && broke < bold, "{broke} {bold}");
        assert!(sleepy < 0.35, "{sleepy}");
    }

    #[test]
    fn shop_buys_gear_and_house_in_turn_without_going_broke() {
        let mut w = Wallet::new(20_000_000);
        let mut bought = Vec::new();
        for _ in 0..8 {
            let Some(p) = plan_purchase(&w, RESERVE) else { break };
            assert!(w.money - p.price() >= RESERVE, "생활비를 남겨야 한다");
            (w.money, w.gear, w.house) = match p {
                Purchase::Gear(g) => (w.money - GEAR_COST[g as usize], g, w.house),
                Purchase::House(h) => (w.money - HOUSE_COST[h as usize - 1], w.gear, h),
            };
            bought.push(p.name());
        }
        assert_eq!(bought, vec!["운동화", "터보칩", "2층집", "부스터", "정원집", "저택"]);
        assert_eq!(w.gear, 3);
        assert_eq!(w.house, 4);
        assert!(w.money > 0);
        assert_eq!(plan_purchase(&w, RESERVE), None, "다 사면 더 안 산다");
    }

    #[test]
    fn a_poor_wallet_cannot_buy_anything() {
        let w = Wallet::new(POOR_LINE - 1);
        assert_eq!(plan_purchase(&w, RESERVE), None);
        assert!(needs_job(w.money));
        assert!(!needs_job(START_MONEY));
    }

    #[test]
    fn track_lap_makes_a_full_ellipse() {
        let p0 = track_point(0.0, 1.0);
        let p25 = track_point(0.25, 1.0);
        let p50 = track_point(0.5, 1.0);
        assert!((p0.0 - (TRACK_CX + LANE_X + LANE_OFFSET)).abs() < 1e-4);
        assert!(p25.1 > 0.0 && p25.0 < p0.0);
        assert!(p50.0 < TRACK_CX && p50.1.abs() < 1e-3);
        // 두 주자의 차선은 서로 겹치지 않는다.
        let inner = track_point(0.0, -1.0);
        assert!(inner.0 < p0.0);
        assert_ne!(start_point(0), start_point(1));
    }

    #[test]
    fn gear_makes_a_robot_faster_and_worth_more() {
        let plain = Wallet::new(START_MONEY);
        let mut geared = Wallet::new(START_MONEY);
        geared.gear = 3;
        assert!(race_speed(0.5, 3, 0.8) > race_speed(0.5, 0, 0.8));
        assert!(geared.worth() > plain.worth());
        assert!(geared.speed_bonus() > 0.0);
        assert_eq!(plain.house_name(), "오두막");
        assert_eq!(geared.gear_name(), "부스터");
    }

    #[test]
    fn money_reads_in_korean_units() {
        assert_eq!(short_money(10_000_000), "1,000만");
        assert_eq!(short_money(8_234_000), "823만");
        assert_eq!(short_money(9_800), "9,800원");
    }
}
