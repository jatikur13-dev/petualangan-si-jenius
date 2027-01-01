//! Cerdas Cermat: one question for both, and the first right answer takes the points.
//! The rules live in `Game::answer` and `Game::buzz`. Here are their numbers and the screen.
use crate::paint::BLUE;
use crate::{
    app::{heat, Game, Look},
    laga::Laga,
    menu::SIDES,
    paint::*,
    play::{blaze, fly, hue, score, visual},
};
use macroquad::prelude::*;
/// Nobody is told how many questions there are, so who is behind never gives up.
pub const ASKS: std::ops::RangeInclusive<u8> = 15..=20;
pub const LIMIT: f32 = 25.;
/// Seconds for the other player once the first one was wrong.
pub const TURN: f32 = 10.;
/// Seconds the right answer stays in view.
pub const SHOW: f32 = 4.;
pub const WIN: i32 = 250;
pub const LOSS: i32 = 100;
pub struct Quiz {
    pub asked: u8,
    /// How many there will be. Never shown.
    pub asks: u8,
    pub left: f32,
}
/// One side of the stage: the owl, the points and how it stands.
fn desk(g: &Game, a: &Art, i: usize) {
    let (p, foe) = (&g.player[i], &g.player[1 - i]);
    let x = [134., 1146.][i];
    let shown = p.feedback > 0.;
    let right = p.chosen == Some(p.q.correct);
    let card = center(x, 397., 236., 590.);
    if g.open(i) && foe.chosen.is_some() {
        round(grow(card, 6. + 3. * (a.t * 7.).sin()), 31., col(SUN))
    } else if heat(p.streak) > 2 {
        round(grow(card, 6.), 30., col(hue(heat(p.streak), a.t * 0.5)))
    }
    panel(card, PAPER);
    round(rect(card.x, card.y, card.w, 74.), 25., col(SIDES[i]));
    draw_rectangle(card.x, card.y + 37., card.w, 37., col(SIDES[i]));
    a.label(["P1", "P2"][i], x - 62., 138., 80., 46., INK);
    a.label(
        &format!("Kelas {}", g.grade[i]),
        x + 42.,
        139.,
        120.,
        25.,
        INK,
    );
    blaze(a, p, rect(x - 86., 308., 172., 134.));
    let owl = center(x, 275., 170., 144.);
    match (shown, p.chosen) {
        (true, Some(_)) => a.pose(owl, if right { 2 } else { 5 }, 1. - p.feedback / SHOW),
        _ => a.buddy(owl),
    }
    score(a, p, x, 398., if p.score < -999 { 62. } else { 78. });
    a.label("poin", x, 452., 150., 25., BLUE);
    let (word, fill) = match p.chosen {
        Some(_) if right => (format!("{}  +{WIN}", p.lit().unwrap_or("Benar")), MINT),
        Some(_) => (format!("Salah  -{LOSS}"), ROSE),
        None if shown && foe.chosen == Some(p.q.correct) => ("Kalah cepat".into(), 0xe4e8f2),
        None if shown => ("Waktu habis".into(), 0xe4e8f2),
        None if foe.chosen.is_some() => ("Giliranmu!".into(), SUN),
        None => ("Rebut!".into(), SKY),
    };
    round(center(x, 514., 206., 54.), 25., col(fill));
    a.label(&word, x, 513., 188., 28., INK);
    a.label("Jawab dengan", x, 582., 200., 21., BLUE);
    a.look.set(g.looks(Some(i)));
    let keys = match (g.looks(Some(i)), g.alt[i]) {
        _ if g.kb => ["A B C D", "1 2 3 4"][i],
        (Look::Keys, _) => "Arah + Enter",
        (_, true) => "ⒶⒷⓍⓎ",
        _ => "Arah + Ⓐ",
    };
    a.label(keys, x, 622., 206., 34., INK)
}
fn answer(g: &Game, a: &Art, k: usize, b: Rect) {
    let q = &g.player[0].q;
    let shown = g.player[0].feedback > 0.;
    let right = shown && q.correct == k;
    let who = (0..2).find(|&i| g.player[i].chosen == Some(k));
    let wrong = who.is_some() && q.correct != k;
    let key = match (right, wrong, shown) {
        (true, ..) => 0x7fdda8,
        (_, true, _) => 0xff9c9c,
        (_, _, true) => 0xe4e8f2,
        _ => KEYS[k],
    };
    let y = b.center().y;
    // Both cursors may stand on one answer: P1 comes from the left, P2 from the right.
    let at = |i: usize| g.open(i) && g.player[i].cursor == k;
    for (i, half) in [(0, b.x), (1, b.x + b.w / 2.)] {
        if at(i) {
            round(
                grow(rect(half, b.y, b.w / 2., b.h), 6.),
                19.,
                col([BLUE, 0xd4568a][i]),
            );
            let x = [b.x - 40., b.right() + 40.][i];
            round(center(x, y, 48., 34.), 14., col([BLUE, 0xd4568a][i]));
            a.label(["P1", "P2"][i], x, y - 1., 40., 22., SNOW)
        }
    }
    if right {
        round(grow(b, 6.), 19., col(0x46b98a))
    } else {
        round(grow(mv(b, 0., 2.), 1.5), 15., col(mix(key, INK, 0.25)))
    }
    round(
        b,
        14.,
        col(mix(key, SNOW, if right || wrong { 0.3 } else { 0.85 })),
    );
    round(rect(b.x, b.y, 58., b.h), 14., col(key));
    draw_rectangle(b.x + 44., b.y, 14., b.h, col(key));
    a.label(["A", "B", "C", "D"][k], b.x + 29., y - 1., 50., 34., INK);
    let text = if q.pins() && !shown {
        format!("Pin {}", ["A", "B", "C", "D"][k])
    } else {
        q.options[k].clone()
    };
    let jawa = text.chars().any(|c| c >= '\u{a980}');
    a.text(
        &text,
        center(b.x + 58. + (b.w - 170.) / 2. + 28., y, b.w - 186., b.h - 2.),
        28.,
        INK,
        !jawa,
    );
    if let Some(i) = who {
        let x = [b.x + 84., b.right() - 32.][i];
        a.label(["P1", "P2"][i], x, y - 1., 42., 23., [BLUE, 0xb8396b][i]);
        return;
    }
    for i in (0..2).filter(|&i| g.open(i)) {
        let x = [b.x + 84., b.right() - 32.][i];
        let p = &g.player[i];
        a.look.set(g.looks(Some(i)));
        if g.kb && i == 1 {
            a.label(["1", "2", "3", "4"][k], x, y - 1., 40., 28., 0xb8396b)
        } else if g.alt[i] && !p.moved {
            a.pad(a.look.get().order()[k], x, y, 38.)
        } else if at(i) {
            a.pad(0, x, y, 38.)
        }
    }
}
pub fn draw(g: &Game, a: &Art, laga: &mut Laga) {
    let Some(quiz) = &g.quiz else { return };
    let p = &g.player[0];
    let q = &p.q;
    let shown = p.feedback > 0.;
    panel(rect(268., 102., 744., 590.), PAPER);
    // The clock shrinks from both ends to the middle, as in Tarung.
    let hot = quiz.left < 5.;
    round(center(640., 126., 700., 16.), 8., col(0xe8eef8));
    let w = 700. * (quiz.left / LIMIT).clamp(0., 1.);
    if w > 16. {
        round(
            center(640., 126., w, 16.),
            8.,
            col(if hot { 0xff8296 } else { 0x7fd8b4 }),
        )
    }
    round(
        center(640., 126., 78., 42.),
        19.,
        col(if hot { ROSE } else { SUN }),
    );
    a.label(
        &(quiz.left.ceil() as u32).to_string(),
        640.,
        125.,
        70.,
        29.,
        INK,
    );
    let ask = center(640., 187., 704., 68.);
    if shown {
        round(ask, 15., col(mix(MINT, SNOW, 0.45)));
        a.text(&q.explain, grow(ask, -7.), 24., INK, false)
    } else {
        a.text(&q.text, ask, 28., INK, true)
    }
    visual(a, g, 0, center(640., 325., 700., 188.), Some(laga));
    for k in 0..4 {
        answer(g, a, k, center(640., 455. + 62. * k as f32, 580., 50.))
    }
    for i in 0..2 {
        desk(g, a, i)
    }
    for (i, p) in g.player.iter().enumerate() {
        let from = vec2(640., 455. + 62. * p.press as f32);
        fly(a, p, from, vec2([134., 1146.][i], 398.))
    }
}
