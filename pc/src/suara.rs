//! Native stereo mixer, single Windows output and sample clock. No system
//! volume changes. The game only posts commands, never waits on playback.
use std::{
    collections::{HashMap, VecDeque},
    f32::consts::TAU,
    ffi::c_void,
    path::{Path, PathBuf},
    sync::{
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
        Arc,
    },
    thread::{self, JoinHandle},
    time::Duration,
};
const RATE: u32 = 22050;
const FRAMES: usize = 441; // 20 ms
const BLOCKS: usize = 3;
const BPM: [f64; 4] = [100., 110., 120., 130.];
type Clip = Arc<[i16]>;

#[derive(Clone, Copy, PartialEq)]
struct Settings {
    level: usize,
    music: bool,
    effects: bool,
    paused: bool,
}
enum Message {
    Set(Settings),
    Effect(Effect),
    Word(Clip, usize),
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
    Clap,
}

pub struct Audio {
    tx: Sender<Message>,
    worker: Option<JoinHandle<()>>,
    settings: Settings,
    clips: HashMap<PathBuf, Clip>,
}
impl Audio {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let settings = Settings {
            level: 0,
            music: false,
            effects: false,
            paused: true,
        };
        let worker = thread::Builder::new()
            .name("Suara".into())
            .spawn(move || run(rx, settings))
            .ok();
        Self {
            tx,
            worker,
            settings,
            clips: HashMap::new(),
        }
    }
    pub fn set(&mut self, level: usize, musik: bool, efek: bool, jeda: bool) {
        let next = Settings {
            level: level.min(3),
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
            "clap" => Effect::Clap,
            _ => return,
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
        let duration = clip.len() as f32 / RATE as f32;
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
impl Default for Audio {
    fn default() -> Self {
        Self::new()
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
                && u32le(&p[4..]) == RATE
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
const MELODY: [&[u8; 64]; 4] = [
    b"5.3.2.3.2..3.5..6.5.3..21...4.3.2.4..6..5..3.2.34.3.1..22...5...",
    b"6..5.4.32.5..7..3..5.7.56.8..6..4..6.8.65.3..2.32.4..6..5...2..3",
    b"6.3.6.8.7.5..3.24.6.8..65..2.5.78..6.3.63.5.8..56.4.2.4.5..7.5..",
    b"8.5..8.97..5.2.56.8.6..35..3.7.56..4.6.89.6..4.67.9.7..58..5.3..",
];
const ROOT: [[u8; 8]; 4] = [
    [48, 43, 45, 41, 38, 40, 41, 43],
    [41, 43, 40, 45, 41, 48, 38, 43],
    [45, 40, 41, 43, 45, 48, 38, 43],
    [48, 43, 45, 40, 41, 38, 43, 48],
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
        let attack = (self.age as f32 / 85.).min(1.);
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
}
impl Mixer {
    fn new(cfg: Settings) -> Self {
        Self {
            cfg,
            step: 0,
            beat: 1.,
            bpm: BPM[cfg.level],
            duck: 1.,
            band: vec![],
            sfx: vec![],
            words: VecDeque::new(),
            gap: 0,
        }
    }
    fn apply(&mut self, msg: Message) {
        match msg {
            Message::Set(s) => {
                if !s.effects {
                    self.sfx.clear()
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
                    Effect::Clap => return,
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
    fn score(&mut self) {
        let level = self.cfg.level;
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
            let tone = [Wood, Bell, Pluck, Chime][level];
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
        for pair in dst.chunks_exact_mut(2) {
            let target = BPM[self.cfg.level];
            self.bpm += (target - self.bpm).clamp(-20. / RATE as f64, 20. / RATE as f64);
            if self.cfg.music {
                if self.beat >= 1. {
                    self.beat -= 1.;
                    self.score()
                }
                self.beat += self.bpm / (30. * RATE as f64);
            }
            let duck = if self.words.is_empty() { 1.0 } else { 0.20 };
            self.duck += (duck - self.duck) * if duck < self.duck { 0.004 } else { 0.00032 };
            let common = mix_notes(&mut self.band) * self.duck
                + mix_notes(&mut self.sfx) * (0.4 + 0.6 * self.duck);
            let mut lr = [common; 2];
            if self.gap > 0 {
                self.gap -= 1
            } else if let Some(word) = self.words.front_mut() {
                let sample = word.clip[word.i] as f32 / 32768.;
                let side = word.seat.min(1);
                lr[side] += sample * 0.74;
                lr[1 - side] += sample * 0.57;
                word.i += 1;
                if word.i == word.clip.len() {
                    self.words.pop_front();
                    self.gap = (RATE / 6) as usize
                }
            }
            for i in 0..2 {
                pair[i] = (lr[i].clamp(-0.94, 0.94) * 32767.).round() as i16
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
fn run(rx: Receiver<Message>, cfg: Settings) {
    let Some(mut device) = Output::open() else {
        return;
    };
    let mut mixer = Mixer::new(cfg);
    loop {
        let timeout = Duration::from_millis(if mixer.cfg.paused { 150 } else { 4 });
        match rx.recv_timeout(timeout) {
            Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => break,
            Ok(msg) => {
                match &msg {
                    Message::Set(s) if mixer.cfg.paused != s.paused => device.set_pause(s.paused),
                    Message::Hush => device.cancel_word(mixer.cfg.paused),
                    _ => {}
                }
                mixer.apply(msg);
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
        if !mixer.cfg.paused && device.pump(&mut mixer).is_err() {
            break;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cfg() -> Settings {
        Settings {
            level: 0,
            music: true,
            effects: true,
            paused: false,
        }
    }
    #[test]
    fn score_changes_without_clipping() {
        let mut m = Mixer::new(cfg());
        let mut buf = vec![0; RATE as usize * 4];
        for i in 0..4 {
            m.apply(Message::Set(Settings { level: i, ..cfg() }));
            m.mix(&mut buf);
            assert_eq!(m.bpm, BPM[i]);
            assert!(buf.iter().any(|x| x.unsigned_abs() > 900));
            assert!(buf.iter().all(|x| x.unsigned_abs() < 20000))
        }
    }
    #[test]
    fn speech_mixing_and_pause() {
        let mut m = Mixer::new(cfg());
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
        m.mix(&mut vec![0; (1024 + (RATE / 6) as usize) * 2]);
        m.mix(&mut samples);
        assert!(samples[1] > samples[0] && samples[0] > 0);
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
            Effect::Clap,
        ] {
            let mut m = Mixer::new(Settings {
                music: false,
                ..cfg()
            });
            let mut samples = vec![0; RATE as usize * 2];
            m.apply(Message::Effect(effect));
            m.mix(&mut samples);
            assert!(samples.iter().any(|x| *x != 0));
            assert!(!signatures.contains(&samples));
            signatures.push(samples);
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
        let mut m = Mixer::new(Settings {
            music: false,
            effects: false,
            ..cfg()
        });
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
