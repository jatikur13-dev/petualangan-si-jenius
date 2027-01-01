use crate::{
    app::*,
    bank::*,
    pads::{Key::*, Pads},
};
/// Cukup lama untuk pindah ke soal berikutnya, juga sesudah peragaan 3D.
const LANJUT: f32 = crate::peraga::SHOW + 0.1;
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
    g.pads(vec![(1, A), (43, Left), (1, Left)]);
    assert_eq!(g.seats, [Some(43), None]);
    g.pads(vec![(65, Right)]);
    assert_eq!(g.seats, [Some(43), Some(65)]);
    g.pads(vec![(65, Down), (43, Start)]);
    assert_eq!(g.page, Page::Lobby);
    g.pads(vec![(65, Start)]);
    assert_eq!(g.grade, [4, 6]);
    assert_eq!(g.page, Page::Play);
    g.advance(5.);
    for _ in 0..100 {
        assert_ne!(g.player[0].q.id, g.player[1].q.id);
        g.pads(vec![(1, A), (43, Right), (65, Down), (65, Right)]);
        assert_eq!([g.player[0].cursor, g.player[1].cursor], [1, 2]);
        for i in 0..2 {
            g.player[i].cursor = g.player[i].q.correct
        }
        g.pads(vec![(43, A), (65, A)]);
        assert_eq!(g.player[0].hits, g.player[1].hits);
        g.advance(LANJUT);
    }
    assert_eq!(g.player[1].hits, 100);
    g.pads(vec![(43, A)]);
    g.pads(vec![(65, Down), (65, A)]);
    assert_eq!(g.player[1].chosen, Some(1));
    g.advance(LANJUT);
    g.device_update(vec![(1, "Ally".into()), (43, "Dongle".into())]);
    assert_eq!(g.page, Page::Lobby);
    assert!(g.resume);
    g.device_update(vec![
        (1, "Ally".into()),
        (43, "Dongle".into()),
        (88, "BT".into()),
    ]);
    g.advance(1.1);
    g.pads(vec![(88, Left), (88, Right)]);
    g.pads(vec![(88, Rt), (88, Start)]);
    assert_eq!(g.page, Page::Play);
    g.advance(5.);
    g.pads(vec![(65, A), (88, Y)]);
    assert_eq!(g.player[1].chosen, Some(3));
    let total = g.player[0].total;
    g.advance(20.);
    g.advance(LANJUT);
    assert_eq!(g.player[0].total, total + 1);
    assert_eq!(g.player[0].time, 20.);
    assert_eq!(g.player[1].time, 20. - LANJUT);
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
    g.advance(5.);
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
        g.advance(LANJUT);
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
        g.advance(5.);
        for _ in 0..50 {
            assert!(seen.insert(g.player[0].q.id.clone()));
            g.answer(0, Some(0));
            g.advance(LANJUT);
        }
    }
}
#[test]
fn waktu() {
    let mut g = Game::new(root());
    g.course = 1;
    g.mode = ModeKind::Challenge;
    g.start();
    g.advance(5.);
    for _ in 0..15 {
        g.answer(0, Some(g.player[0].q.correct));
        g.advance(LANJUT)
    }
    assert_eq!(g.player[0].time, 195.);
    g.advance(10.);
    assert_eq!(g.player[0].time, 182.);
    g.answer(0, Some((g.player[0].q.correct + 1) % 4));
    assert_eq!(g.player[0].time, 179.);
    g.mode = ModeKind::Survival;
    g.start();
    g.advance(5.);
    for l in (0..3).rev() {
        g.advance(19.9);
        assert_eq!(g.player[0].lives, l + 1);
        g.advance(0.2);
        assert_eq!(g.player[0].lives, l);
        g.advance(LANJUT)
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
    g.advance(5.);
    g
}
/// START and the end of its three seconds, without the wait.
#[cfg(test)]
fn jeda(g: &mut Game, id: u32) {
    g.calm = 0.;
    g.pads(vec![(id, Start)]);
    let who = g.halt.expect("START meminta jeda").0;
    assert_eq!((g.page, g.halt), (Page::Play, Some((who, HALT))));
    g.halt = Some((who, 0.));
    g.advance(0.);
    assert_eq!((g.page, g.halt), (Page::Pause, None))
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
        // Children go on pressing until well into the cheering.
        for _ in 0..19 {
            g.step(vec![(2, key), (1, Left), (1, A)], 0.1);
            g.keyboard(key);
            g.key(0, key);
            g.back();
            assert_eq!((g.page, g.sel), (Page::Result, 3))
        }
        assert_eq!(g.player[0].score, 4200);
        g.step(vec![], 0.1);
        // One more A leads to the other games, never straight into the same one.
        g.pads(vec![(2, A), (1, A)]);
        assert_eq!((g.page, g.seats), (Page::Mode, [Some(1), Some(2)]));
    }
}
/// Every button of the result page after every game, alone, with two sticks and with one
/// keyboard for two. Nobody has to take a seat again.
#[test]
fn layar_akhir_memberi_pilihan() {
    for (duel, kb) in [(true, false), (true, true), (false, false)] {
        let mut g = Game::new(root());
        g.duel = duel;
        for &mode in g.modes() {
            for (way, pick) in [
                (vec![Left], 0),
                (vec![], 3),
                (vec![Right], 4),
                (vec![Right; 2], 5),
            ] {
                let mut g = Game::new(root());
                (g.duel, g.kb, g.course, g.mode) = (duel, kb, 1, mode);
                g.device_update(vec![(1, "P1".into()), (2, "P2".into())]);
                let seats = match (duel, kb) {
                    (_, true) => [None; 2],
                    (true, _) => [Some(1), Some(2)],
                    _ => [Some(1), None],
                };
                g.seats = seats;
                g.start();
                g.seats = seats;
                g.count = 0.;
                let right = g.player[0].q.correct;
                g.answer(0, Some(right));
                g.finish();
                assert!(g.player[0].hits < 2 && g.page == Page::Result);
                g.advance(WAKE + 0.01);
                // The second player may choose as well.
                let id = if duel { 2 } else { 1 };
                let press = |g: &mut Game, key| {
                    if kb {
                        g.keyboard(key)
                    } else {
                        g.pads(vec![(id, key)])
                    }
                };
                for key in way {
                    press(&mut g, key)
                }
                assert_eq!(g.sel, pick, "{mode:?}");
                press(&mut g, A);
                let drawn = matches!(mode, ModeKind::Fight | ModeKind::Race);
                let to = match pick {
                    0 if drawn => Page::Hero,
                    0 => Page::Play,
                    3 => Page::Mode,
                    4 => Page::Course,
                    _ => Page::Home,
                };
                let stay = if pick == 5 {
                    ([None; 2], false)
                } else {
                    (seats, kb)
                };
                assert_eq!(
                    (g.page, (g.seats, g.kb)),
                    (to, stay),
                    "{mode:?} {duel} {kb}"
                );
                if pick == 0 && !drawn {
                    assert_eq!((g.player[0].total, g.lag), (0, [0; 2]))
                }
                // From the map it is a subject, then a game, and there it goes.
                if pick == 4 {
                    press(&mut g, A);
                    assert_eq!(g.page, Page::Mode)
                }
                if matches!(pick, 3 | 4) {
                    press(&mut g, A);
                    assert_eq!(
                        (g.page, g.mode, g.seats),
                        (Page::Play, ModeKind::Learn, seats)
                    )
                }
            }
        }
    }
    // The two games with animals start from the same page, and the speed comes first.
    for (steps, pages) in [(3, vec![Page::Hero]), (5, vec![Page::Level, Page::Hero])] {
        let mut g = duel_stik(ModeKind::Learn);
        g.finish();
        g.advance(WAKE + 0.01);
        g.pads(vec![(1, A)]);
        g.pads(vec![(1, Right); steps]);
        for page in pages {
            g.pads(vec![(1, A)]);
            assert_eq!((g.page, g.seats), (page, [Some(1), Some(2)]))
        }
    }
    // Whoever lost the stick meanwhile takes a seat again, the other one stays.
    let mut g = duel_stik(ModeKind::Learn);
    g.finish();
    g.device_update(vec![(1, "P1".into())]);
    g.advance(WAKE + 0.01);
    g.pads(vec![(1, A)]);
    g.pads(vec![(1, A)]);
    assert_eq!((g.page, g.seats), (Page::Lobby, [Some(1), None]));
    g.device_update(vec![(1, "P1".into()), (3, "P2".into())]);
    g.pads(vec![(3, Right)]);
    g.pads(vec![(3, A)]);
    assert_eq!((g.page, g.player[0].total), (Page::Play, 0))
}
/// The fire grows with every row of right answers and says so once per step.
#[test]
fn nyala_ikut_benar_beruntun() {
    let steps = [0, 0, 1, 2, 2, 3, 3, 3, 4, 4, 4, 5, 5, 5];
    for (row, want) in steps.into_iter().enumerate() {
        assert_eq!(heat(row), want, "{row}")
    }
    let mut g = Game::new(root());
    (g.course, g.grade) = (1, [6; 2]);
    g.start();
    g.advance(5.);
    let run = |g: &mut Game, right: bool| {
        g.sfx.clear();
        let k = g.player[0].q.correct + usize::from(!right);
        g.answer(0, Some(k % 4));
        let (word, loud) = (g.player[0].lit(), g.sfx.contains(&"end"));
        assert!(word.is_none() || loud && g.player[0].cheer > 0.);
        assert!(g.player[0].since == 0. && g.player[0].press == k % 4);
        g.advance(LANJUT);
        assert!(g.player[0].since > 0.);
        word
    };
    for row in 1..=12 {
        let word = match row {
            3 => Some("Panas!"),
            5 => Some("Membara!"),
            8 => Some("Menyetrum!"),
            11 => Some("Luar biasa!"),
            _ => None,
        };
        assert_eq!(run(&mut g, true), word, "{row}")
    }
    // A miss puts it out without a word, and the next fire starts small.
    assert_eq!(
        (
            run(&mut g, false),
            g.player[0].was,
            heat(g.player[0].streak)
        ),
        (None, 5, 0)
    );
    assert_eq!(
        [(); 3].map(|_| run(&mut g, true)),
        [None, None, Some("Panas!")]
    );
    // Tarung has an effect of its own.
    let mut g = laga();
    g.player[0].streak = 2;
    g.sfx.clear();
    jawab(&mut g, [(1., true), (2., false)]);
    assert!(g.player[0].streak == 3 && g.player[0].cheer <= 0. && !g.sfx.contains(&"end"))
}
/// Won points reach the number first, then it counts up to the real score.
#[test]
fn poin_menghitung_naik() {
    use crate::play::tally;
    let mut p = Player {
        score: 1350,
        gain: 350,
        streak: 5,
        ..Default::default()
    };
    let mut last = 1000;
    for k in 0..=100 {
        p.since = k as f32 * 0.01;
        let (n, jump) = tally(&p);
        assert!((last..=1350).contains(&n) && (-0.001..=1.).contains(&jump));
        assert!(p.since > 0.45 || (n, jump) == (1000, 0.));
        last = n
    }
    assert_eq!(last, 1350);
    // A miss shows its price at once.
    (p.score, p.gain, p.streak, p.since) = (1250, -100, 0, 0.);
    assert_eq!(tally(&p), (1250, 0.))
}
/// The end of a round with hits, questions, best row and points of both players.
#[cfg(test)]
fn akhir(mode: ModeKind, set: [(usize, usize, usize, i32); 2], lag: [i32; 2]) -> Game {
    let mut g = duel_stik(mode);
    for (p, (hits, total, best, score)) in g.player.iter_mut().zip(set) {
        (p.hits, p.total, p.best, p.score) = (hits, total, best, score)
    }
    g.lag = lag;
    g.finish();
    g
}
#[test]
fn gelar_menurut_jalannya_permainan() {
    use ModeKind::*;
    for (set, lag, want, praise) in [
        // Far behind and still first.
        (
            [(9, 9, 9, 1500), (8, 9, 5, 1100)],
            [500, 200],
            "Comeback hebat!",
            ["9 kali benar terus!", "5 kali benar terus"],
        ),
        // In a long round 500 points are little.
        (
            [(30, 35, 7, 5000), (28, 35, 6, 3900)],
            [900, 200],
            "Hebat!",
            ["7 kali benar terus!", "6 kali benar terus"],
        ),
        (
            [(9, 9, 9, 1500), (8, 9, 5, 1100)],
            [499, 200],
            "Sempurna!",
            ["9 kali benar terus!", "5 kali benar terus"],
        ),
        // Four questions are too few to call it perfect.
        (
            [(4, 4, 4, 400), (1, 4, 1, 100)],
            [0, 300],
            "Unggul terus!",
            ["4 kali benar terus!", "Ayo balas!"],
        ),
        (
            [(1, 9, 1, 100), (10, 11, 8, 2000)],
            [1900, 100],
            "Api tak padam!",
            ["Ayo balas!", "8 kali benar terus!"],
        ),
        (
            [(5, 9, 2, 750), (6, 9, 2, 1000)],
            [300, 200],
            "Menang tipis!",
            ["Ayo balas!", "Benar terbanyak: 6"],
        ),
        (
            [(5, 8, 2, 750), (5, 9, 2, 1001)],
            [300, 0],
            "Unggul terus!",
            ["Paling teliti: 62%", "Juara!"],
        ),
        (
            [(5, 8, 2, 750), (5, 9, 2, 1001)],
            [300, 100],
            "Hebat!",
            ["Paling teliti: 62%", "Juara!"],
        ),
        (
            [(6, 8, 2, 750), (6, 8, 2, 750)],
            [300, 100],
            "Sama hebat!",
            ["Sama kuat!"; 2],
        ),
        (
            [(0, 0, 0, 0), (0, 0, 0, 0)],
            [0, 0],
            "Sama hebat!",
            ["Sama kuat!"; 2],
        ),
    ] {
        for mode in [Learn, Challenge, Survival, Buzz] {
            let g = akhir(mode, set, lag);
            assert_eq!(g.feat(), want, "{set:?}");
            assert_eq!([0, 1].map(|i| g.praise(i)), praise, "{set:?}")
        }
        // The same for the other side.
        let g = akhir(Learn, [set[1], set[0]], [lag[1], lag[0]]);
        assert_eq!(g.feat(), want, "{set:?}")
    }
    // Alone: the row and the share of right answers.
    for ((hits, total, best), want) in [
        ((9, 9, 9), "Sempurna!"),
        ((9, 20, 8), "Api tak padam!"),
        ((11, 20, 4), "Hebat!"),
        ((4, 4, 4), "Hebat!"),
        ((3, 20, 2), "Tetap semangat!"),
        ((0, 0, 0), "Tetap semangat!"),
    ] {
        let mut g = Game::new(root());
        g.start();
        let p = &mut g.player[0];
        (p.hits, p.total, p.best, p.score) = (hits, total, best, 100 * hits as i32);
        g.finish();
        assert_eq!(g.feat(), want, "{hits}/{total}")
    }
}
/// The worst gap comes from the real course of the game, not from the end.
#[test]
fn comeback_dicatat_selama_bermain() {
    let mut g = duel_stik(ModeKind::Learn);
    let mut turns = |i: usize, n: usize| {
        for _ in 0..n {
            g.answer(i, Some(g.player[i].q.correct));
            g.advance(LANJUT)
        }
        (g.lag, g.winner())
    };
    assert_eq!(turns(1, 5), ([750, 0], Some(1)));
    assert_eq!(turns(0, 9), ([750, 250 + 900 - 750], Some(0)));
    g.finish();
    assert_eq!(g.feat(), "Comeback hebat!");
    g.goto(Page::Result);
    g.activate(0);
    assert_eq!((g.page, g.lag), (Page::Play, [0; 2]));
    // Tarung counts the health, over all rounds.
    let mut g = laga();
    bout(&mut g).side[0].hp = 30;
    jawab(&mut g, [(2., false), (3., true)]);
    menuju(&mut g, Phase::Ask);
    let low = nyawa(&g)[0];
    assert!((1..=25).contains(&low));
    assert_eq!(
        (bout(&mut g).side.map(|s| s.low), g.lag),
        ([low, 100], [100 - low, 0])
    );
    bout(&mut g).side[1].hp = 1;
    jawab(&mut g, [(2., true), (3., false)]);
    menuju(&mut g, Phase::Intro);
    assert_eq!((nyawa(&g), bout(&mut g).side[0].low), ([100; 2], low));
    bout(&mut g).side[0].stars = 2;
    g.finish();
    assert_eq!((g.winner(), g.feat()), (Some(0), "Comeback hebat!"));
    for (low, lag, want) in [(26, 74, "Hebat!"), (100, 0, "Unggul terus!")] {
        bout(&mut g).side[0].low = low;
        g.lag[0] = lag;
        assert_eq!(g.feat(), want)
    }
    // Balapan counts places, and only the finish proves anything.
    let set = [(4, 6, 2, 900), (4, 6, 2, 700)];
    for (lag, gap, want) in [
        ([3, 1], Some(3.), "Comeback hebat!"),
        ([2, 1], Some(3.), "Hebat!"),
        ([2, 1], Some(0.9), "Menang tipis!"),
        ([0, 1], Some(3.), "Unggul terus!"),
        ([5, 1], None, "Hebat!"),
        ([0, 1], None, "Hebat!"),
    ] {
        let mut g = akhir(ModeKind::Race, set, lag);
        let r = g.race.as_mut().unwrap();
        let (a, b) = (r.of(0).unwrap(), r.of(1).unwrap());
        r.order.sort_by_key(|&k| (k != a, k != b));
        r.karts[a].done = gap.map(|_| 100.);
        r.karts[b].done = gap.map(|s| 100. + s);
        assert_eq!((g.winner(), g.feat()), (Some(0), want), "{lag:?} {gap:?}")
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
    g.pads(vec![(3, Right)]);
    g.pads(vec![(1, Start), (1, Right), (1, Up)]);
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
    jeda(&mut g, 2);
    for key in [Down, A, B] {
        g.step(vec![(1, key)], 0.016)
    }
    assert_eq!((g.page, g.sel), (Page::Pause, 0));
    assert_eq!(g.seats, [Some(1), Some(2)]);
    // Resuming by mouse must not leave the answer keys dead.
    g.activate(0);
    g.advance(3.);
    g.pads(vec![(1, A)]);
    assert_eq!(g.player[0].chosen, Some(0));
    jeda(&mut g, 2);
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
        g.advance(LANJUT);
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
        g.advance(LANJUT);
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
            (Page::Home, (0..8).collect::<Vec<_>>()),
            (Page::Grade, (0..3).collect()),
            (Page::Course, (0..COURSES.len()).collect()),
            (Page::Chapter, (0..7).collect()),
            (Page::Book, (0..9).collect()),
            (Page::Mode, (0..if duel { 6 } else { 4 }).collect()),
            (Page::Level, (0..3).collect()),
            (Page::Pause, (0..6).filter(|&k| duel || k != 3).collect()),
            (Page::Result, (0..6).filter(|&k| duel || k != 2).collect()),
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
        press(&mut g, one, Left);
        assert_eq!((g.page, g.seats), (Page::Lobby, [Some(one), None]));
        press(&mut g, two, Right);
        assert_eq!((g.page, g.seats), (Page::Lobby, [Some(one), Some(two)]));
        press(&mut g, two, Up);
        assert_eq!(g.grade, [4, 5]);
        press(&mut g, one, A);
        assert_eq!((g.page, g.sure), (Page::Lobby, [true, false]));
        press(&mut g, two, A);
        assert_eq!(g.page, Page::Play);
        g.advance(5.);
        press(&mut g, one, Down);
        press(&mut g, two, Up);
        press(&mut g, one, A);
        press(&mut g, two, A);
        assert_eq!([g.player[0].chosen, g.player[1].chosen], [Some(1), Some(3)]);
        g.back();
        g.advance(1.1);
        for key in [Right, Down, A] {
            press(&mut g, one, key)
        }
        assert_eq!(g.page, Page::Result);
        g.advance(2.1);
        for key in [Right, Right, A] {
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
    g.advance(5.);
    jeda(&mut g, 1)
}
/// Any two of the connected sticks may play. The others cannot take part.
#[test]
fn hanya_stik_terkunci_yang_bermain() {
    let list: Vec<_> = (1..=4).map(|id| (id, format!("Stik {id}"))).collect();
    for (one, two) in [(2, 3), (2, 4), (4, 1)] {
        let others: Vec<u32> = (0..=4).filter(|id| ![one, two].contains(id)).collect();
        let all = |keys: &[crate::pads::Key]| -> Vec<_> {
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
        // The stick that worked the menu cannot join by pressing A too often.
        g.pads(vec![(others[1], A), (others[1], Start)]);
        assert_eq!((g.page, g.seats), (Page::Lobby, [None; 2]));
        g.pads(vec![(others[1], Left)]);
        g.pads(vec![(one, Right), (one, A)]);
        assert_eq!(g.seats, [Some(others[1]), Some(one)]);
        assert_eq!(g.sure, [false, true]);
        // The right one finds that side taken, frees it and joins.
        g.pads(vec![(two, Left)]);
        assert_eq!(g.seats, [Some(others[1]), Some(one)]);
        g.pads(vec![(others[2], Y)]);
        assert_eq!(g.seats, [Some(others[1]), Some(one)]);
        g.pads(vec![(two, Right), (two, Y)]);
        assert_eq!(g.seats, [Some(others[1]), Some(one)]);
        g.pads(vec![(two, Left), (two, Y), (two, Left)]);
        assert_eq!(g.seats, [Some(two), Some(one)]);
        // A refused keyboard has no Y, and mashing A then B must not evict anyone.
        for key in [A, B, A, B] {
            g.keyboard(key)
        }
        // Nobody else can start, leave or clear a confirmed seat.
        g.pads(all(&[Y, B, Start, View, Down, A, Right, Y]));
        assert_eq!((g.page, g.seats), (Page::Lobby, [Some(two), Some(one)]));
        g.pads(vec![(two, Start)]);
        assert_eq!(g.page, Page::Play);
        g.advance(5.);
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
        jeda(&mut g, one);
        g.advance(1.1);
        g.pads(all(&[Start, B, Down, A]));
        g.keyboard(A);
        assert_eq!((g.page, g.sel), (Page::Pause, 0));
        g.pads(vec![(two, A)]);
        g.advance(3.);
        g.pads(vec![(two, A), (one, Down), (one, A)]);
        assert_eq!([g.player[0].chosen, g.player[1].chosen], [Some(0), Some(1)]);
    }
}
#[cfg(test)]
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
    g.advance(5.);
    g
}
#[test]
fn main_sendiri_hanya_stik_pemulai() {
    for (own, other) in [(8, 7), (7, 8), (7, KEYBOARD), (KEYBOARD, 7)] {
        let press = |g: &mut Game, id: u32, key: crate::pads::Key| {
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
        // A button still held from the round may not close the break at once.
        press(&mut g, own, A);
        assert_eq!(g.page, Page::Pause);
        g.advance(1.1);
        press(&mut g, own, A);
        g.advance(3.);
        press(&mut g, own, A);
        assert_eq!((g.page, g.player[0].total), (Page::Play, 1));
        // Off the question any stick may start the next round, and then owns it.
        g.finish();
        g.advance(2.1);
        for key in [Left, A] {
            press(&mut g, other, key)
        }
        assert_eq!((g.page, g.seats[0]), (Page::Play, Some(other)));
    }
    // The round was started on the keyboard and then the child takes a stick.
    let mut g = solo(KEYBOARD);
    jeda(&mut g, 7);
    g.advance(1.1);
    g.pads(vec![(7, A)]);
    assert_eq!(g.page, Page::Pause);
    g.pads(vec![(7, Start)]);
    g.advance(3.);
    g.pads(vec![(7, A)]);
    assert_eq!((g.seats[0], g.player[0].total), (Some(7), 1));
    // Losing the owner stops the clock, and any stick may go on with the round.
    let mut g = solo(8);
    g.device_update(vec![(7, "Rumah".into())]);
    assert_eq!(g.page, Page::Pause);
    g.advance(1.1);
    g.pads(vec![(7, A)]);
    g.advance(3.);
    g.pads(vec![(7, A)]);
    assert_eq!((g.seats[0], g.player[0].total), (Some(7), 1));
}
/// A stick whose A arrives as Enter and B as Esc could play alone but never join.
/// Panen Buah: whoever opens it picks left, the next one right, and a third stick does nothing.
#[test]
fn panen_buah_berdua() {
    let sticks = |ids: &[u32]| ids.iter().map(|&k| (k, format!("Stik {k}"))).collect();
    let mut g = Game::new(root());
    g.device_update(sticks(&[1, 43, 65]));
    g.step(vec![], 1.);
    g.pads(vec![(43, Down)]);
    g.pads(vec![(43, Down)]);
    g.pads(vec![(43, A)]);
    assert_eq!((g.page, g.seats), (Page::Farm, [Some(43), None]));
    (0..40).for_each(|_| g.step(vec![], 0.1));
    g.pads(vec![(65, A)]);
    assert_eq!(g.seats, [Some(43), Some(65)]);
    (g.farm.boat.ask, g.farm.boat.load) = (6, 0);
    g.pads(vec![(1, A), (1, B), (1, Start), (1, Right)]);
    assert_eq!((g.farm.menu, g.farm.boat.load), (None, 0));
    g.pads(vec![(43, A), (65, A)]);
    assert_eq!(g.farm.boat.load, 6);
    (0..10).for_each(|_| g.step(vec![], 0.1));
    assert_eq!(g.farm.phase, crate::panen::Phase::Cheer);
    // A stick that drops out stops nobody, and another one may take its tree.
    g.device_update(sticks(&[1, 43]));
    assert_eq!((g.page, g.seats), (Page::Farm, [Some(43), None]));
    g.pads(vec![(1, A)]);
    assert_eq!(g.seats, [Some(43), Some(1)]);
    // The small menu: B opens and closes it, and only its second button leaves.
    for key in [B, B, Start, A] {
        g.pads(vec![(1, key)])
    }
    assert_eq!((g.page, g.farm.menu), (Page::Farm, None));
    // Someone opened it and left: another stick still gets out.
    g.pads(vec![(1, B)]);
    g.device_update(sticks(&[43, 65]));
    for key in [A, Right, A] {
        g.pads(vec![(65, key)])
    }
    assert_eq!((g.page, g.seats), (Page::Home, [None; 2]))
}
#[test]
fn stik_mode_keyboard_bisa_duel() {
    for first in [KEYBOARD, 7] {
        let mut g = Game::new(root());
        g.device_update(vec![(5, "Ally".into()), (7, "Rumah".into())]);
        g.activate(1);
        g.activate(1);
        g.activate(0);
        let press = |g: &mut Game, id: u32, key: crate::pads::Key| match id {
            KEYBOARD => g.keyboard(key),
            _ => g.pads(vec![(id, key)]),
        };
        let second = KEYBOARD + 7 - first;
        press(&mut g, first, Left);
        press(&mut g, second, Right);
        assert_eq!(g.seats, [Some(first), Some(second)]);
        for id in [first, second] {
            press(&mut g, id, A)
        }
        assert_eq!(g.page, Page::Play);
        g.advance(5.);
        g.pads(vec![(5, Down), (5, A), (5, Start)]);
        press(&mut g, KEYBOARD, A);
        let at = |id| g.seats.iter().position(|s| *s == Some(id)).unwrap();
        assert_eq!(g.player[at(KEYBOARD)].total, 1);
        assert_eq!((g.page, g.player[at(7)].total), (Page::Play, 0));
    }
}
/// The map opens on the subject that was picked last, after a restart as well.
#[test]
fn peta_ingat_pelajaran_terakhir() {
    let file = std::env::temp_dir().join(format!("jenius-peta-{}.txt", std::process::id()));
    let _ = std::fs::remove_file(&file);
    for (from, pick) in [(0, 9), (9, JAWA), (JAWA, 3)] {
        let mut g = Game::new(root());
        g.lib.remember(&file);
        g.activate(0);
        g.activate(1);
        assert_eq!((g.page, g.sel), (Page::Course, from));
        g.activate(pick);
        g.back();
        assert_eq!((g.page, g.sel), (Page::Course, pick));
    }
    std::fs::remove_file(&file).unwrap()
}
/// A docked ROG Ally with two more sticks shows no keyboard until somebody uses one.
#[test]
fn lobi_tanpa_keyboard_sampai_ada_yang_mengetik() {
    let mut g = Game::new(root());
    let sticks = [1, 2, 3].map(|id| (id, format!("Stik {id}")));
    g.device_update(sticks.to_vec());
    for k in [1, 1, 0] {
        g.activate(k)
    }
    assert_eq!((g.page, g.rows()), (Page::Lobby, vec![1, 2, 3]));
    for _ in 0..6 {
        g.pads(vec![(2, Down)]);
        assert_ne!(g.sel, 3, "Stik tersesat ke Pakai keyboard")
    }
    g.keyboard(Left);
    assert_eq!(g.rows(), [1, 2, 3, KEYBOARD]);
    assert_eq!(g.seats[0], Some(KEYBOARD));
}
/// A sign without a shape in the game fonts would reach children as an empty box.
#[test]
fn semua_huruf_bank_punya_bentuk() {
    let face = |f| ttf_parser::Face::parse(f, 0).unwrap();
    let faces = [
        face(include_bytes!("../assets/LilitaOne0.ttf").as_slice()),
        face(include_bytes!("../assets/Nunito0.ttf")),
    ];
    let jawa = face(include_bytes!("../assets/NotoSansJavanese.ttf"));
    let mut seen = std::collections::BTreeSet::new();
    for folder in std::fs::read_dir(root().join("bank")).unwrap() {
        let folder = folder.unwrap().path();
        if folder.is_dir() {
            for file in std::fs::read_dir(folder).unwrap() {
                seen.extend(
                    std::fs::read_to_string(file.unwrap().path())
                        .unwrap()
                        .chars(),
                )
            }
        }
    }
    assert!(seen.len() > 90);
    for c in seen.into_iter().filter(|c| !c.is_control()) {
        // Art::line draws the arrow itself.
        let ok = match c {
            '→' => true,
            '\u{a980}'..='\u{a9df}' => jawa.glyph_index(c).is_some(),
            _ => faces.iter().all(|f| f.glyph_index(c).is_some()),
        };
        assert!(ok, "{c} U+{:04X}", c as u32)
    }
}
#[test]
fn musik_tiap_pelajaran() {
    let mut g = solo(1);
    g.goto(Page::Home);
    assert_eq!(g.song(), Some(0));
    // The map invites with any subject but the last one.
    g.course = 3;
    let mut invited = std::collections::HashSet::new();
    for _ in 0..400 {
        g.goto(Page::Course);
        g.advance(2.);
        invited.insert(g.song().unwrap());
    }
    assert!(invited.len() == COURSES.len() - 1 && !invited.contains(&4) && !invited.contains(&0));
    // The song follows the cursor once it rests on an island.
    let first = g.song();
    g.sel = 1;
    g.advance(0.3);
    g.sel = 7;
    g.advance(0.3);
    assert_eq!(g.song(), first, "still travelling");
    g.advance(0.3);
    assert_eq!(g.song(), Some(8));
    // The same song goes on inside the subject.
    g.activate(7);
    assert_eq!((g.page, g.song()), (Page::Chapter, Some(8)));
    g.course = 1;
    g.start();
    assert_eq!((g.page, g.song()), (Page::Play, Some(2)));
    // Words must be heard, so Listening has a song on the map only.
    g.course = LISTEN;
    assert_eq!(g.song(), None);
    g.mode = ModeKind::Fight;
    g.course = 1;
    assert_eq!(g.song(), Some(crate::suara::FIGHT));
    g.goto(Page::Mode);
    assert_eq!(g.song(), Some(2))
}
#[test]
fn contekan_hanya_di_bab_aksara() {
    let mut g = solo(1);
    for (course, chapter, crib) in [
        (JAWA, 1, true),
        (JAWA, 0, false),
        (JAWA, 2, false),
        (1, 1, false),
    ] {
        (g.course, g.chapter) = (course, chapter);
        assert_eq!(g.crib(), crib)
    }
}
/// People download from the front page. It must offer the version being built.
#[test]
fn halaman_depan_menawarkan_versi_ini() {
    let v = env!("CARGO_PKG_VERSION");
    if v.contains("uji") {
        return;
    }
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
        g.advance(LANJUT);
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
/// Whoever can answer can use every help, on both sides and on any device.
#[test]
fn bantuan_cukup_dengan_arah_dan_a() {
    for seats in [[1, 2], [1, KEYBOARD], [KEYBOARD, 2]] {
        let mut g = duel_stik(ModeKind::Learn);
        g.seats = seats.map(Some);
        for (i, id) in seats.into_iter().enumerate() {
            let press = |g: &mut Game, keys: &[crate::pads::Key]| {
                g.pads(keys.iter().map(|&k| (id, k)).collect());
                let p = &g.player[i];
                assert_eq!(p.total, 0);
                (p.aim, p.cursor)
            };
            assert_eq!(press(&mut g, &[Down; 3]), (None, 3));
            assert_eq!(press(&mut g, &[Down]).0, Some(0));
            assert_eq!(press(&mut g, &[Up]), (None, 3));
            assert_eq!(press(&mut g, &[Down, Down]), (None, 0));
            assert_eq!(press(&mut g, &[Up, Down, Left]).0, Some(2));
            assert_eq!(press(&mut g, &[A]), (None, 3));
            assert!(g.player[i].freeze > 0.);
            assert_eq!(press(&mut g, &[Down, Right]).0, Some(1));
            assert_eq!(press(&mut g, &[A]).0, None);
            assert_eq!(g.player[i].hidden.len(), 2);
            while press(&mut g, &[Down]).0.is_none() {}
            for page in 1..=g.player[i].q.hints.len() {
                assert_eq!(press(&mut g, &[A]).0, Some(0));
                assert_eq!(g.player[i].hint, page)
            }
            assert_eq!(press(&mut g, &[A]).0, None);
            assert_eq!((g.player[i].hint, g.player[i].aid), (0, [false; 3]));
            assert_eq!(press(&mut g, &[Down; 8]).0, None)
        }
    }
}
/// Presses left over from the lobby must never answer the first question.
#[test]
fn hitungan_mundur_menahan_tombol() {
    for duel in [false, true] {
        let mut g = Game::new(root());
        (g.duel, g.course) = (duel, LISTEN);
        g.device_update(vec![(1, "P1".into()), (2, "P2".into())]);
        g.seats = [Some(1), Some(2)];
        g.alt = [true, false];
        g.start();
        let mash = |g: &mut Game| {
            for key in [A, B, X, Y, Down, Lb, Rb, Lt, Start] {
                g.pads(vec![(1, key), (2, key)])
            }
            g.stop(2);
            assert_eq!((g.page, g.halt), (Page::Play, None));
            g.answer(0, Some(0));
            (0..3).for_each(|k| g.help(0, k));
            assert!(g.cue().is_none());
            let p = &g.player[0];
            assert_eq!((p.total, p.cursor, p.aid), (0, 0, [true; 3]));
            assert_eq!(p.time, g.seconds());
        };
        let mut seen = vec![];
        g.sfx.clear();
        while g.count > 0. {
            mash(&mut g);
            seen.push(g.count.ceil() as u32);
            g.advance(0.1)
        }
        seen.dedup();
        assert_eq!(seen, [5, 4, 3, 2, 1]);
        assert_eq!(g.sfx, ["count", "count", "count", "count", "go"]);
        // Going on after a pause counts from three, and that cannot be stopped either.
        jeda(&mut g, 1);
        g.advance(1.1);
        g.pads(vec![(1, A)]);
        assert_eq!((g.page, g.count), (Page::Play, 3.));
        mash(&mut g);
        g.advance(3.);
        g.pads(vec![(1, A)]);
        assert_eq!(g.player[0].chosen, Some(0));
    }
}
/// Any stick picks either side. Two confirmed players start the countdown.
#[test]
fn pilih_sisi() {
    for (one, two) in [(1, 2), (2, 1), (4, 3), (KEYBOARD, 3), (3, KEYBOARD)] {
        let mut g = Game::new(root());
        (g.duel, g.course) = (true, 1);
        g.device_update((1..=4).map(|id| (id, format!("Stik {id}"))).collect());
        g.goto(Page::Lobby);
        let mut press = |id, key| {
            g.pads(vec![(id, key)]);
            (g.page, g.seats, g.sure, g.grade)
        };
        press(two, Right);
        // Over the middle to the other side, and back again.
        press(one, Left);
        assert_eq!(press(two, Left).1, [Some(one), None]);
        assert_eq!(press(two, Left).1, [Some(one), None]);
        press(one, Right);
        press(one, Right);
        press(two, Left);
        assert_eq!(press(two, Left).1, [Some(two), Some(one)]);
        press(one, Left);
        press(two, Right);
        press(two, Right);
        assert_eq!(press(one, Left).1, [Some(one), Some(two)]);
        // Confirming fixes the side and the grade until B opens them again.
        press(two, A);
        press(two, Up);
        assert_eq!(press(two, Left).3, [4, 4]);
        press(two, B);
        assert_eq!(press(two, Up).3, [4, 5]);
        press(two, A);
        let end = press(one, A);
        assert_eq!(end.0, Page::Play);
        assert_eq!((end.1, end.2), ([Some(one), Some(two)], [true; 2]));
        assert_eq!(g.count, 5.);
    }
    // An empty lobby still offers its buttons to any stick.
    let mut g = Game::new(root());
    g.duel = true;
    g.goto(Page::Lobby);
    g.pads(vec![(1, Down), (1, A)]);
    assert!(g.kb && g.page == Page::Play);
    g.goto(Page::Lobby);
    g.reset_seats();
    g.pads(vec![(1, Up), (1, A)]);
    assert!(g.switch);
}
/// B is an answer and BACK sits beside START, so neither may stop a round.
#[test]
fn jeda_hanya_start() {
    for alt in [false, true] {
        let mut g = duel_stik(ModeKind::Learn);
        g.alt = [alt; 2];
        g.pads(vec![(1, B), (1, View), (2, View)]);
        assert_eq!(g.page, Page::Play);
        assert_eq!(g.player[0].chosen, alt.then_some(1));
        jeda(&mut g, 1)
    }
    // Esc is how B arrives from a ROG Ally in Desktop Mode.
    let mut g = solo(KEYBOARD);
    g.keyboard(B);
    assert_eq!((g.page, g.player[0].total), (Page::Play, 0));
}
/// Nobody pauses by accident: not in the first ten seconds, and never at once.
#[test]
fn jeda_menunggu_tiga_detik() {
    for mode in [ModeKind::Learn, ModeKind::Fight] {
        let mut g = duel_stik(mode);
        for _ in 0..99 {
            g.step(vec![(1, Start)], 0.1);
            g.stop(2);
            assert_eq!((g.page, g.halt), (Page::Play, None))
        }
        g.step(vec![], 0.2);
        // Whoever keeps pressing until something happens still gets the break.
        g.pads(vec![(2, Start), (1, Start)]);
        assert_eq!(g.halt, Some((1, HALT)));
        for _ in 0..29 {
            g.step(vec![(2, Start), (1, Start)], 0.1)
        }
        assert_eq!((g.page, g.halt.unwrap().0), (Page::Play, 1));
        g.step(vec![], 0.2);
        assert_eq!((g.page, g.halt), (Page::Pause, None));
        // Three seconds back in, and the ten seconds do not start again.
        g.back();
        assert_eq!((g.page, g.count), (Page::Play, 3.));
        g.advance(3.);
        g.stop(2);
        assert_eq!(g.halt, Some((2, HALT)));
        // Another window in front stops the game at once.
        g.back();
        assert_eq!((g.page, g.halt), (Page::Pause, None));
        g.finish();
        g.activate(0);
        assert!(g.page == Page::Hero || g.calm == 10.)
    }
}
/// A PlayStation pad has no letters: triangle, square, circle and cross are A to D from the top.
#[test]
fn tombol_ps_urut_dari_atas() {
    for (name, want) in [("PS4 Controller", [3, 2, 1, 0]), ("Rexus Gladius", [0, 1, 2, 3])] {
        for (key, answer) in [A, B, X, Y].into_iter().zip(want) {
            let mut g = duel_stik(ModeKind::Learn);
            g.devices[1].1 = name.into();
            g.alt = [true; 2];
            g.pads(vec![(2, key)]);
            assert_eq!(g.player[1].chosen, Some(answer), "{name} {key:?}");
            assert_eq!(g.look(2).order()[answer], [A, B, X, Y].iter().position(|k| *k == key).unwrap());
            // Once the cursor has moved, cross and A confirm it.
            g.advance(LANJUT);
            g.pads(vec![(2, Down), (2, A)]);
            assert_eq!(g.player[1].chosen, Some(1), "{name}")
        }
    }
}
#[test]
fn gambar_tombol_ikut_stik() {
    let mut g = Game::new(root());
    let ps = [
        "PS4 Controller",
        "DualSense Wireless Controller",
        "Wireless Controller",
    ];
    let xbox = [
        "Xbox Wireless Controller",
        "Xbox / XInput 1",
        "ROG Ally",
        "Rexus Gladius",
    ];
    let list = ps.iter().chain(&xbox).enumerate();
    g.device_update(list.map(|(k, s)| (k as u32 + 1, s.to_string())).collect());
    for id in 1..=7 {
        let want = if id < 4 { Look::Ps } else { Look::Xbox };
        assert_eq!(g.look(id), want, "{}", g.devices[id as usize - 1].1)
    }
    assert_eq!(g.look(KEYBOARD), Look::Keys);
    // A clone that lies about itself is corrected with X, until its owner is ready.
    (g.duel, g.course) = (true, 1);
    g.goto(Page::Lobby);
    g.pads(vec![(7, Left), (7, X)]);
    assert_eq!((g.look(7), g.aid_keys(0)[0]), (Look::Ps, "L1"));
    g.pads(vec![(7, A), (7, X)]);
    assert_eq!(g.look(7), Look::Ps);
}
#[cfg(test)]
use crate::tarung::{Act, Bout, Phase, Side, GAGS, LIMIT, READ};
/// Two sticks at the first question of a Tarung duel.
#[cfg(test)]
fn laga() -> Game {
    let mut g = duel_stik(ModeKind::Fight);
    menuju(&mut g, Phase::Ask);
    g
}
#[cfg(test)]
fn bout(g: &mut Game) -> &mut Bout {
    g.bout.as_mut().unwrap()
}
#[cfg(test)]
fn nyawa(g: &Game) -> [i32; 2] {
    g.bout.as_ref().unwrap().side.map(|s| s.hp)
}
/// Lets the fight run until a phase begins.
#[cfg(test)]
fn menuju(g: &mut Game, phase: Phase) {
    for _ in 0..1000 {
        g.step(vec![], 0.05);
        if bout(g).phase == phase {
            return;
        }
    }
    panic!("{phase:?} tidak datang")
}
/// Takes whatever is under the cursors, up to the countdown.
#[cfg(test)]
fn pilih(g: &mut Game, id: [u32; 2]) {
    g.pads(vec![(id[0], A), (id[1], A)]);
    g.advance(1.);
    assert_eq!(g.page, Page::Arena);
    g.pads(vec![(id[1], A)]);
    g.advance(2.)
}
/// Seconds before each player answers and whether it is right.
#[cfg(test)]
fn jawab(g: &mut Game, plan: [(f32, bool); 2]) -> Vec<Act> {
    assert_eq!(bout(g).phase, Phase::Ask);
    let first = usize::from(plan[1].0 < plan[0].0);
    let mut now = 0.;
    for i in [first, 1 - first] {
        g.advance(plan[i].0 - now);
        now = plan[i].0;
        let k = g.player[i].q.correct + usize::from(!plan[i].1);
        g.answer(i, Some(k % 4))
    }
    assert_eq!(bout(g).phase, Phase::Reveal);
    bout(g).acts.clone()
}
/// Who strikes, with how much, as an ultimate, dodged, and the knockout.
#[cfg(test)]
fn pukul(acts: &[Act]) -> Vec<(usize, i32, bool, bool, bool)> {
    acts.iter()
        .map(|a| match *a {
            Act::Hit {
                who,
                dmg,
                ult,
                dodged,
                ko,
                ..
            } => (who, dmg, ult, dodged, ko),
            _ => panic!("{a:?}"),
        })
        .collect()
}
#[test]
fn tarung_kursor_kosong() {
    for (key, first) in [(Right, 0), (Down, 0), (Left, 3), (Up, 3)] {
        let mut g = laga();
        assert_eq!([g.player[0].cursor, g.player[1].cursor], [EMPTY; 2]);
        g.pads(vec![(1, A), (2, A)]);
        assert_eq!([g.player[0].total, g.player[1].total], [0; 2]);
        g.pads(vec![(1, key), (1, A)]);
        assert_eq!(g.player[0].chosen, Some(first));
        assert_eq!(g.player[1].cursor, EMPTY)
    }
    // Long answers stand two by two. Steering skips what 50:50 hides, up to the help.
    let mut g = laga();
    let long = "Jawaban ini sengaja dibuat panjang supaya tidak muat dalam satu baris";
    g.player[0].q.options = vec![long.into(); 4];
    let press = |g: &mut Game, hidden: &[usize], keys: &[crate::pads::Key]| {
        g.player[0].hidden = hidden.to_vec();
        g.pads(keys.iter().map(|&k| (1, k)).collect());
        (g.player[0].cursor, g.player[0].aim)
    };
    for (key, k) in [(Right, 0), (Right, 1), (Down, 3), (Left, 2), (Up, 0)] {
        assert_eq!(press(&mut g, &[], &[key]), (k, None))
    }
    for (key, k) in [(Right, 3), (Up, 0), (Down, 3)] {
        assert_eq!(press(&mut g, &[1, 2], &[key]), (k, None))
    }
    assert_eq!(press(&mut g, &[], &[Up, Up, Right]), (1, Some(1)));
    assert_eq!(press(&mut g, &[], &[Down]), (1, None));
    // Only the lower row is left, so the help comes right above it.
    assert_eq!(press(&mut g, &[0, 1], &[Down, Up]), (3, Some(0)));
    assert_eq!(press(&mut g, &[], &[Right, A]).1, None);
    let p = &g.player[0];
    assert_eq!((p.hidden.len(), p.aid), (2, [true, false, true]));
    assert!(!p.hidden.contains(&p.cursor));
    // Short answers stand in one row. Down has nowhere to go.
    g.player[0].q.options = ["12", "15", "9", "30"].map(String::from).to_vec();
    g.player[0].cursor = EMPTY;
    for (key, k) in [(Right, 0), (Down, 0), (Left, 3), (Left, 2)] {
        assert_eq!(press(&mut g, &[], &[key]), (k, None))
    }
    assert_eq!(press(&mut g, &[0, 1], &[Up]), (2, Some(0)));
    assert_eq!(press(&mut g, &[0, 1], &[Up, Right]), (3, None));
    for (key, hidden) in [(Right, [0, 1]), (Up, [0, 3])] {
        g.player[0].cursor = EMPTY;
        g.player[0].hidden = hidden.to_vec();
        g.pads(vec![(1, key)]);
        assert_eq!(g.player[0].cursor, 2)
    }
}
#[test]
fn tarung_benar_salah_dan_waktu_habis() {
    let mut g = laga();
    let acts = jawab(&mut g, [(2., true), (3., false)]);
    assert_eq!(pukul(&acts), [(0, 15, false, false, false)]);
    // The bar only drops when the blow is shown, after three seconds of reading.
    assert_eq!(nyawa(&g), [100, 100]);
    g.advance(2.9);
    assert_eq!(bout(&mut g).phase, Phase::Reveal);
    g.advance(0.2);
    assert_eq!((bout(&mut g).phase, nyawa(&g)), (Phase::Act(0), [100, 85]));
    let p = &g.player;
    assert_eq!([p[0].mistakes.len(), p[1].mistakes.len()], [0, 1]);
    assert_eq!([p[0].streak, p[1].streak], [1, 0]);
    menuju(&mut g, Phase::Ask);
    let slip = |g: &mut Game, sulk| match bout(g).acts[..] {
        [Act::Slip { mute, dmg, .. }] => assert_eq!((mute, dmg), (sulk, 10)),
        _ => panic!("{:?}", bout(g).acts),
    };
    jawab(&mut g, [(1., false), (2., false)]);
    slip(&mut g, [false; 2]);
    menuju(&mut g, Phase::Ask);
    // Nobody right costs both a little.
    assert_eq!(nyawa(&g), [90, 75]);
    // One clock for both. When it ends, the silent ones are locked without an answer.
    g.advance(LIMIT - 0.1);
    assert_eq!(bout(&mut g).phase, Phase::Ask);
    g.advance(0.2);
    slip(&mut g, [true; 2]);
    for p in &g.player {
        assert_eq!((p.total, p.chosen), (3, None));
        assert_eq!(p.mistakes.last().unwrap().1, None)
    }
    menuju(&mut g, Phase::Ask);
    let k = g.player[0].q.correct + 1;
    g.answer(0, Some(k % 4));
    g.advance(READ + 0.1);
    slip(&mut g, [false, true])
}
/// The other one keeps the rest of the first twelve seconds, or five more.
#[test]
fn tarung_satu_jawaban_memotong_jam_bersama() {
    for right in [true, false] {
        for (late, left) in [(0., 12.), (4., 8.), (9., 5.), (19., 5.), (22., 3.)] {
            let mut g = laga();
            g.advance(late);
            assert_eq!(bout(&mut g).left, 25. - late);
            let k = g.player[1].q.correct + usize::from(!right);
            g.answer(1, Some(k % 4));
            assert_eq!(bout(&mut g).left, left);
            g.advance(left - 0.1);
            assert!(g.open(0) && !g.open(1));
            g.advance(0.2);
            let b = bout(&mut g);
            assert_eq!(
                (b.phase, b.side.map(|s| s.mute)),
                (Phase::Reveal, [true, false])
            );
            assert_eq!(b.side.map(|s| s.right), [Some(false), Some(right)]);
            assert_eq!((g.player[0].total, g.player[0].chosen), (1, None));
            // The next question has the whole clock again.
            menuju(&mut g, Phase::Ask);
            assert_eq!(bout(&mut g).left, LIMIT)
        }
    }
}
/// The last five seconds tick once each, however the clock got there.
#[test]
fn tarung_lima_detik_terakhir_berbunyi() {
    for early in [false, true] {
        let mut g = laga();
        let mut heard = vec![];
        for n in 0..600 {
            if early && n == 40 {
                g.answer(0, Some(0))
            }
            g.sfx.clear();
            g.step(vec![], 0.05);
            if g.sfx.contains(&"detik") {
                heard.push(bout(&mut g).left.ceil())
            }
        }
        assert_eq!(heard, [5., 4., 3., 2., 1.], "{early}")
    }
}
#[test]
fn tarung_balasan_dan_bentrok() {
    let mut g = laga();
    let acts = jawab(&mut g, [(4., true), (2., true)]);
    let [first, second] = [(1, 15, false, false, false), (0, 11, false, false, false)];
    assert_eq!(pukul(&acts), [first, second]);
    // Nobody has to read a correction, so the fight starts after a second.
    g.advance(1.);
    assert_eq!((bout(&mut g).phase, nyawa(&g)), (Phase::Act(0), [85, 100]));
    menuju(&mut g, Phase::Act(1));
    assert_eq!(nyawa(&g), [85, 89]);
    menuju(&mut g, Phase::Ask);
    let acts = jawab(&mut g, [(2., true), (2.5, true)]);
    assert!(matches!(acts[..], [Act::Clash { .. }]));
    menuju(&mut g, Phase::Ask);
    // Power grows in a clash, but only a real blow spends it.
    assert_eq!((nyawa(&g), bout(&mut g).side[0].power), ([85, 89], 2));
    let acts = jawab(&mut g, [(2., true), (2.6, true)]);
    let [first, second] = [(0, 45, true, false, false), (1, 33, true, false, false)];
    assert_eq!(pukul(&acts), [first, second]);
}
#[test]
fn tarung_combo_tenaga_dan_pamungkas() {
    let mut g = laga();
    let mut hp = 100;
    for (dmg, ult, power) in [
        (15, false, 1),
        (20, false, 2),
        (45, true, 0),
        (15, false, 1),
    ] {
        let acts = jawab(&mut g, [(2., true), (3., false)]);
        assert_eq!(pukul(&acts), [(0, dmg, ult, false, false)]);
        assert_eq!(acts[0].len(), if ult { 5.4 } else { 3.4 });
        assert_eq!(bout(&mut g).side[0].power, if ult { 3 } else { power });
        menuju(&mut g, Phase::Act(0));
        hp -= dmg;
        assert_eq!((nyawa(&g)[1], bout(&mut g).side[0].power), (hp, power));
        menuju(&mut g, Phase::Ask)
    }
    // Three in a row means in a row: a mistake starts both again.
    bout(&mut g).side[1].hp = 100;
    jawab(&mut g, [(2., false), (3., false)]);
    menuju(&mut g, Phase::Ask);
    let side = bout(&mut g).side[0];
    assert_eq!((side.combo, side.power), (0, 0));
    let acts = jawab(&mut g, [(2., true), (3., false)]);
    assert_eq!(pukul(&acts), [(0, 15, false, false, false)])
}
#[test]
fn tarung_lima_benar_dapat_hindaran() {
    let mut g = laga();
    let b = bout(&mut g);
    (b.side[1].combo, b.side[1].hp, b.side[0].power) = (4, 10, 2);
    // Earned with the fifth answer, it already saves its owner from this blow.
    let acts = jawab(&mut g, [(2., true), (3., true)]);
    let [first, second] = [(0, 0, true, true, false), (1, 11, false, false, false)];
    assert_eq!(pukul(&acts), [first, second]);
    assert!(bout(&mut g).side[1].dodge);
    menuju(&mut g, Phase::Act(0));
    let side = bout(&mut g).side;
    assert!(!side[1].dodge && side[1].hp == 10 && side[0].power == 0);
    menuju(&mut g, Phase::Ask);
    let acts = jawab(&mut g, [(2., true), (3., true)]);
    assert_eq!(pukul(&acts), [(0, 15, false, false, true)])
}
#[test]
fn tarung_ronde_dan_juara() {
    let mut g = laga();
    bout(&mut g).side[1].hp = 15;
    // The knockout leaves no blow for the slower one.
    let acts = jawab(&mut g, [(2., true), (3., true)]);
    assert_eq!(pukul(&acts), [(0, 15, false, false, true)]);
    assert_eq!(acts[0].len(), 5.8);
    menuju(&mut g, Phase::Round);
    assert_eq!((nyawa(&g), bout(&mut g).champ), ([100, 0], Some(0)));
    menuju(&mut g, Phase::Intro);
    let b = bout(&mut g);
    assert_eq!((b.round, b.champ, b.side[0].stars), (2, None, 1));
    assert_eq!(b.side[1].hp, 100);
    menuju(&mut g, Phase::Ask);
    bout(&mut g).side[0].hp = 9;
    jawab(&mut g, [(2., false), (3., true)]);
    menuju(&mut g, Phase::Round);
    menuju(&mut g, Phase::Ask);
    bout(&mut g).side[1].hp = 5;
    jawab(&mut g, [(2., true), (3., false)]);
    menuju(&mut g, Phase::Over);
    assert_eq!(bout(&mut g).champ, Some(0));
    // Stars decide the duel, never the points.
    g.player[1].score = 9000;
    g.advance(7.9);
    assert_eq!(g.page, Page::Play);
    g.advance(0.2);
    g.step(vec![(1, A)], 0.05);
    assert_eq!((g.page, g.winner()), (Page::Result, Some(0)));
    assert!(g.party > 0.);
    g.advance(2.1);
    g.pads(vec![(1, Left), (1, A)]);
    assert_eq!((g.page, g.lock), (Page::Hero, [false; 2]));
    pilih(&mut g, [1, 2]);
    let b = bout(&mut g);
    assert_eq!((b.round, b.side.map(|s| s.stars)), (1, [0, 0]));
    assert_eq!((g.page, g.count, nyawa(&g)), (Page::Play, 5., [100, 100]));
    // Ending early from the pause page can be a draw.
    g.finish();
    assert_eq!(g.winner(), None)
}
/// Every round starts from nothing. Only an earned dodge comes along.
#[test]
fn tarung_ronde_baru_dari_nol() {
    let mut g = laga();
    let b = bout(&mut g);
    (b.side[0].combo, b.side[0].power, b.side[1].hp) = (4, 1, 5);
    jawab(&mut g, [(2., true), (3., true)]);
    menuju(&mut g, Phase::Round);
    menuju(&mut g, Phase::Ask);
    let b = bout(&mut g);
    assert_eq!((b.round, b.asked), (2, 1));
    assert_eq!(b.side.map(|s| (s.hp, s.combo, s.power)), [(100, 0, 0); 2]);
    assert_eq!(b.side.map(|s| s.dodge), [true, false]);
    let acts = jawab(&mut g, [(2., true), (3., false)]);
    assert_eq!(pukul(&acts), [(0, 15, false, false, false)])
}
/// No number of questions ends a round, only a knockout. Later blows just hurt more.
#[test]
fn tarung_ronde_baru_habis_saat_ko() {
    let mut g = laga();
    for n in 1..=20 {
        assert_eq!((bout(&mut g).round, bout(&mut g).asked), (1, n));
        let acts = jawab(&mut g, [(1., n % 2 == 1), (2., n % 2 == 0)]);
        // Calm for ten questions, then a quarter more with each one.
        let dmg = 15 * (4 + n.saturating_sub(10) as i32) / 4;
        let who = usize::from(n % 2 == 0);
        assert_eq!(pukul(&acts), [(who, dmg, false, false, false)]);
        menuju(&mut g, Phase::Ask);
        for s in &mut bout(&mut g).side {
            s.hp = 100
        }
    }
    // After question ten nobody is equally fast, or a pair of twins would never finish.
    let acts = jawab(&mut g, [(2., true), (2., true)]);
    assert_eq!(pukul(&acts).len(), 2)
}
/// Two who are always wrong still get an end, and never fall both at once.
#[test]
fn tarung_sama_sama_salah_tetap_selesai() {
    let mut first = [0; 2];
    for mute in [false, true] {
        for _ in 0..20 {
            let mut g = laga();
            let who = loop {
                if mute {
                    g.advance(LIMIT + 0.1);
                } else {
                    jawab(&mut g, [(1., false), (2., false)]);
                }
                match bout(&mut g).acts[..] {
                    [Act::Slip { dmg, .. }] => {
                        assert!(nyawa(&g).iter().all(|&hp| hp > dmg));
                        menuju(&mut g, Phase::Ask)
                    }
                    [Act::Hit {
                        who,
                        ko: true,
                        finale: false,
                        ..
                    }] => break who,
                    ref other => panic!("{other:?}"),
                }
            };
            assert!(bout(&mut g).asked < 14, "{}", bout(&mut g).asked);
            menuju(&mut g, Phase::Round);
            assert_eq!((bout(&mut g).champ, nyawa(&g)[1 - who]), (Some(who), 0));
            assert!(nyawa(&g)[who] > 0 && (mute || who == 0));
            first[who] += 1
        }
    }
    // Out of time together there is no quicker one, so chance decides.
    assert!(first[1] > 0, "{first:?}");
    // The healthier one stays on its feet, however slow.
    let mut g = laga();
    (bout(&mut g).side[0].hp, bout(&mut g).side[1].hp) = (5, 7);
    let acts = jawab(&mut g, [(1., false), (2., false)]);
    assert_eq!(pukul(&acts), [(1, 5, false, false, true)])
}
/// Scenes for two wrong answers never repeat at once, and the next question always comes.
#[test]
fn tarung_salah_bareng_tidak_berulang() {
    let mut g = laga();
    let mut seen = vec![];
    for n in 0..200 {
        // Always the first question of a fresh round.
        bout(&mut g).side.iter_mut().for_each(|s| s.hp = 100);
        bout(&mut g).asked = 1;
        if n % 3 == 0 {
            g.advance(LIMIT + 0.1)
        } else {
            jawab(&mut g, [(1., false), (2., false)]);
        }
        let [act @ Act::Slip { gag, .. }] = bout(&mut g).acts[..] else {
            panic!("{:?}", bout(&mut g).acts)
        };
        assert!(act.len() <= 2.5 && seen.last() != Some(&gag));
        seen.push(gag);
        menuju(&mut g, Phase::Ask);
        assert_eq!((nyawa(&g), bout(&mut g).asked), ([90; 2], 2))
    }
    assert!((0..GAGS).all(|k| seen.contains(&k)), "{seen:?}")
}
/// Only a super blow that wins the whole duel gets the big last scene.
#[test]
fn tarung_penutup_hanya_di_ronde_penentu() {
    for (stars, power, hp, last) in [
        (1, 2, 45, true),
        (0, 2, 45, false),
        (1, 1, 20, false),
        (1, 2, 46, false),
    ] {
        let mut g = laga();
        let b = bout(&mut g);
        (b.side[1].stars, b.side[1].power, b.side[0].hp) = (stars, power, hp);
        let acts = jawab(&mut g, [(2., false), (1., true)]);
        let [Act::Hit { finale, ko, .. }] = acts[..] else {
            panic!("{acts:?}")
        };
        assert_eq!((finale, ko), (last, hp != 46));
        assert_eq!(acts[0].len() == 10., last);
        if last {
            menuju(&mut g, Phase::Over);
            assert_eq!(bout(&mut g).champ, Some(1))
        }
    }
}
/// The lowest health counts for the whole duel. Another round does not hide it.
#[test]
fn tarung_nyawa_terendah_satu_laga() {
    let mut g = laga();
    let low = |g: &mut Game| bout(g).side.map(|s| s.low);
    assert_eq!(low(&mut g), [100, 100]);
    bout(&mut g).side[0].hp = 20;
    jawab(&mut g, [(2., false), (1., true)]);
    assert_eq!(low(&mut g), [100, 100]);
    menuju(&mut g, Phase::Ask);
    assert_eq!(low(&mut g), [5, 100]);
    bout(&mut g).side[1].hp = 5;
    jawab(&mut g, [(1., true), (2., false)]);
    menuju(&mut g, Phase::Round);
    menuju(&mut g, Phase::Ask);
    assert_eq!((nyawa(&g), low(&mut g)), ([100; 2], [5, 0]));
    jawab(&mut g, [(2., false), (1., true)]);
    menuju(&mut g, Phase::Ask);
    assert_eq!((nyawa(&g), low(&mut g)), ([85, 100], [5, 0]))
}
#[test]
fn tarung_jeda_dan_stik_lepas() {
    // Once in the middle of a question, once in the middle of a blow.
    for phase in [Phase::Ask, Phase::Act(0)] {
        let mut g = laga();
        if phase != Phase::Ask {
            jawab(&mut g, [(2., true), (3., false)]);
            menuju(&mut g, phase)
        }
        g.advance(1.);
        let see = |g: &mut Game| {
            let ids = [0, 1].map(|i| g.player[i].q.id.clone());
            let b = bout(g);
            (b.phase, b.t, b.left, b.side.map(|s| (s.hp, s.combo)), ids)
        };
        let old = see(&mut g);
        jeda(&mut g, 2);
        for _ in 0..50 {
            g.step(vec![], 0.2)
        }
        assert_eq!((g.page, see(&mut g) == old), (Page::Pause, true));
        g.pads(vec![(1, A)]);
        assert_eq!((g.page, g.count), (Page::Play, 3.));
        g.advance(3.);
        g.device_update(vec![(1, "P1".into())]);
        g.step(vec![(1, A)], 2.);
        assert_eq!((g.page, g.resume), (Page::Lobby, true));
        g.device_update(vec![(1, "P1".into()), (9, "P2".into())]);
        g.pads(vec![(9, Right)]);
        g.pads(vec![(9, A), (1, A)]);
        assert_eq!(g.page, Page::Play);
        g.advance(3.);
        assert!(see(&mut g) == old);
        // Then it goes on where it stopped.
        g.advance(0.5);
        assert_eq!(bout(&mut g).t, old.1 + 0.5);
        menuju(&mut g, Phase::Reveal);
        assert_eq!(g.player[0].total, 1 + usize::from(phase != Phase::Ask))
    }
}
#[test]
fn tarung_tombol_sisa_tidak_menjawab() {
    for alt in [false, true] {
        let mut g = laga();
        g.alt = [alt; 2];
        for n in 1..=8 {
            let old = [0, 1].map(|i| g.player[i].q.id.clone());
            jawab(&mut g, [(1., n % 2 == 0), (3., n % 3 == 0)]);
            let mash = [Right, A, B, X, Y, Lb, Rb, Lt, A];
            while bout(&mut g).phase != Phase::Ask {
                let keys = mash.iter().flat_map(|&k| [(1, k), (2, k)]);
                g.step(keys.collect(), 0.05)
            }
            // Both questions change at once, unanswered and with nothing marked.
            for (i, p) in g.player.iter().enumerate() {
                assert_ne!(p.q.id, old[i]);
                assert_eq!((p.cursor, p.chosen, p.total), (EMPTY, None, n));
                assert_eq!((p.aid, p.boss), ([true; 3], false))
            }
        }
    }
}
#[test]
fn tarung_beku_menahan_jam_bersama() {
    let mut g = laga();
    let pass = |g: &mut Game, steps| {
        for _ in 0..steps {
            g.advance(0.05)
        }
        bout(g).left.round()
    };
    g.pads(vec![(1, Lt)]);
    assert_eq!(pass(&mut g, 100), 25.);
    assert_eq!(pass(&mut g, 40), 23.);
    assert_eq!(g.player[0].aid, [true, true, false]);
    // Frozen seconds do not count towards the twelve that everybody gets.
    let mut early = laga();
    early.pads(vec![(1, Lt)]);
    pass(&mut early, 140);
    early.answer(0, Some(0));
    assert_eq!(bout(&mut early).left.round(), READ - 2.);
    // It also stretches the last five seconds.
    pass(&mut g, 160);
    g.answer(0, Some(0));
    g.pads(vec![(2, Lt)]);
    assert_eq!(pass(&mut g, 100), 5.);
    assert_eq!(pass(&mut g, 40), 3.);
    // Whoever is locked holds the clock no longer.
    let mut g = laga();
    g.pads(vec![(1, Lt)]);
    g.answer(0, Some(0));
    assert_eq!(pass(&mut g, 40), READ - 2.)
}
#[test]
fn tarung_listening_satu_kata_untuk_berdua() {
    let mut g = duel_stik(ModeKind::Fight);
    g.course = LISTEN;
    g.start();
    g.advance(5.);
    menuju(&mut g, Phase::Ask);
    for _ in 0..5 {
        let [a, b] = [0, 1].map(|i| g.player[i].q.clone());
        assert_eq!((&a.id, a.audio()), (&b.id, b.audio()));
        assert_eq!(a.options[a.correct], b.options[b.correct]);
        assert_ne!(a.correct, b.correct);
        assert!(g.cue().is_none());
        g.advance(0.6);
        assert_eq!(g.cue().unwrap().0, 2);
        g.remaining = 1.;
        g.advance(0.9);
        // The clock starts when the word is over.
        assert_eq!(bout(&mut g).left, LIMIT);
        g.advance(0.2);
        g.advance(1.);
        assert_eq!(bout(&mut g).left.round(), 24.);
        assert!(g.cue().is_none());
        g.answer(0, Some(a.correct));
        g.advance(2.);
        assert_eq!(g.cue().unwrap().0, 2);
        g.remaining = 1.;
        g.hush = false;
        g.answer(1, Some((b.correct + 1) % 4));
        assert!(g.hush && g.speaking.is_none() && g.cue().is_none());
        bout(&mut g).side[1].hp = 100;
        menuju(&mut g, Phase::Ask);
        assert_ne!(g.player[0].q.id, a.id)
    }
}
/// From the first menu to the winner with nothing but two sticks.
#[test]
fn tarung_satu_laga_penuh_dengan_dua_stik() {
    let mut g = Game::new(root());
    g.device_update(vec![(7, "Xbox".into()), (8, "PS".into())]);
    // Duel, mathematics, the fourth mode. There is no speed to choose.
    for key in [Down, A, Right, A, Right, Right, Right, A] {
        g.pads(vec![(7, key)])
    }
    assert_eq!((g.page, g.mode), (Page::Lobby, ModeKind::Fight));
    g.back();
    assert_eq!(g.page, Page::Mode);
    g.pads(vec![(7, Right), (7, Right), (7, Right), (7, A)]);
    g.pads(vec![(7, Left), (8, Right), (7, A), (8, A)]);
    pilih(&mut g, [7, 8]);
    assert_eq!((g.page, g.seconds()), (Page::Play, LIMIT));
    let mut asked = 0;
    for _ in 0..20000 {
        g.step(vec![], 0.05);
        if g.page != Page::Play {
            break;
        }
        if g.count > 0. || bout(&mut g).phase != Phase::Ask || bout(&mut g).t > 0. {
            continue;
        }
        asked += 1;
        // P2 is always right and a second slower, P1 misses every other question.
        for i in 0..2 {
            g.advance(1.);
            let right = i == 1 || asked % 2 == 0;
            let k = (g.player[i].q.correct + usize::from(!right)) % 4;
            let id = [7, 8][i];
            // One push into the corner, or along the row.
            let steer = if g.wide(i) == 2 {
                vec![(id, [UpLeft, UpRight, DownLeft, DownRight][k])]
            } else {
                vec![(id, Right); k + 1]
            };
            g.pads([steer, vec![(id, A)]].concat());
            assert_eq!(g.player[i].chosen, Some(k));
            assert!(!g.player[i].boss)
        }
    }
    assert!(g.player[1].hits > 10);
    assert_eq!((g.page, g.winner()), (Page::Result, Some(1)));
    assert_eq!(bout(&mut g).side.map(|s| s.stars), [0, 2]);
    assert_eq!([g.player[0].total, g.player[1].hits], [asked; 2]);
    g.advance(2.1);
    g.pads(vec![(8, Up), (8, A)]);
    assert_eq!((g.page, g.review), (Page::Review, 0))
}
/// One frame of driving. A rival takes the wheel of the players.
#[cfg(test)]
fn setir(g: &mut Game, dt: f32) {
    let race = g.race.as_mut().unwrap();
    for i in 0..2 {
        if let Some(k) = race.of(i) {
            g.drive[i] = race.auto(k, dt)
        }
    }
    g.step(vec![], dt)
}
/// Drives until a question of this player can be answered.
#[cfg(test)]
fn sampai_soal(g: &mut Game, i: usize) {
    for _ in 0..4000 {
        setir(g, 0.02);
        if g.open(i) {
            return;
        }
    }
    panic!("tidak pernah ditanya")
}
/// From the first menu to the finish with nothing but two sticks.
#[test]
fn balapan_penuh_dengan_dua_stik() {
    let mut g = Game::new(root());
    g.device_update(vec![(7, "Xbox".into()), (8, "PS".into())]);
    // Duel, mathematics, the last mode, the middle level.
    for key in [Down, A, Right, A, Left, A, Right, A] {
        g.pads(vec![(7, key)])
    }
    assert_eq!((g.page, g.mode, g.level), (Page::Lobby, ModeKind::Race, 1));
    g.pads(vec![(7, Left), (8, Right), (7, A), (8, A)]);
    pilih(&mut g, [7, 8]);
    assert!(g.page == Page::Play && g.count > 2.);
    assert!(g.player.iter().all(|p| p.aid == [false; 3]));
    let (mut asked, mut real) = ([0; 2], 0.);
    while g.page == Page::Play && real < 400. {
        setir(&mut g, 0.02);
        real += 0.02;
        for i in 0..2 {
            if g.page != Page::Play || !g.open(i) || g.player[i].q.text.is_empty() {
                continue;
            }
            // The buttons answer by themselves, steering does nothing. P1 is always wrong.
            let (id, k) = ([7, 8][i], (g.player[i].q.correct + 1 - i) % 4);
            g.pads(vec![(id, Left), (id, Rt), (id, Lb)]);
            assert!(!g.player[i].moved && g.player[i].chosen.is_none());
            g.pads(vec![(id, [A, B, X, Y][k])]);
            assert_eq!(g.player[i].chosen, Some(k));
            asked[i] += 1;
            let race = g.race.as_ref().unwrap();
            let kart = &race.karts[race.of(i).unwrap()];
            assert_eq!(kart.down.is_some(), i == 0);
            assert_eq!(kart.item.is_some(), i == 1);
            // A second press in the same moment is no second answer.
            g.pads(vec![(id, A), (id, B)]);
            assert_eq!(g.player[i].total, asked[i])
        }
    }
    assert!(real < 300. && asked.iter().all(|&n| n > 3), "{real} {asked:?}");
    assert_eq!((g.page, g.winner()), (Page::Result, Some(1)));
    assert_eq!([0, 1].map(|i| g.player[i].hits), [0, asked[1]]);
    assert!(g.player[1].score >= 100 * asked[1] as i32 + 300);
    // At the end nobody is further back than the worst place ever.
    assert!((0..2).all(|i| g.lag[i] >= g.rank(i) as i32), "{:?}", g.lag);
    // Again: the animals are still marked, and B leads back step by step.
    g.advance(2.1);
    g.pads(vec![(8, Left), (8, A)]);
    assert_eq!(g.page, Page::Hero);
    for page in [Page::Lobby, Page::Level, Page::Mode] {
        g.back();
        assert_eq!(g.page, page)
    }
}
/// Who picks the animal and the track also drives, whoever had the round before.
#[test]
fn balapan_berganti_stik() {
    let mut g = Game::new(root());
    g.device_update(vec![(7, "Xbox".into()), (8, "PS".into())]);
    (g.course, g.mode) = (1, ModeKind::Race);
    g.start();
    for (own, other) in [(7, 8), (8, 7)] {
        g.advance(1.1);
        for _ in 0..2 {
            g.pads(vec![(own, A)]);
            g.advance(2.5)
        }
        assert_eq!((g.page, g.seats[0]), (Page::Play, Some(own)));
        assert!(!g.outsider(own) && g.outsider(other));
        // Once more, and now the other child holds the stick.
        g.finish();
        g.start()
    }
}
/// Alone with the keyboard: Enter fires while driving and answers only after steering.
#[test]
fn balapan_sendiri_dengan_keyboard() {
    let mut g = Game::new(root());
    (g.course, g.level) = (3, 2);
    g.goto(Page::Mode);
    for key in [Left, A, A, A] {
        g.keyboard(key)
    }
    g.advance(1.);
    assert_eq!((g.page, g.mode, g.n()), (Page::Arena, ModeKind::Race, 1));
    g.keyboard(A);
    g.advance(2.5);
    assert_eq!(g.page, Page::Play);
    for right in [true, false] {
        sampai_soal(&mut g, 0);
        g.keyboard(A);
        assert!(g.player[0].chosen.is_none());
        let goal = (g.player[0].q.correct + usize::from(!right)) % 4;
        g.keyboard(Down);
        while g.player[0].cursor != goal {
            g.keyboard(Down)
        }
        g.keyboard(A);
        assert_eq!(g.player[0].chosen, Some(goal));
        let old = g.player[0].q.id.clone();
        setir(&mut g, 0.02);
        assert_eq!(g.player[0].q.id, old);
        for _ in 0..140 {
            setir(&mut g, 0.02)
        }
        assert_ne!(g.player[0].q.id, old)
    }
    // Nobody answers: the time runs out and the kart explodes.
    sampai_soal(&mut g, 0);
    let total = g.player[0].total;
    for _ in 0..1000 {
        g.advance(0.02);
        if g.player[0].total > total {
            break;
        }
    }
    let race = g.race.as_ref().unwrap();
    assert!(race.karts[race.of(0).unwrap()].down.is_some());
    assert_eq!(g.player[0].mistakes.last().unwrap().1, None)
}
/// Two sticks after the lobby, and a third one that has no side.
#[cfg(test)]
fn halaman_hewan() -> Game {
    let mut g = Game::new(root());
    (g.duel, g.course, g.mode) = (true, 1, ModeKind::Fight);
    g.device_update(vec![
        (7, "Xbox".into()),
        (8, "PS".into()),
        (9, "Ally".into()),
    ]);
    g.goto(Page::Lobby);
    g.pads(vec![(7, Left), (8, Right), (7, A), (8, A)]);
    assert_eq!((g.page, g.pick), (Page::Hero, [0, 1]));
    g
}
#[test]
fn tarung_pilih_hewan_dan_arena() {
    let mut g = halaman_hewan();
    // Everyone steers an own cursor. The third stick and the loose keyboard do nothing.
    g.pads(vec![(9, Down), (7, Down), (9, A), (8, Lb), (8, Lb), (9, B)]);
    assert!(g.outsider(KEYBOARD));
    assert_eq!((g.page, g.pick, g.lock), (Page::Hero, [5, 9], [false; 2]));
    // "Acak" stays a secret until it is locked.
    assert_eq!([g.seen(0), g.seen(1)], [Some(5), None]);
    g.pads(vec![(8, A), (8, Right), (8, Up)]);
    assert_eq!((g.pick, g.lock), ([5, 9], [false, true]));
    assert!(g.seen(1).is_some_and(|k| k < 9));
    // B opens the lock again, even in the moment before the next page.
    g.pads(vec![(8, B), (8, Up), (8, Lb), (8, A), (7, A)]);
    assert_eq!((g.hero, g.lock), ([5, 3], [true; 2]));
    g.pads(vec![(7, B)]);
    g.advance(2.);
    assert_eq!((g.page, g.lock), (Page::Hero, [false, true]));
    // Both may take the same animal.
    g.pads(vec![(7, Lb), (7, Lb), (7, Start)]);
    g.advance(1.);
    assert_eq!((g.page, g.hero, g.map), (Page::Arena, [3, 3], 0));
    // One cursor for both, and B leads back with the animals still marked.
    g.pads(vec![(9, Right), (7, Right), (8, Down), (8, Rb), (9, A)]);
    assert_eq!((g.map, g.wait), (10, 0.));
    g.pads(vec![(8, B)]);
    assert_eq!((g.page, g.pick, g.lock), (Page::Hero, [3, 3], [false; 2]));
    g.pads(vec![(8, A), (7, A)]);
    g.advance(1.);
    g.pads(vec![(7, A), (8, Right), (8, B)]);
    assert_eq!((g.page, g.map), (Page::Arena, 10));
    g.advance(0.5);
    assert_eq!((g.page, g.count), (Page::Play, 5.));
    assert_eq!((g.hero, g.arena), ([3, 3], 9));
    // Playing again starts from the last picks.
    g.finish();
    g.advance(2.1);
    g.pads(vec![(8, Left), (8, A)]);
    assert_eq!((g.page, g.pick, g.map), (Page::Hero, [3, 3], 10));
    // Back to the sides. Nobody has to take a seat again.
    g.pads(vec![(7, B)]);
    assert_eq!((g.page, g.seats), (Page::Lobby, [Some(7), Some(8)]));
    g.pads(vec![(7, A), (8, A)]);
    assert_eq!(g.page, Page::Hero);
    // A stick that vanishes stops the picking, not a running duel.
    g.device_update(vec![(7, "Xbox".into())]);
    assert_eq!((g.page, g.resume, g.seats[1]), (Page::Lobby, false, None))
}
#[test]
fn tarung_acak_berputar_lalu_berhenti() {
    let (mut heroes, mut places) = (vec![], vec![]);
    for _ in 0..300 {
        let mut g = halaman_hewan();
        g.pick = [CAST - 1; 2];
        g.pads(vec![(7, A), (8, A)]);
        g.advance(1.);
        g.pads(vec![(8, A)]);
        let mut seen = vec![g.glow()];
        while g.page == Page::Arena {
            g.advance(0.02);
            seen.push(g.glow())
        }
        // It hops over many boxes, never over "Acak", and rests where the fight will be.
        seen.pop();
        assert!(seen.iter().all(|k| (1..=g.lands().len()).contains(k)));
        assert!(seen[seen.len() - 25..].iter().all(|&k| k == g.arena + 1));
        seen.dedup();
        assert_eq!((seen.len(), g.map, g.page), (13, 0, Page::Play));
        heroes.extend(g.hero);
        places.push(g.arena)
    }
    for (all, n) in [(&mut heroes, CAST - 1), (&mut places, crate::tokoh::ARENAS.len())] {
        all.sort();
        all.dedup();
        assert_eq!(*all, (0..n).collect::<Vec<_>>())
    }
}
/// One keyboard for two, a stick that types keys, and the mouse.
#[test]
fn tarung_pilih_dengan_keyboard_dan_tetikus() {
    let mut g = halaman_hewan();
    g.reset_seats();
    g.goto(Page::Lobby);
    g.activate(3);
    assert_eq!((g.page, g.kb), (Page::Hero, true));
    // P1 picks first, then P2. Going back undoes one pick at a time.
    let mut press = |key| {
        g.keyboard(key);
        (g.page, g.pick, g.lock)
    };
    press(Right);
    assert_eq!(press(A), (Page::Hero, [1, 1], [true, false]));
    press(Right);
    assert_eq!(press(B), (Page::Hero, [1, 2], [false; 2]));
    press(A);
    assert_eq!(press(A).2, [true; 2]);
    assert_eq!(press(B).2, [true, false]);
    press(A);
    g.advance(1.);
    g.keyboard(Down);
    g.keyboard(A);
    g.advance(1.);
    assert_eq!((g.page, g.hero, g.arena), (Page::Play, [1, 2], 7));
    let mut g = halaman_hewan();
    g.device_update(vec![(7, "Xbox".into())]);
    g.advance(1.1);
    g.keyboard(Right);
    g.keyboard(A);
    assert_eq!((g.page, g.seats), (Page::Hero, [Some(7), Some(KEYBOARD)]));
    g.keyboard(Down);
    assert_eq!(g.pick, [0, 6]);
    // Clicks: P1's button, a box for P2, then a place.
    g.activate(CAST);
    g.activate(4);
    assert_eq!((g.pick, g.lock), ([0, 4], [true; 2]));
    g.activate(CAST + 1);
    g.activate(8);
    g.activate(2);
    assert_eq!(g.hero, [0, 8]);
    g.advance(1.);
    g.activate(15);
    g.activate(3);
    g.advance(1.);
    assert_eq!((g.page, g.arena), (Page::Play, 14))
}
/// Chance of a right answer, the usual seconds it takes and how much that varies.
#[cfg(test)]
type Anak = (f32, f32, f32);
#[cfg(test)]
fn banyak_laga(kids: [Anak; 2]) -> (f32, f32, [Vec<u8>; 2]) {
    let dice = macroquad::rand::RandGenerator::new();
    dice.srand(2026);
    let roll = || dice.gen_range(0.0001f32, 1.);
    let (mut wins, mut steps) = (0, 0);
    // Questions in every round and in every duel.
    let mut asked = [vec![], vec![]];
    for _ in 0..1000 {
        let mut b = Bout::new();
        let mut round = 0;
        asked[1].push(0);
        let mut plan = [(0., false); 2];
        while !b.done() {
            if b.advance(0.05, false) {
                plan = kids.map(|(skill, usual, spread)| {
                    let bell = (-2. * roll().ln()).sqrt() * (6.2832 * roll()).cos();
                    (usual * (bell * spread).exp(), roll() < skill)
                })
            }
            for (i, &(at, right)) in plan.iter().enumerate() {
                if b.phase == Phase::Ask && b.t >= at {
                    b.lock(i, right)
                } else if b.late(i) {
                    b.lock(i, false)
                }
            }
            let sane = |s: &Side| (0..=100).contains(&s.hp) && s.power < 4 && s.stars < 3;
            assert!(b.side.iter().all(sane) && b.acts.len() < 3);
            assert!(b.round < 4 && b.asked < 30, "laga tidak selesai");
            steps += 1;
            if b.champ.is_some() && b.round > round {
                // Every round ends with exactly one of them down.
                assert_eq!(b.side.iter().filter(|s| s.hp == 0).count(), 1);
                round = b.round;
                asked[0].push(b.asked);
                *asked[1].last_mut().unwrap() += b.asked
            }
        }
        wins += usize::from(b.champ == Some(0));
        assert_eq!(b.side[b.champ.unwrap()].stars, 2)
    }
    asked.iter_mut().for_each(|n| n.sort());
    (wins as f32 / 10., steps as f32 * 0.05 / 60. / 1000., asked)
}
/// Every duel ends with a knockout, however good or bad both are.
#[test]
fn tarung_selalu_sampai_ko() {
    for (skill, same) in [
        (0.9, false),
        (0.7, false),
        (0.5, false),
        (0.3, false),
        (0., false),
        (1., true),
        (0., true),
    ] {
        let kid = (skill, 8., if same { 0. } else { 0.45 });
        let (win, minutes, [round, duel]) = banyak_laga([kid; 2]);
        let [a, b] = [&round, &duel].map(|n| (n[n.len() / 2], n[n.len() - 1]));
        println!(
            "benar {skill}, sama cepat {same}: soal tengah/terbanyak {a:?} tiap ronde, \
             {b:?} tiap laga, {minutes:.1} menit, P1 menang {win:.1}%"
        );
        assert!(a.1 <= 20 && b.1 <= 45, "{a:?} {b:?}");
        if skill > 0.4 && !same {
            assert!((5..=9).contains(&a.0) && (10..=20).contains(&b.0))
        }
    }
}
#[test]
fn tarung_adil_dalam_seribu_laga() {
    for skill in [0.55, 0.75, 0.92] {
        let (win, minutes, _) = banyak_laga([(skill, 8., 0.45); 2]);
        println!("setara {skill}: P1 menang {win:.1}%, {minutes:.1} menit");
        assert!((42. ..=58.).contains(&win), "{win}")
    }
    // The other one can always read for twelve seconds, so a wild guess must not pay.
    let (tebak, lambat) = ((0.25, 1., 0.01), (0.95, 11., 0.35));
    for (name, kids) in [
        (
            "asal tebak detik ke-1, lawan 70% 6 detik",
            [tebak, (0.7, 6., 0.45)],
        ),
        (
            "asal tebak detik ke-1, lawan 70% 9 detik",
            [tebak, (0.7, 9., 0.45)],
        ),
        (
            "teliti 95% 11 detik, lawan 75% 6 detik",
            [lambat, (0.75, 6., 0.4)],
        ),
        (
            "teliti 90% 8 detik, lawan 75% 6 detik",
            [(0.9, 8., 0.35), (0.75, 6., 0.4)],
        ),
    ] {
        let (win, minutes, _) = banyak_laga(kids);
        println!("{name}: menang {win:.1}%, {minutes:.1} menit");
        assert!(kids[0].0 > 0.25 || win < 10., "{win}")
    }
}
/// A duel is a race. Its questions are read in one glance, from every subject.
#[test]
fn soal_tarung_singkat() {
    let mut lib = Library::new(root());
    for c in (0..COURSES.len()).filter(|&c| c != LISTEN) {
        for seat in [1, 2] {
            let read: Vec<usize> = (0..40)
                .map(|_| {
                    let q = lib.next(c, 5, 0, seat, BRIEF).unwrap();
                    let more = q.visual["prompt"].as_str().unwrap_or("");
                    q.text.chars().count() + more.chars().count()
                })
                .collect();
            let few = matches!(c, 8 | 9 | 11..);
            println!("{c} {:?}", read.iter().max());
            assert!(few || read.iter().all(|&n| n <= 60), "{c}: {read:?}")
        }
    }
}
/// One question for both. The first right answer takes 250, a wrong one costs 100.
#[test]
fn cerdas_cermat() {
    let start = || {
        let mut g = duel_stik(ModeKind::Buzz);
        g.grade = [6, 4];
        g.start();
        g.advance(5.);
        assert_eq!(g.player[0].q.id, g.player[1].q.id);
        assert_eq!([g.player[0].cursor, g.player[1].cursor], [EMPTY; 2]);
        g
    };
    let points = |g: &Game| [g.player[0].score, g.player[1].score];
    let next = |g: &mut Game| {
        let old = g.player[0].q.id.clone();
        g.advance(crate::cermat::SHOW);
        assert!(g.open(0) && g.open(1) && g.player[0].q.id != old);
        assert_eq!(g.player[0].q.id, g.player[1].q.id)
    };
    let mut g = start();
    // The slower one gets nothing, even with the right answer.
    let right = g.player[0].q.correct;
    g.answer(1, Some(right));
    g.answer(0, Some(right));
    assert_eq!((points(&g), g.player[0].total), ([0, 250], 0));
    next(&mut g);
    // Wrong: below zero, no answer shown, and ten seconds for the other one.
    let right = g.player[0].q.correct;
    let wrong = (right + 1) % 4;
    g.answer(0, Some(wrong));
    assert_eq!(points(&g), [-100, 250]);
    assert!(g.player[0].feedback <= 0. && !g.open(0) && g.open(1));
    assert_eq!(g.quiz.as_ref().unwrap().left, 10.);
    // The first one is out, and nobody can repeat the wrong answer.
    g.answer(0, Some(right));
    g.answer(1, Some(wrong));
    assert_eq!((points(&g), g.player[1].total), ([-100, 250], 1));
    g.pads(vec![(2, Right), (2, A)]);
    assert!(g.player[1].chosen.is_some_and(|k| k != wrong) && g.player[0].feedback > 0.);
    next(&mut g);
    // Both wrong, then both silent.
    let before = points(&g);
    let right = g.player[0].q.correct;
    g.answer(1, Some((right + 1) % 4));
    g.answer(0, Some((right + 2) % 4));
    assert_eq!(points(&g), before.map(|n| n - 100));
    next(&mut g);
    let before = points(&g);
    g.advance(LIMIT);
    assert_eq!((points(&g), g.player[0].chosen), (before, None));
    // No help in a race.
    next(&mut g);
    for key in [Lb, Rb, Lt] {
        g.pads(vec![(1, key)])
    }
    assert!(g.player[0].hidden.is_empty() && g.player[0].hint == 0 && g.offers(0).is_empty());
}
/// The number of questions is a secret that changes every time. No lead ends it early, so who is
/// behind never has a reason to give up.
#[test]
fn cerdas_cermat_panjangnya_rahasia() {
    use crate::cermat::{ASKS, SHOW};
    let mut g = duel_stik(ModeKind::Buzz);
    let mut seen = [0; 21];
    for n in 0..120 {
        g.start();
        g.advance(5.);
        let asks = g.quiz.as_ref().unwrap().asks;
        assert!(ASKS.contains(&asks));
        seen[asks as usize] += 1;
        for k in 1..=asks {
            let quiz = g.quiz.as_ref().unwrap();
            assert_eq!((g.page, quiz.asked, quiz.asks), (Page::Play, k, asks));
            let right = g.player[0].q.correct;
            match n % 6 {
                // P1 takes all, P2 takes all, P2 always misses first, in turns, silence, both miss.
                0 => g.answer(0, Some(right)),
                1 => g.answer(1, Some(right)),
                2 => {
                    g.answer(1, Some((right + 1) % 4));
                    g.answer(0, Some(right))
                }
                3 => g.answer(k as usize % 2, Some(right)),
                4 => g.advance(LIMIT),
                _ => {
                    g.answer(0, Some((right + 1) % 4));
                    g.answer(1, Some((right + 2) % 4))
                }
            }
            g.advance(SHOW)
        }
        let all = i32::from(asks);
        let want = [
            [250 * all, 0],
            [0, 250 * all],
            [250 * all, -100 * all],
            [250 * (all / 2), 250 * (all - all / 2)],
            [0, 0],
            [-100 * all, -100 * all],
        ][n % 6];
        assert_eq!((g.page, [0, 1].map(|i| g.player[i].score)), (Page::Result, want));
        let champ = (want[0] != want[1]).then_some(usize::from(want[0] < want[1]));
        assert_eq!(g.winner(), champ)
    }
    assert!(seen[15..].iter().all(|&n| n > 5), "{seen:?}")
}
/// Children press anything, in any order. The rules hold, and home is always in reach.
#[test]
fn bocah_asal_pencet() {
    let mut been = std::collections::HashMap::new();
    let mut g = Game::new(root());
    for seed in 0..300 {
        let mut kid = crate::bocah::Bocah::new(seed);
        kid.keen = seed % 3 == 0;
        for _ in 0..if kid.keen { 20_000 } else { 4_000 } {
            let dt = [0.016, 0.05, 0.05, 0.25][kid.n(4)];
            if let Err(e) = kid.frame(&mut g, dt) {
                panic!("benih {seed}: {e}")
            }
        }
        if let Err(e) = kid.home(&mut g) {
            panic!("benih {seed}: {e}")
        }
        for (page, n) in kid.been {
            *been.entry(page).or_insert(0) += n
        }
    }
    println!("{been:#?}");
    assert!(been.contains_key("Juara Tarung") && been.contains_key("Juara Balapan"));
    assert!(been.len() > 20)
}
#[test]
fn soal_tidak_berulang() {
    let path = std::env::temp_dir().join(format!("riwayat-{}.txt", std::process::id()));
    for c in [2, 3, 8, MIX] {
        let _ = std::fs::remove_file(&path);
        let mut ids = std::collections::HashSet::new();
        let mut facts = std::collections::HashSet::new();
        // Three launches of the game, forty questions each.
        for launch in 0..3 {
            let mut lib = Library::new(root());
            lib.remember(&path);
            let mut now = vec![];
            for _ in 0..40 {
                let q = lib.next(c, 5, 0, 0, 0).unwrap();
                assert!(ids.insert(q.id.clone()), "{} keluar dua kali", q.id);
                if std::env::var_os("LIHAT").is_some() && launch == 0 {
                    println!("{} | {} | {}", q.id, q.topic, q.text);
                }
                if q.visual["peraga"].is_object() {
                    // Another model with other numbers is a new puzzle.
                    continue;
                }
                let old = q.facts.iter().find(|f| facts.contains(*f));
                assert!(old.is_none(), "{} mengulang {old:?}", q.id);
                now.extend(q.facts)
            }
            facts.extend(now)
        }
    }
    let _ = std::fs::remove_file(&path);
}
#[test]
fn contoh_peraga_lengkap() {
    for s in crate::peraga::SAMPLES {
        crate::peraga::check(&serde_json::from_str(s).unwrap()).expect(s)
    }
    for s in [
        "{}",
        r#"{"model":"planet","sorot":8}"#,
        r#"{"model":"robot","petak":[3,3],"awal":[3,0,"kanan"],"titik":{},"program":"M"}"#,
    ] {
        assert!(
            crate::peraga::check(&serde_json::from_str(s).unwrap()).is_err(),
            "{s}"
        )
    }
}
/// In Cerdas Cermat P1 of grade 6 got the diagram of another question.
#[test]
fn gambar_soal_dari_kelas_soalnya() {
    for (mode, grade, want) in [
        (ModeKind::Buzz, [6, 4], [4, 4]),
        (ModeKind::Buzz, [4, 6], [4, 4]),
        (ModeKind::Learn, [6, 4], [6, 4]),
    ] {
        let mut g = Game::new(root());
        (g.duel, g.course, g.mode, g.grade) = (true, 1, mode, grade);
        g.seats = [Some(1), Some(2)];
        g.start();
        assert_eq!([0, 1].map(|i| g.player[i].q.grade), want)
    }
}
/// Right, Down, A picks a side and a grade in the lobby. After a stick was lost it ended the duel.
#[test]
fn stik_pengganti_tidak_mengakhiri_duel() {
    let pad = |id: u32| (id, "Xbox".to_string());
    for key in [Up, Down] {
        let mut g = Game::new(root());
        (g.duel, g.course) = (true, 1);
        g.device_update(vec![pad(1), pad(2)]);
        g.seats = [Some(1), Some(2)];
        g.start();
        g.advance(5.);
        g.player[0].score = 4200;
        g.device_update(vec![pad(1)]);
        g.device_update(vec![pad(1), pad(3)]);
        g.advance(1.1);
        for k in [Right, key, A] {
            g.pads(vec![(3, k)])
        }
        assert_eq!(
            (g.page, g.player[0].score, g.switch),
            (Page::Play, 4200, false)
        );
        assert_eq!((g.seats, g.grade), ([Some(1), Some(3)], [4, 4]))
    }
}
/// Without any stick "Ganti stik" led a keyboard duel into a lobby with one row and no way back.
#[test]
fn duel_keyboard_tidak_buntu() {
    let mut g = Game::new(root());
    (g.duel, g.course) = (true, 1);
    g.goto(Page::Lobby);
    g.activate(3);
    g.advance(5.);
    g.back();
    g.advance(1.1);
    assert_eq!((g.page, g.kb, g.swaps()), (Page::Pause, true, false));
    g.activate(3);
    assert_eq!(g.page, Page::Pause);
    for _ in 0..12 {
        g.keyboard(Right);
        assert_ne!(g.sel, 3)
    }
    g.device_update(vec![(1, "Xbox".into())]);
    assert!(g.swaps())
}
/// "Jawab langsung dengan A B X Y" is for sticks. Esc of a keyboard arrives as B.
#[test]
fn alternate_hanya_untuk_stik() {
    let mut g = Game::new(root());
    for key in [Rt, A, A, A, A] {
        g.keyboard(key)
    }
    assert_eq!((g.page, g.alt[0]), (Page::Play, false));
    let mut g = Game::new(root());
    g.device_update(vec![(7, "Xbox".into())]);
    for key in [Rt, A, A, A, A] {
        g.pads(vec![(7, key)])
    }
    assert_eq!((g.page, g.alt[0]), (Page::Play, true))
}
/// Every pin on the map can be reached with the stick, and no arrow throws the owl far off.
#[test]
fn peta_pelajaran_terjangkau_stik() {
    let go = |from: usize, key| {
        let mut g = Game::new(root());
        g.goto(Page::Course);
        g.sel = from;
        g.keyboard(key);
        g.sel
    };
    for from in 0..COURSES.len() {
        let mut seen = vec![from];
        let mut n = 0;
        while n < seen.len() {
            for key in [Up, Down, Left, Right] {
                let k = go(seen[n], key);
                if !seen.contains(&k) {
                    seen.push(k)
                }
            }
            n += 1
        }
        assert_eq!(seen.len(), COURSES.len(), "dari {}", COURSES[from].1);
        let (a, b) = (go(from, Right), go(from, Left));
        assert!(SPOTS[a].0 >= SPOTS[from].0 && SPOTS[b].0 <= SPOTS[from].0)
    }
}
/// No planets in Matematika: a model belongs to the subjects that teach it.
#[test]
fn peraga_cocok_dengan_pelajaran() {
    let all: Vec<usize> = (0..COURSES.len()).filter(|&c| c != MIX).collect();
    for c in all {
        for g in if c == LISTEN { 4..=4 } else { 4..=6 } {
            let mut lib = Library::new(root());
            for (id, model) in lib.models(c, g).unwrap() {
                let home: &[&str] = match model.as_str() {
                    "planet" => &["ipa", "ipas", "umum", "en"],
                    "bulan" | "zat" | "apung" | "rangkaian" => &["ipa", "ipas", "umum"],
                    "pulau" => &["geo", "map", "ipas", "umum"],
                    // Clocks, cards, scales and the like carry sums in any subject.
                    _ => continue,
                };
                assert!(home.contains(&COURSES[c].0), "{id} memakai {model}")
            }
        }
    }
}
/// A long evening with one subject keeps bringing new facts.
#[test]
fn soal_panjang_tetap_baru() {
    for c in [0, 5, 7] {
        let mut lib = Library::new(root());
        let mut facts = std::collections::HashSet::new();
        let mut again = 0;
        for _ in 0..600 {
            let q = lib.next(c, 5, 0, 0, 0).unwrap();
            // The fact of a moving model is only its kind, each question has other numbers.
            let model = q.visual["peraga"].is_object();
            again += usize::from(!model && q.facts.iter().any(|f| facts.contains(f)));
            assert!(facts.insert(q.id.clone()), "{} dua kali", q.id);
            facts.extend(q.facts)
        }
        println!("{}: {again} dari 600 mengulang fakta", COURSES[c].1);
        assert!(again < 100, "{}: {again}", COURSES[c].1)
    }
}
#[test]
#[ignore]
fn soal_cepat() {
    for (c, name) in [
        (1, "math"),
        (MIX, "campuran"),
        (6, "listening"),
        (3, "peta"),
    ] {
        let mut lib = Library::new(root());
        let t = std::time::Instant::now();
        lib.next(c, 5, 0, 0, 0).unwrap();
        let first = t.elapsed();
        let mut worst = std::time::Duration::ZERO;
        for _ in 0..60 {
            let t = std::time::Instant::now();
            lib.next(c, 5, 0, 0, 0).unwrap();
            worst = worst.max(t.elapsed())
        }
        println!("{name}: pertama {first:?}, sesudahnya paling lama {worst:?}")
    }
}
/// The cursor goes where the stick points, on every page, and nothing is out of reach.
#[test]
fn arah_menyerong_dan_semua_tombol_terjangkau() {
    let ways = [Up, Down, Left, Right, UpLeft, UpRight, DownLeft, DownRight];
    for duel in [false, true] {
        for page in [
            Page::Home,
            Page::Course,
            Page::Mode,
            Page::Grade,
            Page::Level,
            Page::Chapter,
            Page::Book,
            Page::Pause,
            Page::Result,
        ] {
            let mut g = Game::new(root());
            let count = match page {
                Page::Home => 8,
                Page::Chapter => 7,
                Page::Course => COURSES.len(),
                Page::Book => 9,
                Page::Pause => 6,
                Page::Result => 6,
                _ => 3,
            };
            (g.duel, g.kb) = (duel, true);
            let count = if page == Page::Mode { g.modes().len() } else { count };
            let hole = match page {
                Page::Pause => Some(3),
                Page::Result if !duel => Some(2),
                _ => None,
            };
            let mut seen = vec![0];
            for at in 0.. {
                let Some(&from) = seen.get(at) else { break };
                for key in ways {
                    (g.page, g.sel) = (page, from);
                    g.key(0, key);
                    assert!(
                        g.sel < count && Some(g.sel) != hole,
                        "{page:?} {from} {key:?}"
                    );
                    if !seen.contains(&g.sel) {
                        seen.push(g.sel)
                    }
                }
            }
            let all = count - usize::from(hole.is_some());
            assert_eq!(seen.len(), all, "{page:?} {seen:?}")
        }
    }
    let mut g = Game::new(root());
    let mut press = |page, sel, key| {
        (g.page, g.sel) = (page, sel);
        g.key(0, key);
        g.sel
    };
    assert_eq!(press(Page::Pause, 0, DownRight), 4);
    assert_eq!(press(Page::Pause, 5, UpLeft), 1);
    assert_eq!(press(Page::Pause, 2, Right), 2);
    assert_eq!(press(Page::Chapter, 3, DownRight), 6);
    assert_eq!(press(Page::Home, 2, DownLeft), 3);
    // "Keluar" may not be one sloppy push away from the first button.
    for key in ways {
        assert_ne!(press(Page::Home, 0, key), 6, "{key:?}")
    }
    // The animals and the places stop at the edge instead of starting over.
    let mut g = halaman_hewan();
    g.pick = [0, 4];
    g.pads(vec![(7, DownRight), (8, RightDown), (8, Right)]);
    assert_eq!(g.pick, [6, 9]);
}
#[test]
fn tarung_menyerong() {
    let mut g = laga();
    let long = "Jawaban ini sengaja dibuat panjang supaya tidak muat dalam satu baris";
    g.player[0].q.options = vec![long.into(); 4];
    // From nothing straight into the corner, then across.
    for (key, k, back) in [
        (UpLeft, 0, 3),
        (RightUp, 1, 2),
        (DownLeft, 2, 1),
        (DownRight, 3, 0),
    ] {
        g.player[0].cursor = EMPTY;
        g.pads(vec![(1, key)]);
        assert_eq!(g.player[0].cursor, k);
        g.pads(vec![(1, key)]);
        assert_eq!((g.player[0].cursor, g.player[0].aim), (k, None));
        let (x, y) = key.way().unwrap();
        let other = [UpLeft, UpRight, DownLeft, DownRight].into_iter();
        let other = other.filter(|o| o.way() == Some((-x, -y))).last().unwrap();
        g.pads(vec![(1, other)]);
        assert_eq!(g.player[0].cursor, back)
    }
    // To the right of B there is nothing. It used to fall back to C.
    g.player[0].cursor = 1;
    g.pads(vec![(1, Right)]);
    assert_eq!(g.player[0].cursor, 1);
    // In one row or one column the stronger axis counts, as before.
    g.player[0].q.options = ["12", "15", "9", "30"].map(String::from).to_vec();
    g.pads(vec![(1, RightDown)]);
    assert_eq!(g.player[0].cursor, 2);
    let mut g = duel_stik(ModeKind::Learn);
    g.pads(vec![(1, DownLeft), (1, DownRight), (1, UpRight)]);
    assert_eq!(g.player[0].cursor, 1)
}
/// A chess question showed the owl, so nobody could see where b6 is.
#[test]
fn soal_petak_catur_punya_papan() {
    use crate::bank::square;
    let q = |topic: &str, text: &str| {
        let mut q = Question::default();
        (q.topic, q.text) = (topic.into(), text.into());
        q
    };
    let ask = "Bidak putih di b6 maju 1 petak. Sampai di mana?";
    assert_eq!(q("Catur", ask).board(), Some((0, [1, 5])));
    assert_eq!(q("Catur", "Kuda catur berada di h1.").board(), Some((2, [7, 0])));
    assert_eq!(q("Catur", "Berapa petak papan catur?").board(), None);
    assert_eq!(q("Panahan", ask).board(), None);
    assert_eq!((square("a1"), square("i1"), square("a9")), (Some([0, 0]), None, None));
    let mut lib = Library::new(root());
    let pjok = crate::bank::COURSES.iter().position(|c| c.0 == "pjok").unwrap();
    for _ in 0..3000 {
        let Ok(q) = lib.next(pjok, 6, 0, 0, 0) else { break };
        let named = q.topic == "Catur" && q.options.iter().all(|s| square(s).is_some());
        assert!(!named || q.board().is_some(), "{}", q.text)
    }
}
/// Alone, whoever holds a stick next may play. The one of the last round must not keep it.
#[test]
fn main_sendiri_ganti_stik_di_layar_akhir() {
    let pad = |id: u32| (id, "Xbox".to_string());
    for mode in [ModeKind::Learn, ModeKind::Race] {
        for next in [2, KEYBOARD] {
            let mut g = Game::new(root());
            (g.course, g.mode) = (1, mode);
            g.device_update(vec![pad(1), pad(2)]);
            g.goto(Page::Arena);
            g.start();
            g.pads(vec![(1, Down)]);
            assert_eq!(g.seats[0], Some(1));
            g.finish();
            g.quiet = 0.;
            // A finger or the mouse starts Belajar, the new stick picks for Balapan.
            g.activate(0);
            for _ in 0..40 {
                if g.page == Page::Play {
                    break;
                }
                if next == KEYBOARD {
                    g.keyboard(A)
                } else {
                    g.pads(vec![(next, A)])
                }
                g.advance(0.5)
            }
            assert_eq!(g.page, Page::Play);
            assert!(!g.outsider(next), "{mode:?}: alat {next} tidak bisa bermain")
        }
    }
}
/// Alone in Balapan the kart belongs to whoever picked it, not to a brother or sister who
/// fiddles with the other stick while it starts.
#[test]
fn balapan_sendiri_milik_yang_memilih() {
    let mut g = Game::new(root());
    g.device_update(vec![(1, "Xbox".into()), (2, "Xbox".into())]);
    g.mode = ModeKind::Race;
    g.goto(Page::Level);
    for _ in 0..40 {
        if g.page == Page::Play {
            break;
        }
        // The first press is the one that counts.
        if g.wait <= 0. {
            g.pads(vec![(1, A)])
        }
        g.pads(vec![(2, Down)]);
        g.advance(0.3)
    }
    g.pads(vec![(2, A), (1, A)]);
    assert_eq!((g.page, g.seats), (Page::Play, [Some(1), None]))
}
/// The stick ran out of power and the round goes on with the keyboard. Esc is no answer.
#[test]
fn keyboard_meneruskan_stik_langsung() {
    let mut g = Game::new(root());
    g.course = 1;
    g.device_update(vec![(7, "Xbox".into())]);
    g.alt[0] = true;
    g.start();
    g.pads(vec![(7, Lb)]);
    g.advance(5.);
    g.device_update(vec![]);
    g.advance(1.1);
    assert_eq!(g.page, Page::Pause);
    g.keyboard(A);
    g.advance(3.);
    g.keyboard(B);
    assert_eq!((g.page, g.player[0].total), (Page::Play, 0))
}
/// Alone in Balapan the words on the result page are about the player, whatever the place.
#[test]
fn gelar_balapan_sendiri() {
    for place in [0, 2] {
        let mut g = Game::new(root());
        g.mode = ModeKind::Race;
        g.goto(Page::Arena);
        g.start();
        let p = &mut g.player[0];
        (p.hits, p.total, p.best) = (9, 9, 9);
        let r = g.race.as_mut().unwrap();
        let me = r.of(0).unwrap();
        r.order.retain(|&k| k != me);
        r.order.insert(place, me);
        g.finish();
        assert_eq!(g.feat(), "Sempurna!", "juara {}", place + 1)
    }
}
/// The battery died while the game wrote its list. What stands before and after still counts.
#[test]
fn riwayat_rusak_tetap_terbaca() {
    let path = std::env::temp_dir().join(format!("riwayat-rusak-{}.txt", std::process::id()));
    std::fs::write(&path, b"pelajaran\tipa\nsoal/1\tfakta/\xc3\0\0\npelajaran\tmath\n").unwrap();
    let mut lib = Library::new(root());
    lib.remember(&path);
    let _ = std::fs::remove_file(&path);
    assert_eq!(lib.last, Some(1))
}
/// Everything at once, in the order of the real loop: up to four sticks, one that types, a
/// real keyboard, plugs, fingers on the screen, other windows and pictures of any length.
#[test]
fn bocah_dengan_semua_alat() {
    use macroquad::prelude::KeyCode as K;
    const TYPED: [K; 27] = [
        K::Up, K::Down, K::Left, K::Right, K::Enter, K::Enter, K::Escape, K::Backspace, K::Space,
        K::Tab, K::F2, K::H, K::F, K::T, K::A, K::B, K::C, K::D, K::L, K::Key1, K::Key2, K::Key3,
        K::Key4, K::Key5, K::Key6, K::Key7, K::LeftShift,
    ];
    const ALL: [crate::pads::Key; 17] = [
        Up, Down, Left, Right, A, A, B, X, Y, Start, View, Lb, Rb, Lt, Rt, UpLeft, RightDown,
    ];
    let seeds = std::env::var("BENIH").ok().and_then(|n| n.parse().ok());
    let seeds = seeds.unwrap_or(150);
    let pads = Pads::fake(&[(1, (1, 1)), (2, (2, 2)), (3, (2, 2))], &[(2, A)]);
    let mut typing = crate::ketik::Typing::new();
    let mut g = Game::new(root());
    let mut been = std::collections::HashMap::<String, u32>::new();
    for seed in 0..seeds {
        let mut kid = crate::bocah::Bocah::new(900 + seed);
        let mut trail = std::collections::VecDeque::new();
        // Some children only walk through the pages, others land in a round now and then.
        let jump = seed % 2 == 0;
        for step in 0..6000 {
            let dt = [0., 1. / 240., 1. / 60., 0.05, 0.25, 0.5][kid.n(6)];
            if kid.n(250) == 0 {
                let id = [1, 2, 3, 4, u32::MAX][kid.n(5)];
                match kid.here.iter().position(|&h| h == id) {
                    Some(k) => _ = kid.here.remove(k),
                    None => kid.here.push(id),
                }
                trail.push_back(format!("colok {:?}", kid.here))
            }
            if jump && kid.n(900) == 0 {
                kid.round(&mut g);
                trail.push_back(format!("ronde {:?} {}", g.mode, g.duel))
            }
            let was = (g.page, g.count, g.sel);
            let active = kid.n(300) > 0;
            if !active && g.page == Page::Play {
                g.back()
            }
            let list = kid.here.iter().map(|&id| (id, format!("Stik {id}")));
            g.device_update(list.collect());
            let marks = |g: &Game| [0, 1].map(|i| {
                let p = &g.player[i];
                (p.total, p.hits, p.score, p.cursor, p.aid, p.hint, p.aim)
            });
            if active {
                let keys: Vec<_> = (0..[0, 0, 0, 1, 1, 2][kid.n(6)]).map(|_| TYPED[kid.n(27)]).collect();
                typing.only(&keys);
                let (mine, out) = (marks(&g), g.page == Page::Play && g.outsider(KEYBOARD));
                if !keys.is_empty() {
                    trail.push_back(format!("{keys:?} di {:?}", g.page))
                }
                crate::keyboard(&mut g, &typing);
                assert!(!out || marks(&g) == mine, "keyboard luar menjawab\n{trail:#?}");
                if g.race.is_some() {
                    g.drive = [0, 1].map(|i| crate::drive(&g, &pads, &typing, i));
                    for i in 0..2 {
                        let Some(r) = &mut g.race else { break };
                        if let Some(k) = r.of(i).filter(|_| kid.n(5) > 0) {
                            g.drive[i] = r.auto(k, dt)
                        }
                    }
                }
                let mut events = vec![];
                for _ in 0..[0, 0, 1, 1, 2, 4][kid.n(6)] {
                    if !kid.here.is_empty() {
                        events.push((kid.here[kid.n(kid.here.len())], ALL[kid.n(17)]))
                    }
                }
                if !events.is_empty() {
                    trail.push_back(format!("{events:?} di {:?} {:?}", g.page, g.seats))
                }
                for e in events {
                    let (mine, page) = (marks(&g), g.page);
                    let out = page == Page::Play && g.outsider(e.0);
                    g.pads(vec![e]);
                    assert!(!out || marks(&g) == mine, "stik luar menjawab\n{trail:#?}");
                    // A solo round answers to whoever started it, not to the last owner.
                    if page != Page::Play && g.page == Page::Play && !g.duel {
                        assert!(!g.outsider(e.0), "pemulai tidak bisa bermain\n{trail:#?}")
                    }
                }
                g.advance(dt);
                // A finger on a button, or on "Kembali".
                if kid.n(25) == 0 && g.quiet <= 0. {
                    let on = crate::bocah::Bocah::buttons(&g);
                    trail.push_back(format!("sentuh di {:?}", g.page));
                    if on.is_empty() || kid.n(8) == 0 {
                        if g.page != Page::Play {
                            g.back()
                        }
                    } else {
                        g.activate(on[kid.n(on.len())])
                    }
                }
                let _ = (g.song(), g.feat(), g.praise(0), g.praise(1), g.cue());
            }
            while trail.len() > 30 {
                trail.pop_front();
            }
            (g.exit, g.fullscreen, g.switch) = (false, false, false);
            g.sfx.clear();
            if g.page != was.0 {
                *been.entry(format!("{:?}", g.page)).or_default() += 1
            }
            let say = |ok: bool, s: &str| {
                assert!(
                    ok,
                    "benih {seed} langkah {step}: {s}, dari {was:?} ke {:?} {:?} {:?}\n{trail:#?}",
                    g.page, g.mode, g.seats
                )
            };
            say(g.page != Page::Error, &g.msg);
            say(g.halt.is_none() || g.page == Page::Play, "jeda tertinggal");
            say(!g.resume || g.page == Page::Lobby && g.duel, "lanjutan tertinggal");
            say(!g.kb || g.duel, "satu keyboard tertinggal");
            say(g.chapter == 0 || g.course == JAWA || jump, "bab Jawa tertinggal");
            let on = crate::bocah::Bocah::buttons(&g);
            let free = matches!(g.page, Page::Play | Page::Hero | Page::Arena | Page::Lobby);
            say(free || on.contains(&g.sel), "sorotan di luar tombol");
            say(g.page != Page::Arena || g.map <= g.lands().len(), "tempat tidak ada");
            say(g.page != Page::Arena || g.glow() <= g.lands().len(), "kotak tidak ada");
            if g.page != Page::Play {
                continue;
            }
            use ModeKind::*;
            say(g.bout.is_some() == (g.mode == Fight), "sisa Tarung");
            say(g.race.is_some() == (g.mode == Race), "sisa Balapan");
            say(g.quiz.is_some() == (g.mode == Buzz), "sisa Cerdas Cermat");
            let here = |id: Option<u32>| id.is_none_or(|id| id == KEYBOARD || kid.here.contains(&id));
            say(g.seats.iter().all(|&s| here(s)), "kursi tanpa alat");
            let full = g.seats.iter().all(Option::is_some) && g.seats[0] != g.seats[1];
            say(!g.duel || g.kb || full, "duel tanpa dua pemain");
            for p in &g.player[..g.n()] {
                say(p.cursor < 4 || g.bout.is_some() || g.quiz.is_some(), "kursor hilang");
                say(!p.hidden.contains(&p.cursor), "kursor di pilihan tertutup");
                say(!p.hidden.contains(&p.q.correct), "jawaban benar tertutup");
                say(p.q.options.len() == 4, "soal kosong")
            }
        }
        if let Err(e) = kid.home(&mut g) {
            panic!("benih {seed}: {e}\n{trail:#?}")
        }
        assert_eq!((g.seats, g.kb, g.resume), ([None; 2], false, false))
    }
    println!("{been:#?}");
    assert!(been.len() >= 14)
}
