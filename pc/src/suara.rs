//! Native stereo mixer, single Windows output and sample clock. No system
//! volume changes. The game only posts commands, never waits on playback.
use crate::bank::{shuffle, COURSES};
use std::{
    collections::{HashMap, VecDeque},
    f32::consts::TAU,
    ffi::c_void,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU32, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
        Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
const RATE: u32 = 44100;
const VOICE: u32 = RATE / 2; // Listening clips
const FRAMES: usize = 882; // 20 ms
const BLOCKS: usize = 3;
const BPM: [f64; 3] = [82., 84., 92.];
/// The whole mix, loud enough for a television across the room.
const LOUD: f32 = 2.5;
/// No sample gets above this.
const TOP: f32 = 0.94;
/// Music sits well below the effects and the spoken words.
const MUSIC: f32 = 0.14;
/// Spoken words, on the speaker's own side and on the other one.
const WORD: [f32; 2] = [0.6, 0.49];
/// Fight effects at full level, about as loud as the answer chimes.
const HIT: f32 = 0.42;
/// A toy motor at full gain, well below the music. Two motors never add up to more than twice this.
const MOTOR: f32 = 0.013;
/// Loudest sum of all fight effects. Leaves room for music and chimes.
const HITS_MAX: f32 = 0.6;
type Clip = Arc<[i16]>;
/// Every song file runs at 92 beats a minute, starts on a beat and lasts whole bars, so
/// two of them always meet in step. The release packages carry the files. A build
/// without them plays the synthesized tunes below.
const BEAT: usize = RATE as usize * 60 / 92;
/// Frames from one song into the next: one bar.
const FADE: usize = 4 * BEAT;
/// Themes: 0 is the menu, then the subjects in order, then the fight and the race. The race
/// runs at 138 beats a minute, three beats on two of the others, so it still meets them in step.
pub const FIGHT: usize = COURSES.len() + 1;
pub const RACE: usize = FIGHT + 1;
fn folder(theme: usize) -> &'static str {
    match theme {
        0 => "menu",
        FIGHT => "tarung",
        RACE => "balap",
        _ => COURSES[theme - 1].0,
    }
}
/// The files of one theme in random order. A song returns only after all the others.
#[derive(Clone, Default)]
struct Bag {
    left: Vec<PathBuf>,
    last: PathBuf,
}
impl Bag {
    fn draw(&mut self, music: &Path, theme: usize) -> Option<PathBuf> {
        if self.left.is_empty() {
            let list = |name: &str| -> Vec<PathBuf> {
                let files = std::fs::read_dir(music.join(name)).into_iter().flatten();
                let files = files.flatten().map(|f| f.path());
                files
                    .filter(|f| f.extension().is_some_and(|e| e == "ogg"))
                    .collect()
            };
            self.left = list(folder(theme));
            if self.left.is_empty() {
                self.left = list("menu")
            }
            shuffle(&mut self.left);
            if self.left.last() == Some(&self.last) {
                self.left.rotate_right(1)
            }
        }
        self.last = self.left.pop()?;
        Some(self.last.clone())
    }
}
/// One song, decoded packet by packet while it plays.
struct Track {
    theme: usize,
    packets: Box<dyn Iterator<Item = Vec<i16>> + Send>,
    part: Vec<i16>,
    at: usize,
    frame: usize,
    end: usize,
}
impl Track {
    fn open(theme: usize, path: &Path) -> Option<Self> {
        let bytes = std::fs::read(path).ok()?;
        // The last page of the file knows the length.
        let page = bytes.windows(4).rposition(|w| w == b"OggS")?;
        let end = u64::from_le_bytes(bytes.get(page + 6..page + 14)?.try_into().ok()?);
        let packets = Box::new(packets(std::io::Cursor::new(bytes))?);
        Some(Self::new(theme, packets, end as usize))
    }
    fn new(theme: usize, packets: Box<dyn Iterator<Item = Vec<i16>> + Send>, end: usize) -> Self {
        Self {
            theme,
            packets,
            part: vec![],
            at: 0,
            frame: 0,
            end,
        }
    }
    fn next(&mut self) -> Option<[f32; 2]> {
        while self.at + 1 >= self.part.len() {
            (self.part, self.at) = (self.packets.next()?, 0)
        }
        let out = [self.part[self.at], self.part[self.at + 1]];
        self.at += 2;
        self.frame += 1;
        Some(out.map(|s| s as f32 / 32768.))
    }
}
/// Fight and race effects and their level. musik/laga/<name>.ogg replaces the drawn sound.
const HITS: [(&str, f32); 41] = [
    ("pukul1", 0.85),
    ("pukul2", 0.85),
    ("pukul3", 0.8),
    ("ayun", 0.4),
    ("ekor", 0.8),
    ("lompat", 0.5),
    ("hentak", 0.95),
    ("seruduk", 0.9),
    ("lidah", 0.55),
    ("hindar", 0.5),
    ("bentrok", 0.7),
    ("jatuh", 0.8),
    ("pusing", 0.4),
    ("peluit", 0.45),
    ("tenaga", 0.5),
    ("pamungkas", 1.),
    ("gong", 0.75),
    ("sorak", 0.6),
    ("ko", 1.),
    ("detik", 0.45),
    ("kesal", 0.6),
    ("menang", 0.8),
    ("telur", 0.7),
    ("durian", 0.9),
    ("pasir", 0.5),
    ("auman", 0.65),
    ("trompet", 0.5),
    ("air", 0.5),
    ("angin", 0.5),
    ("gas", 0.5),
    ("selip", 0.3),
    ("gelinding", 0.5),
    ("dor", 0.8),
    ("kena", 0.7),
    ("perisai", 0.5),
    ("petir", 0.7),
    ("undi", 0.4),
    ("lampu", 0.55),
    ("putaran", 0.5),
    ("slow", 0.5),
    ("normal", 0.5),
];
/// What the game last asked of each motor, gain and rpm in 16 bits each. The mixer takes it out.
type Throttle = Arc<[AtomicU32; 2]>;
/// Nothing asked since the mixer last looked.
const IDLE: u32 = u32::MAX;

#[derive(Clone, Copy, PartialEq)]
struct Settings {
    song: usize,
    music: bool,
    effects: bool,
    paused: bool,
}
impl Settings {
    /// Synthesized tune: menu, subject or fight.
    fn mood(&self) -> usize {
        match self.song {
            0 => 0,
            FIGHT | RACE => 2,
            _ => 1,
        }
    }
}
enum Message {
    Set(Settings),
    Effect(Effect),
    Word(Clip, usize),
    Song(Track),
    Hit(usize, Clip),
    Hush,
    Stop,
}
#[derive(Clone, Copy)]
enum Effect {
    Ok,
    No,
    Go,
    Boss,
    End,
    Tick,
    Count,
    Clap,
    Hit(usize),
}

