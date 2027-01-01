#![cfg_attr(not(test), windows_subsystem = "windows")]
mod app;
mod balap;
mod menu;
mod paint;
mod peraga;
mod sirkuit;
mod play;
use app::{Game, ModeKind, Page, KEYBOARD};
use balap::Drive;
use ketik::Typing;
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
mod gambar;
mod laga;
mod pads;
mod panen;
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
    // `--pratinjau 36 48` draws only some of the screens.
    let preview = args.iter().position(|x| x == "--pratinjau").map(|k| {
        let n = |k: usize, or| args.get(k).and_then(|n| n.parse().ok()).unwrap_or(or);
        n(k + 1, 0)..n(k + 2, SCENES).min(SCENES)
    });
    if kid.is_none() && preview.is_none() {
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
    let shift = typing.down(K::LeftShift);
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
/// What a player holds down while racing.
fn drive(g: &Game, pads: &Pads, typing: &Typing, i: usize) -> Drive {
    use KeyCode as K;
    let axis = |left: bool, right: bool| f32::from(i8::from(right) - i8::from(left));
    let down = |k| typing.down(k);
    let arrows = || Drive {
        steer: axis(down(K::Left), down(K::Right)),
        gas: down(K::Up),
        brake: down(K::Down),
        slide: [down(K::LeftShift), false],
        fire: down(K::Enter) || down(K::L),
        back: down(K::L),
    };
    if g.kb && i == 0 {
        return Drive {
            steer: axis(down(K::F), down(K::H)),
            gas: down(K::T),
            brake: down(K::G),
            slide: [down(K::R), false],
            fire: down(K::Y) || down(K::U),
            back: down(K::U),
        };
    }
    let id = match g.seats[i] {
        _ if g.kb => return arrows(),
        Some(KEYBOARD) => return arrows(),
        None if g.duel => return Drive::default(),
        None => g.hand.unwrap_or(KEYBOARD),
        Some(id) => id,
    };
    let on = |k| pads.held(id, k) || typing.holds(id, k);
    let lever = pads.lever(id).unwrap_or(0.);
    let typed = axis(typing.holds(id, Key::Left), typing.holds(id, Key::Right));
    let d = Drive {
        steer: (lever + typed).clamp(-1., 1.),
        gas: on(Key::A) || on(Key::Rt),
        brake: on(Key::X) || on(Key::Lt),
        slide: [on(Key::Lb), on(Key::Rb)],
        fire: on(Key::B) || on(Key::Y),
        back: on(Key::Y),
    };
    // Alone at the computer, the keyboard always works too.
    let k = if g.duel { Drive::default() } else { arrows() };
    Drive {
        steer: (d.steer + k.steer).clamp(-1., 1.),
        gas: d.gas || k.gas,
        brake: d.brake || k.brake,
        slide: [d.slide[0] || k.slide[0], d.slide[1]],
        fire: d.fire || k.fire,
        back: d.back || k.back,
    }
}
/// Screens for `--pratinjau`, one picture each.
const SCENES: usize = CHEERS + 50;
const CHEERS: usize = MODELS + peraga::SAMPLES.len();
const MODELS: usize = 48;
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
                g.player[0].q = g.lib.next(3, 4, 0, 0, 0).unwrap()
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
                g.player[0].q = g.lib.next(1, 4, 0, 0, 0).unwrap()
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
                g.player[0].q = g.lib.next(0, 4, 0, 0, 0).unwrap()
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
            g.goto(Page::Arena);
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
        36..=47 => {
            g.duel = !matches!(n, 38 | 40..=44 | 47);
            (g.course, g.chapter, g.level) = (2, 0, 1);
            g.seats = [Some(10), Some(40).filter(|_| g.duel)];
            g.hero = [3, 7];
            if n < 37 {
                g.goto(Page::Mode);
                g.sel = 5;
                return;
            }
            g.mode = ModeKind::Race;
            if n == 37 {
                g.goto(Page::Level);
                return;
            }
            if n < 40 {
                g.goto([Page::Hero, Page::Arena][n - 38]);
                g.pick = g.hero;
                return;
            }
            g.goto(Page::Arena);
            g.start();
            if n < 41 {
                g.count = 2.6;
                return;
            }
            g.count = 0.;
            // 41 and 42 race, 43 and 45 ask, 44 explodes, 46 is over and 47 shows the card.
            let far = [9., 47., 300., 300., 300., 400., 300.][n - 41];
            let mut t = 0.;
            while t < far && g.page == Page::Play {
                let ask = g.race.as_ref().is_some_and(|r| r.asks(0).is_some_and(|q| q.left < 5.));
                if ask && matches!(n, 43 | 45 | 47) {
                    break;
                }
                for i in 0..g.n() {
                    let k = (g.player[i].q.correct + usize::from(n == 44 || n == 46)) % 4;
                    let wait = matches!(n, 43 | 45 | 47);
                    if !wait && g.open(i) && g.race.as_ref().is_some_and(|r| !r.late(i)) {
                        g.answer(i, Some(k))
                    }
                }
                let hurt = g.race.as_ref().is_some_and(|r| r.karts[r.of(0).unwrap_or(0)].down.is_some());
                if n == 44 && hurt {
                    break;
                }
                auto(g, 0.05);
                g.advance(0.05);
                t += 0.05
            }
            return;
        }
        CHEERS.. => {
            cheers(g, n - CHEERS);
            return;
        }
        // A question of the bank with its model. Left: the puzzle. Right: the end of its proof.
        MODELS.. => {
            let model: serde_json::Value =
                serde_json::from_str(peraga::SAMPLES[n - MODELS]).unwrap();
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
/// The fire around the points at every heat, then the result page after every kind of round.
fn cheers(g: &mut Game, n: usize) {
    g.devices = vec![
        (10, "Xbox Wireless Controller".into()),
        (40, "PS4 Controller".into()),
    ];
    g.duel = !matches!(n, 7 | 8 | 29..=33);
    g.seats = [Some(10), Some(40).filter(|_| g.duel)];
    (g.alt, g.course, g.chapter, g.level) = ([false, true], [1, 2, 0][n % 3], 0, 1);
    let start = |g: &mut Game, mode| {
        g.mode = mode;
        g.goto(Page::Arena);
        g.start();
        (g.count, g.calm) = (0., 0.)
    };
    let row = |p: &mut app::Player, streak: usize, since: f32| {
        let was = app::heat(streak.saturating_sub(1));
        (p.streak, p.best, p.hits, p.total) = (streak, streak, streak, streak);
        (p.was, p.since, p.gain) = (was, since, if streak % 5 == 0 { 350 } else { 100 });
        p.score = 100 * streak as i32 + 250 * (streak / 5) as i32;
    };
    match n {
        // Every heat for P1 and another one for P2, at rest.
        0..=6 => {
            start(g, [ModeKind::Learn, ModeKind::Challenge, ModeKind::Survival][n % 3]);
            row(&mut g.player[0], [1, 2, 3, 5, 8, 11, 24][n], 3.);
            row(&mut g.player[1], [2, 3, 6, 9, 13, 1, 2][n], 3.);
            g.player[0].boss = n == 6
        }
        7 | 8 => {
            start(g, [ModeKind::Learn, ModeKind::Survival][n - 7]);
            row(&mut g.player[0], [6, 9][n - 7], 3.);
            g.player[0].boss = n == 8
        }
        // Points in the air, landing and counted. P2 missed.
        9..=14 => {
            start(g, ModeKind::Learn);
            let since = [0.1, 0.25, 0.4, 0.6, 0.8, 1.1][n - 9];
            row(&mut g.player[0], [3, 5, 8, 11, 5, 3][n - 9], since);
            let p = &mut g.player[0];
            (p.cheer, p.press) = (1.3 - since, n % 4);
            if since < 0.33 {
                (p.chosen, p.feedback) = (Some(p.q.correct), 0.33 - since);
                p.press = p.q.correct
            }
            let p = &mut g.player[1];
            (p.since, p.was, p.score) = (since, 3, 1250);
            if since < 0.62 {
                (p.chosen, p.feedback) = (Some((p.q.correct + 1) % 4), 0.62 - since)
            }
        }
        15..=19 => {
            start(g, ModeKind::Buzz);
            row(&mut g.player[0], [2, 3, 6, 8, 12][n - 15], 3.);
            row(&mut g.player[1], [0, 5, 9, 11, 3][n - 15], 0.3);
            g.player[0].score = [-100, 750, -1100, 2000, 3000][n - 15];
            g.player[1].gain = cermat::WIN;
            if n > 16 {
                for i in 0..2 {
                    let p = &mut g.player[i];
                    p.feedback = cermat::SHOW - 0.3;
                    p.chosen = (i == 1).then_some(p.q.correct);
                    p.press = p.q.correct
                }
            }
        }
        // Panen Buah: a boat comes, both pick, too many, just right, one leaves, the menu.
        44..=49 => {
            g.goto(Page::Home);
            g.activate(7);
            g.seats = [Some(10), Some(40).filter(|_| n != 44)];
            let wait = |g: &mut Game, s: f32| (0..(s * 20.) as usize).for_each(|_| g.advance(0.05));
            if n == 44 {
                return;
            }
            wait(g, 3.);
            (g.farm.boat.ask, g.farm.boat.load) = (8, [5, 7, 5, 5, 0][n - 45]);
            if n == 45 {
                return wait(g, 1.);
            }
            if n == 49 {
                return g.back();
            }
            g.farm.press(0, Key::A);
            wait(g, [0., 1.2, 2.8][n - 46])
        }
        // Pictures for the words of a question: four answers, its story, and an animal for none.
        36..=43 => {
            let want = (n - 36) / 2;
            g.duel = n % 2 == 0;
            g.seats[1] = Some(40).filter(|_| g.duel);
            g.course = [2, 9, 17, 15][want];
            start(g, ModeKind::Learn);
            for i in 0..g.n() {
                let (course, lib) = (g.course, &mut g.lib);
                let mut all = (0..4000).filter_map(|_| lib.next(course, 5, 0, 0, i).ok());
                let found = all.find(|q| {
                    let bare = q.visual.as_object().is_none_or(|v| v.is_empty());
                    let kind = match gambar::find(q) {
                        Some(gambar::Find::Each(_)) => 0,
                        Some(gambar::Find::Some(_)) => 1,
                        _ => 2,
                    };
                    bare && kind == want.min(2)
                });
                let p = &mut g.player[i];
                p.q = found.unwrap_or_else(|| p.q.clone());
                (p.cursor, p.moved, p.total) = (i + 1, true, n + i);
                if n > 41 || n == 40 && i == 1 {
                    (p.feedback, p.chosen) = (0.4, Some((p.q.correct + i) % 4))
                }
            }
        }
        // Chess: alone, with the answer of P2, and on the small cards of a fight.
        33..=35 => {
            start(g, if n < 35 { ModeKind::Learn } else { ModeKind::Fight });
            for (i, p) in g.player.iter_mut().enumerate() {
                p.q.topic = "Catur".into();
                p.q.visual = serde_json::json!({});
                let ask = ["Bidak putih di b6 maju 1 petak. Sampai di mana?", "Kuda catur ada di e4. Ke mana ia boleh melompat?"];
                p.q.text = ask[i].into();
                if n == 34 && i == 0 {
                    p.q.text = "Apa nama buah catur yang bisa melompat?".into()
                }
                p.q.options = [["b5", "b7", "c6", "a6"], ["e6", "f6", "g6", "h4"]][i].map(String::from).into();
                p.q.correct = 1
            }
            if n == 34 {
                g.answer(1, Some(1));
                g.player[1].feedback = 0.3
            }
        }
        20 | 21 => {
            // The same page while it still sleeps, and just before it wakes.
            cheers(g, 22);
            (g.quiet, g.party) = [(1.6, 3.2), (0.15, 1.75)][n - 20]
        }
        _ => {
            use ModeKind::*;
            let m = [
                Learn, Learn, Challenge, Survival, Buzz, Fight, Race, Learn, Challenge, Race, Learn,
            ];
            start(g, m[(n - 22).min(10)]);
            let set = |p: &mut app::Player, hits, total, best, score| {
                (p.hits, p.total, p.best, p.score) = (hits, total, best, score);
                p.mistakes = vec![(p.q.clone(), None); total - hits]
            };
            let (a, b) = match n {
                // A comeback, a draw, no miss, a long row, a narrow one.
                22 => ((21, 26, 7, 3100), (19, 23, 6, 2400)),
                23 => ((12, 15, 4, 1200), (12, 14, 4, 1200)),
                24 => ((6, 9, 3, 600), (14, 14, 14, 1900)),
                25 => ((15, 18, 9, 2250), (9, 12, 4, 900)),
                26 => ((6, 9, 3, 1200), (7, 8, 2, 1400)),
                27 => ((11, 15, 4, 0), (9, 15, 3, 0)),
                28 => ((7, 9, 4, 1500), (4, 8, 2, 900)),
                29 => ((17, 20, 6, 2200), (0, 0, 0, 0)),
                30 => ((3, 14, 1, 300), (0, 0, 0, 0)),
                31 => ((8, 10, 5, 1800), (0, 0, 0, 0)),
                _ => ((9, 9, 9, 1150), (0, 0, 0, 0)),
            };
            set(&mut g.player[0], a.0, a.1, a.2, a.3);
            set(&mut g.player[1], b.0, b.1, b.2, b.3);
            g.lag = if n == 22 { [900, 0] } else { [100, 300] };
            if let Some(b) = &mut g.bout {
                (b.side[0].stars, b.side[1].stars, b.side[0].low) = (2, 1, 0)
            }
            if let Some(r) = &mut g.race {
                let me = r.of(0).unwrap_or(0);
                let other = r.of(1);
                r.order.sort_by_key(|&k| (k != me, Some(k) != other));
                for (i, &k) in r.order.iter().enumerate() {
                    r.karts[k].done = Some(100. + 3. * i as f32)
                }
                g.lag = [0, 4]
            }
            g.finish();
            (g.quiet, g.party) = (0., [2.2, 0.][n % 2])
        }
    }
}
/// The players drive like rivals, for a preview.
fn auto(g: &mut Game, dt: f32) {
    if let Some(r) = &mut g.race {
        for i in 0..2 {
            if let Some(k) = r.of(i) {
                g.drive[i] = r.auto(k, dt)
            }
        }
    }
}
async fn run(shots: Option<std::ops::Range<usize>>, kid: Option<u64>) {
    let preview = shots.is_some();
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
    let mut sirkuit = None;
    let mut kebun = None;
    let mut full = false;
    let mut size = (0., 0.);
    let mut page = (g.page, 0.);
    let mut last = mouse_position();
    let mut moved = get_time();
    let mut shown = true;
    let (mut frame, std::ops::Range { start: mut shot, end }) = (0, shots.unwrap_or(0..0));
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
            } else if g.bout.is_some() || g.page == Page::Farm {
                g.advance(0.05)
            } else if g.race.is_some() && g.page == Page::Play {
                auto(&mut g, 0.02);
                g.advance(0.02)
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
            while let Some(c) = get_char_pressed() {
                typing.letter(c)
            }
            events.extend(typing.poll(&pads, active));
            if !events.is_empty() {
                stay_awake()
            }
            let mut list = pads.devices();
            list.extend(typing.sticks());
            g.device_update(list);
            g.desk = typing.desk;
            if active {
                keyboard(&mut g, &typing);
                if g.race.is_some() {
                    g.drive = [0, 1].map(|i| drive(&g, &pads, &typing, i))
                }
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
                if let (Page::Play, Some(r)) = (g.page, &g.race) {
                    for c in &r.karts {
                        let Some(i) = c.human else { continue };
                        let idle = if g.count > 0. && g.drive[i].gas { 0.5 } else { 0. };
                        let rev = (c.v.abs() / 31.).max(idle).min(1.) * (0.4 + 0.6 * r.pace);
                        // A word to listen to is more important.
                        let quiet = g.speaking.is_some() || c.down.is_some();
                        a.engine(i, rev, if quiet { 0.25 } else { 1. })
                    }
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
            Page::Pause => 1.,
            Page::Lobby if g.resume => 1.,
            _ => 0.3,
        };
        art.down &= !typing.clicked() && g.quiet <= 0. && get_time() - page.1 >= hold;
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
            Page::Home | Page::Grade | Page::Help | Page::Error | Page::Farm => None,
            Page::Course => Some(bank::COURSES.len()),
            _ => Some(g.course),
        };
        art.bg(place, g.stage());
        let pick = matches!(g.page, Page::Hero | Page::Arena);
        let run = g.page == Page::Play && g.race.is_some();
        if pick || run || g.page == Page::Play && g.bout.is_some() {
            let laga = laga.get_or_insert_with(|| laga::Laga::new(&g.lib.root));
            if run || pick && g.mode == ModeKind::Race {
                let sirkuit = sirkuit.get_or_insert_with(|| sirkuit::Sirkuit::new(&g.lib.root));
                if run {
                    sirkuit.draw(&mut g, &art, laga)
                } else if g.page == Page::Arena {
                    pilih::tracks(&mut g, &art, sirkuit)
                } else {
                    pilih::draw(&mut g, &art, laga, Some(sirkuit))
                }
            } else if pick {
                pilih::draw(&mut g, &art, laga, None)
            } else {
                laga.draw(&mut g, &art)
            }
        } else if g.page == Page::Farm {
            let kebun = kebun.get_or_insert_with(|| panen::Kebun::new(&g.lib.root));
            kebun.draw(&mut g, &art)
        } else if g.page == Page::Play {
            let laga = laga.get_or_insert_with(|| laga::Laga::new(&g.lib.root));
            play::draw(&mut g, &art, laga)
        } else {
            menu::menu(&mut g, &art, pads.label());
            if g.page == Page::Lobby && env!("CARGO_PKG_VERSION").contains("uji") {
                let note = format!("Ketikan terakhir: {}", typing.last);
                art.label(&note, 640., 697., 700., 16., paint::INK)
            }
        }
        frame += 1;
        // The arena camera needs two seconds of play to come to rest, a new map a moment.
        let slow = g.bout.is_some() || g.race.is_some() || g.page == Page::Arena || shot >= CHEERS + 36;
        if preview && frame == if slow { 40 } else { 3 } {
            set_default_camera();
            get_screen_data().export_png(&format!("layar-{shot}.png"));
            (frame, shot) = (0, shot + 1);
            if shot >= end {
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
