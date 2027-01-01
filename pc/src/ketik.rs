//! Knows which device typed a key. A ROG Ally in Desktop Mode types keys and clicks
//! instead of sending stick buttons, and Steam does the same to other sticks. Windows
//! hands all of it to the game as one keyboard and one mouse. Raw Input still names
//! the device, so a stick stays a stick. Call on the window thread.
use crate::pads::{Key, Pads, ECHO};
use macroquad::prelude::KeyCode;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    ffi::c_void,
    mem::size_of,
    ptr::null_mut,
    time::{Duration, Instant},
};

/// Seats count down from here for what types like a stick but cannot be matched to one.
const TYPER: u32 = u32::MAX;
/// The keyboards inside a ROG Ally and a ROG Ally X. The gamepad of the X has the same
/// number, the one of the first Ally calls itself an Xbox 360 stick.
const ALLY: [(u16, u16); 2] = [(0x0b05, 0x1abe), (0x0b05, 0x1b4c)];
const XBOX360: (u16, u16) = (0x045e, 0x028e);
const SHIFT: u16 = 0x10;
/// Ctrl, Alt and both Windows keys.
const WINDOWS: [u16; 4] = [0x11, 0x12, 0x5b, 0x5c];

/// One key or mouse button, by its Windows key code.
#[derive(Clone, Copy)]
struct Stroke {
    device: isize,
    /// USB maker and product, zero for keys that a program made up.
    usb: (u16, u16),
    code: u16,
    down: bool,
}
thread_local!(static QUEUE: RefCell<Vec<Stroke>> = const { RefCell::new(vec![]) });

/// What the buttons of a ROG Ally type in Desktop Mode. Its WASD Mode moves with letters.
fn button(code: u16, shift: bool) -> Option<Key> {
    Some(match code {
        1 => Key::Rb,
        2 => Key::Rt,
        9 if shift => Key::Lt,
        9 => Key::Lb,
        0x0d => Key::A,
        0x1b => Key::B,
        0x21 => Key::Y,
        0x22 => Key::X,
        0x25 | 0x41 => Key::Left,
        0x26 | 0x57 => Key::Up,
        0x27 | 0x44 => Key::Right,
        0x28 | 0x53 => Key::Down,
        _ => return None,
    })
}
fn code(k: KeyCode) -> u16 {
    use KeyCode::*;
    match k {
        Backspace => 8,
        Tab => 9,
        Enter => 0x0d,
        Escape => 0x1b,
        LeftShift | RightShift => SHIFT,
        Left => 0x25,
        Up => 0x26,
        Right => 0x27,
        Down => 0x28,
        F2 => 0x71,
        F11 => 0x7a,
        // Letters, digits and Space have the same number in both.
        _ => k as u16,
    }
}
/// `\\?\HID#VID_0B05&PID_1ABE&...`, or `VID&00020b05_PID&1abe` over Bluetooth.
fn usb(name: &str) -> (u16, u16) {
    let name = name.to_ascii_uppercase();
    let number = |tag: &str| {
        let rest = name.split_once(tag)?.1.get(1..)?;
        let end = rest.find(|c: char| !c.is_ascii_hexdigit());
        let digits = &rest[..end.unwrap_or(rest.len())];
        u16::from_str_radix(digits.get(digits.len().checked_sub(4)?..)?, 16).ok()
    };
    (
        number("VID").unwrap_or_default(),
        number("PID").unwrap_or_default(),
    )
}