pub struct Audio {
    tx: Sender<Message>,
    worker: Option<JoinHandle<()>>,
    settings: Settings,
    clips: HashMap<PathBuf, Clip>,
    throttle: Throttle,
}
impl Audio {
    pub fn new(root: &Path) -> Self {
        let (tx, rx) = mpsc::channel();
        let music = root.join("musik");
        let hits = music.join("laga");
        let (ask, asked) = mpsc::channel();
        let ask = Bag::default().draw(&music, 0).map(|_| ask);
        let settings = Settings {
            song: 0,
            music: false,
            effects: false,
            paused: true,
        };
        let mixer = Mixer::new(settings, ask);
        let throttle = mixer.throttle.clone();
        let worker = thread::Builder::new()
            .name("Suara".into())
            .spawn(move || run(rx, mixer))
            .ok();
        let load = tx.clone();
        thread::spawn(move || {
            for k in 0..HITS.len() {
                let _ = load.send(Message::Hit(k, hit(&hits, k)));
            }
        });
        let load = tx.clone();
        thread::spawn(move || {
            let mut bags = vec![Bag::default(); RACE + 1];
            for theme in asked {
                let files = std::iter::from_fn(|| bags[theme].draw(&music, theme));
                // Skips a broken file, gives up when nothing opens.
                if let Some(t) = files.take(9).find_map(|f| Track::open(theme, &f)) {
                    let _ = load.send(Message::Song(t));
                }
            }
        });
        Self {
            tx,
            worker,
            settings,
            clips: HashMap::new(),
            throttle,
        }
    }
    /// Motor of kart 0 or 1, rpm and gain 0 to 1. Call it every frame. It fades out by itself
    /// a quarter of a second after the last call.
    pub fn engine(&self, k: usize, rpm: f32, gain: f32) {
        if let Some(t) = self.throttle.get(k) {
            press(t, rpm, gain)
        }
    }
    pub fn set(&mut self, song: usize, musik: bool, efek: bool, jeda: bool) {
        let next = Settings {
            song,
            music: musik,
            effects: efek,
            paused: jeda,
        };
        if next != self.settings {
            self.settings = next;
            let _ = self.tx.send(Message::Set(next));
        }
    }
    pub fn sfx(&mut self, name: &str) {
        if !self.settings.effects || self.settings.paused {
            return;
        }
        let effect = match name {
            "ok" => Effect::Ok,
            "no" => Effect::No,
            "go" => Effect::Go,
            "boss" => Effect::Boss,
            "end" => Effect::End,
            "tick" => Effect::Tick,
            "count" => Effect::Count,
            "clap" => Effect::Clap,
            _ => match HITS.iter().position(|h| h.0 == name) {
                Some(k) => Effect::Hit(k),
                None => return,
            },
        };
        let _ = self.tx.send(Message::Effect(effect));
    }
    /// Return clip duration, excluding time queued behind another player.
    /// Local mono speech assets are small. Cache once, share samples with worker.
    pub fn word(&mut self, path: &Path, seat: usize) -> f32 {
        if self.settings.paused {
            return 0.;
        }
        let clip = if let Some(clip) = self.clips.get(path) {
            clip.clone()
        } else {
            if !std::fs::metadata(path).is_ok_and(|m| m.len() <= 2_000_000) {
                return 0.;
            }
            let Some(clip) = std::fs::read(path).ok().and_then(|b| wav(&b)) else {
                return 0.;
            };
            if self.clips.len() >= 128 {
                self.clips.clear();
            }
            self.clips.insert(path.to_path_buf(), clip.clone());
            clip
        };
        let duration = clip.len() as f32 / VOICE as f32;
        if self.tx.send(Message::Word(clip, seat)).is_err() {
            0.
        } else {
            duration
        }
    }
    pub fn hush(&mut self) {
        let _ = self.tx.send(Message::Hush);
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        let _ = self.tx.send(Message::Stop);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
/// Interleaved stereo at RATE. Anything else would play at the wrong speed.
fn packets<R>(file: R) -> Option<impl Iterator<Item = Vec<i16>>>
where
    R: std::io::Read + std::io::Seek,
{
    let mut ogg = lewton::inside_ogg::OggStreamReader::new(file).ok()?;
    let head = &ogg.ident_hdr;
    let fits = (head.audio_sample_rate, head.audio_channels) == (RATE, 2);
    fits.then(|| std::iter::from_fn(move || ogg.read_dec_packet_itl().ok()?))
}
fn song(path: &Path) -> Option<Clip> {
    let file = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    let all: Vec<_> = packets(file)?.flatten().collect();
    (!all.is_empty()).then(|| all.into())
}
fn hit(dir: &Path, k: usize) -> Clip {
    song(&dir.join(format!("{}.ogg", HITS[k].0))).unwrap_or_else(|| draw(&strokes(HITS[k].0)))
}
#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Thud,
    Snap,
    Air,
    Ding,
    Glide,
    Boing,
    Horn,
    Mutter,
}
/// Tone, start and length in seconds, first and last Hz, gain.
type Stroke = (Tone, f32, f32, f32, f32, f32);
/// Cartoon sounds, padded on purpose. Nothing here may sound like pain.
fn strokes(name: &str) -> Vec<Stroke> {
    use Tone::*;
    let bump = |at: f32, g: f32| {
        [
            (Thud, at, 0.34, 230., 76., g),
            (Snap, at, 0.09, 620., 260., 0.4 * g),
        ]
    };
    let bells = |at: f32, gap: f32, len: f32, g: f32, notes: &'static [f32]| {
        (0..notes.len()).map(move |i| (Ding, at + i as f32 * gap, len, notes[i], notes[i], g))
    };
    let boom = [
        (Thud, 0., 0.75, 260., 62., 1.2),
        (Snap, 0., 0.22, 700., 220., 0.5),
    ];
    match name {
        "pukul1" => vec![
            (Thud, 0., 0.24, 290., 88., 1.),
            (Snap, 0., 0.06, 900., 420., 0.5),
            (Boing, 0.04, 0.2, 250., 180., 0.25),
        ],
        "pukul2" => vec![
            (Thud, 0., 0.28, 230., 78., 1.),
            (Snap, 0., 0.08, 520., 260., 0.5),
            (Glide, 0.05, 0.08, 330., 880., 0.3),
        ],
        "pukul3" => vec![
            (Thud, 0., 0.2, 330., 110., 0.9),
            (Glide, 0., 0.13, 460., 330., 0.5),
            (Glide, 0.09, 0.11, 880., 1320., 0.16),
        ],
        "ayun" => vec![(Air, 0., 0.3, 450., 1700., 1.)],
        "ekor" => {
            let mut v = vec![
                (Air, 0., 0.5, 240., 1000., 0.9),
                (Air, 0.14, 0.42, 900., 300., 0.6),
            ];
            v.extend(bump(0.42, 0.7));
            v
        }
        "lompat" => vec![(Boing, 0., 0.42, 210., 640., 1.)],
        "hentak" => {
            let mut v = vec![
                (Thud, 0., 0.5, 220., 62., 1.),
                (Snap, 0., 0.16, 420., 180., 0.5),
            ];
            // Pebbles settle, each one later and quieter.
            v.extend((0..8).map(|i| {
                let i = i as f32;
                let hz = 1900. + i * 617. % 1300.;
                (
                    Snap,
                    0.15 + i * (0.045 + i * 0.006),
                    0.035,
                    hz,
                    hz,
                    0.4 / (1. + i * 0.35),
                )
            }));
            v
        }
        "seruduk" => {
            // Hooves speed up toward the bump.
            let mut v: Vec<Stroke> = (0..9)
                .flat_map(|i| {
                    let i = i as f32;
                    let at = i * (0.165 - i * 0.0075);
                    let g = 0.28 + i * 0.03;
                    [
                        (Thud, at, 0.09, 230., 110., g),
                        (Snap, at, 0.03, 800., 500., 0.6 * g),
                    ]
                })
                .collect();
            v.extend(bump(1., 1.));
            v.push((Boing, 1.06, 0.26, 190., 130., 0.25));
            v
        }
        "lidah" => vec![
            (Glide, 0., 0.16, 280., 1250., 0.7),
            (Glide, 0.17, 0.09, 1300., 480., 0.6),
            (Snap, 0.25, 0.05, 1500., 800., 0.6),
            (Thud, 0.25, 0.09, 420., 210., 0.5),
        ],
        "hindar" => {
            let mut v = vec![(Air, 0., 0.28, 700., 3000., 0.7)];
            v.extend(bells(0.2, 0.07, 0.4, 0.3, &[1568., 2093.]));
            v
        }
        "bentrok" => {
            let mut v = vec![
                (Thud, 0., 0.14, 330., 130., 0.7),
                (Glide, 0., 0.05, 760., 620., 0.6),
                (Snap, 0., 0.05, 1700., 1000., 0.4),
            ];
            v.extend(bells(0.01, 0.05, 0.8, 0.3, &[1047., 1319., 1568.]));
            v
        }
        "jatuh" => {
            let mut v = vec![(Boing, 0.05, 0.28, 170., 120., 0.25)];
            v.extend(bump(0., 1.));
            v.extend(bump(0.38, 0.45));
            v.extend(bump(0.63, 0.2));
            v
        }
        "pusing" => {
            let mut v: Vec<Stroke> = [0., 0.11, 0.62, 0.73, 1.24, 1.35]
                .map(|at| (Glide, at, 0.07, 1900., 2600., 0.3))
                .into();
            v.extend(bells(0., 0.21, 0.5, 0.35, &PUSING));
            v
        }
        "peluit" => vec![(Glide, 0., 0.95, 1450., 380., 1.)],
        "tenaga" => {
            let mut v = vec![
                (Air, 0., 1.1, 400., 2600., 0.18),
                (Glide, 0., 0.95, 262., 523., 0.25),
            ];
            v.extend(bells(0., 0.13, 0.6, 0.5, &NAIK));
            v
        }
        "pamungkas" => {
            let mut v = vec![
                (Air, 0., 0.95, 300., 3000., 0.35),
                (Glide, 0., 0.9, 196., 784., 0.35),
                (Thud, 0.95, 0.7, 250., 60., 1.3),
                (Snap, 0.95, 0.25, 700., 220., 0.6),
            ];
            v.extend(bells(0., 0.13, 0.4, 0.3, &NAIK));
            v.extend(bells(1.02, 0.11, 0.8, 0.34, &PUSING));
            v
        }
        // Bronze partials are uneven, two close ones beat slowly.
        "gong" => vec![
            (Thud, 0., 0.12, 260., 160., 0.5),
            (Ding, 0., 2.4, 147., 146., 1.),
            (Ding, 0., 2.4, 149., 148., 0.6),
            (Ding, 0., 1.8, 294., 293., 0.5),
            (Ding, 0., 1.2, 402., 401., 0.3),
        ],
        "sorak" => {
            // Uneven claps and three party whistles, no voices.
            let mut v: Vec<Stroke> = (0..64)
                .map(|i| {
                    let hz = 900. + (i * 389 % 900) as f32;
                    let at = i as f32 * 0.034 + (i * i * 13 % 37) as f32 * 0.001;
                    (Snap, at, 0.05, hz, 0.7 * hz, 0.6 - i as f32 * 0.008)
                })
                .collect();
            v.extend(
                [(0.1, 523.), (0.5, 659.), (0.9, 784.)]
                    .map(|(at, hz)| (Glide, at, 0.4, hz, 1.5 * hz, 0.22)),
            );
            v.extend(bells(1.35, 0.1, 0.8, 0.4, &[1047., 1319., 1568.]));
            v
        }
        "detik" => vec![
            (Ding, 0., 0.15, 880., 880., 0.7),
            (Thud, 0., 0.13, 230., 130., 0.7),
        ],
        // Two grumbles, a long one and a huff through the nose.
        "kesal" => vec![
            (Mutter, 0., 0.18, 195., 155., 0.7),
            (Mutter, 0.2, 0.18, 215., 165., 0.8),
            (Mutter, 0.41, 0.36, 290., 140., 1.),
            (Air, 0.7, 0.2, 1100., 600., 0.45),
        ],
        "menang" => {
            // 120 beats a minute, three bars, last chord at 6 seconds.
            let mut v: Vec<Stroke> = boom.into();
            let mut at = 0.;
            for (hz, len) in MENANG {
                v.push((Horn, at, len * 0.94, hz, hz, 0.42));
                at += len
            }
            for i in 0..24 {
                let at = i as f32 * 0.25;
                let hz = PUSING[i % 8];
                v.push((Ding, at, 0.4, hz, hz, 0.16));
                // Kendang: 1 is the deep side, 2 the bright side.
                match [1, 0, 2, 2, 1, 2, 0, 2][i % 8] {
                    1 => v.push((Thud, at, 0.2, 200., 120., 0.4)),
                    2 => v.push((Thud, at, 0.09, 430., 300., 0.22)),
                    _ => {}
                }
            }
            for at in [0., 2., 4., 6.] {
                v.push((Ding, at, 1.2, 131., 131., 0.4))
            }
            v.extend(bump(6., 0.8));
            v.extend([523., 659., 784., 1047.].map(|hz| (Horn, 6., 1.2, hz, hz, 0.22)));
            v.extend(bells(6., 0.07, 1., 0.2, &[1047., 1319., 1568., 2093.]));
            v
        }
        // The shell cracks, then the yolk lands and wobbles.
        "telur" => vec![
            (Thud, 0., 0.1, 380., 200., 0.5),
            (Snap, 0., 0.05, 2200., 1300., 0.6),
            (Snap, 0.06, 0.04, 2600., 1500., 0.45),
            (Snap, 0.1, 0.04, 1900., 1200., 0.35),
            (Snap, 0.17, 0.13, 700., 280., 0.8),
            (Boing, 0.18, 0.26, 330., 170., 0.5),
            (Glide, 0.36, 0.06, 300., 540., 0.3),
            (Glide, 0.45, 0.06, 260., 470., 0.22),
        ],
        "durian" => {
            // Each bounce is a padded thump with a woody knock on top.
            let mut v = vec![];
            for (at, g) in [(0., 1.), (0.33, 0.45), (0.55, 0.2)] {
                v.push((Thud, at, 0.28, 250., 82., g));
                v.push((Ding, at, 0.13, 340., 340., 0.6 * g));
                v.push((Snap, at, 0.06, 1100., 500., 0.45 * g))
            }
            v
        }
        "pasir" => {
            let mut v = vec![
                (Air, 0., 0.2, 700., 1700., 0.8),
                (Air, 0.15, 0.24, 1600., 700., 0.8),
            ];
            v.extend((0..14).map(|i| {
                let i = i as f32;
                let hz = 1200. + i * 617. % 1000.;
                (Snap, 0.2 + i * 0.027, 0.04, hz, hz, 0.6 - i * 0.034)
            }));
            v
        }
        // A low start swells into two throats a fourth apart. Proud, not angry.
        "auman" => vec![
            (Mutter, 0., 0.34, 130., 230., 0.5),
            (Mutter, 0.16, 0.74, 250., 170., 1.),
            (Mutter, 0.18, 0.7, 187., 127., 0.8),
            (Air, 0.12, 0.74, 700., 420., 0.5),
        ],
        "trompet" => {
            let mut v = vec![];
            for (at, len, from, to, g) in [
                (0., 0.18, 330., 600., 0.8),
                (0.15, 0.42, 620., 720., 1.),
                (0.54, 0.26, 700., 400., 0.8),
            ] {
                v.push((Horn, at, len, from, to, 0.5 * g));
                v.push((Mutter, at, len, from, to, 0.6 * g))
            }
            v
        }
        "air" => vec![
            (Snap, 0., 0.25, 900., 700., 0.6),
            (Air, 0., 0.45, 650., 1100., 0.9),
            (Air, 0.08, 0.4, 450., 800., 0.6),
            (Snap, 0.36, 0.32, 1100., 420., 0.9),
            (Glide, 0.46, 0.05, 600., 1050., 0.25),
            (Glide, 0.55, 0.05, 520., 940., 0.2),
            (Glide, 0.64, 0.05, 680., 1150., 0.15),
        ],
        "angin" => vec![
            (Air, 0., 0.24, 240., 620., 1.),
            (Thud, 0.09, 0.12, 180., 110., 0.3),
            (Air, 0.2, 0.24, 240., 680., 1.),
            (Thud, 0.29, 0.12, 180., 110., 0.3),
            (Air, 0.28, 0.42, 480., 1200., 0.8),
        ],
        // Turbo: a puff, then the wind and the motor climb together.
        "gas" => vec![
            (Thud, 0., 0.18, 260., 120., 0.6),
            (Air, 0., 0.8, 350., 2200., 0.7),
            (Glide, 0., 0.6, 196., 588., 0.5),
            (Glide, 0.06, 0.54, 294., 882., 0.2),
        ],
        // Soft rubber, two short chirps.
        "selip" => vec![
            (Glide, 0., 0.13, 760., 690., 0.4),
            (Glide, 0.11, 0.2, 820., 640., 0.4),
            (Air, 0., 0.34, 1300., 800., 0.6),
        ],
        // A coconut knocks along, loudest when it passes.
        "gelinding" => (0..11)
            .flat_map(|i| {
                let at = i as f32 * 0.085;
                let g = (0.5 * TAU * (i as f32 + 1.) / 12.).sin();
                let hz = [340., 300., 320.][i % 3];
                [
                    (Thud, at, 0.11, 0.7 * hz, 130., 0.7 * g),
                    (Ding, at, 0.07, hz, hz, 0.45 * g),
                ]
            })
            .collect(),
        // A balloon pops and the air whistles out.
        "dor" => vec![
            (Snap, 0., 0.05, 1500., 700., 0.7),
            (Thud, 0., 0.17, 420., 130., 1.),
            (Glide, 0.1, 0.34, 980., 260., 0.35),
            (Boing, 0.42, 0.2, 240., 150., 0.4),
        ],
        "kena" => {
            let mut v = vec![
                (Thud, 0., 0.2, 310., 110., 0.8),
                (Boing, 0.02, 0.4, 420., 190., 0.6),
            ];
            v.extend(bells(0.16, 0.09, 0.4, 0.22, &[1568., 1319., 1175.]));
            v
        }
        "perisai" => {
            let mut v = vec![(Glide, 0., 0.3, 392., 784., 0.3)];
            v.extend(bells(0.05, 0.06, 0.8, 0.4, &[784., 1175., 1568.]));
            v
        }
        // A small cloud: three crackles and a round rumble.
        "petir" => vec![
            (Snap, 0., 0.07, 2200., 1100., 0.6),
            (Snap, 0.06, 0.06, 1700., 900., 0.5),
            (Snap, 0.11, 0.1, 1300., 500., 0.5),
            (Thud, 0.12, 0.6, 210., 72., 0.9),
            (Air, 0.14, 0.7, 380., 170., 0.5),
        ],
        // The wheel of weapons slows down and lands on a bright note.
        "undi" => {
            let mut v: Vec<Stroke> = (0..10)
                .map(|i| {
                    let at = i as f32 * (0.05 + i as f32 * 0.005);
                    let hz = PUSING[i % 8];
                    (Ding, at, 0.12, hz, hz, 0.5)
                })
                .collect();
            v.extend(bells(0.99, 0.07, 0.6, 0.5, &[1568., 2093.]));
            v
        }
        "lampu" => vec![
            (Ding, 0., 0.4, 659., 659., 0.8),
            (Horn, 0., 0.2, 330., 330., 0.2),
            (Thud, 0., 0.12, 260., 160., 0.5),
        ],
        "putaran" => {
            let mut v = vec![
                (Horn, 0., 0.13, 523., 523., 0.4),
                (Horn, 0.14, 0.13, 659., 659., 0.4),
                (Horn, 0.28, 0.42, 784., 784., 0.45),
            ];
            v.extend(bells(0.28, 0.07, 0.7, 0.25, &[1047., 1319., 1568.]));
            v
        }
        // Time sinks like a tape running down, and comes back up.
        "slow" => vec![
            (Glide, 0., 0.9, 784., 165., 0.6),
            (Boing, 0.1, 0.8, 392., 98., 0.4),
            (Air, 0., 0.9, 1500., 300., 0.35),
        ],
        "normal" => {
            let mut v = vec![
                (Glide, 0., 0.42, 165., 784., 0.6),
                (Air, 0., 0.45, 300., 1500., 0.35),
            ];
            v.extend(bells(0.4, 0.06, 0.5, 0.35, &[1047., 1568.]));
            v
        }
        // "ko": the bump comes back twice as an echo.
        _ => {
            let mut v: Vec<Stroke> = boom.into();
            v.extend(bump(0.3, 0.4));
            v.extend(bump(0.6, 0.18));
            v.extend(bells(0.08, 0.09, 1.2, 0.26, &[784., 1047., 1319., 1568.]));
            v
        }
    }
}
const NAIK: [f32; 7] = [523., 587., 659., 784., 880., 1047., 1319.];
const PUSING: [f32; 8] = [1319., 1568., 1760., 1568., 1319., 1175., 1319., 1568.];
/// Victory tune, Hz and seconds. Five tones, close to a slendro scale.
const MENANG: [(f32, f32); 15] = [
    (523., 0.5),
    (523., 0.25),
    (587., 0.25),
    (659., 0.5),
    (784., 0.5),
    (880., 0.5),
    (784., 0.25),
    (659., 0.25),
    (784., 1.),
    (659., 0.25),
    (784., 0.25),
    (880., 0.25),
    (1047., 0.5),
    (880., 0.25),
    (1175., 0.5),
];
fn draw(strokes: &[Stroke]) -> Clip {
    let rate = RATE as f32;
    let end = strokes.iter().map(|s| s.1 + s.2).fold(0., f32::max);
    let mut mono = vec![0f32; (end * rate) as usize + 1];
    let mut seed = 0x2545_f491u32;
    for &(tone, at, len, from, to, gain) in strokes {
        let n = len * rate;
        // A thud falls to its last pitch in the first quarter.
        let fall = if tone == Tone::Thud { n / 4. } else { n };
        let bend = (to / from).powf(1. / fall);
        let (mut hz, mut x, mut low, mut band) = (from, 0f32, 0f32, 0f32);
        for (i, out) in mono[(at * rate) as usize..]
            .iter_mut()
            .take(n as usize)
            .enumerate()
        {
            let i = i as f32;
            let rest = 1. - i / n;
            if i < fall {
                hz *= bend
            }
            let sway = match tone {
                Tone::Boing => 1. + 0.16 * rest * (TAU * 17. * i / rate).sin(),
                Tone::Glide | Tone::Horn => 1. + 0.012 * (TAU * 6. * i / rate).sin(),
                _ => 1.,
            };
            x += TAU * hz * sway / rate;
            let reed = |n| {
                (1..=n)
                    .map(|k| (k as f32 * x).sin() / k as f32)
                    .sum::<f32>()
            };
            let mut pass = |input: f32, hz: f32| {
                let f = 2. * (0.5 * TAU * hz / rate).sin();
                low += f * band;
                band += f * (input - low - 0.7 * band);
                band / f.sqrt()
            };
            let wave = match tone {
                // Overtones carry the thud on small speakers.
                Tone::Thud => x.sin() + 0.6 * (2. * x).sin() + 0.35 * (3. * x).sin(),
                Tone::Boing => x.sin() + 0.3 * (2. * x).sin() + 0.12 * (3. * x).sin(),
                Tone::Glide => x.sin() + 0.14 * (2. * x).sin(),
                Tone::Ding => {
                    x.sin() + rest * (0.3 * (2.76 * x).sin() + 0.12 * rest * (5.4 * x).sin())
                }
                Tone::Air | Tone::Snap => {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    pass(seed as f32 / u32::MAX as f32 * 2. - 1., hz)
                }
                Tone::Horn => reed(5),
                // The mouth opens and closes over a purring throat.
                Tone::Mutter => {
                    let purr = 0.75 + 0.25 * (TAU * 24. * i / rate).sin();
                    pass(reed(8) * purr, 420. + 700. * (0.5 * TAU * rest).sin())
                }
            };
            let shape = match tone {
                Tone::Air => (0.5 * TAU * rest).sin().powi(2),
                Tone::Glide => (rest * 6.).min(1.),
                Tone::Horn | Tone::Mutter => (rest * 3.).min(1.),
                Tone::Ding => (4. * (rest - 1.)).exp() * rest,
                _ => rest * rest,
            };
            *out += wave * shape * gain * (i / 130.).min(1.)
        }
    }
    // Same loudness for every sound, measured on its loudest 50 ms.
    let peak = mono.iter().fold(0f32, |a, x| a.max(x.abs()));
    let loud = mono
        .chunks(RATE as usize / 20)
        .map(|c| c.iter().map(|x| x * x).sum::<f32>() / (RATE / 20) as f32)
        .fold(0f32, f32::max)
        .sqrt();
    let gain = (0.9 / peak).min(0.25 / loud) * 32767.;
    mono.iter().flat_map(|x| [(x * gain) as i16; 2]).collect()
}
fn wav(bytes: &[u8]) -> Option<Clip> {
    fn u32le(b: &[u8]) -> u32 {
        u32::from_le_bytes(b[..4].try_into().unwrap())
    }
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let end = 8 + u32le(&bytes[4..]) as usize;
    if end > bytes.len() {
        return None;
    }
    let mut off = 12;
    let mut pcm = false;
    let mut data = None;
    while off + 8 <= end {
        let kind = &bytes[off..off + 4];
        let size = u32le(&bytes[off + 4..]) as usize;
        off += 8;
        if off + size > end {
            return None;
        }
        let p = &bytes[off..off + size];
        if kind == b"fmt " {
            pcm = size >= 16
                && p[..4] == [1, 0, 1, 0]
                && u32le(&p[4..]) == VOICE
                && p[12..16] == [2, 0, 16, 0];
        } else if kind == b"data" && size > 0 && size % 2 == 0 {
            data = Some(p)
        }
        off += size + (size & 1)
    }
    if !pcm {
        return None;
    }
    Some(
        data?
            .chunks_exact(2)
            .map(|s| i16::from_le_bytes([s[0], s[1]]))
            .collect(),
    )
}

