use crate::paint::{BLUE, PINK};
use crate::{app::*, bank::*, pads::Key, paint::*, tarung::STARS};
use macroquad::prelude::*;
use Page::*;
pub fn banner(a: &Art, s: &str) {
    a.label(s, 640., 82., 960., 54., SNOW);
    a.label(s, 640., 79., 960., 54., INK)
}
pub fn tip(a: &Art, s: &str) {
    round(center(640., 655., 1080., 48.), 24., col(PAPER));
    a.label(s, 640., 654., 1044., 22., INK)
}
pub const SIDES: [u32; 2] = [SKY, PINK];
/// Card of one player, with the stick that is held.
pub fn player(a: &Art, g: &Game, i: usize, r: Rect) {
    panel(r, PAPER);
    round(rect(r.x, r.y, r.w, 80.), 25., col(SIDES[i]));
    draw_rectangle(r.x, r.y + 40., r.w, 40., col(SIDES[i]));
    let y = r.y + 40.;
    a.label(["P1", "P2"][i], r.x + 62., y, 100., 54., INK);
    let id = g.seats[i].unwrap_or(KEYBOARD);
    a.icon(
        if id == KEYBOARD { "ketik" } else { "stik" },
        center(r.x + 146., y, 62., 56.),
    );
    a.label(&g.stick(id), r.x + 246., y, 146., 30., INK)
}
/// Where a subject stands on the map of Indonesia.
fn spot(k: usize) -> Vec2 {
    let (x, y) = SPOTS[k];
    vec2(40. + (x - 94.65) * MAP, 158. + (6.25 - y) * MAP)
}
/// Small islands all over Indonesia. The chosen one springs up and the owl flies there.
fn sail(g: &Game, a: &Art) -> Option<usize> {
    a.nusantara(vec2(40., 158.));
    let (from, start, since) = a.hop(g.sel, spot(g.sel));
    let p = ((a.t - since) / 0.32).clamp(0., 1.);
    let spring = 1. + 2.7 * (p - 1.).powi(3) + 1.7 * (p - 1.).powi(2);
    let big = |k: usize| match k {
        k if k == g.sel => spring,
        k if k == from => (1. - p).powi(2),
        _ => 0.,
    };
    // The sand of the picture lies on the spot.
    let token = |k: usize, s: f32| {
        let (at, w) = (spot(k), 92. + 98. * s);
        let h = w * 0.875;
        center(at.x, at.y - 0.34 * h - 3. * s * (a.t * 2.).sin(), w, h)
    };
    let hit = |k: usize| {
        let r = token(k, big(k));
        center(r.center().x, r.center().y, r.w * 0.76, r.h * 0.9).contains(a.mouse)
    };
    let over = Some(g.sel)
        .filter(|&k| hit(k))
        .or_else(|| (0..COURSES.len()).find(|&k| hit(k)));
    // The southern ones stand in front, and the chosen one before them all.
    let mut order: Vec<usize> = (0..COURSES.len()).collect();
    order.sort_by(|&i, &j| spot(i).y.total_cmp(&spot(j).y));
    order.sort_by_key(|&k| (k == g.sel, Some(k) == over));
    for k in order {
        let sel = k == g.sel;
        let s = big(k).max(if over == Some(k) && !sel { 0.2 } else { 0. });
        let (r, at) = (token(k, s), spot(k));
        if sel {
            for (d, c) in [(0., 0.4), (22., 0.6)] {
                let glow = center(
                    at.x,
                    at.y,
                    (r.w * 1.16 - d).max(0.),
                    (r.w * 0.3 - d).max(0.),
                );
                veil(glow, glow.h * 0.5, clear(SUN, c))
            }
        }
        a.island(k, r);
        let name = COURSES[k].1;
        let y = at.y + 0.16 * r.h + 7.;
        if s > 0.3 {
            let size = 15. + 8. * s;
            let w = 30. + name.chars().count() as f32 * size * 0.48;
            round(center(at.x, y + 1., w + 5., size + 15.), 18., col(INK));
            round(
                center(at.x, y, w, size + 10.),
                16.,
                col(if sel { SUN } else { PAPER }),
            );
            a.label(name, at.x, y - 1., w - 12., size, INK)
        } else {
            a.label(name, at.x, y, 150., 16., INK)
        }
    }
    // Notes rise in step with the song from the island it belongs to.
    if let Some(k) = g.song().filter(|k| g.music && *k > 0) {
        let r = token(k - 1, big(k - 1));
        for i in 0..3 {
            let up = (a.t * 92. / 240. + i as f32 / 3.).fract();
            let c = clear(INK, (3. * (up * std::f32::consts::PI).sin()).min(1.));
            let x = r.x + 0.22 * r.w + 7. * (up * 9. + i as f32).sin() - 13. * i as f32;
            let y = r.y + 0.3 * r.h - 44. * up;
            draw_circle(x, y, 5.5, c);
            draw_line(x + 4.4, y, x + 4.4, y - 19., 2.4, c);
            draw_line(x + 4., y - 18., x + 11., y - 11., 3., c)
        }
    }
    // The owl flies in a curve and lands beside the island.
    let fly = ((a.t - since) / 0.5).clamp(0., 1.);
    let ease = fly * fly * (3. - 2. * fly);
    let r = token(g.sel, 1.);
    let to = vec2(
        spot(g.sel).x + if r.x > 1000. { -92. } else { 92. },
        r.center().y - 34.,
    );
    let bird = start.lerp(to, ease) - vec2(0., 70. * (fly * std::f32::consts::PI).sin());
    a.bird.set(bird);
    let r = center(bird.x, bird.y, 80., 68.);
    if fly < 1. {
        a.pose(r, 2, fly)
    } else {
        a.buddy(r)
    }
    over.filter(|_| a.down)
}
pub fn menu(g: &mut Game, a: &Art, reader: &str) {
    a.look.set(g.looks(None));
    let mut click = None;
    let mut btn = |k, r: Rect, s: &str, c, size| {
        if a.button(r, s, c, g.sel == k, size) {
            click = Some(k)
        }
    };
    match g.page {
        Home => {
            let x = 389.;
            let y = 198. + a.t.sin() * 4.;
            for (s, dy, size, c) in [
                ("Petualangan", -43., 81., SNOW),
                ("Si Jenius", 44., 115., SUN),
            ] {
                for (dx, h) in [(0., 9.), (-4., 4.), (4., 4.), (0., -4.)] {
                    a.label(s, x + dx, y + dy + h, 626., size, INK)
                }
                a.label(s, x, y + dy, 626., size, c)
            }
            // The islands of the game drift past behind the owl.
            for k in 0..COURSES.len() {
                let far = COURSES.len() as f32 * 330.;
                let at = (k as f32 * 330. - a.t * 16.).rem_euclid(far) + a.bounds.x - 200.;
                if at < a.bounds.x + a.bounds.w + 200. {
                    let y = 536. + 5. * (a.t + k as f32).sin();
                    a.island(k, center(at, y, 190., 166.))
                }
            }
            a.buddy(center(x, 451., 365., 311.));
            for (x, y, r) in [(196., 376., 23.), (570., 459., 31.), (246., 534., 15.)] {
                star(x, y + 8. * a.t.cos(), r, a.t, col(SUN))
            }
            panel(rect(747., 95., 436., 488.), PAPER);
            a.label("Ayo bermain!", 965., 145., 370., 38., INK);
            btn(0, center(965., 222., 350., 76.), "Main sendiri", SUN, 35.);
            btn(1, center(965., 323., 350., 76.), "Duel 2 pemain", MINT, 35.);
            btn(2, center(965., 412., 350., 57.), "Cara main", ICE, 25.);
            for (k, x, label, on) in [(3, 872., "Musik", g.music), (4, 1057., "Efek", g.sound)] {
                btn(
                    k,
                    center(x, 502., 165., 54.),
                    &format!("{label}  {}", if on { "ON" } else { "OFF" }),
                    if on { SKY } else { PAPER },
                    22.,
                )
            }
            a.label(
                concat!("Versi ", env!("CARGO_PKG_VERSION")),
                108.,
                43.,
                170.,
                26.,
                PAPER,
            );
            btn(5, center(1065., 43., 154., 43.), "Layar penuh", PAPER, 19.);
            btn(6, center(1211., 43., 100., 43.), "Keluar", PINK, 19.);
            tip(
                a,
                &format!(
                    "{} stik terdeteksi    /    Ⓐ untuk pilih    /    {}    •    {}",
                    g.devices.len(),
                    trigger(a),
                    style(g.alt[0])
                ),
            );
        }
        Grade | Mode | Level => {
            let (name, labels, desc, icons): (_, &[_], &[_], &[_]) = match g.page {
                Grade => (
                    "Kamu kelas berapa?",
                    &["4", "5", "6"],
                    &["Mulai menjelajah", "Siap naik tingkat", "Uji kemampuanmu"],
                    &[""; 3],
                ),
                Mode => (
                    "Mau main yang mana?",
                    &MODE_NAMES[..g.modes()],
                    &[
                        "5 menit tanpa batas soal",
                        "Benar +1 dtk, salah -3 dtk",
                        "3 nyawa, 20 dtk tiap soal",
                        "Jawab benar, lalu serang!",
                        "Rebutan! +250 atau -100",
                    ],
                    &["jam", "kilat", "hati", "tarung", "bel"],
                ),
                _ => (
                    "Seberapa cepat kamu?",
                    &LEVELS,
                    &["3 menit", "2 menit", "1 menit"],
                    &["kura", "kelinci", "roket"],
                ),
            };
            banner(a, name);
            let n = labels.len();
            let (w, step) = if n == 5 { (232., 246.) } else { (336., 385.) };
            for k in 0..n {
                let x = 640. + (k as f32 - (n as f32 - 1.) / 2.) * step;
                // The three grades climb like stairs.
                let h = if g.page == Grade {
                    210. + 44. * k as f32
                } else {
                    254.
                };
                let top = 596. - h;
                btn(
                    k,
                    rect(x - w / 2., top, w, h),
                    "",
                    KEYS[[0, 3, 1, 2, 0][k]],
                    32.,
                );
                if g.page == Grade {
                    a.figure(labels[k], x, top + h * 0.5 - 24., 150., INK)
                } else {
                    a.icon(icons[k], center(x, top + 82., 150., 128.));
                    a.label(labels[k], x, top + 172., w - 21., 42., INK)
                }
                a.label(desc[k], x, 566., w - 26., 23., INK);
                // The owl waits on the card that A would open.
                if g.sel == k {
                    a.buddy(center(x, top - 58., 160., 136.))
                }
            }
            tip(
                a,
                match g.page {
                    Grade => "Pilih dengan arah stik, lalu tekan Ⓐ",
                    Mode if g.sel == 3 => {
                        "25 detik tiap soal. 12 detik pertama aman, lalu tinggal 5 detik begitu lawan menjawab!"
                    }
                    Mode if g.sel == 4 => {
                        "Satu soal untuk berdua. Yang cepat dan benar dapat poin, yang salah memberi giliran ke lawan."
                    }
                    Mode => "Soal berganti otomatis. Kumpulkan poin sebanyak mungkin!",
                    _ => "Setiap 5 soal, hitungan waktu makin cepat hingga 1,3 kali.",
                },
            )
        }
        Course => {
            banner(a, "Mau terbang ke mana?");
            click = sail(g, a);
            tip(
                a,
                if g.duel {
                    "Pilih satu pelajaran untuk berdua. Sisi dan kelas masing-masing dipilih nanti."
                } else {
                    "Terbanglah dengan arah stik. Tekan Ⓐ untuk mendarat."
                },
            );
        }
        Chapter => {
            banner(a, "Pepak Bahasa Jawa");
            for (k, name) in CHAPTERS.iter().enumerate() {
                let x = if k == 6 {
                    640.
                } else {
                    290. + (k % 3) as f32 * 350.
                };
                let y = 218. + (k / 3) as f32 * 146.;
                btn(
                    k,
                    center(x, y, 322., 112.),
                    "",
                    [0xfff0cf, 0xffe0a0][k % 2],
                    26.,
                );
                // A Javanese letter marks each chapter. The third one has a long tail.
                draw_circle(x - 108., y, 40., col(0xa8744c));
                a.text(
                    ["ꦲ", "ꦗ", "ꦈ", "ꦮ", "ꦏ", "ꦱ", "ꦥ"][k],
                    center(x - 108., y, 90., 100.),
                    if k == 2 { 36. } else { 54. },
                    0xfff6df,
                    true,
                );
                a.label(name, x + 44., y, 202., 30., INK)
            }
            tip(
                a,
                "Buka Pepak untuk membaca contoh aksara, pasangan, dan kosakata.",
            );
        }
        Book => {
            let page = &a.pepak[g.sel];
            banner(a, page[0].as_str().unwrap());
            panel(rect(128., 136., 1024., 451.), PAPER);
            a.label(page[1].as_str().unwrap(), 640., 173., 985., 25., INK);
            let rows = page[2].as_array().unwrap();
            let h = 316. / rows.len() as f32;
            for (i, row) in rows.iter().enumerate() {
                let y = 207. + (i as f32 + 0.5) * h;
                if i % 2 == 0 {
                    round(center(640., y, 980., h), 14., col(ICE))
                }
                let cells = row.as_array().unwrap();
                let w = 968. / cells.len() as f32;
                for (j, cell) in cells.iter().enumerate() {
                    a.text(
                        cell.as_str().unwrap(),
                        center(156. + (j as f32 + 0.5) * w, y, w - 8., h),
                        30.,
                        INK,
                        false,
                    )
                }
            }
            a.label(page[3].as_str().unwrap(), 640., 551., 976., 23., BLUE);
            btn(
                (g.sel + 8) % 9,
                center(225., 649., 200., 55.),
                "Sebelumnya",
                SKY,
                22.,
            );
            btn(
                (g.sel + 1) % 9,
                center(1055., 649., 200., 55.),
                "Berikutnya",
                SUN,
                22.,
            );
            panel(center(640., 649., 426., 54.), PAPER);
            a.label(
                &format!("Halaman {} dari 9   /   Ⓐ untuk keluar", g.sel + 1),
                640.,
                649.,
                390.,
                20.,
                INK,
            );
        }
        Lobby => {
            banner(
                a,
                if g.resume {
                    "Pilih sisi lagi"
                } else {
                    "Pilih sisi"
                },
            );
            a.label(
                &format!(
                    "{} di Pulau {}",
                    MODE_NAMES[g.mode as usize], COURSES[g.course].1
                ),
                640.,
                121.,
                460.,
                22.,
                INK,
            );
            let beat = 0.5 + 0.5 * (a.t * 5.).sin();
            let rows = g.rows();
            let step = (396. / rows.len() as f32).min(82.);
            for (k, &id) in rows.iter().enumerate() {
                let y = 352. + (k as f32 - (rows.len() as f32 - 1.) / 2.) * step;
                let h = (step - 14.).min(58.);
                let seat = g.seats.iter().position(|s| *s == Some(id));
                let sure = seat.is_some_and(|i| g.sure[i]);
                veil(center(640., y, 456., h), 29., clear(SNOW, 0.55));
                for x in [492., 640., 788.] {
                    draw_circle(x, y, 5., clear(INK, 0.3))
                }
                let x = 640. + 148. * g.spot.get(&id).copied().unwrap_or(0.);
                let token = center(x, y, 146., h);
                // The stick that pressed last glows, so everyone finds their own.
                if g.ping.is_some_and(|p| p.0 == id) {
                    round(grow(token, 7.), 34., col(SUN))
                }
                panel(
                    token,
                    if sure {
                        MINT
                    } else {
                        seat.map_or(PAPER, |i| SIDES[i])
                    },
                );
                a.icon(
                    if id == KEYBOARD { "ketik" } else { "stik" },
                    center(x - 45., y, 50., h - 8.),
                );
                a.label(&g.stick(id), x + 25., y - 1., 86., 23., INK);
                for (to, turn, dx) in [(0, 2, -1.), (1, 0, 1.)] {
                    if sure || seat == Some(to) {
                        continue;
                    }
                    let free = seat.is_some() || g.seats[to].is_none();
                    let c = clear(INK, if free { 0.7 } else { 0.15 });
                    arrow(x + dx * (92. + 5. * beat), y, 11., turn, c)
                }
            }
            for i in 0..2 {
                let x = 205. + 870. * i as f32;
                let r = center(x, 372., 336., 460.);
                let Some(id) = g.seats[i] else {
                    veil(r, 28., clear(PAPER, 0.8));
                    a.figure(["P1", "P2"][i], x, 300., 130., mix(SIDES[i], INK, 0.35));
                    let dx = [-1., 1.][i];
                    arrow(x + dx * (10. + 14. * beat), 420., 30., [2, 0][i], col(SUN));
                    a.label(
                        ["Geser ke kiri", "Geser ke kanan"][i],
                        x,
                        500.,
                        300.,
                        32.,
                        INK,
                    );
                    continue;
                };
                a.look.set(g.look(id));
                player(a, g, i, r);
                let name = g.devices.iter().find(|d| d.0 == id);
                a.label(
                    name.map_or("Panah dan Enter", |d| &d.1),
                    x,
                    247.,
                    300.,
                    18.,
                    BLUE,
                );
                a.label(&format!("Kelas {}", g.grade[i]), x, 322., 250., 46., INK);
                if !g.sure[i] {
                    if !g.resume {
                        for (k, y, turn) in [(5, 281., 3), (4, 363., 1)] {
                            btn(k + i * 2, center(x, y, 84., 32.), "", SKY, 20.);
                            arrow(x, y, 9., turn, col(INK))
                        }
                    }
                    let how = format!("{}   {}", trigger(a), style(g.alt[i]));
                    btn(8 + i, center(x, 428., 296., 50.), &how, PAPER, 21.);
                    if id != KEYBOARD {
                        a.label("Gambar tombol salah? Tekan Ⓧ", x, 579., 300., 19., BLUE)
                    }
                    let w = 280. + 10. * beat;
                    btn(11 + i, center(x, 518., w, 86.), "Ⓐ   Siap!", SUN, 40.)
                } else {
                    a.label(style(g.alt[i]), x, 392., 296., 24., BLUE);
                    round(center(x, 496., 296., 106.), 30., col(MINT));
                    for k in [-1., 1.] {
                        star(x + k * 116., 496., 17., a.t * 2., col(INK))
                    }
                    a.label("SIAP!", x, 494., 200., 60., INK);
                    if !g.resume {
                        a.label("Ⓑ untuk mengubah", x, 574., 296., 21., BLUE)
                    }
                }
            }
            if g.seats == [None; 2] || g.resume {
                let (k, title) = match g.resume {
                    true => (10, "Akhiri duel"),
                    _ => (3, "Main di keyboard"),
                };
                btn(k, center(528., 596., 208., 44.), title, PAPER, 20.);
                btn(
                    2,
                    center(752., 596., 208., 44.),
                    &format!("Pembaca: {reader}"),
                    ICE,
                    20.,
                )
            }
            a.look.set(g.looks(None));
            let side = |key| match key {
                Key::Left | Key::Lb => Some(0),
                Key::Right | Key::Rb => Some(1),
                _ => None,
            };
            let waiting = g.ping.filter(|p| !g.seats.contains(&Some(p.0)));
            let taken = waiting
                .and_then(|p| side(p.1))
                .and_then(|i| Some((i, g.seats[i]?)));
            tip(
                a,
                &match (waiting, taken) {
                    (_, Some((i, id))) if g.sure[i] => {
                        format!("{} sudah siap di sisi P{}. Pilih sisi yang lain.", g.stick(id), i + 1)
                    }
                    (_, Some((i, id))) => format!(
                        "Sisi P{} dipakai {}. Pilih sisi lain, atau tekan Ⓨ untuk mengosongkannya.",
                        i + 1,
                        g.stick(id)
                    ),
                    (Some((id, Key::A | Key::Start)), _) => {
                        format!("{}, geser dulu ke kiri atau ke kanan.", g.stick(id))
                    }
                    _ if waiting.is_some_and(|p| g.desk == Some(p.0)) => {
                        "Stik ini mengirim ketikan. Pakai tombol arahnya, atau pilih Gamepad di Command Center ROG Ally.".into()
                    }
                    _ if g.sure[0] != g.sure[1] => {
                        format!("P{} sudah siap. Tinggal menunggu temannya!", 1 + g.sure[1] as u8)
                    }
                    _ if g.resume => {
                        "Nilai kalian aman. Geser stik ke kiri atau kanan, lalu tekan Ⓐ untuk lanjut.".into()
                    }
                    _ => "Geser stikmu ke kiri atau kanan, pilih kelas dengan atas bawah, lalu tekan Ⓐ kalau siap.".into(),
                },
            )
        }
        Help => {
            banner(a, "Cara bermain");
            panel(center(640., 362., 1060., 442.), PAPER);
            for (k,(head,desc)) in [
   ("Normal","Pilih A sampai D dengan arah stik, lalu tekan Ⓐ untuk menjawab."),
   ("Alternate","Tekan langsung    A = Ⓐ       B = Ⓑ       C = Ⓧ       D = Ⓨ"),
   ("Duel","Geser stik ke kiri untuk jadi P1 atau ke kanan untuk jadi P2, lalu tekan Ⓐ kalau siap. START untuk jeda, tunggu 3 detik."),
   ("Tarung","Khusus duel. Pilih hewan dan tempat, lalu jawab benar untuk menyerang. Yang lebih cepat menyerang dulu. Menang dua ronde jadi juara."),
   ("Cerdas Cermat","Khusus duel. Satu soal diperebutkan. Benar +250, salah -100, kalah cepat 0. Kalau salah, lawan dapat giliran 10 detik."),
   ("Boss","Angka di samping mahkota adalah sisa jawaban benar menuju Boss 500 poin. Tiap 5 benar beruntun, bonus 250."),
   ("Bantuan","LB petunjuk, RB hapus dua pilihan, LT bekukan waktu, atau geser ke bawah pilihan D lalu tekan Ⓐ. Masing-masing sekali per permainan."),
   ("Keyboard","P1 memakai A B C D, P2 memakai 1 2 3 4. Guru bisa menjeda dengan Spasi. F11 untuk layar penuh."),
   ("Listening","Dengarkan kata yang diputar otomatis. Jika berdua, lihat tanda P1 atau P2 saat suara diputar.")
  ].iter().enumerate(){
   let y=172.+k as f32*47.5;round(center(250.,y,195.,39.),19.,col([MINT,SKY,SUN][k%3]));a.label(head,250.,y,178.,24.,INK);
   a.text(desc,center(730.,y,740.,46.),20.,INK,false)
  }
            tip(a, "Tekan Ⓑ untuk kembali ke menu.")
        }
        Pause => {
            banner(a, "Istirahat sebentar");
            a.buddy(center(640., 211., 184., 161.));
            let titles = [
                "Lanjut bermain",
                if g.music { "Musik ON" } else { "Musik OFF" },
                if g.sound { "Efek ON" } else { "Efek OFF" },
                "Ganti stik",
                "Lihat hasil",
                "Menu awal",
            ];
            for (k, title) in titles.iter().enumerate() {
                if k == 3 && !g.swaps() {
                    continue;
                }
                btn(
                    k,
                    center(
                        290. + 350. * (k % 3) as f32,
                        365. + 123. * (k / 3) as f32,
                        307.,
                        84.,
                    ),
                    title,
                    [MINT, SKY, SKY, PAPER, SUN, PINK][k],
                    29.,
                )
            }
            tip(a, "Waktu kedua pemain berhenti selama jeda.")
        }
        Result => {
            let best = g.winner().filter(|_| g.duel);
            let title = match best {
                _ if !g.duel => "Hasil petualangan",
                None => "Seri!",
                Some(i) if g.bout.is_some() => ["P1 juara!", "P2 juara!"][i],
                Some(i) => ["P1 menang!", "P2 menang!"][i],
            };
            banner(a, title);
            for i in 0..g.n() {
                let x = if g.duel { 345. + 590. * i as f32 } else { 640. };
                let p = &g.player[i];
                if best == Some(i) {
                    round(grow(center(x, 344., 537., 393.), 12.), 34., col(SUN))
                }
                panel(center(x, 344., 537., 393.), PAPER);
                round(rect(x - 268.5, 147.5, 537., 96.), 25., col(SIDES[i]));
                draw_rectangle(x - 268.5, 190., 537., 54., col(SIDES[i]));
                // The winner wears the crown. Alone, the owl celebrates.
                if best == Some(i) {
                    a.crown(center(x - 226., 150., 96., 77.))
                } else if !g.duel {
                    a.buddy(center(x - 330., 300., 210., 179.))
                }
                a.label(
                    &format!("P{}    /    {}", i + 1, p.title()),
                    x,
                    200.,
                    490.,
                    37.,
                    INK,
                );
                if let Some(b) = &g.bout {
                    let won = b.side[i].stars;
                    for k in 0..STARS {
                        let (turn, c) = if k < won { (a.t, SUN) } else { (0., 0xdfe5f1) };
                        star(x - 172. + 78. * k as f32, 282., 34., turn, col(c))
                    }
                    a.label(&format!("{won} ronde"), x + 78., 277., 262., 52., BLUE)
                } else {
                    star(x - 161., 282., 34., a.t, col(SUN));
                    a.label(&format!("{} poin", p.score), x + 30., 277., 358., 52., BLUE)
                }
                a.label(
                    &format!(
                        "{} benar dari {} soal    /    {}%",
                        p.hits,
                        p.total,
                        p.pct()
                    ),
                    x,
                    351.,
                    490.,
                    29.,
                    INK,
                );
                a.label(
                    &match p.bosses {
                        0 => format!("Terbaik   {} benar beruntun", p.best),
                        n => format!("Terbaik   {} beruntun    /    {n} Boss kalah", p.best),
                    },
                    x,
                    398.,
                    480.,
                    23.,
                    BLUE,
                );
                btn(
                    1 + i,
                    center(x, 475., 410., 54.),
                    &format!("Pembahasan   ({} salah)", p.mistakes.len()),
                    if i == 0 { SKY } else { PINK },
                    25.,
                )
            }
            btn(0, center(467., 620., 302., 67.), "Main lagi", SUN, 31.);
            btn(3, center(813., 620., 302., 67.), "Menu awal", MINT, 31.);
            if g.party > 0. {
                a.confetti(3.6 - g.party)
            }
        }
        Review => {
            let wrong = &g.player[g.review].mistakes;
            banner(a, &format!("Pembahasan P{}", g.review + 1));
            panel(center(640., 356., 1092., 446.), PAPER);
            if let Some((q, ans)) = wrong.get(g.sel) {
                let question = match q.visual["prompt"].as_str() {
                    Some(s) => format!("{s}\n{}", q.text),
                    None => q.text.clone(),
                };
                a.text(&question, center(640., 193., 1010., 105.), 29., INK, true);
                let old = ans.map(|i| q.options[i].as_str()).unwrap_or("Waktu habis");
                for (i, (title, v)) in
                    [("Jawabanmu", old), ("Jawaban tepat", &q.options[q.correct])]
                        .into_iter()
                        .enumerate()
                {
                    let x = 389. + 502. * i as f32;
                    round(
                        center(x, 310., 481., 119.),
                        20.,
                        col(if i == 0 { 0xffdcd8 } else { MINT }),
                    );
                    a.label(title, x, 278., 434., 20., INK);
                    a.text(v, center(x, 329., 452., 73.), 29., INK, true)
                }
                a.text(&q.explain, center(640., 470., 990., 159.), 29., BLUE, false);
                let n = wrong.len();
                btn(
                    (g.sel + n - 1) % n,
                    center(273., 646., 251., 54.),
                    "Sebelumnya",
                    SKY,
                    26.,
                );
                btn(
                    (g.sel + 1) % n,
                    center(1007., 646., 251., 54.),
                    "Berikutnya",
                    SUN,
                    26.,
                );
                panel(center(640., 646., 245., 54.), PAPER);
                a.label(
                    &format!("{} dari {n}", g.sel + 1),
                    640.,
                    646.,
                    211.,
                    23.,
                    INK,
                )
            } else {
                a.label("Tidak ada jawaban salah.", 640., 344., 980., 43., INK)
            }
        }
        Error => {
            banner(a, "Periksa berkas game");
            panel(center(640., 341., 924., 300.), PAPER);
            a.text(&g.msg, center(640., 341., 845., 236.), 32., INK, false);
            tip(a, "Tekan Esc untuk kembali.")
        }
        Hero | Arena | Play => (),
    }
    if g.page != Home && a.button(center(88., 46., 133., 44.), "Kembali", PAPER, false, 21.) {
        g.back();
        return;
    }
    if let Some(k) = click {
        g.activate(k)
    }
}
fn trigger(a: &Art) -> &'static str {
    match a.look.get() {
        Look::Xbox => "RT",
        Look::Ps => "R2",
        Look::Keys => "F2",
    }
}
pub fn style(alt: bool) -> &'static str {
    if alt {
        "Alternate  ⒶⒷⓍⓎ"
    } else {
        "Normal   arah + Ⓐ"
    }
}
