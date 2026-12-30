use crate::{
    app::*,
    bank::*,
    pads::{Key::*, Pads},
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
    g.pads(vec![(88, A)]);
    g.pads(vec![(88, Rt), (43, Start)]);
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
