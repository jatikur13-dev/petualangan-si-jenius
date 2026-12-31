//! Native Windows input. Keep devices separate through the entire pipeline.
//! Call on the window thread. Seat assignment belongs to the game, not SDL slots.
use std::{
    collections::{BTreeMap, HashMap},
    ffi::{c_char, c_void, CStr, OsStr},
    os::windows::ffi::OsStrExt,
    ptr::{null_mut, NonNull},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    X,
    Y,
    Start,
    View,
    Lb,
    Rb,
    Lt,
    Rt,
    R3,
}
use self::Key::*;
const KEYS: [Key; 15] = [
    Up, Down, Left, Right, A, B, X, Y, Start, View, Lb, Rb, Lt, Rt, R3,
];
const DIR: u32 = 15;
const fn bit(k: Key) -> u32 {
    1 << (k as u8)
}
fn mapped_button(n: u8) -> Option<Key> {
    match n {
        0 => Some(A),
        1 => Some(B),
        2 => Some(X),
        3 => Some(Y),
        4 => Some(View),
        6 => Some(Start),
        8 => Some(R3),
        9 => Some(Lb),
        10 => Some(Rb),
        11..=14 => Some(KEYS[(n - 11) as usize]),
        _ => None,
    }
}
fn raw_button(n: u8, sony: bool, button_dpad: bool) -> Option<Key> {
    match n {
        0..=3 => Some(if sony { [X, A, B, Y] } else { [A, B, X, Y] }[n as usize]),
        4 => Some(Lb),
        5 => Some(Rb),
        6 => Some(Lt),
        7 => Some(Rt),
        8 => Some(View),
        9 => Some(Start),
        11 => Some(R3),
        12..=15 if button_dpad => Some(KEYS[(n - 12) as usize]),
        _ => None,
    }
}
fn hat(value: u8) -> u32 {
    let v = value as u32;
    (v & 1) | ((v & 2) << 2) | ((v & 4) >> 1) | ((v & 8) >> 1)
}

#[derive(Default, Clone, Copy)]
struct Sample {
    keys: u32,
    xy: [i32; 2],
}
enum Change {
    Button(Key, bool),
    Hat(u8),
    Axis(usize, i32),
}
struct Reading {
    id: u32,
    name: String,
    sample: Sample,
    changes: Vec<(usize, Change)>,
}

#[derive(Default)]
struct Edges {
    held: Sample,
    latched: bool,
    last: Option<Instant>,
}
impl Edges {
    fn tilt(&mut self, now: Instant, blocked: bool) -> Option<Key> {
        let [x, y] = self.held.xy;
        let radius = x.abs().max(y.abs());
        if radius <= 11000 {
            self.latched = false;
            return None;
        }
        if blocked {
            self.latched = true;
            return None;
        }
        if self.latched || radius < 22282 || (x.abs() - y.abs()).abs() < 3300 {
            return None;
        }
        if self
            .last
            .is_some_and(|last| now.duration_since(last) < Duration::from_millis(175))
        {
            return None;
        }
        self.latched = true;
        self.last = Some(now);
        Some(if x.abs() > y.abs() {
            if x < 0 {
                Left
            } else {
                Right
            }
        } else if y < 0 {
            Up
        } else {
            Down
        })
    }
    fn apply(&mut self, r: Reading, now: Instant, resync: bool, out: &mut Vec<(usize, u32, Key)>) {
        if resync {
            self.held = r.sample;
            self.last = None;
            self.tilt(now, true);
            return;
        }
        let mut pending = None;
        let mut digital = false;
        let mut motion = None;
        let mut changed_axes = 0;
        for (seq, event) in r.changes {
            let old = self.held.keys;
            match event {
                Change::Axis(i, v) => {
                    // Preserve an entire tilt and return between two host polls.
                    // Both axes of a diagonal must be considered together.
                    if changed_axes & (1 << i) != 0
                        && v.abs() <= 11000
                        && self.held.xy[i].abs() >= 22282
                    {
                        if let Some(k) = self.tilt(now, digital || old & DIR != 0) {
                            out.push((seq, r.id, k));
                        }
                    }
                    self.held.xy[i] = v;
                    changed_axes |= 1 << i;
                    motion = Some(seq);
                    if self.held.xy.iter().all(|a| a.abs() <= 11000) {
                        self.latched = false
                    }
                    continue;
                }
                Change::Hat(v) => self.held.keys = (old & !DIR) | hat(v),
                Change::Button(key, down) => {
                    if down {
                        self.held.keys |= bit(key)
                    } else {
                        self.held.keys &= !bit(key)
                    }
                }
            }
            let keys = self.held.keys;
            let dir = keys & DIR;
            if dir != old & DIR {
                if dir == 0 {
                    if let Some(edge) = pending.take() {
                        out.push(edge)
                    }
                } else {
                    digital = true;
                    pending = if old & DIR == 0 && dir.is_power_of_two() {
                        Some((seq, r.id, KEYS[dir.trailing_zeros() as usize]))
                    } else {
                        None
                    };
                }
            }
            let down = keys & !old & !DIR;
            if down != 0 {
                if let Some(edge) = pending.take() {
                    out.push(edge)
                }
                if let Some(at) = motion.take() {
                    if let Some(k) = self.tilt(now, digital || dir != 0) {
                        out.push((at, r.id, k))
                    }
                }
                out.push((seq, r.id, KEYS[down.trailing_zeros() as usize]));
            }
        }
        if let Some(edge) = pending {
            out.push(edge)
        }
        // Reconcile missed SDL events and snapshot-only XInput devices. Without
        // timestamps interpret a direction and confirm in that order.
        let old = self.held.keys;
        self.held = r.sample;
        let dir = r.sample.keys & DIR;
        if old & DIR == 0 && dir.is_power_of_two() {
            out.push((usize::MAX, r.id, KEYS[dir.trailing_zeros() as usize]))
        }
        if let Some(k) = self.tilt(now, digital || dir != 0) {
            out.push((motion.unwrap_or(usize::MAX), r.id, k))
        }
        let new = r.sample.keys & !old & !DIR;
        for k in KEYS {
            if new & bit(k) != 0 {
                out.push((usize::MAX, r.id, k))
            }
        }
    }
}

