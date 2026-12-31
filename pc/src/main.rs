#![cfg_attr(not(test), windows_subsystem = "windows")]
mod app;
mod menu;
mod paint;
mod play;
use app::{Game, Page, KEYBOARD};
use macroquad::prelude::*;
use pads::{Key, Pads};
use paint::Art;
mod atlas;
mod bank;
mod pads;
mod suara;
mod uji;
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.iter().any(|x| x == "--uji-lokal" || x == "--cek-bank") {
        let result = if args.iter().any(|x| x == "--cek-bank") {
            bank::Library::new(bank::root()).validate()
        } else {
            uji::run(true)
        };
        let ok = result.is_ok();
        let text = result.unwrap_or_else(|e| format!("GALAT {e}"));
        let _ = std::fs::write("hasil-uji.txt", text);
        std::process::exit(if ok { 0 } else { 1 })
    }
    let preview = args.iter().any(|x| x == "--pratinjau");
    macroquad::Window::from_config(
        Conf {
            window_title: concat!("Petualangan Si Jenius • ", env!("CARGO_PKG_VERSION")).into(),
            window_width: 1280,
            window_height: 720,
            window_resizable: true,
            high_dpi: true,
            sample_count: 4,
            ..Default::default()
        },
        run(preview),
    );
}
fn focused() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> isize;
        fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
    }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    pid == std::process::id()
}
fn keyboard(g: &mut Game) {
    use KeyCode as K;
    if is_key_pressed(K::F11) {
        g.fullscreen = true
    }
    // A ROG Ally in Desktop Mode and some USB sticks send keys. Unless that is the
    // player it may not touch a stick's round. Space stays for the teacher.
    if g.page != Page::Lobby && g.outsider(KEYBOARD) {
        if g.page == Page::Play && is_key_pressed(K::Space) {
            g.back()
        }
        return;
    }
    if is_key_pressed(K::Escape) {
        // B on a ROG Ally in Desktop Mode arrives as Esc.
        if g.page == Page::Lobby {
            g.keyboard(Key::B)
        } else {
            g.back()
        }
        return;
    }
    if g.page == Page::Play {
        if is_key_pressed(K::Space) {
            g.back();
            return;
        }
        for (i, keys) in [
            [K::A, K::B, K::C, K::D],
            [K::Key1, K::Key2, K::Key3, K::Key4],
        ]
        .iter()
        .enumerate()
        .take(if g.duel && !g.kb { 0 } else { g.n() })
        {
            for (k, &key) in keys.iter().enumerate() {
                if is_key_pressed(key) {
                    g.answer(i, Some(k));
                    g.claim(KEYBOARD)
                }
            }
        }
        if g.kb {
            for (k, key) in [K::Key5, K::Key6, K::Key7].into_iter().enumerate() {
                if is_key_pressed(key) {
                    g.help(1, k)
                }
            }
        }
    }
    let shift = is_key_down(K::LeftShift);
    for (k, event) in [
        (K::Up, Key::Up),
        (K::Down, Key::Down),
        (K::Left, Key::Left),
        (K::Right, Key::Right),
        (K::Enter, Key::A),
        (K::Backspace, Key::B),
        (K::F2, Key::Rt),
        (K::H, Key::Lb),
        (K::F, Key::Rb),
        (K::T, Key::Lt),
        // LB and LT of a ROG Ally in Desktop Mode. Its RB is a mouse click.
        (K::Tab, if shift { Key::Lt } else { Key::Lb }),
    ] {
        if is_key_pressed(k) {
            g.keyboard(event);
            break;
        }
    }
}
/// Screens for `--pratinjau`, one picture each.
const SCENES: usize = 25;
fn scene(g: &mut Game, n: usize) {
    match n {
        1 => {
            g.activate(1);
            g.activate(3);
            g.activate(2);
            g.devices = vec![(10, "Stik 1".into()), (23, "Stik 2".into())];
            g.pads(vec![(10, Key::Left), (23, Key::Right)]);
            g.pads(vec![(23, Key::Down), (23, Key::Rt)]);
            g.advance(1.)
        }
        2 => {
            g.start();
            for _ in 0..2500 {
                if g.player[0].q.text.contains("Surabaya") {
                    break;
                }
                g.player[0].q = g.lib.next(3, 4, 0, 0).unwrap()
            }
        }
        3 => {
            g.course = 1;
            g.start()
        }
        4 => {
            g.duel = false;
            g.course = 7;
            g.chapter = 1;
            g.start()
        }
        5 => {
            g.goto(Page::Book);
            g.sel = 3
        }
        6 => g.goto(Page::Course),
        7 => {
            g.course = 6;
            g.chapter = 0;
            g.start();
            g.speaking = Some(0)
        }
        8 => {
            g.course = 1;
            g.start();
            g.count = 0.;
            g.answer(0, Some((g.player[0].q.correct + 1) % 4));
            g.finish();
            g.activate(1)
        }
        9 => g.goto(Page::Result),
        10 => {
            g.course = 1;
            g.start();
            for _ in 0..50 {
                if g.player[0].q.visual["diagram"].is_string() {
                    break;
                }
                g.player[0].q = g.lib.next(1, 4, 0, 0).unwrap()
            }
            g.player[0].total = 15;
        }
        11 => {
            g.course = 0;
            g.start();
            for _ in 0..5000 {
                if g.player[0].q.visual["photo"].is_string() {
                    break;
                }
                g.player[0].q = g.lib.next(0, 4, 0, 0).unwrap()
            }
            g.player[0].total = 6;
        }
        12 => {
            g.duel = true;
            g.course = 7;
            g.start();
            g.count = 2.6;
            return;
        }
        13 => {
            g.duel = false;
            g.course = 9;
            g.start();
            g.count = 4.95;
            return;
        }
        14 => g.goto(Page::Grade),
        15 => {
            g.course = 2;
            g.goto(Page::Mode);
            g.sel = 1
        }
        16 => {
            g.course = 8;
            g.goto(Page::Level);
            g.sel = 2
        }
        17 => {
            g.course = 7;
            g.goto(Page::Chapter)
        }
        18 => {
            g.duel = true;
            g.course = 6;
            g.goto(Page::Pause)
        }
        19 => {
            g.course = 10;
            g.player[1].score = 1250;
            g.goto(Page::Result)
        }
        20 => {
            g.course = 1;
            g.devices = vec![
                (10, "Xbox Wireless Controller".into()),
                (23, "Rexus Gladius".into()),
                (31, "ROG Ally".into()),
                (40, "PS4 Controller".into()),
            ];
            g.reset_seats();
            g.goto(Page::Lobby);
            g.pads(vec![(31, Key::Left), (31, Key::A), (10, Key::A)]);
            g.advance(1.)
        }
        21 => g.goto(Page::Help),
        22 => {
            g.duel = true;
            g.course = 2;
            g.seats = [Some(10), Some(23)];
            g.alt = [true, false];
            g.start();
            g.count = 0.;
            g.player[0].boss = true;
            g.answer(0, Some(g.player[0].q.correct));
            g.answer(1, Some((g.player[1].q.correct + 1) % 4))
        }
        23 | 24 => {
            g.duel = true;
            g.course = 7;
            g.chapter = 1;
            g.seats = [Some(10), Some(23)];
            g.alt = [false, true];
            g.start();
            if n == 24 {
                g.count = 0.;
                g.help(0, 0);
                g.player[1].done = true
            }
        }
        _ => (),
    }
    g.count = 0.
}
async fn run(preview: bool) {
    macroquad::rand::srand(if preview {
        41
    } else {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64
    });
    let mut g = Game::new(bank::root());
    let mut art = Art::new(g.lib.root.clone());
    let mut pads = Pads::new();
    let mut audio = (!preview).then(|| suara::Audio::new(&g.lib.root));
    let mut full = false;
    let mut last = mouse_position();
    let mut moved = get_time();
    let mut shown = true;
    let mut frame = 0;
    loop {
        let active = focused();
        if preview {
            if frame % 3 == 0 {
                scene(&mut g, frame / 3)
            }
        } else {
            if !active && g.page == Page::Play {
                g.back()
            }
            if mouse_position() != last || is_mouse_button_pressed(MouseButton::Left) {
                moved = get_time();
                last = mouse_position()
            }
            let show = get_time() - moved < 3. || !active;
            if show != shown {
                show_mouse(show);
                shown = show
            }
            if g.switch {
                pads.lock(false);
                pads.switch();
                g.switch = false
            }
            pads.lock(g.seats.iter().any(Option::is_some));
            let events = pads.poll(active);
            g.device_update(pads.devices());
            if active {
                keyboard(&mut g);
                g.step(events, get_frame_time().min(0.25));
            }
            if g.fullscreen {
                full = !full;
                set_fullscreen(full);
                g.fullscreen = false
            }
            if let Some(ref mut a) = audio {
                let song = g.song();
                a.set(
                    song.unwrap_or(0),
                    g.music && song.is_some(),
                    g.sound,
                    !active || g.page == Page::Pause || g.resume,
                );
                if g.hush {
                    a.hush();
                    g.hush = false
                }
                for effect in g.sfx.drain(..) {
                    a.sfx(effect)
                }
                if let Some((i, path)) = g.cue() {
                    g.remaining = a.word(&path, i) + 0.25
                }
            }
        }
        art.frame();
        if !active || preview || !shown {
            art.mouse = vec2(-9999., -9999.);
            art.down = false
        }
        let place = match g.page {
            Page::Home | Page::Grade | Page::Help | Page::Error => None,
            Page::Course => Some(bank::COURSES.len()),
            _ => Some(g.course),
        };
        art.bg(place, g.stage());
        if g.page == Page::Play {
            play::draw(&mut g, &art)
        } else {
            menu::menu(&mut g, &art, pads.label())
        }
        if preview && frame % 3 == 2 {
            set_default_camera();
            get_screen_data().export_png(&format!("layar-{}.png", frame / 3));
            if frame / 3 + 1 == SCENES {
                break;
            }
        }
        if g.exit {
            break;
        }
        frame += 1;
        next_frame().await;
    }
}
