use crate::{
    balap::{Drive, Race, Track, THINK},
    bank::*,
    cermat::{self, Quiz},
    pads::Key,
    panen::Panen,
    tarung::{Bout, Phase, HP, LIMIT},
    tokoh::{place, ARENAS, HEROES, TRACKS},
};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};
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
    /// Tarung and Balapan: everyone picks an animal, then together a place.
    Hero,
    Arena,
    Play,
    Pause,
    Result,
    Review,
    Help,
    Error,
    /// Panen Buah, the first game for classes 1 to 3.
    Farm,
}
use Page::*;
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ModeKind {
    Learn,
    Challenge,
    Survival,
    /// Two animals fight with right answers. Only for a duel.
    Fight,
    /// One question for both, the first right answer takes it. Only for a duel.
    Buzz,
    /// Karts collect question balls. Rivals race too, so one player is enough.
    Race,
}
pub const MODE_NAMES: [&str; 6] = [
    "Belajar",
    "Tantangan",
    "Bertahan",
    "Tarung",
    "Cerdas Cermat",
    "Balapan",
];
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
/// Cursor in Tarung and Cerdas Cermat before the first steering. Nothing is marked.
pub const EMPTY: usize = 4;
/// Boxes on the animal page. "Acak" is the last one, and the first on the page of places.
pub const CAST: usize = HEROES.len() + 1;
/// Seconds from asking for a break to the break, and how long a new round runs before
/// anyone may ask.
pub const HALT: f32 = 3.;
const CALM: f32 = 10.;
/// Seconds that the place found by "Acak" stays in view before the countdown.
const LAND: f32 = 0.6;
/// Points for the places of a race, and how long its card stays after an answer.
const PRIZE: [i32; 6] = [1000, 800, 650, 500, 400, 300];
const CHEER: f32 = 0.7;
const LESSON: f32 = 2.4;
/// Seconds of cheering before the buttons of the result page wake up.
pub const WAKE: f32 = 2.;
/// The word for every new heat.
const HEAT: [&str; 6] = ["", "", "Panas!", "Membara!", "Menyetrum!", "Luar biasa!"];
/// How hot a row of right answers burns: sparks, a small fire, a big one, lightning
/// and at last a fire in all colours.
pub fn heat(row: usize) -> usize {
    match row {
        0 | 1 => 0,
        2 => 1,
        3 | 4 => 2,
        5..=7 => 3,
        8..=10 => 4,
        _ => 5,
    }
}
#[derive(Default)]
pub struct Player {
    pub q: Question,
    pub time: f32,
    pub lives: u8,
    /// Below zero after wrong answers in Cerdas Cermat.
    pub score: i32,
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
    pub gain: i32,
    /// Seconds a Combo or Boss cheer stays up, also over the next question.
    pub cheer: f32,
    /// Seconds since the last answer, which one it was, and the heat before it.
    pub since: f32,
    pub press: usize,
    pub was: usize,
}
impl Player {
    pub fn title(&self) -> &'static str {
        match (self.total, self.pct()) {
            (0, _) => "Siap mencoba",
            (_, 90..) => "Jenius!",
            (_, 75..) => "Bintang Kelas",
            (_, 55..) => "Penjelajah Hebat",
            (10.., 0..=24) => "Terus Berlatih",
            _ => "Pejuang Belajar",
        }
    }
    pub fn pct(&self) -> usize {
        (self.hits * 100)
            .checked_div(self.total)
            .unwrap_or_default()
    }
    /// Number of the question on the card. An answer counts at once, the next card comes later.
    pub fn card(&self) -> usize {
        self.total + usize::from(self.feedback <= 0.)
    }
    pub fn stage(&self) -> usize {
        (self.total / 5).min(3)
    }
    /// The word for the heat that the last answer reached.
    pub fn lit(&self) -> Option<&'static str> {
        let now = heat(self.streak);
        (now > self.was.max(1)).then(|| HEAT[now])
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
/// Arrows and Enter take a seat like one more controller. Some USB sticks are nothing
/// but a keyboard, so the lobby must accept them. shortcut: every keyboard shares this
/// seat, give each one from ketik.rs its own when two such sticks play.
pub const KEYBOARD: u32 = 0;
/// What is printed on the buttons in someone's hands.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Look {
    Xbox,
    Ps,
    Keys,
}
impl Look {
    /// The button of each answer, counted like `PADS`, and the other way round. A PlayStation pad
    /// has no letters, so the answers run from the top: triangle, square, circle, cross.
    pub fn order(self) -> [usize; 4] {
        match self {
            Look::Ps => [3, 2, 1, 0],
            _ => [0, 1, 2, 3],
        }
    }
}
/// PlayStation pads and the USB sticks shaped like them, by the name they report.
fn sony(name: &str) -> bool {
    let name = name.to_lowercase();
    !name.contains("xbox")
        && !name.contains("xinput")
        && (name.trim() == "wireless controller"
            || [
                "ps2",
                "ps3",
                "ps4",
                "ps5",
                "playstation",
                "shock",
                "dualsense",
                "sony",
                "twin usb",
            ]
            .iter()
            .any(|s| name.contains(s)))
}
pub struct Game {
    pub lib: Library,
    pub page: Page,
    pub sel: usize,
    /// Island under the cursor on the map and for how long. Resting there half a second
    /// brings in the song of its subject. It goes on inside, so the tune comes to mean it.
    near: (usize, f32),
    /// Theme that plays on the map.
    tune: usize,
    pub duel: bool,
    pub grade: [u8; 2],
    pub course: usize,
    pub chapter: u8,
    pub mode: ModeKind,
    pub level: usize,
    pub seats: [Option<u32>; 2],
    pub alt: [bool; 2],
    pub player: [Player; 2],
    /// The most points, or health in Tarung, that each player ever was behind. In Balapan
    /// the worst place since the first lap.
    pub lag: [i32; 2],
    pub review: usize,
    pub devices: Vec<(u32, String)>,
    pub music: bool,
    pub sound: bool,
    pub exit: bool,
    pub msg: String,
    pub sfx: Vec<&'static str>,
    pub switch: bool,
    /// A real keyboard was used. Until then it has no row beside two sticks.
    pub typed: bool,
    pub fullscreen: bool,
    /// Whose word is playing. 2 is the word both hear in Tarung and Cerdas Cermat.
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
    /// Sticks whose button pictures were turned around by hand in the lobby.
    pub swap: HashSet<u32>,
    /// The device that pressed last. Menus speak its language.
    pub hand: Option<u32>,
    /// The stick that sends keys because its Desktop Mode is on.
    pub desk: Option<u32>,
    pub kb: bool,
    pub resume: bool,
    /// Countdown before a round starts or goes on. Questions stay hidden and
    /// answer keys do nothing, so leftover presses cannot answer.
    pub count: f32,
    /// Who asked for a break, 2 is the teacher, and the seconds until it comes.
    pub halt: Option<(usize, f32)>,
    /// Seconds until anyone may ask for a break.
    pub calm: f32,
    /// Seconds of confetti left on the result page.
    pub party: f32,
    /// The fight of the Tarung mode, still there on its result page.
    pub bout: Option<Bout>,
    /// The question number and clock of Cerdas Cermat.
    pub quiz: Option<Quiz>,
    /// The karts of Balapan, and what each player does with the wheel.
    pub race: Option<Race>,
    pub drive: [Drive; 2],
    pub farm: Panen,
    /// Who fights and where. "Acak" is already decided here.
    pub hero: [usize; 2],
    pub arena: usize,
    /// Boxes under the cursors. They stay for the next fight.
    pub pick: [usize; 2],
    pub map: usize,
    pub lock: [bool; 2],
    /// Seconds until a finished choice opens the next page.
    pub wait: f32,
    /// The number on the clock of a fight, so each of the last five ticks once.
    beat: f32,
    /// Seconds in which no press counts, because the page changed under the players.
    pub quiet: f32,
}
/// Longitude and latitude of every subject on the map of the menu, in the order of `COURSES`.
pub const SPOTS: [(f32, f32); COURSES.len()] = [
    (97.6, 4.0),   // Geografi, Gayo
    (110., 0.2),   // Matematika
    (115.8, 1.3),  // IPA
    (122.6, 0.6),  // Peta Buta
    (101.6, 0.9),  // Bahasa Indonesia, Riau
    (117., -8.6),  // Bahasa Inggris
    (124.6, -9.4), // Listening
    (113.4, -7.9), // Bahasa Jawa
    (110.2, -7.6), // Sejarah, Borobudur
    (136., -1.),   // Pengetahuan Umum
    (114.6, -3.3), // Sehari-hari, Banjarmasin
    (104.9, -3.7), // Campuran
    (121.6, -8.8), // Pancasila, Ende
    (120., -3.8),  // IPAS, Sidrap
    (128., 0.8),   // Koding
    (138.6, -4.6), // PJOK
    (107.2, -6.9), // Seni Musik, Jawa Barat
    (128.9, -3.2), // Religiusitas, Maluku
];
/// A thing to pick and its place, in rows and columns or on the map.
type Spot = (usize, (f32, f32));
/// Boxes in one row on the page of places.
pub fn cols(n: usize) -> usize {
    match n {
        0..9 => n,
        9..17 => n.div_ceil(2),
        _ => n.div_ceil(3),
    }
}
fn grid(n: usize, cols: usize) -> Vec<Spot> {
    let at = |k| ((k % cols) as f32, (k / cols) as f32);
    (0..n).map(|k| (k, at(k))).collect()
}
/// What lies where the stick points. None at the edge.
fn toward(spots: &[Spot], (x, y): (f32, f32), key: Key) -> Option<usize> {
    let (wx, wy) = key.way()?;
    let far = |&(k, at): &Spot| {
        let (dx, dy) = (at.0 - x, at.1 - y);
        let (along, aside) = (dx * wx + dy * wy, (dx * wy - dy * wx).abs());
        // Straight ahead counts most. The rest is behind.
        (along > aside * 0.4).then_some((along + 1.6 * aside, k))
    };
    let near = spots.iter().filter_map(far);
    near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1)
}
impl Game {
    pub fn new(root: PathBuf) -> Self {
        Self {
            lib: Library::new(root),
            page: Home,
            sel: 0,
            near: (0, f32::NEG_INFINITY),
            tune: 0,
            duel: false,
            grade: [4, 4],
            course: 0,
            chapter: 0,
            mode: ModeKind::Learn,
            level: 0,
            seats: [None; 2],
            alt: [false; 2],
            player: Default::default(),
            lag: [0; 2],
            review: 0,
            devices: vec![],
            music: true,
            sound: true,
            exit: false,
            msg: String::new(),
            sfx: vec![],
            switch: false,
            typed: false,
            fullscreen: false,
            speaking: None,
            remaining: 0.,
            hush: false,
            last: [None; 2],
            sure: [false; 2],
            ping: None,
            spot: HashMap::new(),
            swap: HashSet::new(),
            hand: None,
            desk: None,
            kb: false,
            resume: false,
            count: 0.,
            halt: None,
            calm: 0.,
            party: 0.,
            bout: None,
            quiz: None,
            race: None,
            drive: Default::default(),
            farm: Panen::new(),
            hero: [0, 1],
            arena: 0,
            pick: [0, 1],
            map: 0,
            lock: [false; 2],
            wait: 0.,
            beat: 0.,
            quiet: 0.,
        }
    }
    /// The Javanese script chapter keeps its crib above the questions.
    pub fn crib(&self) -> bool {
        self.course == JAWA
            && self.chapter == 1
            && !matches!(self.mode, ModeKind::Fight | ModeKind::Buzz | ModeKind::Race)
    }
    /// The four buttons answer by themselves. Nobody steers a cursor while driving.
    pub fn direct(&self, i: usize) -> bool {
        // A keyboard may take over a round of someone who used the buttons.
        (self.alt[i] || self.race.is_some()) && self.looks(Some(i)) != Look::Keys
    }
    /// Answers beside each other in Tarung. Short ones all fit in one row.
    pub fn wide(&self, i: usize) -> usize {
        let q = &self.player[i].q;
        // Javanese letters need the room of the two rows.
        let short = |s: &String| s.chars().count() < 8 && s.chars().all(|c| c < '\u{a980}');
        if q.pins() || q.options.iter().all(short) {
            4
        } else {
            2
        }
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
            ModeKind::Fight | ModeKind::Buzz | ModeKind::Race => LIMIT,
        }
    }
    /// Modes on offer. Two of them need two players.
    pub fn modes(&self) -> &'static [ModeKind] {
        use ModeKind::*;
        if self.duel {
            &[Learn, Challenge, Survival, Fight, Buzz, Race]
        } else {
            &[Learn, Challenge, Survival, Race]
        }
    }
    /// The places of this mode, counted like `tokoh::place`.
    pub fn lands(&self) -> std::ops::Range<usize> {
        let n = ARENAS.len();
        if self.mode == ModeKind::Race {
            n..n + TRACKS.len()
        } else {
            0..n
        }
    }
    /// Place of a player in the race, 0 is the first.
    pub fn rank(&self, i: usize) -> usize {
        let race = self.race.as_ref();
        race.and_then(|r| Some(r.rank(r.of(i)?))).unwrap_or(0)
    }
    /// Winner of a duel, by round stars in Tarung, by place in Balapan, else by points.
    pub fn winner(&self) -> Option<usize> {
        if !self.duel {
            return None;
        }
        let [a, b] = match (&self.bout, &self.race) {
            (Some(b), _) => b.side.map(|s| s.stars as i32),
            (_, Some(_)) => [0, 1].map(|i| -(self.rank(i) as i32)),
            _ => [0, 1].map(|i| self.player[i].score),
        };
        (a != b).then_some(usize::from(b > a))
    }
    /// The big words of the result page, for the winner or for whoever plays alone.
    /// They only say what really happened.
    pub fn feat(&self) -> &'static str {
        let Some(w) = self.winner().or((!self.duel).then_some(0)) else {
            return "Sama hebat!";
        };
        let (p, lag) = (&self.player[w], self.lag[w]);
        let (back, close, led) = match (&self.bout, &self.race) {
            (Some(b), _) => (b.side[w].low * 4 <= HP, false, lag == 0),
            (_, Some(r)) => {
                let done = |i| r.of(i).and_then(|k| r.karts[k].done);
                let gap = done(w).zip(done(1 - w)).map(|(a, b)| (a - b).abs());
                let up = lag - self.rank(w) as i32;
                let home = done(w).is_some();
                (
                    home && up >= 3,
                    gap.is_some_and(|s| s < 1.),
                    home && lag == 0,
                )
            }
            // A Boss alone moves 500, so in a long round it takes more to be far behind.
            _ => {
                let won = p.score - self.player[1 - w].score;
                (
                    self.duel && lag >= 500.max(p.score / 5),
                    self.duel && won <= 250,
                    self.duel && lag == 0,
                )
            }
        };
        match p {
            _ if back => "Comeback hebat!",
            _ if p.total >= 5 && p.hits == p.total => "Sempurna!",
            _ if p.best >= 8 => "Api tak padam!",
            _ if close => "Menang tipis!",
            _ if led => "Unggul terus!",
            _ if self.duel || p.pct() >= 55 => "Hebat!",
            _ => "Tetap semangat!",
        }
    }
    /// One honest good word for the card of each player, also for the one who lost.
    pub fn praise(&self, i: usize) -> String {
        let (p, foe) = (&self.player[i], &self.player[1 - i]);
        match self.winner() {
            _ if p.best >= 3 && p.best > foe.best => format!("{} kali benar terus!", p.best),
            _ if p.hits > foe.hits => format!("Benar terbanyak: {}", p.hits),
            _ if p.total >= 5 && p.pct() > foe.pct() => format!("Paling teliti: {}%", p.pct()),
            _ if p.best >= 3 => format!("{} kali benar terus", p.best),
            Some(w) if w == i => "Juara!".into(),
            Some(_) => "Ayo balas!".into(),
            None => "Sama kuat!".into(),
        }
    }
    /// Keeps how far each player ever was behind.
    fn trail(&mut self, at: [i32; 2]) {
        for i in 0..2 {
            self.lag[i] = self.lag[i].max(at[1 - i] - at[i])
        }
    }
    /// The player has a question to answer right now.
    pub fn open(&self, i: usize) -> bool {
        self.page == Play
            && self.count <= 0.
            && i < self.n()
            && self.player[i].ready()
            && self.bout.as_ref().is_none_or(|b| b.open(i))
            && self.race.as_ref().is_none_or(|r| r.open(i))
            && (self.quiz.is_none() || self.player[i].chosen.is_none())
    }
    pub fn stage(&self) -> usize {
        if matches!(self.page, Play | Pause | Result | Review) {
            self.player.iter().map(Player::stage).max().unwrap_or(0)
        } else {
            0
        }
    }
    /// Theme for the audio mixer. Listening has none, the words must be heard.
    pub fn song(&self) -> Option<usize> {
        match self.page {
            Home | Grade | Help | Error => Some(0),
            Course => Some(self.tune),
            Farm => Some(2),
            Play | Pause if self.course == LISTEN => None,
            Play | Pause | Hero | Arena | Result | Review if self.mode == ModeKind::Fight => {
                Some(crate::suara::FIGHT)
            }
            Play | Pause | Hero | Arena | Result | Review if self.mode == ModeKind::Race => {
                Some(crate::suara::RACE)
            }
            _ => Some(self.course + 1),
        }
    }
    pub fn goto(&mut self, page: Page) {
        self.page = page;
        // After a round another game comes first, not the same one again.
        self.sel = if page == Result { 3 } else { 0 };
        self.near = (0, f32::NEG_INFINITY);
        if page == Course {
            self.sel = self.lib.last.unwrap_or(0);
            // The map invites with the song of one subject, never the one just played.
            let k = macroquad::rand::gen_range(0, COURSES.len() - 1);
            self.tune = 1 + k + usize::from(k >= self.course)
        }
        // Tarung and Balapan do not have as many places.
        if self.map > self.lands().len() {
            self.map = 0
        }
        self.quiet = 0.;
        self.wait = 0.;
        self.halt = None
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
    /// A solo round belongs to the stick that started it, or picked the kart for it.
    pub fn claim(&mut self, id: u32) {
        if !self.duel && matches!(self.page, Hero | Arena | Play | Farm) {
            self.seats = [Some(id), None]
        }
    }
    /// Everything that can take a side in the lobby.
    pub fn rows(&self) -> Vec<u32> {
        let typist = (self.typed || self.devices.len() < 2).then_some(KEYBOARD);
        self.devices.iter().map(|d| d.0).chain(typist).collect()
    }
    /// Two players on one keyboard. A stick must not get there by accident.
    pub fn shares(&self) -> bool {
        self.typed || self.devices.is_empty()
    }
    pub fn stick(&self, id: u32) -> String {
        match self.devices.iter().position(|d| d.0 == id) {
            Some(k) => format!("Stik {}", k + 1),
            None => "Keyboard".into(),
        }
    }
    pub fn look(&self, id: u32) -> Look {
        match self.devices.iter().find(|d| d.0 == id) {
            None => Look::Keys,
            // A stick made for PlayStation may call itself Xbox, so X in the lobby turns this around.
            Some(d) if sony(&d.1) != self.swap.contains(&id) => Look::Ps,
            _ => Look::Xbox,
        }
    }
    /// Buttons to draw for a player, or for whoever holds the menu.
    pub fn looks(&self, i: Option<usize>) -> Look {
        if self.kb {
            return Look::Keys;
        }
        let known = |id: &u32| *id == KEYBOARD || self.devices.iter().any(|d| d.0 == *id);
        let seat = i.and_then(|i| self.seats[i]);
        match seat
            .or(self.hand.filter(known))
            .or(self.devices.first().map(|d| d.0))
        {
            Some(id) => self.look(id),
            None => Look::Keys,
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
        let fight = self.mode == ModeKind::Fight;
        let quiz = self.mode == ModeKind::Buzz;
        // Both fighters hear one word, so they share the question.
        let both = quiz || fight && self.course == LISTEN;
        let q = if quiz && i == 1 {
            Ok(self.player[0].q.clone())
        } else if both && i == 1 {
            let mut q = self.player[0].q.clone();
            // In another order, or the marked letter next door gives it away.
            let k = macroquad::rand::gen_range(1, 4);
            q.options.rotate_right(k);
            q.correct = (q.correct + k) % 4;
            Ok(q)
        } else {
            self.lib.next(
                self.course,
                // Of two grades the lower one, so both can know the answer.
                if quiz {
                    self.grade[0].min(self.grade[1])
                } else {
                    self.grade[i]
                },
                self.chapter,
                if self.duel && !both { i as u8 + 1 } else { 0 },
                match self.mode {
                    ModeKind::Fight => BRIEF,
                    ModeKind::Race => GLANCE,
                    _ => 0,
                },
            )
        };
        match q {
            Ok(q) => {
                let p = &mut self.player[i];
                p.new_question(q);
                if fight || quiz {
                    (p.cursor, p.boss) = (EMPTY, false)
                }
                if let Some(race) = &mut self.race {
                    p.boss = false;
                    // A word needs time to be heard, and a long question to be read.
                    let heard = if p.q.audio().is_some() { 4. } else { 0. };
                    let read = p.q.size(GLANCE).saturating_sub(GLANCE) as f32 / 14.;
                    race.think[i] = THINK[race.level] + heard + read.min(8.)
                }
                if p.boss {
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
        if !self.duel && self.page != Arena {
            // A new round belongs to whoever presses now, not to the one of the last round.
            self.seats = [None; 2]
        }
        for i in 0..2 {
            // A keyboard has no A, B, X and Y to answer with.
            self.alt[i] &= self.looks(Some(i)) != Look::Keys
        }
        if self.resume {
            self.resume = false;
            self.play_on();
            return;
        }
        if matches!(self.mode, ModeKind::Fight | ModeKind::Race)
            && matches!(self.page, Mode | Level | Lobby | Result)
        {
            self.cast();
            return;
        }
        self.goto(Play);
        self.hush = true;
        self.speaking = None;
        self.remaining = 0.;
        self.player = Default::default();
        self.lag = [0; 2];
        self.bout = (self.mode == ModeKind::Fight).then(Bout::new);
        self.quiz = (self.mode == ModeKind::Buzz).then_some(Quiz {
            asked: 1,
            asks: macroquad::rand::gen_range(*cermat::ASKS.start(), cermat::ASKS.end() + 1),
            left: LIMIT,
        });
        self.race = None;
        self.drive = Default::default();
        if self.mode == ModeKind::Race {
            // Only a test or a preview starts without the page of places.
            if !self.lands().contains(&self.arena) {
                self.arena = self.lands().start
            }
            let seed = macroquad::rand::rand() as u64;
            match Track::load(&self.lib.root, place(self.arena).file) {
                Ok(t) => {
                    self.race = Some(Race::new(t, &self.hero[..self.n()], self.level, seed))
                }
                Err(e) => return self.fail(e),
            }
        }
        for i in 0..self.n() {
            self.player[i] = Player {
                lives: 3,
                time: self.seconds(),
                aid: [self.quiz.is_none() && self.race.is_none(); 3],
                ..Default::default()
            };
            self.next(i);
            if self.page == Error {
                return;
            }
        }
        self.count = 5.;
        self.calm = CALM;
        self.sfx.push("count");
    }
    /// To the page of animals. Alone, the other side is always ready.
    fn cast(&mut self) {
        self.lock = [false, !self.duel];
        self.goto(Hero)
    }
    /// Back into a running round, with a short countdown.
    fn play_on(&mut self) {
        self.goto(Play);
        self.count = self.count.max(3.);
        self.sfx.push("count")
    }
    /// START only asks for a break and the round goes on until then. Pressing again changes
    /// nothing, because children press until something happens.
    pub fn stop(&mut self, who: usize) {
        if self.page != Play || self.halt.is_some() || self.count > 0. {
            return;
        }
        if self.calm > 0. {
            self.sfx.push("no");
            return;
        }
        self.halt = Some((who, HALT));
        self.sfx.push("tick")
    }
    pub fn back(&mut self) {
        match self.page {
            Home => (),
            Result if self.quiet > 0. => (),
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
                } else if matches!(self.mode, ModeKind::Challenge | ModeKind::Race) {
                    self.goto(Level)
                } else {
                    self.goto(Mode)
                }
            }
            Hero if !self.duel => self.goto(Level),
            // Both keep their stick and may change side or grade.
            Hero => {
                self.sure = [false; 2];
                self.kb = false;
                self.goto(Lobby)
            }
            Arena => self.cast(),
            Play => self.interrupt(Pause),
            Pause => self.play_on(),
            Review => self.goto(Result),
            Farm => {
                let open = self.farm.menu.is_some();
                self.farm.menu = (!open).then_some(0)
            }
        }
    }
    /// Whoever opened Panen Buah picks on the left, the next one to press A on the right.
    fn harvest(&mut self, id: u32, seat: Option<usize>, key: Key) {
        let free = self.seats.iter().position(Option::is_none);
        let alone = self.seats == [None; 2];
        match (seat, key, self.farm.menu) {
            (None, Key::A, menu) if free.is_some() && (menu.is_none() || !alone) => {
                self.seats[free.unwrap_or(0)] = Some(id);
                self.sfx.push("ok")
            }
            (None, ..) if !alone => (),
            (_, Key::B | Key::Start | Key::View, _) => self.back(),
            (_, Key::A, Some(k)) => self.activate(7 + k),
            (_, Key::Left | Key::Right, Some(k)) => {
                self.farm.menu = Some(1 - k);
                self.sfx.push("tick")
            }
            (Some(i), _, None) => self.farm.press(i, key),
            _ => (),
        }
    }
    /// Two players on one keyboard have no other stick to go to, and the lobby no way back.
    pub fn swaps(&self) -> bool {
        self.duel && !(self.kb && self.devices.is_empty())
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
                7 => {
                    self.duel = false;
                    self.reset_seats();
                    self.farm = Panen::new();
                    self.goto(Farm)
                }
                _ => (),
            },
            Grade => {
                self.grade[0] = 4 + k as u8;
                self.goto(Course)
            }
            Course => {
                self.course = k;
                self.lib.pick(k);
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
                self.mode = self.modes()[k];
                if matches!(self.mode, ModeKind::Challenge | ModeKind::Race) {
                    self.goto(Level)
                } else {
                    self.start()
                }
            }
            Level => {
                self.level = k;
                self.start()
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
            // A click picks for whoever is still choosing, P1 first.
            Hero if k < CAST && self.lock != [true; 2] => {
                let i = usize::from(self.lock[0]);
                self.pick[i] = k;
                self.settle(i)
            }
            Hero if k >= CAST && self.lock[k - CAST] => self.unlock(k - CAST),
            Hero if k >= CAST => self.settle(k - CAST),
            Arena if self.wait <= 0. => {
                self.map = k;
                self.settle(0)
            }
            Hero | Arena | Play => (),
            Pause => match k {
                0 => self.play_on(),
                1 => self.music = !self.music,
                2 => self.sound = !self.sound,
                3 if !self.swaps() => (),
                3 => {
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
                // In a duel both keep their sticks, so the next round starts at once.
                3 => self.goto(Mode),
                4 => self.goto(Course),
                _ => self.home(),
            },
            Review => self.sel = k.min(self.player[self.review].mistakes.len().saturating_sub(1)),
            Help | Error => self.back(),
            // Bunches from left to right, the house, and the two buttons of its menu.
            Farm => match k {
                0..=5 if self.farm.menu.is_none() => {
                    self.farm.at[k / 3] = k % 3;
                    self.farm.press(k / 3, Key::A)
                }
                6 if self.farm.menu.is_none() => self.back(),
                7 => self.farm.menu = None,
                8 if self.farm.menu.is_some() => self.home(),
                _ => (),
            },
        }
    }
    /// The box under the cursor is final. "Acak" is decided now.
    fn settle(&mut self, i: usize) {
        use macroquad::rand::gen_range;
        self.sfx.push("ok");
        if self.page == Hero {
            self.lock[i] = true;
            self.hero[i] = match self.pick[i] {
                k if k < HEROES.len() => k,
                _ => gen_range(0, HEROES.len()),
            };
            if self.lock == [true; 2] {
                self.wait = 0.9
            }
        } else if self.map > 0 {
            self.arena = self.lands().start + self.map - 1;
            self.wait = 0.4
        } else {
            let lands = self.lands();
            self.arena = gen_range(lands.start, lands.end);
            self.wait = 1. + LAND
        }
    }
    fn unlock(&mut self, i: usize) {
        self.lock[i] = false;
        self.wait = 0.;
        self.sfx.push("tick")
    }
    /// The animal to show for a player. "Acak" stays a secret until it is locked.
    pub fn seen(&self, i: usize) -> Option<usize> {
        if self.lock[i] {
            Some(self.hero[i])
        } else {
            Some(self.pick[i]).filter(|&k| k < HEROES.len())
        }
    }
    /// The place box that shines. "Acak" hops around, slower and slower, until it lands.
    pub fn glow(&self) -> usize {
        if self.page != Arena || self.map > 0 || self.wait <= 0. {
            return self.map;
        }
        let left = (self.wait - LAND).max(0.);
        let lands = self.lands();
        1 + (self.arena - lands.start + 7 * (left * left * 12.).ceil() as usize) % lands.len()
    }
    /// Steering on the two picking pages.
    fn choose(&mut self, i: usize, key: Key) {
        use Key::*;
        let back = matches!(key, B | View);
        // With one keyboard P1 picks first, and going back undoes the last pick.
        let i = if self.kb {
            usize::from(self.lock[usize::from(back)])
        } else {
            i
        };
        let hero = self.page == Hero;
        if back && hero && self.lock[i] {
            self.unlock(i)
        } else if if hero { self.lock[i] } else { self.wait > 0. } {
            // Already chosen.
        } else if back {
            self.back()
        } else if matches!(key, A | Start) {
            self.settle(i)
        } else {
            let lands = self.lands().len() + 1;
            let (at, n) = if hero {
                (&mut self.pick[i], CAST)
            } else {
                (&mut self.map, lands)
            };
            let boxes = grid(n, if hero { n / 2 } else { cols(n) });
            let to = match key {
                Lb => Some((*at + n - 1) % n),
                Rb => Some((*at + 1) % n),
                _ => toward(&boxes, boxes[*at].1, key),
            };
            if let Some(k) = to {
                *at = k;
                self.sfx.push("tick")
            }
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
                if self.duel && matches!(self.page, Hero | Arena | Play | Pause) {
                    self.resume = matches!(self.page, Play | Pause);
                    self.interrupt(Lobby)
                } else if self.page == Play {
                    self.interrupt(Pause)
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
        self.typed = true;
        if matches!(self.page, Lobby | Farm) || self.seats.contains(&Some(KEYBOARD)) {
            self.pads(vec![(KEYBOARD, key)])
        } else if !self.outsider(KEYBOARD) {
            self.hand = Some(KEYBOARD);
            let free = self.wait <= 0.;
            self.key(0, key);
            if free {
                self.claim(KEYBOARD)
            }
        }
    }
    pub fn pads(&mut self, events: Vec<(u32, Key)>) {
        if let Some(e) = events.last() {
            self.hand = Some(e.0)
        }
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
                let key = key.lean();
                let before = self.ping.replace((id, key));
                let last = before.filter(|p| p.0 == id).map(|p| p.1);
                let side = |key| match key {
                    Key::Left | Key::Lb => Some(0),
                    Key::Right | Key::Rb => Some(1),
                    _ => None,
                };
                // The buttons below only serve an empty lobby or a stopped duel.
                // Up and Down pick a grade before a duel, so they may not end one before A.
                let steers =
                    self.seats == [None; 2] || self.resume && seat.is_some_and(|i| self.sure[i]);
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
                    (_, Key::X) if seat.is_none_or(|i| !self.sure[i]) => {
                        if !self.swap.remove(&id) {
                            self.swap.insert(id);
                        }
                        self.sfx.push("tick")
                    }
                    (_, Key::Up | Key::Down) if steers => {
                        let row = [(0, true), (10, self.resume), (3, !self.resume && self.shares()), (2, true)];
                        let row: Vec<_> = row.iter().filter(|b| b.1).map(|b| b.0).collect();
                        let at = row.iter().position(|&k| k == self.sel).unwrap_or(0);
                        let step = if key == Key::Up { row.len() - 1 } else { 1 };
                        self.sel = row[(at + step) % row.len()];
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
            if initial == Farm {
                self.harvest(id, seat, key.lean());
                continue;
            }
            if self.outsider(id) {
                // Alone, the owner may be a keyboard nobody holds or a stick with an empty
                // battery. START of any other stick stops the round and takes it over.
                if self.duel || key != Key::Start {
                    continue;
                }
                if initial == Play {
                    self.stop(0);
                    continue;
                }
            }
            // START still pauses, so a stick can always reach the menu.
            if initial == Play && self.kb && key != Key::Start {
                continue;
            }
            let i = seat.unwrap_or(0);
            self.last[i] = Some(key);
            // Nothing is left to pick while the next page is on its way.
            let free = self.wait <= 0.;
            self.key(i, key);
            if free {
                self.claim(id)
            }
        }
    }
    pub fn key(&mut self, i: usize, key: Key) {
        use Key::*;
        if self.quiet > 0. {
            return;
        }
        if matches!(self.page, Hero | Arena) {
            self.choose(i, key);
            return;
        }
        if self.page == Play {
            // Only START pauses. B is an answer, and BACK sits right beside START.
            if key == Start {
                self.stop(i);
                return;
            }
            if !self.open(i) {
                return;
            }
            if self.race.is_some() {
                // The wheel, the gas and an Enter for the weapon are no answers.
                let direct = self.direct(i);
                let fresh = key == A && !self.player[i].moved;
                if self.kb || direct && !matches!(key, A | B | X | Y) || !direct && fresh {
                    return;
                }
            }
            // Some sticks never send LB, RB or LT. Direction and A must be enough.
            if let (A, Some(k)) = (key, self.player[i].aim) {
                self.help(i, k);
                return;
            }
            // Tarung lays the answers out in rows, the others in one column.
            let wide = if self.bout.is_some() { self.wide(i) } else { 1 };
            // Only two by two is there something at an angle.
            let slant = key != key.lean() && wide == 2 && self.player[i].aim.is_none();
            let key = if slant { key } else { key.lean() };
            match key {
                Left | Up | Right | Down => {
                    let row = self.offers(i);
                    let fight = self.bout.is_some();
                    let p = &mut self.player[i];
                    p.moved = true;
                    self.sfx.push("tick");
                    let back = matches!(key, Left | Up);
                    // The help stands above the answers in Tarung, below them elsewhere.
                    let mut free = (0..4).filter(|k| !p.hidden.contains(k));
                    let (gate, edge) = if fight {
                        (Up, free.next())
                    } else {
                        (Down, free.next_back())
                    };
                    let mut fresh = p.cursor == EMPTY;
                    if let Some(at) = row.iter().position(|&k| p.aim == Some(k)) {
                        // Left and right walk along the help, up and down leave it.
                        let step = if key == Left { row.len() - 1 } else { 1 };
                        if matches!(key, Left | Right) {
                            p.aim = Some(row[(at + step) % row.len()]);
                            return;
                        }
                        p.aim = None;
                        if fight {
                            return;
                        }
                        fresh = true
                    } else if key == gate
                        && edge.map(|k| k / wide) == Some(p.cursor / wide)
                        && !row.is_empty()
                    {
                        p.aim = Some(row[0]);
                        return;
                    }
                    if fresh {
                        p.cursor = if back { 0 } else { 3 }
                    }
                    let c = p.cursor;
                    if fight && !fresh && (wide == 2 || matches!(key, Up | Down)) {
                        let mut seen = grid(4, wide);
                        let from = seen[c].1;
                        seen.retain(|s| !p.hidden.contains(&s.0));
                        p.cursor = toward(&seen, from, key).unwrap_or(c);
                        return;
                    }
                    let path = [1, 2, 3, 4].map(|n| (c + if back { 4 - n } else { n }) % 4);
                    let free = path.into_iter().find(|k| !p.hidden.contains(k));
                    p.cursor = free.unwrap_or(c)
                }
                _ if slant => {
                    let p = &mut self.player[i];
                    let mut seen = grid(4, 2);
                    // From nothing it goes straight to that corner.
                    let from = seen.get(p.cursor).map_or((0.5, 0.5), |s| s.1);
                    seen.retain(|s| !p.hidden.contains(&s.0));
                    if let Some(k) = toward(&seen, from, key) {
                        (p.cursor, p.moved) = (k, true);
                        self.sfx.push("tick")
                    }
                }
                // After steering, A confirms the highlighted choice.
                A | B | X | Y if self.direct(i) && !(key == A && self.player[i].moved) => self.answer(
                    i,
                    Some(
                        self.looks(Some(i)).order()[match key {
                            A => 0,
                            B => 1,
                            X => 2,
                            _ => 3,
                        }],
                    ),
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
        let spots = self.spots();
        let Some(at) = spots.iter().position(|s| s.0 == self.sel) else {
            return;
        };
        // "Keluar" stands behind "Layar penuh". A sloppy push may not land on it.
        let key = if self.page == Home && matches!(key, UpRight | RightUp) {
            key.lean()
        } else {
            key
        };
        let line = matches!(self.page, Grade | Mode | Level | Book | Review);
        let to = match if line { key.lean() } else { key } {
            Lb => Some(at + spots.len() - 1),
            Rb => Some(at + 1),
            Left | Up if line => Some(at + spots.len() - 1),
            Right | Down if line => Some(at + 1),
            _ => None,
        };
        let to = match to {
            Some(n) => Some(spots[n % spots.len()].0),
            None => toward(&spots, spots[at].1, key),
        };
        if let Some(k) = to {
            self.sel = k;
            self.sfx.push("tick")
        }
    }
    /// What the stick can reach on a menu page.
    fn spots(&self) -> Vec<Spot> {
        let mut all = match self.page {
            Home => {
                // 5 and 6 stand far above the others, in the corner of the screen.
                let (x, y) = (
                    [0., 0., 0., -0.5, 0.5, 0.1, 0.9, 0.],
                    [0., 1., 3., 4., 4., -2.5, -2.5, 2.],
                );
                (0..8).map(|k| (k, (x[k], y[k]))).collect()
            }
            Course => (0..SPOTS.len())
                .map(|k| (k, (SPOTS[k].0, -SPOTS[k].1)))
                .collect(),
            Mode => grid(self.modes().len(), 9),
            Grade | Level => grid(3, 3),
            Chapter => grid(7, 3),
            Book => grid(9, 9),
            Pause => grid(6, 3),
            Result => {
                let row = [0, 3, 4, 5].into_iter().zip(0..);
                let row = row.map(|(k, x)| (k, (x as f32, 1.)));
                row.chain([(1, (0.54, 0.)), (2, (2.46, 0.))]).collect()
            }
            Review => grid(self.player[self.review].mistakes.len().max(1), 9),
            _ => vec![],
        };
        match self.page {
            // The last chapter stands in the middle.
            Chapter => all[6].1 .0 = 1.,
            Pause if !self.swaps() => {
                all.remove(3);
            }
            Result if !self.duel => {
                all.pop();
                all[4].1 .0 = 1.5
            }
            _ => (),
        }
        all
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
        } else if self.looks(Some(i)) == Look::Ps {
            ["L1", "R1", "L2"]
        } else {
            ["LB", "RB", "LT"]
        }
    }
    pub fn help(&mut self, i: usize, k: usize) {
        if !self.open(i) {
            return;
        }
        let p = &mut self.player[i];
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
        if !self.open(i) {
            return;
        }
        let p = &mut self.player[i];
        if ans.is_some_and(|a| a > 3 || p.hidden.contains(&a)) {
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
        (p.since, p.press, p.was) = (0., ans.unwrap_or(0), heat(p.streak));
        let right = ans == Some(p.q.correct);
        if right {
            p.hits += 1;
            p.streak += 1;
            p.best = p.best.max(p.streak);
            let combo = p.streak % 5 == 0 && self.quiz.is_none();
            p.gain = match (&self.quiz, p.boss) {
                (Some(_), _) => cermat::WIN,
                (_, true) => 500,
                _ => 100,
            } + if combo { 250 } else { 0 };
            p.score += p.gain;
            p.bosses += usize::from(p.boss);
            if self.mode == ModeKind::Challenge {
                p.time += 1.
            }
            p.feedback = 0.33;
            // The fight and the race cheer in their own way.
            let calm = self.bout.is_none() && self.race.is_none();
            if p.boss || combo || calm && p.lit().is_some() {
                p.cheer = 1.3;
                self.sfx.push("end")
            } else {
                self.sfx.push("ok")
            }
        } else {
            p.mistakes.push((p.q.clone(), ans));
            p.streak = 0;
            if self.quiz.is_some() {
                p.score -= cermat::LOSS
            }
            if self.mode == ModeKind::Challenge {
                p.time = (p.time - 3.).max(0.)
            }
            if self.mode == ModeKind::Survival {
                p.lives -= 1
            }
            p.feedback = if ans.is_some() { 0.62 } else { 0.075 };
            self.sfx.push("no");
        }
        // The model needs time to show why.
        if p.q.visual["peraga"].is_object() {
            p.feedback = crate::peraga::SHOW
        }
        if let Some(b) = &mut self.bout {
            // The fight shows the result by itself.
            (p.feedback, p.cheer) = (0., 0.);
            b.lock(i, right);
            if b.phase != Phase::Ask && self.speaking.take().is_some() {
                self.hush = true
            }
        }
        if let Some(race) = &mut self.race {
            // Time to read why, while the kart is in pieces anyway.
            (p.feedback, p.cheer) = (if right { CHEER } else { LESSON }, 0.);
            race.reply(i, right)
        }
        if self.bout.is_none() && self.race.is_none() {
            self.trail([0, 1].map(|i| self.player[i].score))
        }
        if let Some(quiz) = &mut self.quiz {
            self.player[i].feedback = 0.;
            let foe = &mut self.player[1 - i];
            if right || foe.chosen.is_some() {
                self.reveal();
                return;
            }
            // Only that it was wrong is said. The other one now has a turn without a race.
            quiz.left = cermat::TURN;
            foe.hidden.extend(ans);
            if Some(foe.cursor) == ans {
                foe.cursor = EMPTY
            }
        }
    }
    fn reveal(&mut self) {
        for p in &mut self.player {
            p.feedback = cermat::SHOW
        }
        if self.speaking.take().is_some() {
            self.hush = true
        }
    }
    /// One clock for both. Who stays silent gains and loses nothing.
    fn buzz(&mut self, dt: f32) {
        let Some(quiz) = &mut self.quiz else { return };
        if self.player[0].feedback > 0. {
            for p in &mut self.player {
                p.feedback -= dt
            }
            if self.player[0].feedback > 0. {
                return;
            }
            if quiz.asked == quiz.asks {
                self.finish();
                return;
            }
            quiz.asked += 1;
            quiz.left = LIMIT;
            self.next(0);
            self.next(1);
            return;
        }
        let shown = quiz.left.ceil();
        quiz.left = (quiz.left - dt).max(0.);
        if quiz.left.ceil() < shown && (1. ..=5.).contains(&quiz.left.ceil()) {
            self.sfx.push("detik")
        }
        for p in &mut self.player {
            p.delay -= dt
        }
        if quiz.left <= 0. {
            self.sfx.push("no");
            self.reveal()
        }
    }
    pub fn finish(&mut self) {
        self.hush = true;
        self.speaking = None;
        for i in 0..self.n() {
            let race = self.race.as_ref();
            if race.is_some_and(|r| r.of(i).is_some_and(|k| r.karts[k].done.is_some())) {
                self.player[i].score += PRIZE[self.rank(i)]
            }
        }
        self.interrupt(Result);
        self.quiet = WAKE;
        self.sfx.push("end");
        if self.player.iter().any(|p| p.hits > 0) {
            self.party = 3.6;
            self.sfx.push("clap")
        }
    }
    pub fn advance(&mut self, dt: f32) {
        self.quiet = (self.quiet - dt).max(0.);
        self.party = (self.party - dt).max(0.);
        if self.page == Farm {
            self.farm.advance(dt);
            self.sfx.append(&mut self.farm.sfx)
        }
        if self.page == Course {
            if self.near.0 != self.sel {
                self.near = (self.sel, 0.)
            }
            self.near.1 += dt;
            if self.near.1 > 0.5 {
                self.tune = self.near.0 + 1
            }
        }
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
        if matches!(self.page, Hero | Arena) && self.wait > 0. {
            let was = self.glow();
            self.wait = (self.wait - dt).max(0.);
            if self.wait <= 0. {
                if self.page == Hero {
                    self.goto(Arena)
                } else {
                    self.start()
                }
            } else if self.glow() != was {
                self.sfx.push("tick")
            }
            return;
        }
        if self.page != Play {
            return;
        }
        if self.count > 0. {
            let shown = self.count.ceil();
            self.count = (self.count - dt).max(0.);
            if let Some(race) = &mut self.race {
                race.rev(self.drive, dt)
            }
            if self.count.ceil() < shown {
                self.sfx.push(if self.count > 0. { "count" } else { "go" })
            }
            return;
        }
        self.calm = (self.calm - dt).max(0.);
        for p in &mut self.player {
            p.since += dt
        }
        if let Some((_, left)) = &mut self.halt {
            let shown = left.ceil();
            *left -= dt;
            if *left <= 0. {
                self.back();
                return;
            }
            if left.ceil() < shown {
                self.sfx.push("tick")
            }
        }
        self.remaining -= dt;
        if self.remaining <= 0. && self.speaking.take().is_some() {
            if let Some(b) = &mut self.bout {
                b.wait = false
            }
        }
        if self.bout.is_some() {
            self.fight(dt);
            return;
        }
        if self.quiz.is_some() {
            self.buzz(dt);
            return;
        }
        if self.race.is_some() {
            self.dash(dt);
            return;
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
    /// Tarung moves both players through the same phases.
    fn fight(&mut self, dt: f32) {
        let Some(b) = &self.bout else { return };
        if b.done() {
            self.finish();
            return;
        }
        let (ask, wait) = (b.phase == Phase::Ask, b.wait);
        let mut held = false;
        for i in 0..2 {
            let open = self.open(i);
            let p = &mut self.player[i];
            if ask {
                p.delay -= dt
            }
            if open && !wait && p.freeze > 0. {
                p.freeze -= dt;
                held = true
            }
        }
        if self.bout.as_mut().is_some_and(|b| b.advance(dt, held)) {
            // The first question was already drawn from the bank at the start.
            if self.player[0].total > 0 {
                self.next(0);
                self.next(1)
            }
            let wait = self.player[0].q.audio().is_some();
            self.bout.iter_mut().for_each(|b| b.wait = wait)
        }
        if let Some(health) = self.bout.as_ref().map(|b| b.side.map(|s| s.hp)) {
            self.trail(health)
        }
        if let Some(b) = self.bout.as_ref().filter(|b| b.phase == Phase::Ask) {
            let now = b.left.ceil();
            if now != self.beat && (1. ..=5.).contains(&now) {
                self.sfx.push("detik")
            }
            self.beat = now
        }
        for i in 0..2 {
            if self.bout.as_ref().is_some_and(|b| b.late(i)) {
                self.answer(i, None)
            }
        }
    }
    /// The karts drive on their own. Here only the questions follow them.
    fn dash(&mut self, dt: f32) {
        let Some(race) = &mut self.race else { return };
        let left = |r: &Race, i| r.asks(i).map_or(9., |q| q.left.ceil());
        let was = [0, 1].map(|i| left(race, i));
        race.advance(self.drive, dt);
        if race.over() {
            self.finish();
            return;
        }
        for (i, was) in was.into_iter().enumerate().take(self.n()) {
            let Some(race) = &self.race else { return };
            let (asks, late, now) = (race.asks(i).is_some(), race.late(i), left(race, i));
            // Everybody starts in the middle of the crowd, so the first lap does not count.
            if race.of(i).is_some_and(|k| race.lap(k) > 0) {
                self.lag[i] = self.lag[i].max(self.rank(i) as i32)
            }
            if now < was && now <= 3. && now > 0. {
                self.sfx.push("detik")
            }
            let p = &mut self.player[i];
            if p.feedback > 0. {
                p.feedback -= dt;
                if p.feedback <= 0. || asks {
                    p.feedback = 0.;
                    self.next(i)
                }
            } else if asks {
                p.delay -= dt
            }
            if late {
                self.answer(i, None)
            }
        }
    }
    pub fn cue(&mut self) -> Option<(usize, PathBuf)> {
        if self.remaining > 0. {
            return None;
        }
        let i = (0..self.n())
            .filter(|&i| {
                let p = &self.player[i];
                self.open(i) && p.delay <= 0. && p.q.audio().is_some()
            })
            .min_by(|&a, &b| self.player[a].delay.total_cmp(&self.player[b].delay))?;
        self.player[i].delay = 3.6;
        let path = audio_path(&self.lib.root, self.player[i].q.audio()?);
        let who = if self.bout.is_some() || self.quiz.is_some() {
            self.player[1 - i].delay = 3.6;
            2
        } else {
            i
        };
        self.speaking = Some(who);
        Some((who, path))
    }
}