type Ptr = *mut c_void;
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(path: *const u16, file: Ptr, flags: u32) -> Ptr;
    fn FreeLibrary(handle: Ptr) -> i32;
    fn GetProcAddress(handle: Ptr, name: *const c_char) -> Ptr;
}
struct Library(NonNull<c_void>);
impl Library {
    fn open(path: &OsStr, flags: u32) -> Option<Self> {
        let name: Vec<u16> = path.encode_wide().chain(Some(0)).collect();
        NonNull::new(unsafe { LoadLibraryExW(name.as_ptr(), null_mut(), flags) }).map(Self)
    }
    fn symbol(&self, name: &'static [u8]) -> Option<NonNull<c_void>> {
        NonNull::new(unsafe { GetProcAddress(self.0.as_ptr(), name.as_ptr().cast()) })
    }
}
impl Drop for Library {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0.as_ptr());
        }
    }
}

// All pointers belong to the module stored inside Api. Only load the absolute
// path next to this executable. Never search the current directory or PATH.
macro_rules! sdl_api {
    ($($name:ident($($arg:ty),*) -> $ret:ty;)*)=>{
        #[allow(non_snake_case)]
        struct Api { $($name:unsafe extern "C" fn($($arg),*) -> $ret,)* _lib:Library }
        impl Api {
            fn open()->Option<Self>{
                let path=if cfg!(test){std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/SDL3.dll")}else{std::env::current_exe().ok()?.with_file_name("SDL3.dll")};
                let lib=Library::open(path.as_os_str(),0x100|0x800)?;
                Some(Self {
                    $($name:unsafe{std::mem::transmute::<Ptr,unsafe extern "C" fn($($arg),*) -> $ret>(
                        lib.symbol(concat!(stringify!($name),"\0").as_bytes())?.as_ptr()
                    )},)*
                    _lib:lib
                })
            }
        }
    }
}
#[repr(C, align(8))]
struct Event([u8; 128]);
#[repr(C, align(8))]
struct VirtualPad {
    version: u32,
    kind: u16,
    padding: u16,
    vendor: u16,
    product: u16,
    axes: u16,
    buttons: u16,
    balls: u16,
    hats: u16,
    // No masks, strings, user data or external callbacks (SDL 3.4 x64).
    reserved: [u8; 116],
}
sdl_api! {
    SDL_InitSubSystem(u32)->bool;
    SDL_QuitSubSystem(u32)->();
    SDL_PumpEvents()->();
    SDL_UpdateGamepads()->();
    SDL_PeepEvents(*mut Event,i32,i32,u32,u32)->i32;
    SDL_GetJoysticks(*mut i32)->*mut u32;
    SDL_free(Ptr)->();
    SDL_IsGamepad(u32)->bool;
    SDL_OpenGamepad(u32)->Ptr;
    SDL_GetGamepadJoystick(Ptr)->Ptr;
    SDL_OpenJoystick(u32)->Ptr;
    SDL_JoystickConnected(Ptr)->bool;
    SDL_GetJoystickName(Ptr)->*const c_char;
    SDL_GetJoystickVendor(Ptr)->u16;
    SDL_GetNumJoystickButtons(Ptr)->i32;
    SDL_GetNumJoystickHats(Ptr)->i32;
    SDL_GetNumJoystickAxes(Ptr)->i32;
    SDL_GamepadHasButton(Ptr,i32)->bool;
    SDL_GamepadHasAxis(Ptr,i32)->bool;
    SDL_GetJoystickAxis(Ptr,i32)->i16;
    SDL_GetJoystickHat(Ptr,i32)->u8;
    SDL_GetJoystickButton(Ptr,i32)->bool;
    SDL_GetGamepadAxis(Ptr,i32)->i16;
    SDL_GetGamepadButton(Ptr,i32)->bool;
    SDL_CloseGamepad(Ptr)->();
    SDL_CloseJoystick(Ptr)->();
    SDL_AttachVirtualJoystick(*const VirtualPad)->u32;
    SDL_DetachVirtualJoystick(u32)->bool;
    SDL_SetJoystickVirtualButton(Ptr,i32,bool)->bool;
    SDL_SetJoystickVirtualHat(Ptr,i32,u8)->bool;
    SDL_SetJoystickVirtualAxis(Ptr,i32,i16)->bool;
}

struct Device {
    joy: Ptr,
    pad: Ptr,
    name: String,
    sony: bool,
    raw_hat: bool,
    button_dpad: bool,
    buttons: u8,
    raw_axes: bool,
    axes: i32,
    changes: Vec<(usize, Change)>,
}
impl Device {
    fn open(api: &Api, id: u32) -> Option<Self> {
        unsafe {
            let pad = if (api.SDL_IsGamepad)(id) {
                (api.SDL_OpenGamepad)(id)
            } else {
                null_mut()
            };
            let raw = pad.is_null();
            let joy = if raw {
                (api.SDL_OpenJoystick)(id)
            } else {
                (api.SDL_GetGamepadJoystick)(pad)
            };
            let count = if joy.is_null() {
                0
            } else {
                (api.SDL_GetNumJoystickButtons)(joy)
            };
            if count < 2 {
                if !raw {
                    (api.SDL_CloseGamepad)(pad)
                } else if !joy.is_null() {
                    (api.SDL_CloseJoystick)(joy)
                }
                return None;
            }
            let label = (api.SDL_GetJoystickName)(joy);
            let name = if label.is_null() {
                "Gamepad".to_owned()
            } else {
                CStr::from_ptr(label)
                    .to_string_lossy()
                    .chars()
                    .take(60)
                    .collect()
            };
            let no_dpad = raw || (11..=14).all(|n| !(api.SDL_GamepadHasButton)(pad, n));
            let raw_axes =
                raw || !(api.SDL_GamepadHasAxis)(pad, 0) && !(api.SDL_GamepadHasAxis)(pad, 1);
            let has_hat = (api.SDL_GetNumJoystickHats)(joy) > 0;
            Some(Self {
                joy,
                pad,
                name,
                sony: (api.SDL_GetJoystickVendor)(joy) == 0x054c,
                raw_hat: no_dpad && has_hat,
                button_dpad: raw && !has_hat && (count == 16 || count == 17),
                buttons: count.min(16) as u8,
                raw_axes,
                axes: (api.SDL_GetNumJoystickAxes)(joy),
                changes: vec![],
            })
        }
    }
    fn close(&self, api: &Api) {
        unsafe {
            if self.pad.is_null() {
                (api.SDL_CloseJoystick)(self.joy)
            } else {
                (api.SDL_CloseGamepad)(self.pad)
            }
        }
    }
    fn sample(&self, api: &Api) -> Sample {
        unsafe {
            let mut keys = if self.raw_hat {
                hat((api.SDL_GetJoystickHat)(self.joy, 0))
            } else {
                0
            };
            if self.pad.is_null() {
                for n in 0..self.buttons {
                    if (api.SDL_GetJoystickButton)(self.joy, n as i32) {
                        if let Some(k) = raw_button(n, self.sony, self.button_dpad) {
                            keys |= bit(k)
                        }
                    }
                }
            } else {
                for n in 0..15 {
                    if (api.SDL_GetGamepadButton)(self.pad, n as i32) {
                        if let Some(k) = mapped_button(n) {
                            keys |= bit(k)
                        }
                    }
                }
                if (api.SDL_GetGamepadAxis)(self.pad, 4) > 16383 {
                    keys |= bit(Lt)
                }
                if (api.SDL_GetGamepadAxis)(self.pad, 5) > 16383 {
                    keys |= bit(Rt)
                }
            }
            let axis = |n| {
                if self.raw_axes {
                    if self.axes > n {
                        (api.SDL_GetJoystickAxis)(self.joy, n) as i32
                    } else {
                        0
                    }
                } else {
                    (api.SDL_GetGamepadAxis)(self.pad, n) as i32
                }
            };
            Sample {
                keys,
                xy: [axis(0), axis(1)],
            }
        }
    }
    fn event(&self, t: u32, b: &[u8]) -> Option<Change> {
        let n = b[20];
        let axis = i16::from_ne_bytes([b[24], b[25]]) as i32;
        // Mapped controllers also emit raw joystick events. Consume only one
        // representation for each control, including hats on partial mappings.
        match t {
            0x600 if self.raw_axes && n < 2 => Some(Change::Axis(n as usize, axis)),
            0x602 if self.raw_hat && n == 0 => Some(Change::Hat(b[21])),
            0x603 | 0x604 if self.pad.is_null() => Some(Change::Button(
                raw_button(n, self.sony, self.button_dpad)?,
                t == 0x603,
            )),
            0x650 if !self.raw_axes && n < 2 => Some(Change::Axis(n as usize, axis)),
            0x650 if !self.pad.is_null() && (n == 4 || n == 5) => {
                Some(Change::Button(if n == 4 { Lt } else { Rt }, axis > 16383))
            }
            0x651 | 0x652 if !self.pad.is_null() => {
                Some(Change::Button(mapped_button(n)?, t == 0x651))
            }
            _ => None,
        }
    }
}
const GAMEPAD: u32 = 0x2000;
struct Sdl {
    api: Api,
    devices: BTreeMap<u32, Device>,
    scan: Option<Instant>,
    test: Option<Vec<u32>>,
}
impl Sdl {
    fn new() -> Option<Self> {
        let api = Api::open()?;
        if !unsafe { (api.SDL_InitSubSystem)(GAMEPAD) } {
            return None;
        }
        Some(Self {
            api,
            devices: BTreeMap::new(),
            scan: None,
            test: None,
        })
    }
    fn scan(&mut self) {
        unsafe {
            let mut n = 0;
            let ptr = (self.api.SDL_GetJoysticks)(&mut n);
            if ptr.is_null() {
                return;
            }
            for &id in std::slice::from_raw_parts(ptr, n.max(0) as usize) {
                if self.test.as_ref().is_some_and(|ids| !ids.contains(&id)) {
                    continue;
                }
                if let std::collections::btree_map::Entry::Vacant(slot) = self.devices.entry(id) {
                    if let Some(d) = Device::open(&self.api, id) {
                        slot.insert(d);
                    }
                }
            }
            (self.api.SDL_free)(ptr.cast());
        }
    }
    fn read(&mut self, now: Instant) -> Vec<Reading> {
        unsafe {
            (self.api.SDL_PumpEvents)();
            (self.api.SDL_UpdateGamepads)();
        }
        if self.scan.is_none_or(|next| now >= next) {
            self.scan = Some(now + Duration::from_millis(200));
            self.scan();
        }
        let mut events = [const { Event([0; 128]) }; 64];
        let mut seq = 0;
        loop {
            // SDL_GETEVENT. Do not consume window, keyboard or mouse events.
            let n = unsafe { (self.api.SDL_PeepEvents)(events.as_mut_ptr(), 64, 2, 0x600, 0x6ff) };
            if n <= 0 {
                break;
            }
            for ev in &events[..n as usize] {
                seq += 1;
                let t = u32::from_ne_bytes(ev.0[..4].try_into().unwrap());
                if t == 0x605 || t == 0x653 {
                    self.scan = None
                }
                let id = u32::from_ne_bytes(ev.0[16..20].try_into().unwrap());
                if let Some(d) = self.devices.get_mut(&id) {
                    if let Some(change) = d.event(t, &ev.0) {
                        d.changes.push((seq, change))
                    }
                }
            }
            if n < 64 {
                break;
            }
        }
        let mut out = Vec::new();
        self.devices.retain(|&id, d| {
            if !unsafe { (self.api.SDL_JoystickConnected)(d.joy) } {
                d.close(&self.api);
                return false;
            }
            let changes = std::mem::take(&mut d.changes);
            if self.test.as_ref().is_none_or(|ids| ids.contains(&id)) {
                out.push(Reading {
                    id,
                    name: d.name.clone(),
                    sample: d.sample(&self.api),
                    changes,
                });
            }
            true
        });
        out
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reader {
    Sdl,
    Xbox,
}

/// XInput only sees Xbox sticks. On a tie go back to SDL, or a stick of another
/// make that connects after P1 has joined is never read.
fn better(other: Reader, seen: usize, now: usize) -> bool {
    seen > now || other == Reader::Sdl && seen > 0 && seen == now
}
pub struct Pads {
    sdl: Option<Sdl>,
    xbox: Option<Xbox>,
    reader: Reader,
    manual: bool,
    locked: bool,
    resync: bool,
    probe: Option<Instant>,
    names: Vec<(u32, String)>,
    states: HashMap<u32, Edges>,
}
impl Pads {
    pub fn new() -> Self {
        let sdl = Sdl::new();
        let reader = if sdl.is_some() {
            Reader::Sdl
        } else {
            Reader::Xbox
        };
        Self {
            sdl,
            xbox: Xbox::new(),
            reader,
            manual: false,
            locked: false,
            resync: true,
            probe: None,
            names: Vec::new(),
            states: HashMap::new(),
        }
    }
    pub fn devices(&self) -> Vec<(u32, String)> {
        self.names.clone()
    }
    pub fn label(&self) -> &str {
        match self.reader {
            Reader::Sdl => "SDL3",
            Reader::Xbox if self.xbox.is_some() => "XInput",
            _ => "Tidak tersedia",
        }
    }
    pub fn lock(&mut self, value: bool) {
        if self.locked && !value {
            self.probe = None
        }
        self.locked = value;
    }
    fn other(&self) -> Reader {
        if self.reader == Reader::Sdl {
            Reader::Xbox
        } else {
            Reader::Sdl
        }
    }
    pub fn switch(&mut self) {
        if self.sdl.is_some() && self.xbox.is_some() {
            self.reader = self.other();
            self.manual = true;
            self.resync = true;
            self.names.clear();
            self.states.clear();
        }
    }
    fn read(&mut self, reader: Reader, now: Instant) -> Vec<Reading> {
        match reader {
            Reader::Sdl => self.sdl.as_mut().map(|s| s.read(now)),
            Reader::Xbox => self.xbox.as_mut().map(|x| x.read(now)),
        }
        .unwrap_or_default()
    }
    pub fn poll(&mut self, active: bool) -> Vec<(u32, Key)> {
        if !active {
            self.resync = true;
            return vec![];
        }
        let now = Instant::now();
        let mut reads = self.read(self.reader, now);
        if !self.manual && !self.locked && self.probe.is_none_or(|next| now >= next) {
            self.probe = Some(now + Duration::from_millis(450));
            let other = self.other();
            let candidate = self.read(other, now);
            if better(other, candidate.len(), reads.len()) {
                self.reader = other;
                self.resync = true;
                self.states.clear();
                reads = candidate
            }
        }
        self.names.clear();
        self.states
            .retain(|id, _| reads.iter().any(|r| *id == r.id));
        let mut events = Vec::new();
        for mut r in reads {
            let id = r.id;
            self.names.push((id, std::mem::take(&mut r.name)));
            self.states
                .entry(id)
                .or_default()
                .apply(r, now, self.resync, &mut events);
        }
        self.resync = false;
        events.sort_by_key(|e| e.0);
        events.into_iter().map(|(_, id, k)| (id, k)).collect()
    }

    // SDL virtual joysticks live only in this process. Never address a physical
    // handle, post an OS event, or consume real input as part of the test.
    pub fn virtual_test(&mut self) -> Result<(), String> {
        let sdl = self.sdl.as_mut().ok_or("SDL3.dll tidak dapat dimuat")?;
        sdl.test = Some(vec![]);
        let previous = (self.reader, self.manual, self.locked);
        self.reader = Reader::Sdl;
        self.manual = true;
        self.locked = true;
        self.resync = true;
        let result = self.check_virtual();
        let sdl = self.sdl.as_mut().unwrap();
        for id in sdl.test.take().unwrap() {
            if let Some(d) = sdl.devices.remove(&id) {
                d.close(&sdl.api)
            }
            unsafe {
                (sdl.api.SDL_DetachVirtualJoystick)(id);
            }
        }
        sdl.scan = None;
        (self.reader, self.manual, self.locked) = previous;
        self.names.clear();
        self.states.clear();
        self.probe = None;
        self.resync = true;
        result
    }
    fn check_virtual(&mut self) -> Result<(), String> {
        let [built_in, first, second] = {
            let s = self.sdl.as_mut().unwrap();
            let ids = s.test.as_mut().unwrap();
            for i in 0..3 {
                let desc = VirtualPad {
                    version: std::mem::size_of::<VirtualPad>() as u32,
                    kind: if i == 0 { 1 } else { 0 },
                    padding: 0,
                    vendor: 0xfffe,
                    product: 30 + i,
                    axes: if i == 0 { 6 } else { 2 },
                    buttons: if i == 0 { 15 } else { 16 },
                    balls: 0,
                    hats: u16::from(i == 1),
                    reserved: [0; 116],
                };
                let id = unsafe { (s.api.SDL_AttachVirtualJoystick)(&desc) };
                if id == 0 {
                    return Err(format!("Gagal memasang stik virtual {i}"));
                }
                ids.push(id)
            }
            s.scan = None;
            [ids[0], ids[1], ids[2]]
        };
        self.poll(true);
        if self.names.len() != 3 {
            return Err("Tiga stik virtual belum terdeteksi".into());
        }
        let test = |pads: &mut Self, expected: &[(u32, Key)]| -> Result<(), String> {
            let got = pads.poll(true);
            if got != expected {
                return Err(format!("Input {got:?}, harapan {expected:?}"));
            }
            Ok(())
        };
        self.simulate(built_in, &[Right])?;
        self.simulate(built_in, &[Right, A])?;
        self.simulate(built_in, &[])?;
        test(self, &[(built_in, Right), (built_in, A)])?;
        // End-to-end route, including the lobby transition and both answer locks.
        let mut game = crate::app::Game::new(crate::bank::root());
        game.activate(1);
        game.activate(1);
        game.activate(0);
        game.device_update(self.devices());
        for (id, side) in [(first, Left), (second, Right)] {
            self.simulate(id, &[side])?;
            self.simulate(id, &[])?;
            game.pads(self.poll(true));
        }
        if game.seats != [Some(first), Some(second)] {
            return Err("Kursi duel SDL salah".into());
        }
        game.start();
        game.advance(5.);
        if game.page != crate::app::Page::Play {
            return Err(format!("Duel gagal {}", game.msg));
        }
        for n in 1..=40 {
            self.simulate(first, &[Down])?;
            self.simulate(second, &[Up])?;
            self.simulate(built_in, &[A])?;
            self.simulate(first, &[Down, A])?;
            self.simulate(second, &[Up, A])?;
            for id in [first, second, built_in] {
                self.simulate(id, &[])?
            }
            game.pads(self.poll(true));
            if game.player[0].chosen != Some(1)
                || game.player[1].chosen != Some(3)
                || game.player.iter().any(|p| p.total != n)
            {
                return Err(format!("Duel SDL tidak serentak di putaran {n}"));
            }
            game.advance(0.7);
        }
        self.simulate(first, &[A])?;
        self.simulate(second, &[A])?;
        test(self, &[(first, A), (second, A)])?;
        test(self, &[])?;
        self.simulate(first, &[])?;
        self.simulate(second, &[])?;
        for direction in [Down, Right, Up, Left] {
            self.simulate(first, &[direction])?;
            self.simulate(second, &[direction])?;
            self.simulate(second, &[direction, A])?;
            self.simulate(first, &[direction, A])?;
            self.simulate(first, &[])?;
            self.simulate(second, &[])?;
            test(
                self,
                &[
                    (first, direction),
                    (second, direction),
                    (second, A),
                    (first, A),
                ],
            )?;
        }
        self.tilt_virtual(first, 0, 30000)?;
        self.tilt_virtual(second, 30000, 0)?;
        self.simulate(first, &[A])?;
        self.simulate(second, &[A])?;
        test(
            self,
            &[(first, Down), (second, Right), (first, A), (second, A)],
        )?;
        test(self, &[])?;
        self.poll(false);
        self.simulate(first, &[])?;
        self.simulate(second, &[])?;
        self.simulate(second, &[A])?;
        test(self, &[])?;
        self.simulate(second, &[])?;
        self.simulate(second, &[A])?;
        test(self, &[(second, A)])?;
        // Disconnecting P2 must not renumber either of the other devices.
        let s = self.sdl.as_mut().unwrap();
        if !unsafe { (s.api.SDL_DetachVirtualJoystick)(second) } {
            return Err("Cabut P2".into());
        }
        s.test.as_mut().unwrap().pop();
        test(self, &[])?;
        if self.names.len() != 2 || self.names.iter().any(|(id, _)| *id == second) {
            return Err("ID lama P2 tertinggal".into());
        }
        let s = self.sdl.as_mut().unwrap();
        let desc = VirtualPad {
            version: std::mem::size_of::<VirtualPad>() as u32,
            kind: 0,
            padding: 0,
            vendor: 0xfffe,
            product: 32,
            axes: 2,
            buttons: 16,
            balls: 0,
            hats: 0,
            reserved: [0; 116],
        };
        let replacement = unsafe { (s.api.SDL_AttachVirtualJoystick)(&desc) };
        if replacement == 0 {
            return Err("Sambung P2".into());
        }
        s.test.as_mut().unwrap().push(replacement);
        s.scan = None;
        test(self, &[])?;
        if replacement == second || self.names.len() != 3 {
            return Err("Pemakaian ulang ID lama P2".into());
        }
        self.simulate(first, &[Left])?;
        self.simulate(replacement, &[Right])?;
        self.simulate(first, &[Left, A])?;
        self.simulate(replacement, &[Right, A])?;
        test(
            self,
            &[
                (first, Left),
                (replacement, Right),
                (first, A),
                (replacement, A),
            ],
        )?;
        Ok(())
    }
    fn simulate(&self, id: u32, keys: &[Key]) -> Result<(), String> {
        let s = self.sdl.as_ref().unwrap();
        let slot = s
            .test
            .as_ref()
            .and_then(|ids| ids.iter().position(|&k| k == id))
            .ok_or("Bukan stik virtual")?;
        let joy = s.devices[&id].joy;
        unsafe {
            if !(s.api.SDL_SetJoystickVirtualButton)(joy, 0, keys.contains(&A)) {
                return Err("Tombol virtual".into());
            }
            if slot == 1 {
                let mut v = 0;
                for (i, k) in [Up, Right, Down, Left].iter().enumerate() {
                    if keys.contains(k) {
                        v |= 1 << i
                    }
                }
                if !(s.api.SDL_SetJoystickVirtualHat)(joy, 0, v) {
                    return Err("Hat virtual".into());
                }
            } else {
                for (i, k) in [Up, Down, Left, Right].iter().enumerate() {
                    let button = if slot == 0 { 11 } else { 12 } + i as i32;
                    if !(s.api.SDL_SetJoystickVirtualButton)(joy, button, keys.contains(k)) {
                        return Err("D-pad virtual".into());
                    }
                }
            }
            (s.api.SDL_UpdateGamepads)();
        }
        Ok(())
    }
    fn tilt_virtual(&self, id: u32, x: i16, y: i16) -> Result<(), String> {
        let s = self.sdl.as_ref().unwrap();
        if !s.test.as_ref().is_some_and(|ids| ids.contains(&id)) {
            return Err("Bukan stik virtual".into());
        }
        let joy = s.devices[&id].joy;
        unsafe {
            if !(s.api.SDL_SetJoystickVirtualAxis)(joy, 0, x)
                || !(s.api.SDL_SetJoystickVirtualAxis)(joy, 1, y)
            {
                return Err("Analog virtual".into());
            }
            (s.api.SDL_UpdateGamepads)();
        }
        Ok(())
    }
}
impl Default for Pads {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sdl_duel() {
        Pads::new().virtual_test().unwrap();
    }
    #[test]
    fn sdl_wins_a_tie() {
        assert!(better(Reader::Sdl, 2, 2));
        assert!(!better(Reader::Xbox, 2, 2));
        assert!(better(Reader::Xbox, 3, 2));
        assert!(!better(Reader::Sdl, 0, 0));
    }
    #[test]
    fn simultaneous_snapshots() {
        let now = Instant::now();
        let mut edges = [Edges::default(), Edges::default()];
        let mut out = vec![];
        for (i, state) in edges.iter_mut().enumerate() {
            let snap = || Reading {
                id: i as u32,
                name: String::new(),
                sample: Sample {
                    xy: if i == 0 { [0, 30000] } else { [-32000, 0] },
                    keys: bit(A),
                },
                changes: vec![],
            };
            state.apply(snap(), now, false, &mut out);
            state.apply(snap(), now + Duration::from_millis(900), false, &mut out);
        }
        assert_eq!(
            out.into_iter()
                .map(|(_, id, k)| (id, k))
                .collect::<Vec<_>>(),
            vec![(0, Down), (0, A), (1, Left), (1, A)]
        );
    }
    #[test]
    fn no_drift_or_diagonal_slide() {
        let mut state = Edges::default();
        let start = Instant::now();
        let mut out = vec![];
        for (ms, xy) in [
            (0, [11000, 0]),
            (30, [25000, 24000]),
            (50, [30000, 0]),
            (400, [0, 31000]),
            (500, [0, 0]),
            (520, [0, -32768]),
        ] {
            state.apply(
                Reading {
                    id: 7,
                    name: String::new(),
                    sample: Sample { xy, keys: 0 },
                    changes: vec![],
                },
                start + Duration::from_millis(ms),
                false,
                &mut out,
            );
        }
        assert_eq!(
            out.into_iter().map(|(_, _, k)| k).collect::<Vec<_>>(),
            vec![Right, Up]
        );
    }
}
impl Drop for Sdl {
    fn drop(&mut self) {
        for d in self.devices.values() {
            d.close(&self.api)
        }
        unsafe { (self.api.SDL_QuitSubSystem)(GAMEPAD) }
    }
}

#[repr(C)]
#[derive(Default)]
struct XboxState {
    packet: u32,
    buttons: u16,
    lt: u8,
    rt: u8,
    x: i16,
    y: i16,
    rx: i16,
    ry: i16,
}
type GetState = unsafe extern "system" fn(u32, *mut XboxState) -> u32;
struct Xbox {
    _lib: Library,
    get: GetState,
    slots: [Option<u32>; 4],
    next_id: u32,
    retry: [Option<Instant>; 4],
}
impl Xbox {
    fn new() -> Option<Self> {
        let lib = Library::open(OsStr::new("xinput1_4.dll"), 0x800)?;
        let get = unsafe {
            std::mem::transmute::<Ptr, GetState>(lib.symbol(b"XInputGetState\0")?.as_ptr())
        };
        Some(Self {
            _lib: lib,
            get,
            slots: [None; 4],
            next_id: 0x80000000,
            retry: [None; 4],
        })
    }
    fn read(&mut self, now: Instant) -> Vec<Reading> {
        let mut out = Vec::new();
        for n in 0..4 {
            if self.retry[n].is_some_and(|t| now < t) {
                continue;
            }
            let mut s = XboxState::default();
            if unsafe { (self.get)(n as u32, &mut s) } != 0 {
                self.slots[n] = None;
                self.retry[n] = Some(now + Duration::from_millis(250));
                continue;
            }
            // A slot is not a hardware identity. After an observed disconnect,
            // issue a new ID and require the player to join again.
            if self.slots[n].is_none() {
                self.slots[n] = Some(self.next_id);
                self.next_id += 1;
            }
            let mut keys = u32::from(s.buttons & 15);
            for (mask, k) in [
                (16, Start),
                (32, View),
                (128, R3),
                (256, Lb),
                (512, Rb),
                (4096, A),
                (8192, B),
                (16384, X),
                (32768, Y),
            ] {
                if s.buttons & mask != 0 {
                    keys |= bit(k)
                }
            }
            if s.lt >= 128 {
                keys |= bit(Lt)
            }
            if s.rt >= 128 {
                keys |= bit(Rt)
            }
            out.push(Reading {
                id: self.slots[n].unwrap(),
                name: format!("Xbox / XInput {}", n + 1),
                sample: Sample {
                    keys,
                    xy: [s.x as i32, -(s.y as i32)],
                },
                changes: vec![],
            });
        }
        out
    }
}
