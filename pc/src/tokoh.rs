//! Who can fight and where. The 3D files are named after `file`.
/// The big moves that end an attack. Which one comes is always a surprise.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Big {
    Slash,
    Whip,
    Lick,
    Pounce,
    Ram,
    Quake,
    Palm,
    Belly,
    Kick,
    Egg,
    Sand,
    Roar,
    Hammer,
    Throw,
    Spin,
    Hook,
    Mule,
    Dive,
    Gust,
    Spray,
    Zigzag,
}
pub struct Hero {
    pub name: &'static str,
    pub kind: &'static str,
    pub home: &'static str,
    pub file: &'static str,
    /// Bone that carries the ribbons: 0 for a belt, 2 for a headband.
    pub belt: usize,
    /// The chain of bones 16 to 20 hangs from the face instead of the back.
    pub trunk: bool,
    /// Colour of its swooshes and its glow.
    pub tint: u32,
    pub moves: [Big; 4],
}
pub struct Arena {
    pub name: &'static str,
    pub home: &'static str,
    pub file: &'static str,
    /// Size of one picture on the fighting floor in metres.
    pub tile: f32,
    /// Colour of far things, and where that starts and ends in metres.
    pub mist: u32,
    pub far: [f32; 2],
}
use Big::*;
const fn hero(
    name: &'static str,
    kind: &'static str,
    home: &'static str,
    file: &'static str,
    tint: u32,
    moves: [Big; 4],
) -> Hero {
    Hero {
        name,
        kind,
        home,
        file,
        belt: 0,
        trunk: false,
        tint,
        moves,
    }
}
pub const HEROES: [Hero; 9] = [
    hero(
        "Koko",
        "Komodo",
        "Pulau Komodo",
        "komodo",
        0xa8ff9a,
        [Slash, Whip, Lick, Pounce],
    ),
    Hero {
        belt: 2,
        ..hero(
            "Bara",
            "Badak jawa",
            "Ujung Kulon",
            "badak",
            0x9ccfff,
            [Ram, Quake, Palm, Belly],
        )
    },
    hero(
        "Malo",
        "Burung maleo",
        "Sulawesi",
        "maleo",
        0xffc2d1,
        [Kick, Egg, Sand, Spin],
    ),
    hero(
        "Rimba",
        "Harimau sumatra",
        "Kerinci, Sumatra",
        "harimau",
        0xffdf8f,
        [Slash, Pounce, Roar, Whip],
    ),
    hero(
        "Uli",
        "Orangutan",
        "Tapanuli, Sumatra",
        "orangutan",
        0xa4ebdc,
        [Hammer, Throw, Spin, Palm],
    ),
    hero(
        "Nono",
        "Anoa",
        "Sulawesi",
        "anoa",
        0xffcfa6,
        [Ram, Hook, Mule, Quake],
    ),
    hero(
        "Garu",
        "Elang jawa",
        "Gunung Halimun, Jawa",
        "elang",
        0xffe49a,
        [Dive, Gust, Slash, Kick],
    ),
    Hero {
        belt: 2,
        trunk: true,
        ..hero(
            "Gama",
            "Gajah sumatra",
            "Way Kambas, Lampung",
            "gajah",
            0xb9e4ff,
            [Lick, Spray, Quake, Belly],
        )
    },
    hero(
        "Tari",
        "Tarsius",
        "Tangkoko, Sulawesi",
        "tarsius",
        0xffd0b0,
        [Zigzag, Spin, Whip, Kick],
    ),
];
const fn arena(
    name: &'static str,
    home: &'static str,
    file: &'static str,
    mist: u32,
    far: [f32; 2],
    tile: f32,
) -> Arena {
    Arena {
        name,
        home,
        file,
        tile,
        mist,
        far,
    }
}
pub const ARENAS: [Arena; 15] = [
    arena("Monas", "Jakarta", "monas", 0xc4e6fb, [22., 130.], 1.5),
    arena(
        "Tugu Jogja",
        "Yogyakarta",
        "jogja",
        0xf6e6dc,
        [24., 150.],
        1.9,
    ),
    arena(
        "Tugu Muda",
        "Semarang",
        "semarang",
        0xcdebf8,
        [24., 150.],
        1.35,
    ),
    arena(
        "Taman Laut Bunaken",
        "Sulawesi Utara",
        "bunaken",
        0x7fdcf3,
        [12., 60.],
        1.5,
    ),
    arena(
        "Lompat Batu Nias",
        "Sumatera Utara",
        "nias",
        0xcfeefb,
        [24., 135.],
        1.7,
    ),
    arena(
        "Candi Borobudur",
        "Magelang",
        "borobudur",
        0xe3f1f4,
        [20., 112.],
        1.9,
    ),
    arena(
        "Candi Prambanan",
        "Yogyakarta",
        "prambanan",
        0xe9ebf5,
        [24., 135.],
        1.8,
    ),
    arena(
        "Jam Gadang",
        "Bukittinggi",
        "jamgadang",
        0xd2ebf8,
        [24., 140.],
        1.7,
    ),
    arena(
        "Rumah Gadang",
        "Sumatera Barat",
        "rumahgadang",
        0xd6eef2,
        [24., 135.],
        1.8,
    ),
    arena(
        "Danau Toba",
        "Sumatera Utara",
        "toba",
        0xcfe9fb,
        [34., 190.],
        2.0,
    ),
    arena(
        "Raja Ampat",
        "Papua Barat Daya",
        "rajaampat",
        0xc9f1f6,
        [30., 150.],
        1.5,
    ),
    arena(
        "Gunung Bromo",
        "Jawa Timur",
        "bromo",
        0xffeace,
        [50., 330.],
        1.6,
    ),
    arena(
        "Jembatan Ampera",
        "Palembang",
        "ampera",
        0xcdeafc,
        [34., 170.],
        1.7,
    ),
    arena(
        "Tongkonan Toraja",
        "Sulawesi Selatan",
        "toraja",
        0xd3ecf7,
        [34., 185.],
        1.9,
    ),
    arena(
        "Pura Ulun Danu",
        "Bali",
        "ulundanu",
        0xdff1fb,
        [30., 165.],
        2.0,
    ),
];
/// Where the karts race. `balap` reads the way of the road from a text beside the mesh.
pub const TRACKS: [Arena; 19] = [
    arena(
        "Taman Nusantara",
        "Taman rekreasi",
        "balap-nusantara",
        0xcfeafa,
        [70., 330.],
        4.,
    ),
    arena(
        "Tugu Muda",
        "Semarang",
        "balap-semarang",
        0xe2ecee,
        [130., 430.],
        4.,
    ),
    arena(
        "Malioboro",
        "Yogyakarta",
        "balap-jogja",
        0xdcebf2,
        [120., 420.],
        4.,
    ),
    arena(
        "Asia Afrika",
        "Bandung",
        "balap-bandung",
        0xdce8ea,
        [130., 420.],
        4.,
    ),
    arena(
        "Bundaran HI",
        "Jakarta",
        "balap-jakarta",
        0xdde7ec,
        [140., 460.],
        4.,
    ),
    arena(
        "Jembatan Ampera",
        "Palembang",
        "balap-palembang",
        0xe4e2d6,
        [140., 480.],
        4.,
    ),
    arena(
        "Pantai Losari",
        "Makassar",
        "balap-makassar",
        0xffddb4,
        [150., 520.],
        4.,
    ),
    arena(
        "Kelok Sembilan",
        "Sumatera Barat",
        "balap-kelok9",
        0xcfe3df,
        [110., 380.],
        4.,
    ),
    arena(
        "Jembatan Youtefa",
        "Jayapura",
        "balap-jayapura",
        0xcfe8ee,
        [160., 560.],
        4.,
    ),
    arena(
        "Sirkuit Mandalika",
        "Lombok",
        "balap-mandalika",
        0xd6eaf0,
        [170., 600.],
        4.,
    ),
    arena(
        "Sirkuit Sentul",
        "Bogor",
        "balap-sentul",
        0xdde9e4,
        [180., 620.],
        4.,
    ),
    arena(
        "Sirkuit Ancol",
        "Jakarta Utara",
        "balap-ancol",
        0xd8edf4,
        [190., 640.],
        4.,
    ),
    arena(
        "Sirkuit Mijen",
        "Semarang",
        "balap-mijen",
        0xd9e9dd,
        [150., 540.],
        4.,
    ),
    arena(
        "Sirkuit Boyolali",
        "Boyolali",
        "balap-boyolali",
        0xe6ebe2,
        [190., 640.],
        4.,
    ),
    arena(
        "Gelora Bung Tomo",
        "Surabaya",
        "balap-bungtomo",
        0xede9d4,
        [210., 680.],
        4.,
    ),
    arena(
        "Puncak Mario",
        "Sidrap",
        "balap-sidrap",
        0xf3e6cf,
        [200., 650.],
        4.,
    ),
    arena(
        "Sirkuit Manggul",
        "Lahat",
        "balap-lahat",
        0xe7e4cf,
        [150., 520.],
        4.,
    ),
    arena(
        "Sirkuit Marido",
        "Tabalong",
        "balap-tabalong",
        0xe2ece6,
        [170., 560.],
        4.,
    ),
    arena(
        "Sirkuit Merauke",
        "Papua Selatan",
        "balap-merauke",
        0xf6d9b4,
        [220., 720.],
        4.,
    ),
];
/// How hard the bends of a track are, and what the players read.
pub const HARD: [usize; TRACKS.len()] = [0, 1, 1, 1, 2, 2, 0, 2, 2, 2, 0, 2, 1, 2, 1, 2, 2, 1, 0];
pub const HARDS: [&str; 3] = ["Mudah", "Sedang", "Sulit"];
/// The garden of Panen Buah has no row of its own on any page.
pub const FARM: usize = ARENAS.len() + TRACKS.len();
pub const GARDEN: Arena = arena("Kebun Mangga", "", "panen", 0xd5f1f7, [40., 170.], 1.5);
/// Arenas come first, then the tracks.
pub fn place(k: usize) -> &'static Arena {
    match k {
        FARM => &GARDEN,
        _ => ARENAS
            .get(k)
            .unwrap_or_else(|| &TRACKS[k - ARENAS.len()]),
    }
}