// Four original eight-bar phrases. Every character is an eighth note.
// A second pass answers the first phrase with a lighter upper voice.
const MELODY: [&[u8; 64]; 3] = [
    b"5.3.2.3.2..3.5..6.5.3..21...4.3.2.4..6..5..3.2.34.3.1..22...5...",
    b"6..5.4.32.5..7..3..5.7.56.8..6..4..6.8.65.3..2.32.4..6..5...2..3",
    b"6.3.6.8.7.5..3.24.6.8..65..2.5.78..6.3.63.5.8..56.4.2.4.5..7.5..",
];
const ROOT: [[u8; 8]; 3] = [
    [48, 43, 45, 41, 38, 40, 41, 43],
    [41, 43, 40, 45, 41, 48, 38, 43],
    [45, 40, 41, 43, 45, 48, 38, 43],
];
const SCALE: [u8; 10] = [0, 60, 62, 64, 65, 67, 69, 71, 72, 74];
#[derive(Clone, Copy)]
enum Sound {
    Wood,
    Pluck,
    Bell,
    Chime,
    Bass,
    Kick,
    Brush,
    Buzz,
    Clap,
}
use self::Sound::*;
struct Note {
    sound: Sound,
    gain: f32,
    age: i32,
    len: i32,
    phase: f32,
    step: f32,
}
impl Note {
    fn new(sound: Sound, midi: u8, gain: f32, ms: i32, delay: i32) -> Self {
        let freq = 440. * 2f32.powf((midi as f32 - 69.) / 12.);
        Self {
            sound,
            gain,
            age: -delay * RATE as i32 / 1000,
            len: ms * RATE as i32 / 1000,
            phase: 0.,
            step: TAU * freq / RATE as f32,
        }
    }
    fn sample(&mut self) -> f32 {
        self.age += 1;
        if self.age <= 0 {
            return 0.;
        }
        let x = self.phase;
        let rest = (self.len - self.age) as f32 / self.len as f32;
        let attack = (self.age as f32 / 170.).min(1.);
        self.phase += self.step
            * if matches!(self.sound, Kick) {
                1. + rest.powi(8) * 2.2
            } else {
                1.
            };
        let partial = match self.sound {
            Wood => x.sin() + 0.34 * rest * (3.98 * x).sin(),
            Pluck => x.sin() + 0.35 * (2. * x).sin() + 0.18 * rest * (3. * x).sin(),
            Bell => (x + 1.4 * rest * (2.02 * x).sin()).sin(),
            Chime => x.sin() + 0.24 * (5.01 * x).sin() + 0.16 * (2.03 * x).sin(),
            Bass => x.sin() + 0.3 * (2. * x).sin(),
            Kick => x.sin(),
            Brush => ((x * 7.12).sin() + (x * 4.89).sin()) * (x * 1.31).cos(),
            Buzz => x.sin() + 0.42 * (3. * x).sin() + 0.19 * (5. * x).sin(),
            Clap => ((x * 911.).sin() * 43758.547).fract(),
        };
        partial * self.gain * rest * rest * attack
    }
}
fn mix_notes(v: &mut Vec<Note>) -> f32 {
    let mut sum = 0.;
    v.retain_mut(|n| {
        sum += n.sample();
        n.age < n.len
    });
    sum
}
fn press(t: &AtomicU32, rpm: f32, gain: f32) {
    let [rpm, gain] = [rpm, gain].map(|x| (x.clamp(0., 1.) * 65534.) as u32);
    t.store(gain << 16 | rpm, Ordering::Relaxed)
}
#[derive(Clone, Copy, Default)]
struct Motor {
    rpm: f32,
    gain: f32,
    want: [f32; 2],
    phase: f32,
    sway: f32,
    still: usize,
}
impl Motor {
    /// Reads the throttle once a block.
    fn steer(&mut self, t: &AtomicU32, frames: usize) {
        let t = t.swap(IDLE, Ordering::Relaxed);
        self.still += frames;
        if t != IDLE {
            self.want = [t & 0xffff, t >> 16].map(|x| x as f32 / 65534.);
            self.still = 0
        } else if self.still > RATE as usize / 4 {
            self.want[1] = 0.
        }
    }
    /// A soft purr that puffs on every eighth wave. Speed and level glide, so nothing clicks.
    fn sample(&mut self, pitch: f32, on: bool) -> f32 {
        let want = if on { self.want[1] } else { 0. };
        if want == 0. && self.gain < 1e-4 {
            self.gain = 0.;
            return 0.;
        }
        self.gain += (want - self.gain) * 0.0007;
        self.rpm += (self.want[0] - self.rpm) * 0.0003;
        // Two slow sways keep a long race from turning into a drone.
        self.sway = (self.sway + TAU * 0.37 / RATE as f32) % TAU;
        let sway = 1. + 0.012 * self.sway.sin() + 0.008 * (13. * self.sway).sin();
        let hz = pitch * (1. + 1.5 * self.rpm) * sway;
        self.phase = (self.phase + TAU * hz / RATE as f32) % (8. * TAU);
        let x = self.phase;
        let puff = 0.66 + 0.34 * (0.125 * x).cos();
        let wave = 0.5 * x.sin() + 0.28 * (2. * x).sin() + 0.14 * (3. * x).sin();
        MOTOR * self.gain * puff * wave
    }
}
struct Speech {
    clip: Clip,
    seat: usize,
    i: usize,
}
struct Mixer {
    cfg: Settings,
    step: usize,
    beat: f64,
    bpm: f64,
    duck: f32,
    band: Vec<Note>,
    sfx: Vec<Note>,
    words: VecDeque<Speech>,
    gap: usize,
    /// Asks the loader for a song of this theme. Without files the synthesizer plays.
    ask: Option<Sender<usize>>,
    asked: Option<usize>,
    old: Option<Track>,
    now: Option<Track>,
    next: Option<Track>,
    fade: usize,
    volume: f32,
    hits: [Option<Clip>; HITS.len()],
    live: Vec<(usize, Clip, usize)>,
    crest: f32,
    /// Loudest sample of the whole mix lately, for the last limiter.
    peak: f32,
    dip: f32,
    throttle: Throttle,
    motors: [Motor; 2],
}
impl Mixer {
    fn new(cfg: Settings, ask: Option<Sender<usize>>) -> Self {
        Self {
            cfg,
            step: 0,
            beat: 1.,
            bpm: BPM[cfg.mood()],
            duck: 1.,
            band: vec![],
            sfx: vec![],
            words: VecDeque::new(),
            gap: 0,
            ask,
            asked: None,
            old: None,
            now: None,
            next: None,
            fade: 0,
            volume: 0.,
            hits: [const { None }; HITS.len()],
            live: vec![],
            crest: 0.,
            peak: 0.,
            dip: 1.,
            throttle: Arc::new([const { AtomicU32::new(IDLE) }; 2]),
            motors: [Motor::default(); 2],
        }
    }
    /// The next stereo sample. A new song comes in on a beat of the old one, near its end
    /// or when the theme changed, and never in the middle of another change.
    fn play(&mut self) -> [f32; 2] {
        let turn = self.now.as_ref().is_none_or(|t| {
            let over = t.frame + FADE + BEAT > t.end;
            t.frame % BEAT == 0 && self.old.is_none() && (over || t.theme != self.cfg.song)
        });
        if turn && self.next.is_some() {
            self.old = std::mem::replace(&mut self.now, self.next.take());
            self.fade = 0
        }
        // Equal power, so the middle of the change is as loud as its ends.
        self.fade = (self.fade + 1).min(FADE);
        let (up, down) = (0.25 * TAU * self.fade as f32 / FADE as f32).sin_cos();
        if self.fade == FADE {
            self.old = None
        }
        let mut out = [0.; 2];
        for (track, gain) in [(&mut self.now, up), (&mut self.old, down)] {
            match track.as_mut().map(Track::next) {
                Some(Some(s)) => out = [0, 1].map(|i| out[i] + s[i] * gain * MUSIC),
                _ => *track = None,
            }
        }
        out
    }
    fn apply(&mut self, msg: Message) {
        match msg {
            Message::Set(s) => {
                if !s.effects {
                    self.sfx.clear();
                    self.live.clear()
                }
                if !s.music {
                    self.band.clear()
                }
                self.cfg = s
            }
            Message::Hush => {
                self.words.clear();
                self.gap = 0
            }
            Message::Word(clip, seat) => self.words.push_back(Speech { clip, seat, i: 0 }),
            Message::Song(track) => {
                self.asked = None;
                self.next = Some(track)
            }
            Message::Hit(k, clip) => self.hits[k] = Some(clip),
            Message::Effect(Effect::Hit(k)) if self.cfg.effects && !self.cfg.paused => {
                // Drawn here when the loader has not reached it yet.
                let clip = self.hits[k].get_or_insert_with(|| draw(&strokes(HITS[k].0)));
                if self.live.len() == 8 {
                    self.live.remove(0);
                }
                self.live.push((k, clip.clone(), 0))
            }
            Message::Effect(Effect::Clap) if self.cfg.effects && !self.cfg.paused => {
                // Forty uneven claps over 1.3 seconds.
                self.sfx.extend((0..40).map(|i| {
                    Note::new(Clap, 60 + i as u8 % 24, 0.05, 80, i * 32 + i * i * 13 % 37)
                }))
            }
            Message::Effect(effect) if self.cfg.effects && !self.cfg.paused => {
                let (kind, notes, dur, delay, gain): (_, &[u8], _, _, _) = match effect {
                    Effect::Ok => (Chime, &[76, 79, 84], 245, 70, 0.097),
                    Effect::No => (Buzz, &[55, 48], 226, 155, 0.129),
                    Effect::Go => (Wood, &[60, 64, 67, 72], 260, 83, 0.121),
                    Effect::Boss => (Pluck, &[48, 60, 55, 67, 72], 338, 87, 0.123),
                    Effect::End => (Bell, &[67, 64, 72, 76, 79, 84], 430, 111, 0.106),
                    Effect::Tick => (Wood, &[79], 74, 0, 0.062),
                    Effect::Count => (Pluck, &[67, 79], 260, 0, 0.11),
                    Effect::Clap | Effect::Hit(_) => return,
                };
                if self.sfx.len() > 24 {
                    self.sfx.drain(..6);
                }
                for (i, n) in notes.iter().enumerate() {
                    self.sfx
                        .push(Note::new(kind, *n, gain, dur, i as i32 * delay))
                }
            }
            _ => {}
        }
    }
    /// All fight effects as one stereo sample. The limiter turns the sum down
    /// at once and lets go slowly, so many hits together never crackle.
    fn fight(&mut self) -> [f32; 2] {
        let mut sum = [0.; 2];
        self.live.retain_mut(|(k, clip, at)| {
            let gain = HIT * HITS[*k].1 / 32768.;
            sum[0] += clip[*at] as f32 * gain;
            sum[1] += clip[*at + 1] as f32 * gain;
            *at += 2;
            *at + 1 < clip.len()
        });
        self.crest = (self.crest * 0.9998).max(sum[0].abs()).max(sum[1].abs());
        sum.map(|s| s * HITS_MAX / self.crest.max(HITS_MAX))
    }
    fn score(&mut self) {
        let level = self.cfg.mood();
        let step = self.step % 64;
        let sub = step % 8;
        let bar = step / 8;
        let root = ROOT[level][bar];
        let v = &mut self.band;
        if sub == 0 || sub == 4 {
            v.push(Note::new(
                Bass,
                root + if sub == 0 { 0 } else { 7 },
                0.061,
                555,
                0,
            ));
            v.push(Note::new(Kick, 34, 0.044, 190, 0))
        }
        if sub == 2 || sub == 6 {
            v.push(Note::new(Pluck, root + 19, 0.022, 300, 0));
            v.push(Note::new(Wood, root + 24, 0.020, 300, 0))
        }
        if sub % 2 == 1 && (sub == 3 || sub == 7 || level >= 2) {
            v.push(Note::new(Brush, 80, 0.009, 85, 0))
        }
        let n = MELODY[level][step];
        if n != b'.' {
            let note = SCALE[(n - b'0') as usize];
            let tone = [Wood, Bell, Pluck][level];
            v.push(Note::new(tone, note, 0.060, 478, 0));
            if self.step >= 64 && sub % 2 == 0 {
                v.push(Note::new(Bell, note + 12, 0.016, 389, 105))
            }
        }
        self.step = (self.step + 1) % 128
    }
    fn mix(&mut self, dst: &mut [i16]) {
        if self.cfg.paused {
            dst.fill(0);
            return;
        }
        let theme = self.cfg.song;
        if self.next.as_ref().is_some_and(|t| t.theme != theme) {
            self.next = None
        }
        if self.next.is_none() && self.asked != Some(theme) {
            if let Some(ask) = &self.ask {
                self.asked = ask.send(theme).ok().map(|_| theme)
            }
        }
        for (motor, t) in self.motors.iter_mut().zip(self.throttle.iter()) {
            motor.steer(t, dst.len() / 2)
        }
        for pair in dst.chunks_exact_mut(2) {
            let target = BPM[self.cfg.mood()];
            self.bpm += (target - self.bpm).clamp(-20. / RATE as f64, 20. / RATE as f64);
            let mut tune = [0.; 2];
            // Switched off, for a listening question too, the song fades out in half a second.
            let on = f32::from(u8::from(self.cfg.music));
            self.volume += (on - self.volume).clamp(-2. / RATE as f32, 2. / RATE as f32);
            if self.ask.is_some() {
                if self.volume > 0. {
                    tune = self.play().map(|s| s * self.volume)
                }
            } else if self.cfg.music {
                if self.beat >= 1. {
                    self.beat -= 1.;
                    self.score()
                }
                self.beat += self.bpm / (30. * RATE as f64);
            }
            let duck = if self.words.is_empty() { 1.0 } else { 0.20 };
            self.duck += (duck - self.duck) * if duck < self.duck { 0.004 } else { 0.00016 };
            // Music steps back for the biggest moments.
            let big =
                |h: &(usize, Clip, usize)| matches!(HITS[h.0].0, "pamungkas" | "ko" | "menang");
            let dip = if self.live.iter().any(big) { 0.45 } else { 1. };
            self.dip += (dip - self.dip) * if dip < self.dip { 0.001 } else { 0.00006 };
            let music = self.duck * self.dip;
            let front = 0.4 + 0.6 * self.duck;
            let band = mix_notes(&mut self.band) * music;
            let chime = mix_notes(&mut self.sfx) * front;
            let hits = self.fight();
            // Kart 1 purrs a third higher. Two karts each lean to their player's side.
            let [a, b] = &mut self.motors;
            let lean = [1. - 0.5 * b.gain, 1. - 0.5 * a.gain];
            let on = self.cfg.effects;
            let purr = [a.sample(104., on) * music, b.sample(131., on) * music];
            let purr = [purr[0] + purr[1] * lean[1], purr[0] * lean[0] + purr[1]];
            let mut lr = [0, 1].map(|i| tune[i] * music + band + chime + hits[i] * front + purr[i]);
            if self.gap > 0 {
                self.gap -= 1
            } else if let Some(word) = self.words.front_mut() {
                // Two output frames for each recorded sample.
                let next = word.clip[(word.i + 1).div_ceil(2).min(word.clip.len() - 1)];
                let sample = (word.clip[word.i / 2] as f32 + next as f32) / 65536.;
                for (i, out) in lr.iter_mut().enumerate() {
                    // Seat 2 is a word for both players, equally loud on both sides.
                    let near = word.seat == i || word.seat == 2;
                    *out += sample * WORD[usize::from(!near)]
                }
                word.i += 1;
                if word.i == word.clip.len() * 2 {
                    self.words.pop_front();
                    self.gap = (RATE / 6) as usize
                }
            }
            self.peak = (self.peak * 0.9998).max(lr[0].abs()).max(lr[1].abs());
            let gain = LOUD.min(TOP / self.peak.max(0.01));
            for i in 0..2 {
                pair[i] = (lr[i] * gain * 32767.).round() as i16
            }
        }
    }
}

