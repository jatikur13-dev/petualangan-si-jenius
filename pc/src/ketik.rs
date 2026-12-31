//! Knows which device typed a key. A ROG Ally in Desktop Mode types keys and clicks
//! instead of sending stick buttons, and Steam does the same to other sticks. Windows
//! hands all of it to the game as one keyboard and one mouse. Raw Input still names
//! the device, so a stick stays a stick. Call on the window thread.
use crate::pads::{Key, Pads};
use macroquad::prelude::KeyCode;
use std::{
    cell::RefCell,
    collections::HashSet,
    ffi::c_void,
    mem::size_of,
    ptr::null_mut,
    time::{Duration, Instant},
};

/// Seat of a ROG Ally whose own gamepad cannot be told apart from another stick.
pub const TYPER: u32 = u32::MAX;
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
    /// A ROG Ally that needs a seat of its own has typed something.
    pub alone: bool,
    /// The stick that is in Desktop Mode. Its levers do not reach the game.
    pub desk: Option<u32>,
}
impl Typing {
    pub fn new() -> Self {
        Self {
            on: listen(),
            held: HashSet::new(),
            keys: vec![],
            clicked: None,
            alone: false,
            desk: None,
        }
    }
    /// Pressed on a real keyboard in this frame.
    pub fn pressed(&self, k: KeyCode) -> bool {
        if self.on {
            self.keys.contains(&code(k))
        } else {
            macroquad::prelude::is_key_pressed(k)
        }
    }
    /// The last click was the RB of a stick. The click arrives beside the raw press.
    pub fn clicked(&self) -> bool {
        self.clicked
            .is_some_and(|t| t.elapsed() < Duration::from_millis(120))
    }
    /// Presses that sticks typed. Call after the sticks were read.
    pub fn poll(&mut self, pads: &Pads, active: bool) -> Vec<(u32, Key)> {
        self.keys.clear();
        let mut out = vec![];
        for s in QUEUE.with(RefCell::take) {
            if !s.down {
                self.held.remove(&(s.device, s.code));
            } else if active && self.held.insert((s.device, s.code)) {
                // Alt+Tab, Win+D and Ctrl+C belong to Windows.
                if WINDOWS.iter().any(|&k| self.held.contains(&(s.device, k))) {
                    continue;
                }
                let id = match pads.find(s.usb).filter(|_| s.usb.0 > 0) {
                    None if ALLY.contains(&s.usb) => pads.find(XBOX360).unwrap_or(TYPER),
                    // A program types what someone does on a stick that is read already.
                    None if s.device == 0 && pads.held(None) => continue,
                    None => {
                        self.keys.push(s.code);
                        continue;
                    }
                    Some(id) => id,
                };
                let shift = self.held.contains(&(s.device, SHIFT));
                let Some(key) = button(s.code, shift) else {
                    continue;
                };
                if s.code < 3 {
                    self.clicked = Some(Instant::now())
                }
                // A stick that does both would press everything twice.
                if !pads.held(Some((id, key))) {
                    self.alone |= id == TYPER;
                    self.desk = Some(id);
                    out.push((id, key))
                }
            }
        }
        // Its own A or lever means that it left Desktop Mode.
        self.desk = self
            .desk
            .filter(|&id| !pads.held(Some((id, Key::A))) && !pads.held(Some((id, Key::Up))));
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
    #[test]
    fn nomor_usb_dari_nama() {
        assert_eq!(usb(r"\\?\HID#VID_0B05&PID_1ABE&MI_00&Col01#7&1"), ALLY[0]);
        let blue = "HID#{00001812}_Dev_VID&02054c_PID&0ce6_REV&0100";
        assert_eq!(usb(blue), (0x054c, 0x0ce6));
        assert_eq!(usb(r"\\?\ACPI#ATK3001#4&2"), (0, 0));
    }
}