pub struct Typing {
    on: bool,
    held: HashSet<(isize, u16)>,
    /// New presses of a real keyboard in this frame.
    keys: Vec<u16>,
    clicked: Option<Instant>,
    /// Typing sticks with a seat of their own, by what they type on.
    own: Vec<(isize, String)>,
    /// The stick that is in Desktop Mode. Its levers do not reach the game.
    pub desk: Option<u32>,
    /// Keyboards and mice that are a part of a stick.
    from: HashMap<isize, u32>,
    /// Keys from a program that wait until it is clear whether a stick made them.
    late: Vec<(Instant, Stroke)>,
    /// Typed letters, and when Raw Input last told of each key. The touch keyboard of
    /// Windows sends letters without a key, which Raw Input never tells.
    letters: Vec<(Instant, u16)>,
    heard: HashMap<u16, Instant>,
    /// What typed last, for a photo of a test version.
    pub last: String,
}
impl Typing {
    pub fn new() -> Self {
        Self {
            on: listen(),
            held: HashSet::new(),
            keys: vec![],
            clicked: None,
            own: vec![],
            desk: None,
            from: HashMap::new(),
            late: vec![],
            letters: vec![],
            heard: HashMap::new(),
            last: String::new(),
        }
    }
    /// These keys of a real keyboard went down in this frame and no others.
    #[cfg(test)]
    pub fn only(&mut self, keys: &[KeyCode]) {
        self.on = true;
        self.keys = keys.iter().map(|&k| code(k)).collect();
        self.held = self.keys.iter().map(|&c| (9, c)).collect()
    }
    /// The sticks that `Pads` does not know of.
    pub fn sticks(&self) -> impl Iterator<Item = (u32, String)> + '_ {
        let seats = self.own.iter().enumerate();
        seats.map(|(k, (_, name))| (TYPER - k as u32, name.clone()))
    }
    fn seat(&mut self, device: isize, name: impl Fn() -> String) -> u32 {
        let k = self.own.iter().position(|o| o.0 == device);
        TYPER
            - k.unwrap_or_else(|| {
                self.own.push((device, name()));
                self.own.len() - 1
            }) as u32
    }
    /// Pressed on a real keyboard in this frame.
    pub fn pressed(&self, k: KeyCode) -> bool {
        if self.on {
            self.keys.contains(&code(k))
        } else {
            macroquad::prelude::is_key_pressed(k)
        }
    }
    /// Held down on a real keyboard.
    pub fn down(&self, k: KeyCode) -> bool {
        if self.on {
            let mut held = self.held.iter();
            held.any(|&(from, c)| c == code(k) && !self.from.contains_key(&from))
        } else {
            macroquad::prelude::is_key_down(k)
        }
    }
    /// Held down on a stick that types.
    pub fn holds(&self, id: u32, k: Key) -> bool {
        let mut held = self.held.iter();
        held.any(|&(from, c)| {
            self.from.get(&from) == Some(&id) && button(c, false).is_some_and(|b| b == k)
        })
    }
    /// The last click was the RB of a stick. The click arrives beside the raw press.
    pub fn clicked(&self) -> bool {
        self.clicked
            .is_some_and(|t| t.elapsed() < Duration::from_millis(120))
    }
    /// A letter arrived, from any keyboard.
    pub fn letter(&mut self, c: char) {
        if c.is_ascii_alphanumeric() || c == ' ' || c == '\r' {
            let code = c.to_ascii_uppercase() as u16;
            self.letters.push((Instant::now(), code))
        }
    }
    /// Presses that sticks typed. Call after the sticks were read.
    pub fn poll(&mut self, pads: &Pads, active: bool) -> Vec<(u32, Key)> {
        self.keys.clear();
        let mut out = vec![];
        // The desktop layout of Steam types what a stick does, a moment early or late. The
        // keyboard on the screen types just like it, but nobody uses a stick meanwhile.
        let busy = pads.fresh(None);
        if busy {
            for (_, s) in self.late.drain(..) {
                self.held.remove(&(0, s.code));
            }
            self.letters.clear()
        }
        let due = |l: &&(Instant, Stroke)| l.0.elapsed() > ECHO;
        let due = self.late.iter().take_while(due).count();
        let mut news: Vec<_> = self.late.drain(..due).map(|l| l.1).collect();
        for s in QUEUE.with(RefCell::take) {
            if s.down {
                self.heard.insert(s.code, Instant::now());
                let (maker, product) = s.usb;
                let who = match s.device {
                    0 if busy => "tiruan stik",
                    0 => "program",
                    _ => "alat",
                };
                self.last = format!("{who} {maker:04x}:{product:04x}, tombol {:x}", s.code)
            }
            if s.device != 0 || !pads.any() {
                news.push(s)
            } else if busy {
                self.held.remove(&(0, s.code));
                if s.down && s.code < 3 {
                    self.clicked = Some(Instant::now())
                }
            } else if s.code > 2 {
                self.late.push((Instant::now(), s))
            }
        }
        let due = self.letters.iter().take_while(|l| l.0.elapsed() > ECHO);
        let due = due.count();
        for (t, code) in self.letters.drain(..due) {
            let key = |h: &Instant| h.max(&t).duration_since(*h.min(&t)) < ECHO;
            if !self.heard.get(&code).is_some_and(key) {
                self.last = format!("huruf, tombol {code:x}");
                news.extend([true, false].map(|down| Stroke {
                    device: 0,
                    usb: (0, 0),
                    code,
                    down,
                }))
            }
        }
        for s in news {
            if !s.down {
                self.held.remove(&(s.device, s.code));
            } else if active && self.held.insert((s.device, s.code)) {
                // Alt+Tab, Win+D and Ctrl+C belong to Windows.
                if WINDOWS.iter().any(|&k| self.held.contains(&(s.device, k))) {
                    continue;
                }
                let same = pads.find(s.usb);
                let id = match same[..] {
                    [id] => id,
                    [] if ALLY.contains(&s.usb) => match pads.find(XBOX360)[..] {
                        [id] => id,
                        // Its keyboard and its mouse share one seat.
                        _ => self.seat(0, || "ROG Ally".into()),
                    },
                    [] => {
                        self.keys.push(s.code);
                        continue;
                    }
                    // Twins share their number, so nobody knows which of them types.
                    _ if same.iter().any(|&id| pads.fresh(Some(id))) => continue,
                    _ => self.seat(s.device, || pads.name(same[0])),
                };
                self.from.insert(s.device, id);
                let shift = self.held.contains(&(s.device, SHIFT));
                let Some(key) = button(s.code, shift) else {
                    continue;
                };
                if s.code < 3 {
                    self.clicked = Some(Instant::now())
                }
                // A stick that does both would press everything twice.
                if !pads.fresh(Some(id)) {
                    self.desk = Some(id);
                    out.push((id, key))
                }
            }
        }
        // Its own A or lever means that it left Desktop Mode.
        self.desk = self
            .desk
            .filter(|&id| !pads.held(id, Key::A) && !pads.held(id, Key::Up));
        if !active {
            self.held.clear()
        }
        out
    }
}

