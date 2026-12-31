//! Rules of a Tarung duel: rounds, health and who strikes. Nothing is drawn here.
pub const HP: i32 = 100;
/// Correct answers that fill the power bar.
pub const POWER: u8 = 3;
/// Round stars that win the duel.
pub const STARS: u8 = 2;
/// Questions after which the healthier fighter takes the round.
const ASKS: u8 = 15;
/// Seconds each question gives. One clock runs for both players.
pub const LIMIT: f32 = 25.;
/// Seconds left at most once one player has answered, right or wrong.
pub const RUSH: f32 = 5.;
/// Seconds everybody gets to read, or a wild guess in the first second would win duels.
pub const READ: f32 = 12.;
/// Two right answers this close together count as equally fast.
const TIE: f32 = 0.5;
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Act {
    /// `seed` only picks the moves that are drawn. The damage comes from the answers.
    Hit {
        who: usize,
        seed: u32,
        ult: bool,
        dodged: bool,
        dmg: i32,
        ko: bool,
    },
    Clash {
        seed: u32,
    },
    /// Nobody was right. A wrong one trips, a mute one is cross about it.
    Slip {
        seed: u32,
        mute: [bool; 2],
    },
}
impl Act {
    pub fn len(&self) -> f32 {
        match *self {
            Act::Hit { ult, ko, .. } => (if ult { 5.4 } else { 3.4 }) + if ko { 1.6 } else { 0. },
            Act::Clash { .. } => 3.,
            Act::Slip { .. } => 2.8,
        }
    }
}
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Phase {
    Intro,
    Ask,
    Reveal,
    Act(usize),
    /// The winner of a round. The last round goes straight to `Over`.
    Round,
    Over,
}
#[derive(Debug, Default, Copy, Clone)]
pub struct Side {
    pub hp: i32,
    /// Right answers in a row. Damage grows up to the fourth.
    pub combo: u8,
    pub power: u8,
    pub dodge: bool,
    pub stars: u8,
    /// Seconds after the question came when this player was locked.
    pub at: f32,
    /// How the answer was. None while the player still thinks.
    pub right: Option<bool>,
    /// The time ran out without an answer.
    pub mute: bool,
}
pub struct Bout {
    pub side: [Side; 2],
    pub phase: Phase,
    /// Seconds in this phase.
    pub t: f32,
    pub round: u8,
    /// Questions asked in this round, the current one included.
    pub asked: u8,
    pub acts: Vec<Act>,
    /// Seconds left to answer, for both players.
    pub left: f32,
    /// Winner of the round or the duel, during `Round` and `Over`.
    pub champ: Option<usize>,
    /// The clock waits, because the word of a Listening question is not over yet.
    pub wait: bool,
}
impl Bout {
    pub fn new() -> Self {
        let side = Side {
            hp: HP,
            ..Default::default()
        };
        Self {
            side: [side; 2],
            phase: Phase::Intro,
            t: 0.,
            round: 1,
            asked: 0,
            acts: vec![],
            left: LIMIT,
            champ: None,
            wait: false,
        }
    }
    /// Seconds the current phase lasts. A question ends when both are locked.
    pub fn len(&self) -> f32 {
        match self.phase {
            Phase::Intro => 2.,
            Phase::Ask => f32::INFINITY,
            Phase::Reveal if self.side.iter().all(|s| s.right == Some(true)) => 1.,
            Phase::Reveal => 3.,
            Phase::Act(k) => self.acts[k].len(),
            Phase::Round => 3.4,
            Phase::Over => 8.,
        }
    }
    pub fn open(&self, i: usize) -> bool {
        self.phase == Phase::Ask && self.side[i].right.is_none()
    }
    pub fn late(&self, i: usize) -> bool {
        self.open(i) && self.left <= 0.
    }
    pub fn done(&self) -> bool {
        self.phase == Phase::Over && self.t >= self.len()
    }
    /// Lets time pass. True when a question begins, for both players at once.
    pub fn advance(&mut self, dt: f32, held: bool) -> bool {
        self.t += dt;
        if self.phase == Phase::Ask && !self.wait && !held {
            self.left = (self.left - dt).max(0.)
        }
        if self.t < self.len() {
            return false;
        }
        match self.phase {
            Phase::Ask | Phase::Over => return false,
            Phase::Reveal => self.act(0),
            Phase::Act(k) if k + 1 < self.acts.len() => self.act(k + 1),
            Phase::Act(_) if self.settled() => {
                let i = usize::from(self.side[1].hp > self.side[0].hp);
                self.champ = Some(i);
                self.side[i].stars += 1;
                self.go(if self.side[i].stars == STARS {
                    Phase::Over
                } else {
                    Phase::Round
                })
            }
            Phase::Round => {
                self.round += 1;
                self.asked = 0;
                self.champ = None;
                for s in &mut self.side {
                    s.hp = HP
                }
                self.go(Phase::Intro)
            }
            Phase::Intro | Phase::Act(_) => {
                self.asked += 1;
                self.left = LIMIT;
                for s in &mut self.side {
                    s.right = None
                }
                self.go(Phase::Ask);
                return true;
            }
        }
        false
    }
    fn go(&mut self, phase: Phase) {
        self.phase = phase;
        self.t = 0.
    }
    /// Equal health after the last question goes on until it differs.
    fn settled(&self) -> bool {
        let [a, b] = self.side.map(|s| s.hp);
        a.min(b) <= 0 || self.asked >= ASKS && a != b
    }
    /// Health, power and dodges only change once the fight shows it.
    fn act(&mut self, k: usize) {
        self.go(Phase::Act(k));
        if let Act::Hit {
            who,
            ult,
            dodged,
            dmg,
            ..
        } = self.acts[k]
        {
            if ult {
                self.side[who].power = 0
            }
            let foe = &mut self.side[1 - who];
            foe.hp = (foe.hp - dmg).max(0);
            foe.dodge &= !dodged
        }
    }
    /// Player `i` has answered or ran out of time.
    pub fn lock(&mut self, i: usize, right: bool) {
        if !self.open(i) {
            return;
        }
        let s = &mut self.side[i];
        s.mute = self.left <= 0.;
        s.right = Some(right);
        s.at = self.t;
        if right {
            s.combo += 1;
            s.power = (s.power + 1).min(POWER);
            s.dodge |= s.combo % 5 == 0
        } else {
            s.combo = 0
        }
        if self.open(1 - i) {
            // Counted on the clock, so spoken words and frozen time do not eat into it.
            self.left = self.left.min(RUSH.max(READ - (LIMIT - self.left)));
            return;
        }
        self.acts = self.plan();
        self.go(Phase::Reveal)
    }
    /// The fast one strikes first, the slow one answers with three quarters.
    fn plan(&self) -> Vec<Act> {
        let [a, b] = self.side;
        let right = self.side.map(|s| s.right == Some(true));
        let seed = macroquad::rand::rand;
        if right == [false; 2] {
            return vec![Act::Slip {
                seed: seed(),
                mute: self.side.map(|s| s.mute),
            }];
        }
        if right == [true; 2] && (a.at - b.at).abs() <= TIE {
            return vec![Act::Clash { seed: seed() }];
        }
        let first = usize::from(b.at < a.at);
        let mut acts = vec![];
        for who in [first, 1 - first] {
            let foe = self.side[1 - who];
            // A knocked out fighter cannot strike back.
            if !right[who] || matches!(acts.last(), Some(Act::Hit { ko: true, .. })) {
                continue;
            }
            let ult = self.side[who].power == POWER;
            let full = if ult {
                32
            } else {
                8 + 4 * self.side[who].combo.min(4) as i32
            };
            let dmg = match (foe.dodge, acts.is_empty()) {
                (true, _) => 0,
                (_, true) => full,
                _ => full * 3 / 4,
            };
            acts.push(Act::Hit {
                who,
                seed: seed(),
                ult,
                dodged: foe.dodge,
                dmg,
                ko: dmg >= foe.hp,
            })
        }
        acts
    }
}
