//! The two pages before a Tarung fight or a race: who takes part, and where.
use crate::{app::*, laga::Laga, menu::*, paint::*, sirkuit::Sirkuit, tokoh::*};
use macroquad::prelude::*;

/// Cursors on an animal. When both players stand on it they share the frame.
fn cursors(a: &Art, r: Rect, on: [bool; 2]) {
    let (r, x) = (grow(r, 8.), r.center().x);
    round(grow(r, 2.5), 28., col(INK));
    round(r, 26., col(SIDES[usize::from(!on[0])]));
    if on == [true; 2] {
        round(rect(x, r.y, r.w / 2., r.h), 26., col(SIDES[1]));
        draw_rectangle(x, r.y, 28., r.h, col(SIDES[1]))
    }
    for i in (0..2).filter(|&i| on[i]) {
        let tag = center(x + (i as f32 - 0.5) * r.w * 0.68, r.y - 5., 38., 25.);
        round(grow(tag, 2.5), 15., col(INK));
        round(tag, 13., col(SIDES[i]));
        a.label(
            ["P1", "P2"][i],
            tag.center().x,
            tag.center().y,
            34.,
            20.,
            INK,
        )
    }
}
fn dice(r: Rect) {
    panel(r, SNOW);
    let (c, d) = (r.center(), r.w * 0.26);
    for (x, y) in [(0., 0.), (-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        draw_circle(c.x + x * d, c.y + y * d, r.w * 0.09, col(INK))
    }
}
/// Small pictures of all places. Returns the one that was clicked.
fn boxes<'a>(
    g: &Game,
    a: &Art,
    list: &[Arena],
    view: impl Fn(usize) -> &'a Texture2D,
    fill: impl Fn(usize) -> u32,
) -> Option<usize> {
    let (n, mut click) = (list.len() + 1, None);
    let cols = cols(n);
    let top = if n > 2 * cols { 350. } else { 460. };
    for k in 0..n {
        let x = 640. + ((k % cols) as f32 - (cols as f32 - 1.) / 2.) * 154.;
        let r = center(x, top + (k / cols) as f32 * 110., 144., 98.);
        let c = if k > 0 { fill(k - 1) } else { PAPER };
        if a.button(r, "", c, g.glow() == k, 20.) {
            click = Some(k)
        }
        let pic = center(x, r.y + 38., 128., 68.);
        let name = match list.get(k.wrapping_sub(1)) {
            Some(p) => {
                a.texture(pic, view(k - 1), true);
                p.name
            }
            None => {
                dice(center(x, r.y + 38., 54., 54.));
                "Acak"
            }
        };
        a.label(name, x, r.y + 85., 126., 18., INK)
    }
    click
}
/// Name of a place over the page, and a few words about it.
fn title(a: &Art, name: &str, home: &str) {
    banner(a, name);
    let w = 44. + home.chars().count() as f32 * 12.;
    round(center(640., 128., w, 34.), 17., col(PAPER));
    a.label(home, 640., 127., w - 20., 22., INK)
}
/// Where to race, with a flight over the track behind it.
pub fn tracks(g: &mut Game, a: &Art, sirkuit: &mut Sirkuit) {
    let at = g.glow();
    let land = if at > 0 { at - 1 } else { 0 };
    let root = g.lib.root.clone();
    sirkuit.fly(a, &root, g.lands().start + land);
    a.flat();
    a.look.set(g.looks(None));
    match TRACKS.get(at.wrapping_sub(1)) {
        Some(p) => title(a, p.name, &format!("{}, {}", HARDS[HARD[at - 1]], p.home)),
        None => title(a, "Lintasan acak", "Kejutan! Bisa di mana saja"),
    }
    let click = boxes(
        g,
        a,
        &TRACKS,
        |k| sirkuit.view(k),
        |k| mix([MINT, SUN, ROSE][HARD[k]], SNOW, 0.35),
    );
    tip(
        a,
        "Mau balapan di mana? Geser, lalu tekan Ⓐ. Ⓑ untuk kembali.",
    );
    if a.button(center(88., 46., 133., 44.), "Kembali", PAPER, false, 21.) {
        g.back()
    } else if let Some(k) = click {
        g.activate(k)
    }
}
pub fn draw(g: &mut Game, a: &Art, laga: &mut Laga, sirkuit: Option<&mut Sirkuit>) {
    let mut click = None;
    if g.page == Page::Hero {
        let seen = [0, 1].map(|i| g.seen(i).filter(|_| i < g.n()));
        let land = if g.lands().contains(&g.arena) {
            g.arena
        } else {
            g.lands().start
        };
        let race = sirkuit.is_some();
        if let Some(sirkuit) = sirkuit {
            sirkuit.garage(a, &g.lib.root, land, seen, g.lock);
            a.flat()
        } else {
            laga.stand(a, seen, land, g.lock, 474., 330., 870.)
        }
        a.look.set(g.looks(None));
        banner(
            a,
            if race {
                "Pilih pembalapmu!"
            } else {
                "Pilih jagoanmu!"
            },
        );
        for k in 0..CAST {
            let x = 640. + ((k % 5) as f32 - 2.) * 104.;
            let r = center(x, 446. + (k / 5) as f32 * 116., 88., 88.);
            let on = [0, 1].map(|i| i < g.n() && g.pick[i] == k);
            if on != [false; 2] {
                cursors(a, r, on)
            }
            let hero = HEROES.get(k);
            let fill = hero.map_or(SUN, |h| mix(h.tint, SNOW, 0.45));
            if a.button(r, "", fill, false, 20.) {
                click = Some(k)
            }
            if hero.is_some() {
                a.texture(grow(r, -3.), laga.face(k), false)
            } else {
                dice(center(x, r.y + 34., 46., 46.));
                a.label("Acak", x, r.y + 74., 80., 21., INK)
            }
        }
        // One keyboard serves P1 first, then P2.
        let turn = usize::from(g.lock[0]);
        for (i, k) in seen.into_iter().enumerate().take(g.n()) {
            let x = 205. + 870. * i as f32;
            a.look.set(g.looks(Some(i)));
            let (name, kind, home) = match k {
                Some(k) => (HEROES[k].name, HEROES[k].kind, HEROES[k].home),
                None => {
                    a.figure("?", x, 316., 250., mix(SIDES[i], INK, 0.35));
                    ("Acak", "Siapa ya?", "Kejutan! Lihat nanti")
                }
            };
            panel(center(x, 556., 330., 138.), SIDES[i]);
            a.label(name, x, 512., 300., 42., INK);
            a.label(kind, x, 543., 300., 23., INK);
            a.label(home, x, 566., 300., 18., INK);
            let (label, c) = match g.lock[i] {
                true if g.kb => ("SIAP!", MINT),
                true => ("SIAP!    Ⓑ ubah", MINT),
                false if g.kb && i != turn => ("Tunggu giliran", PAPER),
                false => ("Ⓐ   Pilih", SUN),
            };
            if a.button(center(x, 599., 236., 36.), label, c, false, 23.) {
                click = Some(CAST + i)
            }
        }
        a.look.set(g.looks(None));
        let ready = g.lock.iter().position(|&l| l);
        tip(
            a,
            &match ready {
                _ if g.lock == [true; 2] && race => "Siap balapan!".into(),
                _ if g.lock == [true; 2] => "Siap bertarung!".into(),
                _ if !g.duel => "Geser untuk memilih hewan, lalu tekan Ⓐ.".into(),
                _ if g.kb => format!(
                    "Giliran P{}! Pilih dengan panah, lalu tekan Ⓐ.",
                    turn + 1
                ),
                Some(i) => format!("P{} sudah siap. Tinggal menunggu temannya!", i + 1),
                None => "Geser untuk memilih hewan, lalu tekan Ⓐ. Boleh sama!".into(),
            },
        )
    } else {
        let at = g.glow();
        // The picture behind waits for the place where "Acak" lands.
        let still = g.map > 0 || at == g.arena + 1 && g.wait > 0.;
        let place = ARENAS.get(at.wrapping_sub(1));
        laga.stand(
            a,
            g.hero.map(Some),
            if still { at - 1 } else { 0 },
            [still && g.wait > 0.; 2],
            388.,
            232.,
            800.,
        );
        a.look.set(g.looks(None));
        let (name, home) = match place {
            Some(p) => (p.name, p.home),
            None => ("Arena acak", "Kejutan! Bisa di mana saja"),
        };
        title(a, name, home);
        click = boxes(g, a, &ARENAS, |k| laga.view(k), |_| PAPER);
        tip(
            a,
            "Mau bertarung di mana? Geser, lalu tekan Ⓐ. Ⓑ untuk kembali.",
        )
    }
    if a.button(center(88., 46., 133., 44.), "Kembali", PAPER, false, 21.) {
        g.back()
    } else if let Some(k) = click {
        g.activate(k)
    }
}
