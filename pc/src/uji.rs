use crate::{
    app::*,
    bank::*,
    pads::{Key, Key::*, Pads},
};
#[test]
fn foto_geografi() {
    let folder = root().join("assets/foto");
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        let image = image::open(&path).unwrap();
        assert!(
            image.width() >= 320 && image.height() > 100,
            "{}",
            path.display()
        );
    }
}
pub fn duel() -> Result<(), String> {
    let mut g = Game::new(root());
    g.activate(1);
    g.activate(1);
    g.activate(2);
    assert_eq!(g.page, Page::Lobby);
    g.device_update(vec![
        (1, "Ally".into()),
        (43, "Dongle".into()),
        (65, "BT".into()),
    ]);
    g.pads(vec![(43, A), (1, A)]);
    assert_eq!(g.seats, [Some(43), None]);
    g.pads(vec![(43, A), (65, A)]);
    assert_eq!(g.seats, [Some(43), Some(65)]);
    g.pads(vec![(65, Left), (43, Start)]);
    assert_eq!(g.page, Page::Lobby);
    g.pads(vec![(65, Start)]);
    assert_eq!(g.grade, [4, 6]);
    assert_eq!(g.page, Page::Play);
    for _ in 0..100 {
        assert_ne!(g.player[0].q.id, g.player[1].q.id);
        g.pads(vec![(1, A), (43, Right), (65, Down), (65, Right)]);
        assert_eq!([g.player[0].cursor, g.player[1].cursor], [1, 2]);
        for i in 0..2 {
            g.player[i].cursor = g.player[i].q.correct
        }
        g.pads(vec![(43, A), (65, A)]);
        assert_eq!(g.player[0].hits, g.player[1].hits);
        g.advance(0.4);
    }
    assert_eq!(g.player[1].hits, 100);
    g.pads(vec![(43, A)]);
    g.pads(vec![(65, Down), (65, A)]);
    assert_eq!(g.player[1].chosen, Some(1));
    g.advance(0.7);
    g.device_update(vec![(1, "Ally".into()), (43, "Dongle".into())]);
    assert_eq!(g.page, Page::Lobby);
    assert!(g.resume);
    g.device_update(vec![
        (1, "Ally".into()),
        (43, "Dongle".into()),
        (88, "BT".into()),
    ]);
    g.advance(1.1);
    g.pads(vec![(88, A)]);
    g.pads(vec![(88, Rt), (88, Start)]);
    assert_eq!(g.page, Page::Play);
    g.pads(vec![(65, A), (88, Y)]);
    assert_eq!(g.player[1].chosen, Some(3));
    let total = g.player[0].total;
    g.advance(20.);
    g.advance(0.1);
    assert_eq!(g.player[0].total, total + 1);
    assert_eq!(g.player[0].time, 20.);
    assert_eq!(g.player[1].time, 19.9);
    Ok(())
}
pub fn run(validate: bool) -> Result<String, String> {
    let mut pads = Pads::new();
    pads.poll(true);
    let mut log = format!("Pembaca {} • {:?}\n", pads.label(), pads.devices());
    pads.virtual_test()?;
    log.push_str("SDL 3 stik virtual lulus\n");
    duel()?;
    log.push_str("100 pasang jawaban, P2 saat P1 terkunci, penyambungan ulang, timer lulus\n");
    if validate {
        log += &Library::new(root()).validate()?
    }
    Ok(log)
}
#[test]
fn duel_100() {
    duel().unwrap()
}
#[test]
fn listening_duel() {
    let mut g = Game::new(root());
    g.duel = true;
    g.kb = true;
    g.course = LISTEN;
    g.start();
    assert_eq!(g.page, Page::Play);
    assert!(g.cue().is_none());
    g.advance(0.55);
    let (i, path) = g.cue().unwrap();
    assert_eq!(i, 0);
    assert!(path.exists());
    g.remaining = 1.;
    assert!(g.cue().is_none());
    g.advance(1.1);
    assert_eq!(g.cue().unwrap().0, 1);
    let mut answers = [
        std::collections::HashSet::new(),
        std::collections::HashSet::new(),
    ];
    for _ in 0..100 {
        for i in 0..2 {
            answers[i].insert(g.player[i].q.id.clone());
            g.answer(i, Some(0))
        }
        g.advance(0.8);
    }
    assert!(answers[0].is_disjoint(&answers[1]));
}
#[test]
fn shuffle_restart() {
    let mut g = Game::new(root());
    g.course = 2;
    let mut seen = std::collections::HashSet::new();
    for _ in 0..5 {
        g.start();
        for _ in 0..50 {
            assert!(seen.insert(g.player[0].q.id.clone()));
            g.answer(0, Some(0));
            g.advance(0.8);
        }
    }
}
#[test]
fn waktu() {
    let mut g = Game::new(root());
    g.course = 1;
    g.mode = ModeKind::Challenge;
    g.start();
    for _ in 0..15 {
        g.answer(0, Some(g.player[0].q.correct));
        g.advance(0.4)
    }
    assert_eq!(g.player[0].time, 195.);
    g.advance(10.);
    assert_eq!(g.player[0].time, 182.);
    g.answer(0, Some((g.player[0].q.correct + 1) % 4));
    assert_eq!(g.player[0].time, 179.);
    g.mode = ModeKind::Survival;
    g.start();
    for l in (0..3).rev() {
        g.advance(19.9);
        assert_eq!(g.player[0].lives, l + 1);
        g.advance(0.2);
        assert_eq!(g.player[0].lives, l);
        g.advance(0.1)
    }
    assert_eq!(g.page, Page::Result);
    assert_eq!(g.player[0].mistakes.len(), 3);
}
#[cfg(test)]
fn duel_stik(mode: ModeKind) -> Game {
    let mut g = Game::new(root());
    g.duel = true;
    g.course = 1;
    g.mode = mode;
    g.device_update(vec![(1, "P1".into()), (2, "P2".into())]);
    g.seats = [Some(1), Some(2)];
    g.start();
    assert_eq!(g.page, Page::Play);
    g
}
#[test]
fn hasil_tidak_terhapus_tombol_sisa() {
    for (alt, key) in [(false, A), (true, B), (false, Start)] {
        let mut g = duel_stik(ModeKind::Learn);
        g.alt = [alt; 2];
        for p in &mut g.player {
            p.score = 4200;
            p.time = 0.01
        }
        g.step(vec![], 0.016);
        assert_eq!(g.page, Page::Result);
        g.step(vec![(2, key)], 0.016);
        g.key(0, key);
        assert_eq!(g.page, Page::Result);
        assert_eq!(g.player[0].score, 4200);
        g.step(vec![], 1.);
        g.pads(vec![(2, A)]);
        assert_eq!(g.page, Page::Play);
    }
}
#[test]
fn stik_lepas_tidak_membatalkan_duel() {
    let mut g = duel_stik(ModeKind::Learn);
    g.alt = [true; 2];
    g.player[0].score = 4200;
    g.device_update(vec![(1, "P1".into())]);
    for _ in 0..3 {
        g.step(vec![(1, B)], 0.6);
        assert_eq!(g.page, Page::Lobby);
        assert!(g.resume);
    }
    g.device_update(vec![(1, "P1".into()), (3, "P2".into())]);
    g.pads(vec![(3, A)]);
    g.pads(vec![(1, Start)]);
    assert_eq!(g.page, Page::Lobby);
    g.pads(vec![(3, Start)]);
    assert_eq!(g.page, Page::Play);
    assert_eq!(g.player[0].score, 4200);
    // Both seats empty, then a deliberate exit from the keyboard or mouse.
    g.device_update(vec![]);
    g.device_update(vec![(4, "P1".into())]);
    g.step(vec![], 1.1);
    g.pads(vec![(4, B)]);
    assert_eq!(g.page, Page::Lobby);
    g.back();
    assert_eq!(g.page, Page::Home);
}
#[test]
fn jeda_menahan_tombol_lawan() {
    let mut g = duel_stik(ModeKind::Learn);
    g.step(vec![(2, Start)], 0.016);
    for key in [Down, A, B] {
        g.step(vec![(1, key)], 0.016)
    }
    assert_eq!((g.page, g.sel), (Page::Pause, 0));
    assert_eq!(g.seats, [Some(1), Some(2)]);
    // Resuming by mouse must not leave the answer keys dead.
    g.activate(0);
    g.pads(vec![(1, A)]);
    assert_eq!(g.player[0].chosen, Some(0));
    g.step(vec![(2, Start)], 0.016);
    g.step(vec![], 1.);
    g.pads(vec![(2, Start)]);
    assert_eq!(g.page, Page::Play);
}
#[test]
fn alternate_mengirim_sorotan() {
    for (keys, answer) in [
        (vec![A], 0),
        (vec![Down, Down, A], 2),
        (vec![Down, Down, Y], 3),
    ] {
        let mut g = duel_stik(ModeKind::Learn);
        g.alt = [true; 2];
        g.pads(keys.into_iter().map(|k| (1, k)).collect());
        assert_eq!(g.player[0].chosen, Some(answer));
        // The next question returns to the direct layout.
        g.advance(0.7);
        g.pads(vec![(1, A)]);
        assert_eq!(g.player[0].chosen, Some(0));
    }
}
#[test]
fn tombol_mendahului_jam() {
    let mut g = duel_stik(ModeKind::Survival);
    g.player[0].time = 0.01;
    let correct = g.player[0].q.correct;
    g.player[0].cursor = correct;
    g.step(vec![(1, A)], 0.016);
    assert_eq!((g.player[0].hits, g.player[0].lives), (1, 3));
    // A press while the old result is visible cannot answer the next question.
    let old = g.player[0].q.id.clone();
    g.player[0].feedback = 0.01;
    g.step(vec![(1, A)], 0.016);
    assert_ne!(g.player[0].q.id, old);
    assert_eq!((g.player[0].chosen, g.player[0].total), (None, 1));
}
#[test]
fn boss_dan_combo() {
    let mut g = duel_stik(ModeKind::Learn);
    let jawab = |g: &mut Game, benar: bool| {
        let p = &g.player[0];
        let k = (p.q.correct + usize::from(!benar)) % 4;
        g.answer(0, Some(k));
        g.advance(1.);
        g.advance(0.);
    };
    for n in 1..=10 {
        assert!(!g.player[0].boss, "Boss terlalu cepat pada soal {n}");
        jawab(&mut g, true)
    }
    // Sepuluh soal 100 poin, dan bonus 250 pada jawaban kelima dan kesepuluh.
    assert_eq!(g.player[0].score, 1500);
    assert!(g.player[0].boss && !g.player[1].boss);
    jawab(&mut g, true);
    assert_eq!((g.player[0].score, g.player[0].bosses), (2000, 1));
    assert!(!g.player[0].boss);
    for _ in 12..=20 {
        jawab(&mut g, true)
    }
    assert!(g.player[0].boss);
    jawab(&mut g, false);
    assert!(!g.player[0].boss, "Boss yang gagal tidak diulang");
    assert_eq!((g.player[0].bosses, g.player[0].streak), (1, 0));
    g.finish();
    assert!(g.party > 0. && g.sfx.contains(&"clap"));
    let mut kosong = duel_stik(ModeKind::Learn);
    kosong.finish();
    assert_eq!(kosong.party, 0.)
}
/// Every button must be reachable, and a whole duel playable, without a mouse.
#[test]
fn semua_layar_dengan_stik() {
    for duel in [false, true] {
        for (page, buttons) in [
            (Page::Home, (0..7).collect::<Vec<_>>()),
            (Page::Grade, (0..3).collect()),
            (Page::Course, (0..12).collect()),
            (Page::Chapter, (0..7).collect()),
            (Page::Book, (0..9).collect()),
            (Page::Mode, (0..3).collect()),
            (Page::Level, (0..3).collect()),
            (Page::Pause, (0..6).filter(|&k| duel || k != 3).collect()),
            (Page::Result, (0..4).filter(|&k| duel || k != 2).collect()),
        ] {
            let mut g = Game::new(root());
            g.duel = duel;
            let mut seen = vec![0];
            let mut next = 0;
            while next < seen.len() {
                for key in [Up, Down, Left, Right] {
                    g.goto(page);
                    g.sel = seen[next];
                    g.pads(vec![(7, key)]);
                    if !seen.contains(&g.sel) {
                        seen.push(g.sel)
                    }
                }
                next += 1
            }
            seen.sort();
            assert_eq!(seen, buttons, "duel {duel}");
        }
    }
    // KEYBOARD is what a ROG Ally sends in Desktop Mode. It has no START there.
    for (one, two) in [(7, 8), (KEYBOARD, 8), (7, KEYBOARD)] {
        let mut g = Game::new(root());
        g.device_update(vec![(7, "Xbox".into()), (8, "PS".into())]);
        let press = |g: &mut Game, id: u32, key| {
            if id == KEYBOARD {
                g.keyboard(key)
            } else {
                g.pads(vec![(id, key)])
            }
            g.device_update(g.devices.clone());
        };
        for key in [Down, A, Right, A, A] {
            press(&mut g, one, key)
        }
        assert_eq!(g.page, Page::Lobby);
        press(&mut g, one, A);
        assert_eq!((g.page, g.seats), (Page::Lobby, [Some(one), None]));
        press(&mut g, two, A);
        // A double press on joining must not skip the choice of grade.
        press(&mut g, two, A);
        assert_eq!((g.page, g.seats), (Page::Lobby, [Some(one), Some(two)]));
        press(&mut g, two, Right);
        assert_eq!(g.grade, [4, 5]);
        g.advance(0.6);
        press(&mut g, one, A);
        assert_eq!((g.page, g.sure), (Page::Lobby, [true, false]));
        press(&mut g, two, A);
        assert_eq!(g.page, Page::Play);
        press(&mut g, one, Down);
        press(&mut g, two, Up);
        press(&mut g, one, A);
        press(&mut g, two, A);
        assert_eq!([g.player[0].chosen, g.player[1].chosen], [Some(1), Some(3)]);
        g.back();
        g.advance(1.1);
        for key in [Right, Right, Right, Right, A] {
            press(&mut g, one, key)
        }
        assert_eq!(g.page, Page::Result);
        g.advance(1.1);
        for key in [Up, A] {
            press(&mut g, two, key)
        }
        assert_eq!(g.page, Page::Home);
    }
    // A stick can leave a duel whose partner is gone, and a keyboard duel.
    let mut g = duel_stik(ModeKind::Learn);
    g.device_update(vec![(1, "P1".into())]);
    g.advance(1.1);
    for key in [Down, A] {
        g.pads(vec![(1, key)])
    }
    assert_eq!(g.page, Page::Home);
    let mut g = Game::new(root());
    g.duel = true;
    g.kb = true;
    g.start();
    g.pads(vec![(1, Start)]);
    assert_eq!(g.page, Page::Pause);
}
/// Any two of the connected sticks may play. The others cannot take part.
#[test]
fn hanya_stik_terkunci_yang_bermain() {
    let list: Vec<_> = (1..=4).map(|id| (id, format!("Stik {id}"))).collect();
    for (one, two) in [(2, 3), (2, 4), (4, 1)] {
        let others: Vec<u32> = (0..=4).filter(|id| ![one, two].contains(id)).collect();
        let all = |keys: &[Key]| -> Vec<_> {
            let pairs = others
                .iter()
                .flat_map(|&id| keys.iter().map(move |&k| (id, k)));
            pairs.collect()
        };
        let mut g = Game::new(root());
        g.device_update(list.clone());
        for key in [Down, A, Right, A, A] {
            g.pads(vec![(others[1], key)])
        }
        // The stick that worked the menu takes P1 by accident.
        g.pads(vec![(others[1], A)]);
        g.pads(vec![(one, A)]);
        g.step(vec![(one, A)], 0.6);
        g.pads(vec![(one, A)]);
        assert_eq!(g.seats, [Some(others[1]), Some(one)]);
        assert_eq!(g.sure, [false, true]);
        // The right one finds the lobby full, frees that seat and joins.
        g.pads(vec![(two, A)]);
        assert_eq!(g.seats, [Some(others[1]), Some(one)]);
        g.pads(vec![(others[2], Y)]);
        assert_eq!(g.seats, [Some(others[1]), Some(one)]);
        g.pads(vec![(two, A)]);
        g.pads(vec![(two, Y)]);
        g.pads(vec![(two, A)]);
        assert_eq!(g.seats, [Some(two), Some(one)]);
        // A refused keyboard has no Y, and mashing A then B must not evict anyone.
        for key in [A, B, A, B] {
            g.keyboard(key)
        }
        // Nobody else can start, leave or clear a confirmed seat.
        g.pads(all(&[Y, B, Start, View, Down, A]));
        assert_eq!((g.page, g.seats), (Page::Lobby, [Some(two), Some(one)]));
        g.pads(vec![(two, Start)]);
        assert_eq!(g.page, Page::Play);
        for _ in 0..3 {
            g.step(all(&[Down, A, B, X, Y, Start, View, Lb, Rb, Lt]), 0.016);
            for key in [Down, A, B, Start] {
                g.keyboard(key)
            }
        }
        assert_eq!(g.page, Page::Play);
        assert!(g
            .player
            .iter()
            .all(|p| p.cursor == 0 && p.total == 0 && p.aid == [true; 3]));
        // Unplugging an outsider changes nothing, and it cannot end a pause.
        let left = |id: &u32| *id != others[1];
        g.device_update(list.iter().filter(|d| left(&d.0)).cloned().collect());
        assert_eq!(g.page, Page::Play);
        g.device_update(list.clone());
        g.pads(vec![(one, Start)]);
        g.advance(1.1);
        g.pads(all(&[Start, B, Down, A]));
        g.keyboard(A);
        assert_eq!((g.page, g.sel), (Page::Pause, 0));
        g.pads(vec![(two, A)]);
        g.pads(vec![(two, A), (one, Down), (one, A)]);
        assert_eq!([g.player[0].chosen, g.player[1].chosen], [Some(0), Some(1)]);
    }
}
fn solo(id: u32) -> Game {
    let mut g = Game::new(root());
    g.device_update(vec![
        (5, "Ally".into()),
        (7, "Rumah".into()),
        (8, "Home".into()),
    ]);
    for _ in 0..9 {
        if g.page == Page::Play {
            break;
        }
        if id == KEYBOARD {
            g.keyboard(A)
        } else {
            g.pads(vec![(id, A)])
        }
    }
    assert_eq!((g.page, g.seats), (Page::Play, [Some(id), None]));
    g
}
#[test]
fn main_sendiri_hanya_stik_pemulai() {
    for (own, other) in [(8, 7), (7, 8), (7, KEYBOARD), (KEYBOARD, 7)] {
        let press = |g: &mut Game, id: u32, key: Key| {
            if id == KEYBOARD {
                g.keyboard(key)
            } else {
                g.pads(vec![(id, key)])
            }
        };
        let mut g = solo(own);
        for key in [Down, A, B, X, Y, Start, View, Lb, Rb, Lt] {
            press(&mut g, other, key)
        }
        let p = &g.player[0];
        assert_eq!((g.page, p.cursor, p.total), (Page::Play, 0, 0));
        g.back();
        press(&mut g, other, A);
        assert_eq!(g.page, Page::Pause);
        press(&mut g, own, A);
        press(&mut g, own, A);
        assert_eq!((g.page, g.player[0].total), (Page::Play, 1));
        // Off the question any stick may start the next round, and then owns it.
        g.finish();
        g.advance(1.1);
        press(&mut g, other, A);
        assert_eq!((g.page, g.seats[0]), (Page::Play, Some(other)));
    }
    // Losing the owner frees the round instead of stranding it.
    let mut g = solo(8);
    g.device_update(vec![(7, "Rumah".into())]);
    g.pads(vec![(7, A)]);
    assert_eq!((g.seats[0], g.player[0].total), (Some(7), 1));
}
/// A stick whose A arrives as Enter and B as Esc could play alone but never join.
#[test]
fn stik_mode_keyboard_bisa_duel() {
    for first in [KEYBOARD, 7] {
        let mut g = Game::new(root());
        g.device_update(vec![(5, "Ally".into()), (7, "Rumah".into())]);
        g.activate(1);
        g.activate(1);
        g.activate(0);
        let press = |g: &mut Game, id: u32, key: Key| match id {
            KEYBOARD => g.keyboard(key),
            _ => g.pads(vec![(id, key)]),
        };
        let second = KEYBOARD + 7 - first;
        for id in [first, second] {
            press(&mut g, id, A)
        }
        assert_eq!(g.seats, [Some(first), Some(second)]);
        g.advance(0.6);
        for id in [first, second] {
            press(&mut g, id, A)
        }
        assert_eq!(g.page, Page::Play);
        g.pads(vec![(5, Down), (5, A), (5, Start)]);
        press(&mut g, KEYBOARD, A);
        let at = |id| g.seats.iter().position(|s| *s == Some(id)).unwrap();
        assert_eq!(g.player[at(KEYBOARD)].total, 1);
        assert_eq!((g.page, g.player[at(7)].total), (Page::Play, 0));
    }
}
/// People download from the front page. It must offer the version being built.
#[test]
fn halaman_depan_menawarkan_versi_ini() {
    let v = env!("CARGO_PKG_VERSION");
    let read =
        |f| std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(f));
    let page = read("../README.md").unwrap();
    for file in ["Setup.exe", "Portable.zip"] {
        assert!(page.contains(&format!("/v{v}/Petualangan-Si-Jenius-{v}-{file}")))
    }
    assert!(page.contains(&format!("Versi terbaru: {v}")));
    assert!(read("Cara-Main.txt")
        .unwrap()
        .contains(&format!("JENIUS {v} ")));
}
#[test]
fn bantuan_sekali_tiap_permainan() {
    let mut g = duel_stik(ModeKind::Learn);
    let ids = g.seats.map(Option::unwrap);
    let next = |g: &mut Game| {
        g.answer(0, Some(g.player[0].q.correct));
        g.advance(0.8);
        assert!(g.player[0].ready())
    };
    g.pads(vec![(ids[0], Lb)]);
    assert_eq!(
        (g.player[0].hint, g.player[0].aid),
        (1, [false, true, true])
    );
    // The open hint can be read to the end, but not opened again.
    for _ in 0..g.player[0].q.hints.len() {
        g.pads(vec![(ids[0], Lb)])
    }
    g.pads(vec![(ids[0], Lb), (ids[0], Rb), (ids[0], Lt)]);
    let p = &g.player[0];
    assert_eq!((p.hint, p.hidden.len(), p.aid), (0, 2, [false; 3]));
    assert!(p.freeze > 0.);
    for _ in 0..12 {
        next(&mut g);
        g.player[0].freeze = 0.;
        g.pads(vec![(ids[0], Lb), (ids[0], Rb), (ids[0], Lt)]);
        for k in 0..3 {
            g.help(0, k)
        }
        let p = &g.player[0];
        assert_eq!((p.hint, p.hidden.len(), p.freeze), (0, 0, 0.));
    }
    // The other player keeps theirs, and a pause gives nothing back.
    assert_eq!(g.player[1].aid, [true; 3]);
    g.back();
    g.back();
    assert_eq!((g.page, g.player[0].aid), (Page::Play, [false; 3]));
    g.finish();
    g.start();
    assert_eq!(g.player[0].aid, [true; 3]);
}