#[repr(C)]
struct Target {
    page: u16,
    usage: u16,
    flags: u32,
    window: isize,
}
#[link(name = "user32")]
extern "system" {
    fn CreateWindowExW(
        extra: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: isize,
        menu: isize,
        module: isize,
        data: *mut c_void,
    ) -> isize;
    fn SetWindowLongPtrW(window: isize, index: i32, value: isize) -> isize;
    fn DefWindowProcW(window: isize, msg: u32, w: usize, l: isize) -> isize;
    fn RegisterRawInputDevices(list: *const Target, count: u32, size: u32) -> i32;
    fn GetRawInputData(input: isize, what: u32, out: *mut c_void, size: *mut u32, head: u32)
        -> u32;
    fn GetRawInputDeviceInfoW(device: isize, what: u32, out: *mut c_void, size: *mut u32) -> u32;
    fn EnumThreadWindows(
        thread: u32,
        call: unsafe extern "system" fn(isize, isize) -> i32,
        data: isize,
    ) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThreadId() -> u32;
}
#[link(name = "shell32")]
extern "system" {
    fn DragAcceptFiles(window: isize, accept: i32);
}
unsafe extern "system" fn refuse(window: isize, _: isize) -> i32 {
    DragAcceptFiles(window, 0);
    1
}
/// Keyboard and mouse reports go to a window of their own that is never shown.
fn listen() -> bool {
    let class: Vec<u16> = "Static\0".encode_utf16().collect();
    unsafe {
        let none = null_mut();
        // -3 is the parent of windows that only take messages.
        let window = CreateWindowExW(0, class.as_ptr(), none as _, 0, 0, 0, 0, 0, -3, 0, 0, none);
        if window == 0 {
            return false;
        }
        SetWindowLongPtrW(window, -4, take as *const () as isize);
        // miniquad reads every file that is dropped on the game and dies on a folder.
        EnumThreadWindows(GetCurrentThreadId(), refuse, 0);
        let targets = [6, 2].map(|usage| Target {
            page: 1,
            usage,
            flags: 0,
            window,
        });
        RegisterRawInputDevices(targets.as_ptr(), 2, size_of::<Target>() as u32) != 0
    }
}
unsafe extern "system" fn take(window: isize, msg: u32, w: usize, l: isize) -> isize {
    const WM_INPUT: u32 = 0xff;
    if msg == WM_INPUT {
        // RAWINPUT on x64: kind, size, device, wParam, then the mouse or keyboard part.
        let mut data = [0u64; 8];
        let mut size = size_of::<[u64; 8]>() as u32;
        let n = GetRawInputData(l, 0x10000003, data.as_mut_ptr().cast(), &mut size, 24);
        if n != u32::MAX && n >= 40 {
            let device = data[1] as isize;
            let part = |i: usize| (data[3 + i / 4] >> (16 * (i % 4))) as u16;
            let mut news = vec![];
            if data[0] as u32 == 1 {
                news.push((part(3), part(1) & 1 == 0))
            } else if data[0] as u32 == 0 {
                for (mask, code, down) in [(1, 1, true), (2, 1, false), (4, 2, true), (8, 2, false)]
                {
                    if part(2) & mask != 0 {
                        news.push((code, down))
                    }
                }
            }
            if !news.is_empty() {
                let usb = owner(device);
                QUEUE.with_borrow_mut(|q| {
                    q.extend(news.into_iter().map(|(code, down)| Stroke {
                        device,
                        usb,
                        code,
                        down,
                    }))
                })
            }
        }
    }
    DefWindowProcW(window, msg, w, l)
}
fn owner(device: isize) -> (u16, u16) {
    let mut name = [0u16; 260];
    let mut size = name.len() as u32;
    let n =
        unsafe { GetRawInputDeviceInfoW(device, 0x20000007, name.as_mut_ptr().cast(), &mut size) };
    if device == 0 || n == u32::MAX {
        return (0, 0);
    }
    usb(&String::from_utf16_lossy(&name[..(n as usize).min(260)]))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn typed(t: &mut Typing, pads: &Pads, usb: (u16, u16), codes: &[u16]) -> Vec<Key> {
        let device = isize::from(usb.0 > 0) * 77;
        for down in [true, false] {
            QUEUE.with_borrow_mut(|q| {
                q.extend(codes.iter().map(|&code| Stroke {
                    device,
                    usb,
                    code,
                    down,
                }))
            })
        }
        t.poll(pads, true).into_iter().map(|e| e.1).collect()
    }
    /// A ROG Ally in Desktop Mode is a stick with all its buttons, never a keyboard.
    #[test]
    fn ally_mode_desktop_tetap_stik() {
        let pads = Pads::new();
        let mut t = Typing::new();
        t.on = true;
        for (codes, key) in [
            (&[0x25][..], Key::Left),
            (&[0x44], Key::Right),
            (&[0x0d], Key::A),
            (&[0x1b], Key::B),
            (&[0x22], Key::X),
            (&[0x21], Key::Y),
            (&[9], Key::Lb),
            (&[SHIFT, 9], Key::Lt),
            (&[1], Key::Rb),
            (&[2], Key::Rt),
        ] {
            assert_eq!(typed(&mut t, &pads, ALLY[0], codes), [key]);
            assert!(t.keys.is_empty());
        }
        assert!(t.desk.is_some() && t.clicked());
        // The same keys from a keyboard stay keys, held ones count once.
        assert!(typed(&mut t, &pads, (0x046d, 0xc31c), &[0x0d, 0x0d, 0x41]).is_empty());
        assert_eq!(t.keys, [0x0d, 0x41]);
        assert!(t.pressed(KeyCode::Enter) && t.pressed(KeyCode::A));
        assert!(typed(&mut t, &pads, (0, 0), &[0x20]).is_empty() && t.pressed(KeyCode::Space));
        assert!(t.poll(&pads, true).is_empty() && t.keys.is_empty());
    }
    /// A docked ROG Ally with two sticks of one make, while Steam types what they do.
    /// A quick tap is over before the frame looks at the stick.
    #[test]
    fn dok_ally_dengan_steam_bukan_keyboard() {
        let (ally, rexus) = (XBOX360, (0x0079, 0x181c));
        let pads = Pads::fake(&[(5, ally), (7, rexus), (8, rexus)], &[]);
        let mut t = Typing::new();
        t.on = true;
        let sticks = [(5, ally), (7, rexus), (8, rexus)];
        for (code, late) in [
            (0x0d, 0),
            (0x1b, 1),
            (0x25, 0),
            (0x28, 1),
            (0x20, 0),
            (1, 1),
        ] {
            // The stick shows up after what Steam typed for it, or before.
            for _ in 0..late {
                assert!(typed(&mut t, &pads, (0, 0), &[code]).is_empty());
                assert!(t.keys.is_empty())
            }
            let busy = Pads::fake(&sticks, &[(8, Key::A)]);
            for _ in late..2 {
                assert!(typed(&mut t, &busy, (0, 0), &[code]).is_empty());
                assert!(t.keys.is_empty() && t.held.is_empty())
            }
            std::thread::sleep(ECHO + Duration::from_millis(9));
            assert!(typed(&mut t, &pads, (0, 0), &[]).is_empty());
            assert!(t.keys.is_empty(), "{code:#x} dari Steam jadi keyboard")
        }
        // The keyboard on the screen of the Ally is heard, while every stick rests.
        typed(&mut t, &pads, (0, 0), &[0x41, 0x0d]);
        assert!(t.keys.is_empty());
        std::thread::sleep(ECHO + Duration::from_millis(9));
        typed(&mut t, &pads, (0, 0), &[]);
        assert!(t.pressed(KeyCode::A) && t.pressed(KeyCode::Enter) && t.held.is_empty());
        // So is a letter of the touch keyboard, but no key counts twice.
        typed(&mut t, &pads, (0x046d, 0xc31c), &[0x43]);
        for c in ['b', 'c'] {
            t.letter(c)
        }
        std::thread::sleep(ECHO + Duration::from_millis(9));
        typed(&mut t, &pads, (0, 0), &[]);
        assert!(t.pressed(KeyCode::B) && !t.pressed(KeyCode::C));
        // A finger on the screen is a click without a stick.
        t.clicked = None;
        typed(&mut t, &pads, (0, 0), &[1]);
        assert!(!t.clicked());
        let busy = Pads::fake(&[(7, rexus)], &[(7, Key::Rt)]);
        typed(&mut t, &busy, (0, 0), &[1]);
        assert!(t.clicked() && t.sticks().next().is_none());
        // Real keyboards are still heard beside the sticks.
        typed(&mut t, &pads, (0x046d, 0xc31c), &[0x0d]);
        assert!(t.pressed(KeyCode::Enter));
    }
    /// The lever of a worn stick never rests in the middle. Its owner can still type on the screen.
    #[test]
    fn analog_miring_tidak_membungkam_keyboard_layar() {
        let mut pads = Pads::fake(&[(5, XBOX360)], &[]);
        let mut t = Typing::new();
        t.on = true;
        pads.lean(5, [5200, -3000]);
        // While the lever moves, Steam may type for it.
        typed(&mut t, &pads, (0, 0), &[0x25]);
        std::thread::sleep(ECHO + Duration::from_millis(9));
        pads.lean(5, [5350, -3100]);
        typed(&mut t, &pads, (0, 0), &[0x41]);
        assert!(t.keys.is_empty());
        t.letter('b');
        std::thread::sleep(ECHO + Duration::from_millis(9));
        pads.lean(5, [5200, -3000]);
        typed(&mut t, &pads, (0, 0), &[]);
        assert!(t.pressed(KeyCode::A) && t.pressed(KeyCode::B))
    }
    #[test]
    fn stik_kembar_yang_mengetik_bukan_keyboard() {
        let rexus = (0x0079, 0x181c);
        let pads = Pads::fake(&[(7, rexus), (8, rexus)], &[]);
        let mut t = Typing::new();
        t.on = true;
        let press = |t: &mut Typing, pads: &Pads, device, code, down| {
            let usb = rexus;
            QUEUE.with_borrow_mut(|q| {
                q.push(Stroke {
                    device,
                    usb,
                    code,
                    down,
                })
            });
            t.poll(pads, true)
        };
        let [one, two] = [71, 72].map(|d| press(&mut t, &pads, d, 0x25, true)[0]);
        assert_eq!((one.1, two.1), (Key::Left, Key::Left));
        assert!(one.0 != two.0 && t.keys.is_empty() && !t.down(KeyCode::Left));
        assert!(t.holds(one.0, Key::Left) && t.holds(two.0, Key::Left));
        press(&mut t, &pads, 71, 0x25, false);
        assert!(!t.holds(one.0, Key::Left) && t.holds(two.0, Key::Left));
        assert_eq!(t.sticks().map(|s| s.0).collect::<Vec<_>>(), [one.0, two.0]);
        // Whoever sends buttons as well is read there, not twice.
        let busy = Pads::fake(&[(7, rexus), (8, rexus)], &[(8, Key::A)]);
        assert!(press(&mut t, &busy, 71, 0x0d, true).is_empty() && t.keys.is_empty());
    }
    #[test]
    fn nomor_usb_dari_nama() {
        assert_eq!(usb(r"\\?\HID#VID_0B05&PID_1ABE&MI_00&Col01#7&1"), ALLY[0]);
        let blue = "HID#{00001812}_Dev_VID&02054c_PID&0ce6_REV&0100";
        assert_eq!(usb(blue), (0x054c, 0x0ce6));
        assert_eq!(usb(r"\\?\ACPI#ATK3001#4&2"), (0, 0));
    }
}
