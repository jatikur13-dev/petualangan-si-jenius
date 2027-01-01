//! Rules of a Tarung duel: rounds, health and who strikes. Nothing is drawn here.
pub const HP: i32 = 100;
/// Right answers in a row that fill the power for a super blow.
pub const POWER: u8 = 3;
/// Round stars that win the duel.
pub const STARS: u8 = 2;
/// After this many questions in a round every blow grows by a quarter per question, so it ends.
const CALM: u8 = 10;
/// What both lose when nobody was right.
const SLIP: i32 = 10;
/// Scenes for that moment.
pub const GAGS: u8 = 8;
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
        /// A super blow that wins the whole duel. It gets a scene of its own.
        finale: bool,
    },
    Clash {
        seed: u32,
    },
    /// Nobody was right. They laugh about it in scene `gag`.
    Slip {
        gag: u8,
        seed: u32,
        mute: [bool; 2],
        dmg: i32,
    },
}
impl Act {
    pub fn len(&self) -> f32 {
        match *self {
            Act::Hit { finale: true, .. } => 10.,
            Act::Hit { ult, ko, .. } => (if ult { 5.4 } else { 3.4 }) + if ko { 2.4 } else { 0. },
            Act::Clash { .. } => 3.,
            Act::Slip { .. } => 2.5,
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
    /// Lowest health of the whole duel. A new round does not reset it.
    pub low: i32,
    /// Right answers in a row. Every fifth one earns a dodge.
    pub combo: u8,
    /// Right answers in a row since the last super blow, up to `POWER`.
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
    /// Scene that the last `Slip` showed.
    gag: u8,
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
            low: HP,
            ..Default::default()
        };
        Self {
            side: [side; 2],
            phase: Phase::Intro,
            t: 0.,
            round: 1,
            asked: 0,
            acts: vec![],
            gag: macroquad::rand::gen_range(0, GAGS),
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
            Phase::Act(_) if self.side.iter().any(|s| s.hp == 0) => {
                let i = usize::from(self.side[0].hp == 0);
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
                // Only an earned dodge comes along.
                for s in &mut self.side {
                    (s.hp, s.combo, s.power) = (HP, 0, 0)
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
    /// Health, power and dodges only change once the fight shows it.
    fn act(&mut self, k: usize) {
        self.go(Phase::Act(k));
        let mut loss = [0; 2];
        match self.acts[k] {
            Act::Hit {
                who,
                ult,
                dodged,
                dmg,
                ..
            } => {
                if ult {
                    self.side[who].power = 0
                }
                self.side[1 - who].dodge &= !dodged;
                loss[1 - who] = dmg
            }
            Act::Slip { dmg, .. } => loss = [dmg; 2],
            Act::Clash { .. } => {}
        }
        for (s, n) in self.side.iter_mut().zip(loss) {
            s.hp = (s.hp - n).max(0);
            s.low = s.low.min(s.hp)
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
            (s.combo, s.power) = (0, 0)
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
    fn plan(&mut self) -> Vec<Act> {
        let [a, b] = self.side;
        let right = self.side.map(|s| s.right == Some(true));
        let seed = macroquad::rand::rand;
        let late = self.asked.saturating_sub(CALM) as i32;
        let grow = |n: i32| n * (4 + late) / 4;
        let first = if a.at == b.at {
            macroquad::rand::gen_range(0, 2)
        } else {
            usize::from(b.at < a.at)
        };
        if right == [false; 2] {
            let dmg = grow(SLIP);
            if a.hp.min(b.hp) > dmg {
                // Any scene but the last one.
                self.gag = (self.gag + macroquad::rand::gen_range(1, GAGS)) % GAGS;
                return vec![Act::Slip {
                    gag: self.gag,
                    seed: seed(),
                    mute: self.side.map(|s| s.mute),
                    dmg,
                }];
            }
            // Never both at once: the healthier one, or else the quicker one, ends the round.
            let who = match a.hp.cmp(&b.hp) {
                std::cmp::Ordering::Equal => first,
                more => usize::from(more.is_lt()),
            };
            return vec![Act::Hit {
                who,
                seed: seed(),
                ult: false,
                dodged: false,
                dmg: self.side[1 - who].hp,
                ko: true,
                finale: false,
            }];
        }
        if right == [true; 2] && late == 0 && (a.at - b.at).abs() <= TIE {
            return vec![Act::Clash { seed: seed() }];
        }
        let mut acts = vec![];
        for who in [first, 1 - first] {
            let foe = self.side[1 - who];
            // A knocked out fighter cannot strike back.
            if !right[who] || matches!(acts.last(), Some(Act::Hit { ko: true, .. })) {
                continue;
            }
            let Side { power, stars, .. } = self.side[who];
            let ult = power == POWER;
            let full = grow(if ult { 45 } else { 10 + 5 * power as i32 });
            let dmg = match (foe.dodge, acts.is_empty()) {
                (true, _) => 0,
                (_, true) => full,
                _ => full * 3 / 4,
            };
            let ko = dmg >= foe.hp;
            acts.push(Act::Hit {
                who,
                seed: seed(),
                ult,
                dodged: foe.dodge,
                dmg,
                ko,
                finale: ult && ko && stars + 1 == STARS,
            })
        }
        acts
    }
}
