//! A child who presses everything: five devices, plugs, clicks and other windows.
//! The tests let it loose on the rules, `--uji-bocah` on the drawn game.
use crate::{
    app::*,
    balap::Drive,
    bank::{COURSES, LISTEN},
    pads::Key::{self, *},
    tarung::HP,
};
use macroquad::rand::RandGenerator;
use std::collections::VecDeque;
const KEYS: [Key; 23] = [
    Up, Down, Left, Right, A, B, X, Y, Start, View, Lb, Rb, Lt, Rt, R3, UpLeft, UpRight, DownLeft,
    DownRight, LeftUp, LeftDown, RightUp, RightDown,
];
/// What must not go backwards or change by itself.
#[derive(Clone, Copy)]
struct Seen {
    page: Page,
    count: f32,
    calm: f32,
    halt: Option<(usize, f32)>,
    player: [(usize, usize, i32, [bool; 3]); 2],
}
impl Seen {
    fn new(g: &Game) -> Self {
        Self {
            page: g.page,
            count: g.count,
            calm: g.calm,
            halt: g.halt,
            player: [0, 1].map(|i| {
                let p = &g.player[i];
                (p.total, p.hits, p.score, p.aid)
            }),
        }
    }
}
pub struct Bocah {
    pub dice: RandGenerator,
    /// Sticks that are plugged in right now.
    pub here: Vec<u32>,
    /// What the child does for the next frames, and with which stick and key.
    habit: (u32, u32, u32, usize),
    trail: VecDeque<String>,
    /// Only plays: no START, no plugs, no other window. So rounds come to their end.
    pub keen: bool,
    /// Frames until it is put into a round again.
    left: u32,
    /// Pages and finished rounds, to prove that the child got everywhere.
    pub been: std::collections::HashMap<String, u32>,
}
impl Bocah {
    pub fn new(seed: u64) -> Self {
        let dice = RandGenerator::new();
        dice.srand(seed);
        Self {
            dice,
            here: vec![1, 2],
            habit: (0, 0, 1, 0),
            trail: VecDeque::new(),
            keen: false,
            left: 0,
            been: Default::default(),
        }
    }
    pub fn n(&self, n: usize) -> usize {
        (self.dice.rand() >> 4) as usize % n
    }
    fn list(&self) -> Vec<(u32, String)> {
        let name = ["Xbox", "PS4 Controller", "ROG Ally", "Twin USB"];
        let name = |id: u32| (id, name[id as usize - 1].to_string());
        self.here.iter().map(|&id| name(id)).collect()
    }
    /// Everything a click can reach on this page.
    pub fn buttons(g: &Game) -> Vec<usize> {
        let free = g.seats == [None; 2];
        match g.page {
            Page::Home => (0..8).collect(),
            Page::Chapter => (0..7).collect(),
            Page::Farm => (0..9).collect(),
            Page::Grade | Page::Level => (0..3).collect(),
            Page::Course => (0..COURSES.len()).collect(),
            Page::Book => (0..9).collect(),
            Page::Mode => (0..g.modes().len()).collect(),
            Page::Lobby => (2..13).filter(|&k| k != 3 || free).collect(),
            Page::Hero => (0..CAST + 2).collect(),
            Page::Arena => (0..=g.lands().len()).collect(),
            Page::Pause => (0..6).filter(|&k| k != 3 || g.swaps()).collect(),
            Page::Result => (0..6).filter(|&k| k != 2 || g.duel).collect(),
            Page::Review => (0..g.player[g.review].mistakes.len().max(1)).collect(),
            Page::Help | Page::Error => vec![0],
            Page::Play => vec![],
        }
    }
    /// Any round of any mode, alone or with two of the devices.
    pub fn round(&mut self, g: &mut Game) {
        g.reset_seats();
        (g.duel, g.resume, g.chapter) = (self.n(4) > 0, false, 0);
        g.course = self.n(COURSES.len());
        g.grade = [0; 2].map(|_| 4 + self.n(3) as u8);
        g.level = self.n(3);
        g.mode = g.modes()[self.n(g.modes().len())];
        g.alt = [0; 2].map(|_| self.n(2) == 0);
        if g.duel {
            g.seats = [Some(1), Some(2 * self.n(2) as u32)]
        }
        // A keen child is past the pages where Tarung picks its animals.
        g.goto(if self.keen { Page::Arena } else { Page::Result });
        g.start()
    }
    /// One frame of mischief, in the order of the real loop.
    pub fn frame(&mut self, g: &mut Game, dt: f32) -> Result<(), String> {
        // Children wander off through the menu, so they are brought back.
        self.left = match g.page {
            Page::Play if self.keen => 60,
            Page::Play => 300,
            _ => self.left.saturating_sub(1),
        };
        if self.left == 0 {
            self.round(g)
        }
        let was = Seen::new(g);
        if self.habit.1 == 0 {
            self.habit = (
                self.n(9) as u32,
                5 + self.n(90) as u32,
                self.n(5) as u32,
                self.n(KEYS.len()),
            )
        }
        self.habit.1 -= 1;
        let (mut habit, _, id, mut key) = self.habit;
        if self.keen {
            (habit, key) = (habit % 4, key % 8)
        }
        if self.n(400) == 0 && !self.keen {
            let id = 1 + self.n(4) as u32;
            match self.here.iter().position(|&h| h == id) {
                Some(k) => _ = self.here.remove(k),
                None => self.here.push(id),
            }
            self.note(format!("colok {:?}", self.here))
        }
        let left = !self.keen && self.n(if habit == 8 { 20 } else { 900 }) == 0;
        if left && g.page == Page::Play {
            self.note("pindah jendela".into());
            g.back()
        }
        if g.race.is_some() && self.n(8) == 0 {
            // Keen ones mostly follow the road, so that they see the finish.
            let wild = !self.keen || self.n(4) == 0;
            for i in 0..2 {
                let Some(race) = &mut g.race else { break };
                let Some(k) = race.of(i) else { continue };
                g.drive[i] = match wild {
                    true => Drive {
                        steer: self.n(5) as f32 / 2. - 1.,
                        gas: self.n(5) > 0,
                        brake: self.n(7) == 0,
                        slide: [self.n(3) == 0, self.n(4) == 0],
                        fire: self.n(4) == 0,
                        back: self.n(2) == 0,
                    },
                    false => race.auto(k, dt),
                }
            }
        }
        g.device_update(self.list());
        let mut events = vec![];
        let mut press = |id: u32, key: Key| {
            if id == KEYBOARD || self.here.contains(&id) {
                events.push((id, key))
            }
        };
        let any = |b: &Self| KEYS[b.n(if b.keen { 8 } else { KEYS.len() })];
        match habit {
            // One button, as fast as it goes.
            0 => press(id, KEYS[key]),
            1 => (0..4).for_each(|_| press(self.n(5) as u32, any(self))),
            // Steering and A with every stick at once.
            2 | 3 => (1..5).for_each(|id| press(id, KEYS[self.n(5)])),
            4 => press(id, if self.n(3) == 0 { any(self) } else { Start }),
            // Looks out of the window while the clock runs.
            5 => (),
            6 if self.n(6) == 0 => {
                let on = Self::buttons(g);
                if !on.is_empty() {
                    let k = on[self.n(on.len())];
                    self.note(format!("klik {k} di {:?}", g.page));
                    g.activate(k)
                }
            }
            7 if self.n(3) == 0 => press(id, any(self)),
            _ => (),
        }
        let outside = g.page == Page::Play
            && !g.kb
            && events.iter().all(|e| g.outsider(e.0))
            && was.page == Page::Play;
        let mine = Seen::new(g);
        if !events.is_empty() {
            self.note(format!("{events:?} di {:?}", g.page))
        }
        for e in events.extract_if(.., |e| e.0 == KEYBOARD) {
            // main.rs keeps the real keyboard out of a round of sticks.
            if g.page == Page::Lobby || !g.outsider(KEYBOARD) {
                g.keyboard(e.1)
            }
        }
        g.pads(events);
        if outside && Seen::new(g).player != mine.player {
            return Err(self.tell("Alat tanpa kursi mengubah permainan"));
        }
        g.advance(dt);
        self.check(g, was, left)
            .map_err(|e| self.tell(&format!("{e} di {:?}", g.page)))
    }
    fn note(&mut self, s: String) {
        if self.trail.len() == 40 {
            self.trail.pop_front();
        }
        self.trail.push_back(s)
    }
    fn tell(&self, e: &str) -> String {
        let trail: Vec<_> = self.trail.iter().cloned().collect();
        format!("{e}\nJejak:\n{}", trail.join("\n"))
    }
    fn check(&mut self, g: &mut Game, was: Seen, left: bool) -> Result<(), String> {
        let fail = |bad: bool, s: &str| if bad { Err(s.to_string()) } else { Ok(()) };
        if g.page != was.page {
            let who = if g.duel { "berdua" } else { "sendiri" };
            let name = match g.page {
                Page::Result if g.bout.as_ref().is_some_and(|b| b.done()) => "Juara Tarung".into(),
                Page::Result if g.race.as_ref().is_some_and(|r| r.over()) => "Juara Balapan".into(),
                Page::Result | Page::Play => format!("{:?} {:?} {who}", g.page, g.mode),
                _ => format!("{:?}", g.page),
            };
            *self.been.entry(name).or_default() += 1
        }
        g.exit = false;
        g.fullscreen = false;
        g.sfx.clear();
        fail(g.page == Page::Error, &g.msg)?;
        fail(g.halt.is_some() && g.page != Page::Play, "Jeda tertinggal")?;
        let on = Self::buttons(g);
        let seen = on.is_empty() || matches!(g.page, Page::Hero | Page::Arena | Page::Lobby);
        fail(!seen && !on.contains(&g.sel), "Sorotan di luar tombol")?;
        if g.page == Page::Pause && was.page == Page::Play && !left {
            let due = was.calm <= 0. && was.count <= 0. && was.halt.is_some();
            // The only stick fell out, so nobody asked.
            let gone = !g.duel && g.seats[0].is_none();
            fail(!due && !gone, "Jeda tanpa hitungan")?
        }
        if g.page != Page::Play {
            return Ok(());
        }
        let fresh = g.count == 5. || was.page != Page::Play && g.player[0].total == 0;
        for i in 0..g.n() {
            let p = &g.player[i];
            let old = was.player[i];
            fail(p.lives > 3, "Nyawa di luar batas")?;
            fail(!(0. ..=1000.).contains(&p.time), "Waktu di luar batas")?;
            fail(p.hidden.contains(&p.q.correct), "Jawaban benar tertutup")?;
            fail(p.hidden.contains(&p.cursor), "Kursor di pilihan tertutup")?;
            fail(
                p.cursor > 3 && g.bout.is_none() && g.quiz.is_none(),
                "Kursor hilang",
            )?;
            fail(p.hits > p.total, "Benar lebih banyak dari soal")?;
            let aim = p.aim.is_none_or(|k| g.offers(i).contains(&k));
            fail(!aim, "Bantuan habis masih tersorot")?;
            let mut four = p.q.options.clone();
            four.sort();
            four.dedup();
            fail(four.len() != 4, "Pilihan kembar")?;
            if fresh {
                continue;
            }
            let less = p.score < old.2 && (g.quiz.is_none() || p.score != old.2 - 100);
            fail(p.total < old.0 || less, "Nilai mundur")?;
            fail(p.total > old.0 + 1, "Dua jawaban dalam satu langkah")?;
            fail(p.total > old.0 && was.count > 0., "Menjawab saat hitungan")?;
            let again = (0..3).any(|k| p.aid[k] && !old.3[k]);
            fail(again, "Bantuan kembali lagi")?
        }
        if let Some(quiz) = &g.quiz {
            let [a, b] = &g.player;
            fail(a.q.id != b.q.id || quiz.asked > quiz.asks, "Soal tidak sama")?;
            fail(
                a.hits + b.hits > quiz.asked as usize,
                "Satu soal, dua pemenang",
            )?
        } else if g.duel && g.bout.is_none() && g.course != LISTEN {
            let [a, b] = &g.player;
            fail(a.q.id == b.q.id && !a.done && !b.done, "Soal kembar")?
        }
        if let Some(b) = &g.bout {
            for s in &b.side {
                fail(!(0..=HP).contains(&s.hp) || s.stars > 2, "Laga rusak")?
            }
            fail(b.round > 3 || b.acts.len() > 2, "Laga tidak selesai")?
        }
        Ok(())
    }
    /// A calm player takes over with one stick and must reach the front page.
    #[cfg(test)]
    pub fn home(&mut self, g: &mut Game) -> Result<(), String> {
        let from = (g.page, g.seats, g.sure, g.kb, g.resume);
        for _ in 0..400 {
            let seat = (0..2).find(|&i| g.seats[i].is_some_and(|id| id != KEYBOARD));
            let id = seat.and_then(|i| g.seats[i]).or(self.here.first().copied());
            // Only the B of the keyboard itself undoes its "ready".
            let typed = g.page == Page::Lobby
                && !g.resume
                && (0..2).any(|i| g.seats[i] == Some(KEYBOARD) && g.sure[i]);
            let id = id.filter(|_| !typed).unwrap_or(KEYBOARD);
            let free = g.seats == [None; 2];
            let last = g.ping.filter(|p| p.0 == id).map(|p| p.1);
            let key = match g.page {
                Page::Home => return Ok(()),
                Page::Play => Start,
                // Someone else left the garden: take a tree first.
                Page::Farm if !free && !g.seats.contains(&Some(id)) => A,
                Page::Farm => match g.farm.menu {
                    None => B,
                    Some(0) => Right,
                    _ => A,
                },
                Page::Pause if g.outsider(id) => Start,
                // The last button of both leads home.
                Page::Pause | Page::Result if Some(&g.sel) == Self::buttons(g).last() => A,
                Page::Pause | Page::Result => DownRight,
                // A side that someone took and left: steer there, then Y frees it.
                Page::Lobby if !free && seat.is_none() && id != KEYBOARD => {
                    // In a stopped duel the side of a ready player stays taken.
                    let left = g.resume && g.sure[1] || g.seats[0].is_some() && !g.sure[0];
                    match (last, left) {
                        (Some(Left | Right), _) => Y,
                        (_, true) => Left,
                        _ => Right,
                    }
                }
                Page::Lobby if g.resume && (0..2).any(|i| g.seats[i] == Some(id) && !g.sure[i]) => {
                    A
                }
                Page::Lobby if g.resume && (free || g.seats.contains(&Some(id))) => {
                    if g.sel == 10 && matches!(last, Some(Up | Down)) {
                        A
                    } else {
                        Down
                    }
                }
                _ => B,
            };
            // A press of someone who looks at the answer first.
            let wait = g.page == Page::Play && g.halt.is_some();
            if wait {
                // The three seconds are running.
            } else if id == KEYBOARD && key == Start {
                g.stop(2)
            } else if id == KEYBOARD {
                g.keyboard(key)
            } else {
                g.pads(vec![(id, key)])
            }
            g.advance(0.25);
            g.advance(0.25);
            g.sfx.clear()
        }
        Err(self.tell(&format!("Terjebak di {:?}, dari {from:?}", g.page)))
    }
}
