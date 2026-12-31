#![cfg_attr(not(test), windows_subsystem = "windows")]
mod app;
mod menu;
mod paint;
mod peraga;
mod play;
use app::{Game, Page, KEYBOARD};
use ketik::{Typing, TYPER};
use macroquad::prelude::*;
use pads::{Key, Pads};
use paint::Art;
mod atlas;
mod bank;
mod bocah;
mod cermat;
#[allow(dead_code)]
mod daftar;
mod gerak;
mod ketik;
mod laga;
mod pads;
mod pilih;
mod suara;
mod tarung;
mod tiga;
mod tokoh;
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
    if args.get(1).is_some_and(|x| x == "--hapus") {
        if let Err(e) = daftar::leave(args.get(2).map(String::as_str)) {
            daftar::ask("Petualangan Si Jenius", &e.to_string(), 0x10);
        }
        return;
    }
    let kid = args.iter().position(|x| x == "--uji-bocah");
    let kid = kid.map(|k| args.get(k + 1).and_then(|n| n.parse().ok()).unwrap_or(1));
    let preview = args.iter().any(|x| x == "--pratinjau");
    if kid.is_none() && !preview {
        std::panic::set_hook(Box::new(|_| {
            if std::thread::current().name() == Some("main") {
                // From another thread, so that the broken window gets no more messages.
                let _ = std::thread::spawn(|| {
                    daftar::ask("Petualangan Si Jenius", "Game berhenti karena ada kendala. Coba buka lagi. Kalau tetap gagal, perbarui driver kartu grafis.", 0x10)
                })
                .join();
            }
        }));
    }
    macroquad::Window::from_config(
        Conf {
            window_title: concat!("Petualangan Si Jenius • ", env!("CARGO_PKG_VERSION")).into(),
            window_width: 1280,
            window_height: 720,
            window_resizable: true,
            high_dpi: true,
            sample_count: 4,
            icon: Some(macroquad::miniquad::conf::Icon {
                small: *include_bytes!("../assets/logo/logo-16.rgba"),
                medium: *include_bytes!("../assets/logo/logo-32.rgba"),
                big: *include_bytes!("../assets/logo/logo-64.rgba"),
            }),
            platform: macroquad::miniquad::conf::Platform {
                swap_interval: kid.map(|_| 0),
                ..Default::default()
            },
            ..Default::default()
        },
        run(preview, kid),
    );
}
/// Windows does not count a stick as someone at the computer and would dim the screen.
fn stay_awake() {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadExecutionState(what: u32) -> u32;
    }
    unsafe { SetThreadExecutionState(3) };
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
fn keyboard(g: &mut Game, typing: &Typing) {
    use KeyCode as K;
    let is_key_pressed = |k| typing.pressed(k);
    if is_key_pressed(K::F11) {
        g.fullscreen = true
    }
    // Some USB sticks are nothing but a keyboard. Unless that is the player it may
    // not touch a stick's round. Space stays for the teacher.
    if !matches!(g.page, Page::Lobby | Page::Error) && g.outsider(KEYBOARD) {
        if is_key_pressed(K::Space) {
            g.stop(2)
        }
        return;
    }
    if is_key_pressed(K::Escape) {
        // B of a stick that types arrives as Esc, so it must not pause a round.
        if matches!(g.page, Page::Lobby | Page::Hero | Page::Arena | Page::Play) {
            g.keyboard(Key::B)
        } else {
            g.back()
        }
        return;
    }
    if g.page == Page::Play {
        if is_key_pressed(K::Space) {
            g.stop(2);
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
        // LB and LT of a stick that types.
        (K::Tab, if shift { Key::Lt } else { Key::Lb }),
    ] {
        if is_key_pressed(k) {
            g.keyboard(event)
        }
    }
}
/// Screens for `--pratinjau`, one picture each.
const SCENES: usize = 36 + peraga::SAMPLES.len();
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
                g.player[0].q = g.lib.next(3, 4, 0, 0, false).unwrap()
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
                g.player[0].q = g.lib.next(1, 4, 0, 0, false).unwrap()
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
                g.player[0].q = g.lib.next(0, 4, 0, 0, false).unwrap()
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
            g.seats = [Some(10), Some(40)];
            g.alt = [true, true];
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
            g.seats = [Some(10), Some(40)];
            g.alt = [false, true];
            g.start();
            if n == 24 {
                g.count = 0.;
                g.help(0, 0);
                g.player[1].done = true
            }
        }
        25 => {
            g.duel = true;
            (g.course, g.chapter) = (1, 0);
            g.goto(Page::Mode);
            g.sel = 3
        }
        26 => {
            g.mode = app::ModeKind::Fight;
            g.start();
            g.count = 0.;
            g.advance(2.)
        }
        27 => {
            for (i, stars, hits) in [(0, 1, 9), (1, 2, 11)] {
                g.bout.as_mut().unwrap().side[i].stars = stars;
                let p = &mut g.player[i];
                (p.total, p.hits, p.best) = (14, hits, 5);
                p.mistakes = vec![(p.q.clone(), None); 14 - hits]
            }
            g.goto(Page::Result)
        }
        28 => {
            // P1 is ready with the tiger, P2 still looks at the eagle.
            g.start();
            g.pick = [3, 6];
            g.pads(vec![(10, Key::A)])
        }
        29 => {
            g.hero = [3, 6];
            g.goto(Page::Arena);
            g.map = 6
        }
        30 | 31 => {
            // The clock of a Tantangan round runs out, and someone asks for a break.
            (g.duel, g.course, g.chapter) = (n == 31, 2, 0);
            g.mode = app::ModeKind::Challenge;
            g.start();
            g.calm = if n == 31 { 0. } else { 7.4 };
            g.player[0].time = 14.;
            g.halt = (n == 31).then_some((0, 2.3))
        }
        32 => {
            g.mode = app::ModeKind::Fight;
            g.start();
            g.count = 0.;
            g.advance(2.);
            (g.calm, g.halt) = (0., Some((1, 4.)))
        }
        33..=35 => {
            // Cerdas Cermat: both think, P1 was wrong, P2 took the points.
            g.mode = app::ModeKind::Buzz;
            g.course = [1, 0, 6][n - 33];
            g.alt = [true, false];
            g.start();
            (g.count, g.calm) = (0., 0.);
            (g.player[0].score, g.player[1].score) = (-100, 1250);
            let k = g.player[0].q.correct;
            if n == 33 {
                g.pads(vec![(40, Key::Right), (40, Key::Right)])
            }
            if n > 33 {
                g.answer(0, Some((k + 1) % 4))
            }
            if n > 34 {
                g.answer(1, Some(k));
                g.advance(1.2)
            }
        }
        // A question of the bank with its model. Left: the puzzle. Right: the end of its proof.
        36.. => {
            let model: serde_json::Value = serde_json::from_str(peraga::SAMPLES[n - 36]).unwrap();
            let q = g.lib.with_model(model["model"].as_str().unwrap());
            let Some(q) = q else { return };
            (g.duel, g.course, g.chapter) = (true, q.course, 0);
            g.mode = app::ModeKind::Learn;
            g.seats = [Some(10), Some(23)];
            g.alt = [true; 2];
            g.start();
            g.count = 0.;
            for p in &mut g.player {
                p.q = q.clone()
            }
            g.answer(1, Some(g.player[1].q.correct));
            g.player[1].feedback = 0.1
        }
        _ => (),
    }
    g.count = 0.
}
async fn run(preview: bool, kid: Option<u64>) {
    macroquad::rand::srand(if preview {
        41
    } else {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64
    });
    let mut g = Game::new(bank::root());
    if let Some(dir) = std::env::var_os("LOCALAPPDATA").filter(|_| !preview && kid.is_none()) {
        g.lib
            .remember(&std::path::Path::new(&dir).join("Petualangan Si Jenius/riwayat.txt"))
    }
    let mut art = Art::new(g.lib.root.clone());
    let mut pads = Pads::new();
    let mut typing = Typing::new();
    let mut kid = kid.map(bocah::Bocah::new);
    let mut audio = (!preview && kid.is_none()).then(|| suara::Audio::new(&g.lib.root));
    let mut laga = None;
    let mut full = false;
    let mut size = (0., 0.);
    let mut page = (g.page, 0.);
    let mut last = mouse_position();
    let mut moved = get_time();
    let mut shown = true;
    let (mut frame, mut shot) = (0, 0);
    loop {
        let active = focused();
        if let Some(kid) = &mut kid {
            // Several steps of the rules for every picture.
            for _ in 0..1 + kid.n(6) {
                if let Err(e) = kid.frame(&mut g, 0.05) {
                    let _ = std::fs::write("hasil-uji.txt", format!("GALAT {e}"));
                    std::process::exit(1)
                }
            }
        } else if preview {
            if frame == 0 {
                scene(&mut g, shot)
            } else if g.bout.is_some() {
                g.advance(0.05)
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
            // Holding goes on where there is much to pass, never over the answers.
            pads.glide = get_time() - page.1 > 0.3
                && matches!(
                    g.page,
                    Page::Course | Page::Hero | Page::Arena | Page::Book | Page::Review
                );
            let mut events = pads.poll(active);
            events.extend(typing.poll(&pads, active));
            if !events.is_empty() {
                stay_awake()
            }
            let mut list = pads.devices();
            if typing.alone {
                list.push((TYPER, "ROG Ally".into()))
            }
            g.device_update(list);
            g.desk = typing.desk;
            if active {
                keyboard(&mut g, &typing);
                g.step(events, get_frame_time().min(0.25));
            }
            if g.fullscreen {
                full = !full;
                if full {
                    size = (screen_width(), screen_height())
                }
                set_fullscreen(full);
                if !full {
                    // miniquad keeps the size of the screen, which hides the foot under the taskbar.
                    request_new_screen_size(size.0, size.1)
                }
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
        if page.0 != g.page {
            page = (g.page, get_time())
        }
        // A tap meant for the last page may not press a button of the new one.
        let hold = match g.page {
            Page::Pause | Page::Result => 1.,
            Page::Lobby if g.resume => 1.,
            _ => 0.3,
        };
        art.down &= !typing.clicked() && get_time() - page.1 >= hold;
        if let Some(kid) = &kid {
            let r = art.bounds;
            art.mouse = r.point() + vec2(kid.n(999) as f32, kid.n(999) as f32) / 999. * r.size();
            art.down = kid.n(3) == 0;
            if frame % 300 == 0 {
                let size = [
                    (1280., 720.),
                    (1920., 1080.),
                    (640., 900.),
                    (200., 120.),
                    (1600., 500.),
                ];
                let (w, h) = size[frame / 300 % size.len()];
                request_new_screen_size(w, h)
            }
        }
        let place = match g.page {
            Page::Home | Page::Grade | Page::Help | Page::Error => None,
            Page::Course => Some(bank::COURSES.len()),
            _ => Some(g.course),
        };
        art.bg(place, g.stage());
        let pick = matches!(g.page, Page::Hero | Page::Arena);
        if pick || g.page == Page::Play && g.bout.is_some() {
            let laga = laga.get_or_insert_with(|| laga::Laga::new(&g.lib.root));
            if pick {
                pilih::draw(&mut g, &art, laga)
            } else {
                laga.draw(&mut g, &art)
            }
        } else if g.page == Page::Play {
            play::draw(&mut g, &art)
        } else {
            menu::menu(&mut g, &art, pads.label())
        }
        frame += 1;
        // The arena camera needs two seconds of play to come to rest, a new map a moment.
        let slow = g.bout.is_some() || g.page == Page::Arena;
        if preview && frame == if slow { 40 } else { 3 } {
            set_default_camera();
            get_screen_data().export_png(&format!("layar-{shot}.png"));
            (frame, shot) = (0, shot + 1);
            if shot == SCENES {
                break;
            }
        }
        if let Some(kid) = kid.as_ref().filter(|_| frame % 500 == 0) {
            set_default_camera();
            get_screen_data().export_png(&format!("layar-{}.png", frame / 500));
            if frame == 20_000 {
                let _ = std::fs::write("hasil-uji.txt", format!("Bocah selesai\n{:#?}", kid.been));
                break;
            }
        }
        if g.exit && kid.is_none() {
            break;
        }
        next_frame().await;
    }
}
