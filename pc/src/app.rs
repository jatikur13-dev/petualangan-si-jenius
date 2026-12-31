use crate::{bank::*, pads::Key};
use std::{collections::HashMap, path::PathBuf};
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Page {
    Home,
    Grade,
    Course,
    Chapter,
    Book,
    Mode,
    Level,
    Lobby,
    Play,
    Pause,
    Result,
    Review,
    Help,
    Error,
}
use Page::*;
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ModeKind {
    Learn,
    Challenge,
    Survival,
}
pub const MODE_NAMES: [&str; 3] = ["Belajar", "Tantangan", "Survival"];
pub const LEVELS: [&str; 3] = ["Mudah", "Sedang", "Sulit"];
pub const CHAPTERS: [&str; 7] = [
    "Semua bab",
    "Aksara Jawa",
    "Unggah-ungguh",
    "Wayang",
    "Kawruh basa",
    "Kasusastran",
    "Buka Pepak",
];
#[derive(Default)]
pub struct Player {
    pub q: Question,
    pub time: f32,
    pub lives: u8,
    pub score: usize,
    pub streak: usize,
    pub best: usize,
    pub total: usize,
    pub hits: usize,
    pub cursor: usize,
    pub hidden: Vec<usize>,
    pub hint: usize,
    pub feedback: f32,
    pub chosen: Option<usize>,
    pub done: bool,
    pub mistakes: Vec<(Question, Option<usize>)>,
    pub freeze: f32,
    /// Hint, 50:50 and freeze still unused. Each works once per game.
    pub aid: [bool; 3],
    /// Help button under the cursor. Steering reaches it below the last answer.
    pub aim: Option<usize>,
    pub delay: f32,
    pub moved: bool,
    pub boss: bool,
    pub bosses: usize,
    pub gain: usize,
    /// Seconds a Combo or Boss cheer stays up, also over the next question.
    pub cheer: f32,
}
impl Player {
    pub fn title(&self) -> &'static str {
        match (self.total, self.pct()) {
            (0, _) => "Siap mencoba",
            (_, 90..) => "Jenius!",
            (_, 75..) => "Bintang Kelas",
            (_, 55..) => "Penjelajah Hebat",
            (10.., 0..=24) => "Tukang Ngasal",
            _ => "Pejuang Belajar",
        }
    }
    pub fn pct(&self) -> usize {
        (self.hits * 100)
            .checked_div(self.total)
            .unwrap_or_default()
    }
    pub fn stage(&self) -> usize {
        (self.total / 5).min(3)
    }
    pub fn ready(&self) -> bool {
        !self.done && self.feedback <= 0.
    }
    fn new_question(&mut self, q: Question) {
        // Every tenth correct answer earns a Boss. Missing it does not repeat it.
        self.boss = self.hits % 10 == 0 && self.chosen == Some(self.q.correct);
        self.q = q;
        self.cursor = 0;
        self.aim = None;
        self.hidden.clear();
        self.hint = 0;
        self.chosen = None;
        self.delay = 0.52;
        self.moved = false
    }
}
/// Arrows and Enter take a seat like one more controller. A ROG Ally in Desktop
/// Mode and some USB sticks send their buttons this way, so the lobby must accept
/// them. shortcut: every keyboard shares this seat, use Raw Input when two sticks
/// both type keys.
pub const KEYBOARD: u32 = 0;
pub struct Game {
    pub lib: Library,
    pub page: Page,
    pub sel: usize,
    pub duel: bool,
    pub grade: [u8; 2],
    pub course: usize,
    pub chapter: u8,
    pub mode: ModeKind,
    pub level: usize,
    pub seats: [Option<u32>; 2],
    pub alt: [bool; 2],
    pub player: [Player; 2],
    pub review: usize,
    pub devices: Vec<(u32, String)>,
    pub music: bool,
    pub sound: bool,
    pub exit: bool,
    pub msg: String,
    pub sfx: Vec<&'static str>,
    pub switch: bool,
    pub fullscreen: bool,
    pub speaking: Option<usize>,
    pub remaining: f32,
    pub hush: bool,
    pub last: [Option<Key>; 2],
    /// A seat only plays once its own stick has confirmed it.
    pub sure: [bool; 2],
    /// The last stick that pressed something in the lobby, seated or not.
    pub ping: Option<(u32, Key)>,
    /// Where every row of the lobby is drawn, from -1 for P1 to 1 for P2.
    pub spot: HashMap<u32, f32>,
    pub kb: bool,
    pub resume: bool,
    /// Countdown before a round starts or goes on. Questions stay hidden and
    /// answer keys do nothing, so leftover presses cannot answer.
    pub count: f32,
    /// Seconds of confetti left on the result page.
    pub party: f32,
    quiet: f32,
}
impl Game {
    pub fn new(root: PathBuf) -> Self {
        Self {
            lib: Library::new(root),
            page: Home,
            sel: 0,
            duel: false,
            grade: [4, 4],
            course: 0,
            chapter: 0,
            mode: ModeKind::Learn,
            level: 0,
            seats: [None; 2],
            alt: [false; 2],
            player: Default::default(),
            review: 0,
            devices: vec![],
            music: true,
            sound: true,
            exit: false,
            msg: String::new(),
            sfx: vec![],
            switch: false,
            fullscreen: false,
            speaking: None,
            remaining: 0.,
            hush: false,
            last: [None; 2],
            sure: [false; 2],
            ping: None,
            spot: HashMap::new(),
            kb: false,
            resume: false,
            count: 0.,
            party: 0.,
            quiet: 0.,
        }
    }
    /// The Javanese script chapter keeps its crib above the questions.
    pub fn crib(&self) -> bool {
        self.course == JAWA && self.chapter == 1
    }
    pub fn n(&self) -> usize {
        if self.duel {
            2
        } else {
            1
        }
    }
    pub fn seconds(&self) -> f32 {
        match self.mode {
            ModeKind::Learn => 300.,
            ModeKind::Survival => 20.,
            ModeKind::Challenge => [180., 120., 60.][self.level],
        }
    }
    pub fn stage(&self) -> usize {
        if matches!(self.page, Play | Pause | Result | Review) {
            self.player.iter().map(Player::stage).max().unwrap_or(0)
        } else {
            0
        }
    }
    /// Song for the audio mixer. Listening has none, the words must be heard.
    pub fn song(&self) -> Option<usize> {
        if !matches!(self.page, Play | Pause) {
            Some(0)
        } else if self.course == LISTEN {
            None
        } else if self.duel || self.stage() > 1 {
            Some(2)
        } else {
            Some(1)
        }
    }
    pub fn goto(&mut self, page: Page) {
        self.page = page;
        self.sel = 0;
        self.quiet = 0.
    }
    // The round stopped under the players. Presses meant for a question must
    // not operate the screen that replaced it.
    fn interrupt(&mut self, page: Page) {
        self.goto(page);
        self.quiet = 1.
    }
    fn fail(&mut self, e: String) {
        self.msg = e;
        self.goto(Error)
    }
    pub fn reset_seats(&mut self) {
        self.leave(0);
        self.leave(1);
        self.ping = None;
        self.kb = false
    }
    fn leave(&mut self, i: usize) {
        self.seats[i] = None;
        self.last[i] = None;
        self.sure[i] = false
    }
    /// Once a seat is taken, only seated sticks may touch the duel or the solo round.
    pub fn outsider(&self, id: u32) -> bool {
        (self.duel || matches!(self.page, Play | Pause))
            && self.seats.iter().any(Option::is_some)
            && !self.seats.contains(&Some(id))
    }
    /// A solo round belongs to the stick that started it.
    pub fn claim(&mut self, id: u32) {
        if !self.duel && self.page == Play {
            self.seats = [Some(id), None]
        }
    }
    /// Everything that can take a side in the lobby.
    pub fn rows(&self) -> Vec<u32> {
        self.devices.iter().map(|d| d.0).chain([KEYBOARD]).collect()
    }
    pub fn stick(&self, id: u32) -> String {
        match self.devices.iter().position(|d| d.0 == id) {
            Some(k) => format!("Stik {}", k + 1),
            None => "Keyboard".into(),
        }
    }
    fn home(&mut self) {
        self.reset_seats();
        self.hush = true;
        self.speaking = None;
        self.resume = false;
        self.goto(Home)
    }
    fn next(&mut self, i: usize) {
        match self.lib.next(
            self.course,
            self.grade[i],
            self.chapter,
            if self.duel { i as u8 + 1 } else { 0 },
        ) {
            Ok(q) => {
                self.player[i].new_question(q);
                if self.player[i].boss {
                    self.sfx.push("boss")
                }
            }
            Err(e) => self.fail(e),
        }
    }
    pub fn start(&mut self) {
        if self.duel && !self.kb && self.seats.iter().any(Option::is_none) {
            if self.page == Lobby {
                self.sfx.push("no")
            }
            self.goto(Lobby);
            return;
        }
        self.sure = [true; 2];
        if self.resume {
            self.resume = false;
            self.play_on();
            return;
        }
        self.goto(Play);
        self.hush = true;
        self.speaking = None;
        self.remaining = 0.;
        self.player = Default::default();
        for i in 0..self.n() {
            self.player[i] = Player {
                lives: 3,
                time: self.seconds(),
                aid: [true; 3],
                ..Default::default()
            };
            self.next(i);
            if self.page == Error {
                return;
            }
        }
        self.count = 5.;
        self.sfx.push("count");
    }
    /// Back into a running round, with a short countdown.
    fn play_on(&mut self) {
        self.goto(Play);
        self.count = self.count.max(3.);
        self.sfx.push("count")
    }
    fn ready(&mut self) {
        if self.duel {
            self.reset_seats();
            self.goto(Lobby)
        } else {
            self.start()
        }
    }
    pub fn back(&mut self) {
        match self.page {
            Home => (),
            Grade | Help | Result | Error => self.home(),
            Course => {
                if self.duel {
                    self.home()
                } else {
                    self.goto(Grade)
                }
            }
            Mode => {
                if self.course == JAWA {
                    self.goto(Chapter)
                } else {
                    self.goto(Course)
                }
            }
            Chapter => self.goto(Course),
            Book => self.goto(Chapter),
            Level => self.goto(Mode),
            Lobby => {
                self.reset_seats();
                if self.resume {
                    self.home()
                } else if self.mode == ModeKind::Challenge {
                    self.goto(Level)
                } else {
                    self.goto(Mode)
                }
            }
            Play if self.duel => self.interrupt(Pause),
            Play => self.goto(Pause),
            Pause => self.play_on(),
            Review => self.goto(Result),
        }
    }
    pub fn activate(&mut self, k: usize) {
        match self.page {
            Home => match k {
                0 | 1 => {
                    self.duel = k == 1;
                    self.resume = false;
                    self.goto(if self.duel { Course } else { Grade })
                }
                2 => self.goto(Help),
                3 => self.music = !self.music,
                4 => self.sound = !self.sound,
                5 => self.fullscreen = true,
                6 => self.exit = true,
                _ => (),
            },
            Grade => {
                self.grade[0] = 4 + k as u8;
                self.goto(Course)
            }
            Course => {
                self.course = k;
                self.chapter = 0;
                self.goto(if k == JAWA { Chapter } else { Mode })
            }
            Chapter => {
                if k == 6 {
                    self.goto(Book)
                } else {
                    self.chapter = k as u8;
                    self.goto(Mode)
                }
            }
            Book => self.sel = k % 9,
            Mode => {
                self.mode = [ModeKind::Learn, ModeKind::Challenge, ModeKind::Survival][k];
                if k == 1 {
                    self.goto(Level)
                } else {
                    self.ready()
                }
            }
            Level => {
                self.level = k;
                self.ready()
            }
            Lobby => match k {
                2 => {
                    self.reset_seats();
                    self.switch = true
                }
                3 if self.seats == [None; 2] => {
                    self.kb = true;
                    self.start()
                }
                4..=7 => self.grade_step((k - 4) / 2, k % 2 == 1),
                11 | 12 if self.seats[k - 11].is_some() => self.confirm(k - 11),
                8 | 9 => self.alt[k - 8] = !self.alt[k - 8],
                10 => self.home(),
                _ => (),
            },
            Play => (),
            Pause => match k {
                0 => self.play_on(),
                1 => self.music = !self.music,
                2 => self.sound = !self.sound,
                3 if self.duel => {
                    self.resume = true;
                    self.reset_seats();
                    self.goto(Lobby)
                }
                4 => self.finish(),
                _ => self.home(),
            },
            Result => match k {
                0 => self.start(),
                1 | 2 if k <= self.n() => {
                    self.review = k - 1;
                    self.goto(Review)
                }
                _ => self.home(),
            },
            Review => self.sel = k.min(self.player[self.review].mistakes.len().saturating_sub(1)),
            Help | Error => self.back(),
        }
    }
    fn confirm(&mut self, i: usize) {
        self.sure[i] = true;
        self.sfx.push("ok");
        if self.sure == [true; 2] {
            self.start()
        }
    }
    fn grade_step(&mut self, i: usize, right: bool) {
        if !self.resume {
            self.grade[i] = 4 + (self.grade[i] - 4 + if right { 1 } else { 2 }) % 3
        }
    }
    pub fn device_update(&mut self, list: Vec<(u32, String)>) {
        self.devices = list;
        for i in 0..2 {
            if self.seats[i]
                .is_some_and(|id| id != KEYBOARD && !self.devices.iter().any(|d| d.0 == id))
            {
                self.leave(i);
                if self.duel && matches!(self.page, Play | Pause) {
                    self.resume = true;
                    self.interrupt(Lobby)
                }
            }
        }
    }
    /// Input before clock. A press belongs to the question the player saw.
    pub fn step(&mut self, events: Vec<(u32, Key)>, dt: f32) {
        self.pads(events);
        self.advance(dt)
    }
    pub fn keyboard(&mut self, key: Key) {
        if self.page == Lobby || self.seats.contains(&Some(KEYBOARD)) {
            self.pads(vec![(KEYBOARD, key)])
        } else if !self.outsider(KEYBOARD) {
            self.key(0, key);
            self.claim(KEYBOARD)
        }
    }
    pub fn pads(&mut self, events: Vec<(u32, Key)>) {
        if self.quiet > 0. {
            return;
        }
        let initial = self.page;
        for (id, key) in events {
            if initial != self.page {
                break;
            }
            let seat = self.seats.iter().position(|s| *s == Some(id));
            if initial == Lobby {
                let before = self.ping.replace((id, key));
                let last = before.filter(|p| p.0 == id).map(|p| p.1);
                let side = |key| match key {
                    Key::Left | Key::Lb => Some(0),
                    Key::Right | Key::Rb => Some(1),
                    _ => None,
                };
                // The buttons below only serve an empty lobby or a stopped duel.
                let steers = self.seats == [None; 2] || self.resume && seat.is_some();
                if let Some(to) = side(key) {
                    // One step at a time, from one side over the middle to the other.
                    match seat {
                        Some(i) if self.sure[i] || i == to => continue,
                        Some(i) => self.leave(i),
                        None if self.seats[to].is_none() => self.seats[to] = Some(id),
                        None => {
                            self.sfx.push("no");
                            continue;
                        }
                    }
                    self.sel = 0;
                    self.sfx.push("tick");
                    continue;
                }
                match (seat, key) {
                    (_, Key::Up | Key::Down) if steers => {
                        let row = [0, if self.resume { 10 } else { 3 }, 2];
                        let at = row.iter().position(|&k| k == self.sel).unwrap_or(0);
                        self.sel = row[(at + if key == Key::Up { 2 } else { 1 }) % 3];
                        self.sfx.push("tick")
                    }
                    (_, Key::A)
                        if steers && self.sel != 0 && matches!(last, Some(Key::Up | Key::Down)) =>
                    {
                        self.activate(self.sel)
                    }
                    (Some(i), Key::Up | Key::Down) if !self.sure[i] => {
                        self.grade_step(i, key == Key::Up);
                        self.sfx.push("tick")
                    }
                    (Some(i), Key::Rt) if !self.sure[i] => self.alt[i] = !self.alt[i],
                    (Some(i), Key::A | Key::Start) if !self.sure[i] => self.confirm(i),
                    (Some(i), Key::B | Key::View) if !self.sure[i] => self.leave(i),
                    // B is an answer key. It must not disturb a paused duel.
                    (Some(i), Key::B) if !self.resume => self.sure[i] = false,
                    (None, Key::A | Key::Start) => self.sfx.push("no"),
                    // A stick that found a side taken may free it until it is confirmed.
                    (None, Key::Y) => {
                        if let Some(i) = last.and_then(side).filter(|&i| !self.sure[i]) {
                            self.leave(i)
                        }
                    }
                    (None, Key::B | Key::View) if self.seats == [None; 2] && !self.resume => {
                        self.back()
                    }
                    _ => (),
                }
                continue;
            }
            if self.outsider(id) {
                continue;
            }
            // START still pauses, so a stick can always reach the menu.
            if initial == Play && self.kb && key != Key::Start {
                continue;
            }
            let i = seat.unwrap_or(0);
            self.last[i] = Some(key);
            self.key(i, key);
            self.claim(id);
        }
    }
    pub fn key(&mut self, i: usize, key: Key) {
        use Key::*;
        if self.quiet > 0. {
            return;
        }
        if self.page == Play {
            if matches!(key, Start | View) {
                self.back();
                return;
            }
            if self.count > 0. || i >= self.n() || !self.player[i].ready() {
                return;
            }
            // Some sticks never send LB, RB or LT. Direction and A must be enough.
            if let (A, Some(k)) = (key, self.player[i].aim) {
                self.help(i, k);
                return;
            }
            match key {
                Left | Up | Right | Down => {
                    let row = self.offers(i);
                    let p = &mut self.player[i];
                    p.moved = true;
                    self.sfx.push("tick");
                    let last = (0..4).rfind(|k| !p.hidden.contains(k));
                    if let Some(at) = row.iter().position(|&k| p.aim == Some(k)) {
                        // Left and right walk along the help, up and down leave it.
                        let step = if key == Left { row.len() - 1 } else { 1 };
                        if matches!(key, Left | Right) {
                            p.aim = Some(row[(at + step) % row.len()]);
                            return;
                        }
                        p.aim = None;
                        p.cursor = if key == Up { 0 } else { 3 }
                    } else if key == Down && last == Some(p.cursor) && !row.is_empty() {
                        p.aim = Some(row[0]);
                        return;
                    }
                    for _ in 0..4 {
                        p.cursor = (p.cursor + if matches!(key, Left | Up) { 3 } else { 1 }) % 4;
                        if !p.hidden.contains(&p.cursor) {
                            break;
                        }
                    }
                }
                // After steering, A confirms the highlighted choice.
                A | B | X | Y if self.alt[i] && !(key == A && self.player[i].moved) => self.answer(
                    i,
                    Some(match key {
                        A => 0,
                        B => 1,
                        X => 2,
                        _ => 3,
                    }),
                ),
                A => self.answer(i, Some(self.player[i].cursor)),
                Lb => self.help(i, 0),
                Rb => self.help(i, 1),
                Lt => self.help(i, 2),
                _ => (),
            }
            return;
        }
        if matches!(key, B | View) || key == Start && self.page == Pause {
            self.back();
            return;
        }
        if key == Rt {
            self.alt[i] = !self.alt[i];
            return;
        }
        if matches!(key, A | Start) {
            if matches!(self.page, Review | Book) {
                self.back()
            } else {
                self.activate(self.sel)
            }
            return;
        }
        let (count, cols) = match self.page {
            Home => (7, 1),
            Course => (12, 4),
            Grade | Mode | Level => (3, 3),
            Chapter => (7, 3),
            Book => (9, 1),
            Pause => (6, 3),
            Result => (4, 1),
            Review => (self.player[self.review].mistakes.len().max(1), 1),
            _ => return,
        };
        if matches!(key, Up | Left | Right | Down | Lb | Rb) {
            let delta = match key {
                Up | Down if cols < count => cols,
                _ => 1,
            };
            let forward = matches!(key, Down | Right | Rb);
            if self.page == Chapter && matches!(key, Up | Down) {
                self.sel = match (self.sel, forward) {
                    (6, true) => 1,
                    (6, false) => 4,
                    (0..=2, false) | (3..=5, true) => 6,
                    (k, true) => k + 3,
                    (k, false) => k - 3,
                };
            } else if self.page == Home {
                self.sel = match (self.sel, key) {
                    (3, Right) | (5, Left) => 4,
                    (4, Left) => 3,
                    (4, Up) => 2,
                    (3 | 4, Down) => 0,
                    (0, Up) => 5,
                    (5 | 6, Down) => 0,
                    (5 | 6, Up) => 3,
                    (k, true_key) if matches!(true_key, Down | Right | Rb) => (k + 1) % count,
                    (k, _) => (k + count - 1) % count,
                };
            } else {
                self.sel = (self.sel + if forward { delta } else { count - delta }) % count;
                if (self.page == Result && !self.duel && self.sel == 2)
                    || (self.page == Pause && !self.duel && self.sel == 3)
                {
                    self.sel = if forward { self.sel + 1 } else { self.sel - 1 }
                }
            }
            self.sfx.push("tick")
        }
    }
    /// Help buttons on screen. An open hint shows only its own.
    pub fn offers(&self, i: usize) -> Vec<usize> {
        let p = &self.player[i];
        let count = if self.mode == ModeKind::Survival {
            2
        } else {
            3
        };
        if p.hint > 0 {
            vec![0]
        } else {
            (0..count).filter(|&k| p.aid[k]).collect()
        }
    }
    /// Names of the three help keys on whatever the player holds.
    pub fn aid_keys(&self, i: usize) -> [&'static str; 3] {
        if self.kb && i == 1 {
            ["5", "6", "7"]
        } else if self.kb || self.seats[i] == Some(KEYBOARD) {
            ["H", "F", "T"]
        } else {
            ["LB", "RB", "LT"]
        }
    }
    pub fn help(&mut self, i: usize, k: usize) {
        let p = &mut self.player[i];
        if self.count > 0. || !p.ready() {
            return;
        }
        match k {
            // An open hint may still turn its page or close.
            0 if p.aid[0] || p.hint > 0 => {
                p.aid[0] = false;
                p.hint = (p.hint + 1) % (p.q.hints.len() + 1)
            }
            1 if p.aid[1] => {
                p.aid[1] = false;
                let keep = (p.q.correct + macroquad::rand::gen_range(1, 4)) % 4;
                p.hidden = (0..4).filter(|&a| a != p.q.correct && a != keep).collect();
                if p.hidden.contains(&p.cursor) {
                    p.cursor = (0..4).find(|a| !p.hidden.contains(a)).unwrap()
                }
            }
            2 if self.mode != ModeKind::Survival && p.aid[2] => {
                p.aid[2] = false;
                p.freeze = 5.
            }
            _ => (),
        }
        p.aim = p.aim.filter(|&a| a == 0 && p.hint > 0)
    }
    pub fn answer(&mut self, i: usize, ans: Option<usize>) {
        if self.page != Play || self.count > 0. || i >= self.n() {
            return;
        }
        let p = &mut self.player[i];
        if !p.ready() || ans.is_some_and(|a| a > 3 || p.hidden.contains(&a)) {
            return;
        }
        if self.speaking == Some(i) {
            self.speaking = None;
            self.hush = true;
            self.remaining = 0.35
        }
        p.chosen = ans;
        p.total += 1;
        p.cheer = 0.;
        if ans == Some(p.q.correct) {
            p.hits += 1;
            p.streak += 1;
            p.best = p.best.max(p.streak);
            let combo = p.streak % 5 == 0;
            p.gain = if p.boss { 500 } else { 100 } + if combo { 250 } else { 0 };
            p.score += p.gain;
            p.bosses += usize::from(p.boss);
            if self.mode == ModeKind::Challenge {
                p.time += 1.
            }
            p.feedback = 0.33;
            if p.boss || combo {
                p.cheer = 1.3;
                self.sfx.push("end")
            } else {
                self.sfx.push("ok")
            }
        } else {
            p.mistakes.push((p.q.clone(), ans));
            p.streak = 0;
            if self.mode == ModeKind::Challenge {
                p.time = (p.time - 3.).max(0.)
            }
            if self.mode == ModeKind::Survival {
                p.lives -= 1
            }
            p.feedback = if ans.is_some() { 0.62 } else { 0.075 };
            self.sfx.push("no");
        }
    }
    pub fn finish(&mut self) {
        self.hush = true;
        self.speaking = None;
        self.interrupt(Result);
        self.sfx.push("end");
        if self.player.iter().any(|p| p.hits > 0) {
            self.party = 3.6;
            self.sfx.push("clap")
        }
    }
    pub fn advance(&mut self, dt: f32) {
        self.quiet = (self.quiet - dt).max(0.);
        self.party = (self.party - dt).max(0.);
        if self.page == Lobby {
            for id in self.rows() {
                let to = match self.seats.iter().position(|s| *s == Some(id)) {
                    Some(i) => i as f32 * 2. - 1.,
                    None => 0.,
                };
                let at = self.spot.entry(id).or_insert(0.);
                *at += (to - *at) * (dt * 14.).min(1.)
            }
        }
        if self.page != Play {
            return;
        }
        if self.count > 0. {
            let shown = self.count.ceil();
            self.count = (self.count - dt).max(0.);
            if self.count.ceil() < shown {
                self.sfx.push(if self.count > 0. { "count" } else { "go" })
            }
            return;
        }
        self.remaining -= dt;
        if self.remaining <= 0. {
            self.speaking = None
        }
        for i in 0..self.n() {
            let p = &mut self.player[i];
            p.cheer = (p.cheer - dt).max(0.);
            if p.done {
                continue;
            }
            if p.feedback > 0. {
                p.feedback -= dt;
                if p.feedback <= 0. {
                    if p.lives == 0 || self.mode != ModeKind::Survival && p.time <= 0. {
                        p.done = true;
                        continue;
                    }
                    if self.mode == ModeKind::Survival {
                        p.time = 20.
                    }
                    self.next(i);
                }
                continue;
            }
            p.delay -= dt;
            if p.freeze > 0. {
                p.freeze -= dt;
                continue;
            }
            let speed = if self.mode == ModeKind::Challenge {
                1. + p.stage() as f32 * 0.1
            } else {
                1.
            };
            p.time = (p.time - dt * speed).max(0.);
            if p.time <= 0. {
                if self.mode == ModeKind::Survival {
                    self.answer(i, None)
                } else {
                    p.done = true;
                }
            }
        }
        if self.player[..self.n()].iter().all(|p| p.done) {
            self.finish()
        }
    }
    pub fn cue(&mut self) -> Option<(usize, PathBuf)> {
        if self.page != Play || self.count > 0. || self.remaining > 0. {
            return None;
        }
        let i = (0..self.n())
            .filter(|&i| {
                let p = &self.player[i];
                p.ready() && p.delay <= 0. && p.q.audio().is_some()
            })
            .min_by(|&a, &b| self.player[a].delay.total_cmp(&self.player[b].delay))?;
        self.speaking = Some(i);
        self.player[i].delay = 3.6;
        Some((i, audio_path(&self.lib.root, self.player[i].q.audio()?)))
    }
}