type Handle = *mut c_void;
#[repr(C)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes_sec: u32,
    align: u16,
    bits: u16,
    extra: u16,
}
#[repr(C)]
struct Header {
    data: *mut i16,
    size: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut Header,
    reserved: usize,
}
#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(
        out: *mut Handle,
        device: u32,
        format: *const Format,
        callback: usize,
        instance: usize,
        flags: u32,
    ) -> u32;
    fn waveOutClose(h: Handle) -> u32;
    fn waveOutReset(h: Handle) -> u32;
    fn waveOutPause(h: Handle) -> u32;
    fn waveOutRestart(h: Handle) -> u32;
    fn waveOutPrepareHeader(h: Handle, p: *mut Header, n: u32) -> u32;
    fn waveOutUnprepareHeader(h: Handle, p: *mut Header, n: u32) -> u32;
    fn waveOutWrite(h: Handle, p: *mut Header, n: u32) -> u32;
}
const HDR: u32 = std::mem::size_of::<Header>() as u32;
struct Block {
    // WinMM holds pointers to both objects until unprepare succeeds.
    header: Box<std::cell::UnsafeCell<Header>>,
    samples: Box<[i16; FRAMES * 2]>,
    prepared: bool,
    speech: bool,
}
impl Block {
    fn new() -> Self {
        Self {
            header: Box::new(std::cell::UnsafeCell::new(unsafe { std::mem::zeroed() })),
            samples: Box::new([0; FRAMES * 2]),
            prepared: false,
            speech: false,
        }
    }
}
struct Output {
    h: Handle,
    blocks: [Block; BLOCKS],
    next: usize,
}
impl Output {
    fn open() -> Option<Self> {
        let fmt = Format {
            tag: 1,
            channels: 2,
            rate: RATE,
            bytes_sec: RATE * 4,
            align: 4,
            bits: 16,
            extra: 0,
        };
        let mut h = std::ptr::null_mut();
        if unsafe { waveOutOpen(&mut h, u32::MAX, &fmt, 0, 0, 0) } != 0 {
            return None;
        }
        Some(Self {
            h,
            blocks: std::array::from_fn(|_| Block::new()),
            next: 0,
        })
    }
    fn set_pause(&mut self, paused: bool) {
        unsafe {
            if paused {
                waveOutPause(self.h);
            } else {
                waveOutRestart(self.h);
            }
        }
    }
    fn cancel_word(&mut self, paused: bool) {
        if self.blocks.iter().any(|b| b.speech) {
            unsafe {
                waveOutReset(self.h);
            }
            for b in &mut self.blocks {
                b.speech = false
            }
            if paused {
                self.set_pause(true)
            }
        }
    }
    fn pump(&mut self, mixer: &mut Mixer) -> Result<(), u32> {
        for _ in 0..BLOCKS {
            let b = &mut self.blocks[self.next];
            let ptr = b.header.get();
            unsafe {
                if b.prepared {
                    // Ask WinMM to release the header. No reads or writes to a
                    // live buffer and no busy waiting on the game thread.
                    match waveOutUnprepareHeader(self.h, ptr, HDR) {
                        0 => b.prepared = false,
                        33 => break, // WAVERR_STILLPLAYING
                        err => return Err(err),
                    }
                }
                b.speech = !mixer.words.is_empty();
                mixer.mix(&mut b.samples[..]);
                *ptr = std::mem::zeroed();
                (*ptr).data = b.samples.as_mut_ptr();
                (*ptr).size = (FRAMES * 4) as u32;
                let rc = waveOutPrepareHeader(self.h, ptr, HDR);
                if rc != 0 {
                    return Err(rc);
                }
                b.prepared = true;
                let rc = waveOutWrite(self.h, ptr, HDR);
                if rc != 0 {
                    return Err(rc);
                }
            }
            self.next = (self.next + 1) % BLOCKS;
        }
        Ok(())
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.h);
            for b in &mut self.blocks {
                if b.prepared && waveOutUnprepareHeader(self.h, b.header.get(), HDR) != 0 {
                    // Do not free memory still owned by a failed device.
                    std::mem::forget(std::mem::replace(b, Block::new()));
                }
            }
            waveOutClose(self.h);
        }
    }
}
fn run(rx: Receiver<Message>, mut mixer: Mixer) {
    let mut device = Output::open();
    let mut tried = Instant::now();
    loop {
        let timeout = Duration::from_millis(if mixer.cfg.paused { 150 } else { 4 });
        match rx.recv_timeout(timeout) {
            Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => break,
            Ok(msg) => {
                match (&msg, &mut device) {
                    (Message::Set(s), Some(d)) if mixer.cfg.paused != s.paused => {
                        d.set_pause(s.paused)
                    }
                    (Message::Hush, Some(d)) => d.cancel_word(mixer.cfg.paused),
                    _ => {}
                }
                mixer.apply(msg);
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
        if mixer.cfg.paused {
            continue;
        }
        if device.as_mut().is_some_and(|d| d.pump(&mut mixer).is_err()) {
            device = None
        }
        // A headset came off or was not there yet. Look again every second.
        if device.is_none() {
            // Words nobody could hear are not played later.
            mixer.words.clear();
            if tried.elapsed() > Duration::from_secs(1) {
                tried = Instant::now();
                device = Output::open()
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cfg() -> Settings {
        Settings {
            song: 0,
            music: true,
            effects: true,
            paused: false,
        }
    }
    #[test]
    fn score_changes_without_clipping() {
        let mut m = Mixer::new(cfg(), None);
        let mut buf = vec![0; RATE as usize * 4];
        for (song, bpm) in [0, 1, FIGHT].into_iter().zip(BPM) {
            m.apply(Message::Set(Settings { song, ..cfg() }));
            m.mix(&mut buf);
            assert_eq!(m.bpm, bpm);
            assert!(buf.iter().any(|x| x.unsigned_abs() > 900));
            assert!(buf.iter().all(|x| x.unsigned_abs() < 20000))
        }
    }
    #[test]
    fn speech_mixing_and_pause() {
        let mut m = Mixer::new(cfg(), None);
        let mut samples = [0; 1024];
        let clip: Clip = vec![12000; 2048].into();
        m.apply(Message::Word(clip.clone(), 0));
        m.apply(Message::Word(clip, 1));
        m.mix(&mut samples);
        assert!(m.duck < 0.35);
        assert_eq!(m.words[0].i, 512);
        assert_eq!(m.words[1].i, 0);
        m.apply(Message::Set(Settings {
            paused: true,
            ..cfg()
        }));
        m.mix(&mut samples);
        assert!(samples.iter().all(|x| *x == 0));
        assert_eq!(m.words[0].i, 512);
        m.apply(Message::Set(Settings {
            music: false,
            effects: false,
            ..cfg()
        }));
        m.mix(&mut samples);
        assert!(samples[0] > samples[1] && samples[1] > 0);
        m.mix(&mut vec![0; (3072 + (RATE / 6) as usize) * 2]);
        m.mix(&mut samples);
        assert!(samples[1] > samples[0] && samples[0] > 0);
        m.apply(Message::Hush);
        m.gap = 0;
        m.apply(Message::Word(vec![12000; 2048].into(), 2));
        m.mix(&mut samples);
        assert!(samples[0] == samples[1] && samples[0] > 0);
        m.apply(Message::Hush);
        m.mix(&mut samples);
        assert!(samples.iter().all(|x| *x == 0));
    }
    #[test]
    fn effects() {
        let mut signatures = vec![];
        for effect in [
            Effect::Ok,
            Effect::No,
            Effect::Go,
            Effect::Boss,
            Effect::End,
            Effect::Tick,
            Effect::Count,
            Effect::Clap,
        ] {
            let mut m = Mixer::new(
                Settings {
                    music: false,
                    ..cfg()
                },
                None,
            );
            let mut samples = vec![0; RATE as usize * 2];
            m.apply(Message::Effect(effect));
            m.mix(&mut samples);
            assert!(samples.iter().any(|x| *x != 0));
            assert!(!signatures.contains(&samples));
            signatures.push(samples);
        }
    }
    fn track(theme: usize, sample: i16, beats: usize) -> Track {
        let all = vec![sample; beats * BEAT * 2];
        Track::new(theme, Box::new(std::iter::once(all)), beats * BEAT)
    }
    #[test]
    fn songs_change_on_the_beat() {
        let (tx, asked) = mpsc::channel();
        let mut m = Mixer::new(cfg(), Some(tx));
        let mut beat = vec![0; BEAT * 2];
        m.mix(&mut beat);
        assert!(beat.iter().all(|x| *x == 0), "silent until a song is ready");
        m.apply(Message::Song(track(0, 9000, 16)));
        for _ in 0..5 {
            m.mix(&mut beat)
        }
        let full = beat[9];
        assert!((3140..3160).contains(&full), "{full}");
        assert_eq!(asked.try_iter().collect::<Vec<_>>(), [0, 0]);
        // A late answer for the old subject is thrown away and the new one asked for again.
        let set = |song| Message::Set(Settings { song, ..cfg() });
        m.apply(set(2));
        m.mix(&mut beat[..BEAT]);
        m.apply(Message::Song(track(0, 1, 16)));
        m.mix(&mut beat[..100]);
        assert_eq!(asked.try_iter().collect::<Vec<_>>(), [2, 2]);
        m.apply(Message::Song(track(2, 9000, 16)));
        m.mix(&mut beat[..100]);
        assert!(m.now.as_ref().unwrap().theme == 0, "waits for the beat");
        m.mix(&mut beat);
        assert!(m.now.as_ref().unwrap().theme == 2 && m.old.is_some());
        // Moving on at once waits for the end of this change. No jump anywhere.
        m.apply(set(3));
        m.apply(Message::Song(track(3, 9000, 16)));
        let mut last = beat[2 * BEAT - 1];
        for _ in 0..12 {
            m.mix(&mut beat);
            for x in &beat {
                assert!(
                    (x - last).abs() < 22 && (3000..4500).contains(x),
                    "{last} {x}"
                );
                last = *x
            }
        }
        assert!(m.now.as_ref().unwrap().theme == 3 && m.old.is_none());
        // Near its end the next song of the same theme takes over without a gap.
        m.apply(Message::Song(track(3, 9000, 16)));
        for _ in 0..9 {
            m.mix(&mut beat);
            assert!(beat.iter().all(|x| (3000..4500).contains(x)))
        }
        assert!(m.now.as_ref().unwrap().frame < 9 * BEAT);
        m.apply(Message::Word(vec![0; 90000].into(), 0));
        m.mix(&mut beat);
        assert!(beat[2 * BEAT - 1] < 1000, "speech stays in front");
        m.apply(Message::Hush);
        // A listening question has no music. It fades away instead of stopping.
        m.apply(Message::Set(Settings {
            music: false,
            ..cfg()
        }));
        m.mix(&mut beat[..2000]);
        assert!(beat[1999] > 0);
        m.mix(&mut vec![0; RATE as usize]);
        m.mix(&mut beat);
        assert!(beat.iter().all(|x| *x == 0))
    }
    #[test]
    fn songs_in_random_order() {
        let dir = std::env::temp_dir().join(format!("musik-{}", std::process::id()));
        for (d, n) in [("menu", 1), ("math", 5)] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
            for i in 0..n {
                std::fs::write(dir.join(format!("{d}/{i}.ogg")), "").unwrap()
            }
        }
        std::fs::write(dir.join("math/catatan.txt"), "").unwrap();
        let mut bag = Bag::default();
        let got: Vec<_> = (0..200).map(|_| bag.draw(&dir, 2).unwrap()).collect();
        assert!(got.windows(2).all(|w| w[0] != w[1]), "never twice in a row");
        for round in got.chunks(5) {
            let mut round = round.to_vec();
            round.sort();
            round.dedup();
            assert_eq!(round.len(), 5, "every song once a round")
        }
        // A subject without songs borrows those of the menu.
        let menu = Bag::default().draw(&dir, 1).unwrap();
        assert!(menu.starts_with(dir.join("menu")));
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(Bag::default().draw(&dir, 1).is_none())
    }
    #[test]
    fn song_files() {
        let power = |c: &[i16]| {
            let sum: f64 = c.iter().map(|x| (*x as f64).powi(2)).sum();
            (sum / c.len() as f64).sqrt() as f32
        };
        let word = std::fs::read(crate::bank::root().join("audio/angry.wav")).unwrap();
        let word = power(&wav(&word).unwrap()) * WORD[0];
        // The songs ship in the release packages, not in the repository.
        let music = crate::bank::root().join("musik");
        if !music.exists() {
            return;
        }
        for theme in 0..=RACE {
            let name = folder(theme);
            let mut bag = Bag::default();
            let file = bag.draw(&music, theme).unwrap();
            assert!(file.starts_with(music.join(name)), "{name} has no song");
            for file in bag.left.into_iter().chain([file]) {
                let t = Track::open(theme, &file).expect(name);
                let bars = t.end as f32 / BEAT as f32 / 4.;
                assert!(
                    bars > 15.9 && (bars - bars.round()).abs() < 0.01,
                    "{file:?}"
                );
                // About twenty seconds from the first beat on.
                let part: Vec<_> = t.packets.take(900).flatten().collect();
                assert!(power(&part) * MUSIC * 3. < word, "{file:?} is too loud");
                assert!(power(&part) > 300., "{file:?} is silent")
            }
        }
    }
    #[test]
    fn fight_sounds_without_files() {
        let mut seen: Vec<Clip> = vec![];
        for k in 0..HITS.len() {
            let name = HITS[k].0;
            let clip = hit(Path::new("tidak-ada"), k);
            let seconds = clip.len() as f32 / RATE as f32 / 2.;
            let longest = if name == "menang" { 7.6 } else { 2.6 };
            assert!((0.12..longest).contains(&seconds), "{name} {seconds}");
            assert!(clip.iter().all(|x| x.unsigned_abs() < 29800), "{name}");
            assert!(
                clip[clip.len() - 40..].iter().all(|x| x.abs() < 400),
                "{name} ends in a click"
            );
            assert!(!seen.contains(&clip), "{name}");
            seen.push(clip);
            let mut m = Mixer::new(
                Settings {
                    music: false,
                    ..cfg()
                },
                None,
            );
            let mut buf = vec![0; RATE as usize / 2];
            m.apply(Message::Effect(Effect::Hit(k)));
            m.mix(&mut buf);
            assert!(buf.iter().any(|x| x.unsigned_abs() > 1000), "{name}");
        }
    }
    #[test]
    fn six_hits_over_music() {
        let (tx, _asked) = mpsc::channel();
        let mut m = Mixer::new(cfg(), Some(tx));
        m.apply(Message::Song(track(0, i16::MAX, 64)));
        m.mix(&mut vec![0; FADE * 2]);
        let mut buf = vec![0; 9000];
        m.mix(&mut buf);
        let calm = buf[8999];
        for _ in 0..6 {
            m.apply(Message::Hit(18, vec![i16::MAX; RATE as usize].into()));
            m.apply(Message::Effect(Effect::Hit(18)))
        }
        m.mix(&mut buf);
        let top = buf.iter().max().unwrap();
        assert!((20000..30803).contains(top), "limited, not clipped: {top}");
        assert!(m.dip < 0.5, "music steps back");
        m.mix(&mut vec![0; RATE as usize * 4]);
        m.mix(&mut buf);
        assert!((buf[8999] - calm).abs() < 150, "and returns");
        m.apply(Message::Effect(Effect::Hit(0)));
        m.apply(Message::Set(Settings {
            effects: false,
            ..cfg()
        }));
        m.apply(Message::Effect(Effect::Hit(0)));
        assert!(m.live.is_empty());
    }
    #[test]
    fn race_sounds() {
        assert_eq!(folder(RACE), "balap");
        for name in [
            "gas",
            "lompat",
            "selip",
            "gelinding",
            "dor",
            "kena",
            "perisai",
            "petir",
            "undi",
            "lampu",
            "putaran",
            "slow",
            "normal",
        ] {
            assert!(HITS.iter().any(|h| h.0 == name), "{name}")
        }
    }
    #[test]
    fn motors_purr_without_a_click() {
        let alone = Settings {
            music: false,
            ..cfg()
        };
        let drive = |m: &mut Mixer, rpm: f32, gain: f32| {
            let mut buf = vec![0; FRAMES * 2];
            for t in m.throttle.iter() {
                press(t, rpm, gain)
            }
            m.mix(&mut buf);
            buf
        };
        let step = |b: &[i16]| b.iter().zip(&b[2..]).map(|(a, b)| (b - a).abs()).max();
        let mut m = Mixer::new(alone, None);
        let full: Vec<i16> = (0..200).flat_map(|_| drive(&mut m, 1., 1.)).collect();
        let top = (2. * MOTOR * LOUD * 32767.) as i16;
        assert!(full.iter().any(|x| x.abs() > top / 3));
        // The harshest driving, new values every 20 ms, is never rougher than full speed.
        let mut wild = vec![];
        for i in 0..600 {
            wild.extend(drive(
                &mut m,
                (i * 7 % 3) as f32 / 2.,
                (i * 5 % 4) as f32 / 3.,
            ))
        }
        assert!(full.iter().chain(&wild).all(|x| x.abs() <= top));
        assert!(step(&wild) <= step(&full).map(|x| x + 2));
        // The last call holds for a quarter of a second, then the motor fades to nothing.
        drive(&mut m, 1., 1.);
        let mut rest = vec![0; RATE as usize * 2];
        m.mix(&mut rest[..RATE as usize / 5 * 2]);
        assert!(m.motors[0].gain > 0.5);
        m.mix(&mut rest);
        assert!(step(&rest) <= step(&full) && rest[RATE as usize..].iter().all(|x| *x == 0));
        // The effects switch fades it too.
        drive(&mut m, 1., 1.);
        drive(&mut m, 1., 1.);
        m.apply(Message::Set(Settings {
            effects: false,
            ..alone
        }));
        let off: Vec<i16> = (0..25).flat_map(|_| drive(&mut m, 1., 1.)).collect();
        assert!(off[20] != 0 && step(&off) <= step(&full));
        assert!(off[off.len() - 99..].iter().all(|x| *x == 0));
        // Loudest song, many hits and both motors stay under the hard limit of the mix.
        let (tx, _asked) = mpsc::channel();
        let mut m = Mixer::new(cfg(), Some(tx));
        m.apply(Message::Song(track(0, i16::MAX, 64)));
        for i in 0..400 {
            if i % 50 == 0 {
                m.apply(Message::Hit(0, vec![i16::MAX; RATE as usize].into()));
                m.apply(Message::Effect(Effect::Hit(0)))
            }
            assert!(drive(&mut m, 1., 1.).iter().all(|x| x.abs() < 30803))
        }
    }
    #[test]
    fn victory_fanfare() {
        let k = HITS.iter().position(|h| h.0 == "menang").unwrap();
        // The recorded one ships in the release packages only.
        for dir in ["tidak-ada".into(), crate::bank::root().join("musik/laga")] {
            let clip = hit(&dir, k);
            let loud = |from: f32| -> f64 {
                let i = (from * RATE as f32) as usize * 2;
                let part = &clip[i..i + RATE as usize / 5];
                part.iter().map(|x| (*x as f64).powi(2)).sum::<f64>()
            };
            let seconds = clip.len() as f32 / RATE as f32 / 2.;
            assert!((6.8..7.6).contains(&seconds), "{seconds}");
            assert!(loud(0.) > 1.5 * loud(1.8), "opens with a big hit");
            assert!(loud(6.) > 1.5 * loud(5.88), "last chord at 6 seconds");
            let mut m = Mixer::new(cfg(), None);
            m.apply(Message::Hit(k, clip));
            m.apply(Message::Effect(Effect::Hit(k)));
            m.mix(&mut vec![0; RATE as usize * 10]);
            assert!(m.dip < 0.5, "music stays back");
            m.mix(&mut vec![0; RATE as usize * 12]);
            assert!(m.live.is_empty() && m.dip > 0.95);
        }
    }
    #[test]
    fn wav_chunks() {
        let mut bytes = vec![
            82, 73, 70, 70, 48, 0, 0, 0, 87, 65, 86, 69, 102, 109, 116, 32, 16, 0, 0, 0, 1, 0, 1,
            0, 34, 86, 0, 0, 68, 172, 0, 0, 2, 0, 16, 0, 74, 85, 78, 75, 1, 0, 0, 0, 0, 0, 100, 97,
            116, 97, 2, 0, 0, 0, 42, 0,
        ];
        assert_eq!(&*wav(&bytes).unwrap(), &[42]);
        for n in 0..bytes.len() {
            assert!(wav(&bytes[..n]).is_none())
        }
        bytes[22] = 2;
        assert!(wav(&bytes).is_none());
    }
    #[test]
    #[ignore = "explicit Windows output test using only zero samples"]
    fn windows_silence() {
        let mut device = Output::open().expect("perangkat audio");
        let mut m = Mixer::new(
            Settings {
                music: false,
                effects: false,
                ..cfg()
            },
            None,
        );
        let mut count = 0;
        for j in 0..35 {
            let before = device.next;
            device.pump(&mut m).unwrap();
            if before != device.next {
                count += 1
            }
            if j == 12 {
                device.set_pause(true);
                device.set_pause(false)
            }
            thread::sleep(Duration::from_millis(6));
        }
        assert!(count > 1);
    }
}
