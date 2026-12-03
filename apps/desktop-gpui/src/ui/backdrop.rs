//! Dekorasi latar panel chat: adegan prosedural (vektor + partikel) yang digambar di belakang isi chat.
//! Tanpa aset gambar — semua bentuk dihitung dari waktu `secs` sehingga tajam di semua resolusi dan ringan.
//! Warna adegan bersifat ilustrasi (bukan token peran UI); intensitas diturunkan dari tema (terang/gelap).
//!
//! Aturan komposisi: area tengah (kolom sapaan + composer, ±22–78% lebar) dibiarkan tenang. Objek utama
//! (gunung, matahari, jendela, pohon) diletakkan di tepi kiri/kanan atau di sepertiga atas agar tidak tertutup.
use gpui::{fill, hsla, linear_color_stop, linear_gradient, point, px, size, Bounds, Hsla, PathBuilder, Pixels, Point, Window};

#[path = "backdrop_festivals.rs"]
mod festivals;
#[path = "backdrop_nature.rs"]
mod nature;
#[path = "backdrop_places.rs"]
mod places;
#[path = "backdrop_space.rs"]
mod space;
#[path = "backdrop_weather.rs"]
mod weather;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    // 12 latar bawaan
    Fuji,
    Aurora,
    Stars,
    Sunset,
    Rain,
    Snow,
    Fireworks,
    Reef,
    Room,
    Beach,
    Sakura,
    City,
    // Hari perayaan & festival (20)
    NewYear,
    Eid,
    Ramadan,
    LunarNewYear,
    Christmas,
    Independence,
    Vesak,
    Nyepi,
    Diwali,
    Halloween,
    Valentine,
    Easter,
    Tanabata,
    MidAutumn,
    Thanksgiving,
    EarthDay,
    Birthday,
    Carnival,
    LanternFest,
    Graduation,
    // Alam & lanskap (25)
    MistyForest,
    Rainforest,
    BambooGrove,
    AutumnWoods,
    CrystalCave,
    GlowwormCave,
    LavaCave,
    DeepOcean,
    OpenSea,
    KelpForest,
    ArcticIce,
    Glacier,
    DesertDunes,
    Oasis,
    Savanna,
    Meadow,
    Lavender,
    Sunflower,
    Waterfall,
    MountainLake,
    Volcano,
    Canyon,
    Mangrove,
    RiceTerrace,
    TropicalIsland,
    // Luar angkasa & kosmos (10)
    DeepSpace,
    Nebula,
    MoonSurface,
    Mars,
    Saturn,
    BlackHole,
    SpaceStation,
    Comet,
    Galaxy,
    MeteorShower,
    // Tempat, arsitektur & ruang sehari-hari (25)
    Village,
    KampungNight,
    Classroom,
    SchoolYard,
    Library,
    Cafe,
    BedroomDay,
    StudyDesk,
    Rooftop,
    CyberCity,
    OldTown,
    TrainStation,
    Harbor,
    Lighthouse,
    Temple,
    Castle,
    Pagoda,
    NightMarket,
    Greenhouse,
    Workshop,
    Laboratory,
    Bakery,
    MusicStudio,
    Campfire,
    Treehouse,
    // Situasi, waktu & cuaca (20)
    Sunrise,
    Morning,
    Sunny,
    Afternoon,
    Twilight,
    MidnightAurora,
    Cloudy,
    Thunderstorm,
    Drizzle,
    Rainbow,
    Foggy,
    Windy,
    Snowstorm,
    SolarEclipse,
    LunarEclipse,
    Heatwave,
    SpringDew,
    FullMoon,
    StarryRain,
    ZenGarden,
}

impl Scene {
    pub const ALL: [Scene; 112] = [
        Scene::Fuji,
        Scene::Aurora,
        Scene::Stars,
        Scene::Sunset,
        Scene::Rain,
        Scene::Snow,
        Scene::Fireworks,
        Scene::Reef,
        Scene::Room,
        Scene::Beach,
        Scene::Sakura,
        Scene::City,
        Scene::NewYear,
        Scene::Eid,
        Scene::Ramadan,
        Scene::LunarNewYear,
        Scene::Christmas,
        Scene::Independence,
        Scene::Vesak,
        Scene::Nyepi,
        Scene::Diwali,
        Scene::Halloween,
        Scene::Valentine,
        Scene::Easter,
        Scene::Tanabata,
        Scene::MidAutumn,
        Scene::Thanksgiving,
        Scene::EarthDay,
        Scene::Birthday,
        Scene::Carnival,
        Scene::LanternFest,
        Scene::Graduation,
        Scene::MistyForest,
        Scene::Rainforest,
        Scene::BambooGrove,
        Scene::AutumnWoods,
        Scene::CrystalCave,
        Scene::GlowwormCave,
        Scene::LavaCave,
        Scene::DeepOcean,
        Scene::OpenSea,
        Scene::KelpForest,
        Scene::ArcticIce,
        Scene::Glacier,
        Scene::DesertDunes,
        Scene::Oasis,
        Scene::Savanna,
        Scene::Meadow,
        Scene::Lavender,
        Scene::Sunflower,
        Scene::Waterfall,
        Scene::MountainLake,
        Scene::Volcano,
        Scene::Canyon,
        Scene::Mangrove,
        Scene::RiceTerrace,
        Scene::TropicalIsland,
        Scene::DeepSpace,
        Scene::Nebula,
        Scene::MoonSurface,
        Scene::Mars,
        Scene::Saturn,
        Scene::BlackHole,
        Scene::SpaceStation,
        Scene::Comet,
        Scene::Galaxy,
        Scene::MeteorShower,
        Scene::Village,
        Scene::KampungNight,
        Scene::Classroom,
        Scene::SchoolYard,
        Scene::Library,
        Scene::Cafe,
        Scene::BedroomDay,
        Scene::StudyDesk,
        Scene::Rooftop,
        Scene::CyberCity,
        Scene::OldTown,
        Scene::TrainStation,
        Scene::Harbor,
        Scene::Lighthouse,
        Scene::Temple,
        Scene::Castle,
        Scene::Pagoda,
        Scene::NightMarket,
        Scene::Greenhouse,
        Scene::Workshop,
        Scene::Laboratory,
        Scene::Bakery,
        Scene::MusicStudio,
        Scene::Campfire,
        Scene::Treehouse,
        Scene::Sunrise,
        Scene::Morning,
        Scene::Sunny,
        Scene::Afternoon,
        Scene::Twilight,
        Scene::MidnightAurora,
        Scene::Cloudy,
        Scene::Thunderstorm,
        Scene::Drizzle,
        Scene::Rainbow,
        Scene::Foggy,
        Scene::Windy,
        Scene::Snowstorm,
        Scene::SolarEclipse,
        Scene::LunarEclipse,
        Scene::Heatwave,
        Scene::SpringDew,
        Scene::FullMoon,
        Scene::StarryRain,
        Scene::ZenGarden,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Scene::Fuji => "fuji",
            Scene::Aurora => "aurora",
            Scene::Stars => "stars",
            Scene::Sunset => "sunset",
            Scene::Rain => "rain",
            Scene::Snow => "snow",
            Scene::Fireworks => "fireworks",
            Scene::Reef => "reef",
            Scene::Room => "room",
            Scene::Beach => "beach",
            Scene::Sakura => "sakura",
            Scene::City => "city",
            Scene::NewYear => "new_year",
            Scene::Eid => "eid",
            Scene::Ramadan => "ramadan",
            Scene::LunarNewYear => "lunar_new_year",
            Scene::Christmas => "christmas",
            Scene::Independence => "independence",
            Scene::Vesak => "vesak",
            Scene::Nyepi => "nyepi",
            Scene::Diwali => "diwali",
            Scene::Halloween => "halloween",
            Scene::Valentine => "valentine",
            Scene::Easter => "easter",
            Scene::Tanabata => "tanabata",
            Scene::MidAutumn => "mid_autumn",
            Scene::Thanksgiving => "thanksgiving",
            Scene::EarthDay => "earth_day",
            Scene::Birthday => "birthday",
            Scene::Carnival => "carnival",
            Scene::LanternFest => "lantern_fest",
            Scene::Graduation => "graduation",
            Scene::MistyForest => "misty_forest",
            Scene::Rainforest => "rainforest",
            Scene::BambooGrove => "bamboo_grove",
            Scene::AutumnWoods => "autumn_woods",
            Scene::CrystalCave => "crystal_cave",
            Scene::GlowwormCave => "glowworm_cave",
            Scene::LavaCave => "lava_cave",
            Scene::DeepOcean => "deep_ocean",
            Scene::OpenSea => "open_sea",
            Scene::KelpForest => "kelp_forest",
            Scene::ArcticIce => "arctic_ice",
            Scene::Glacier => "glacier",
            Scene::DesertDunes => "desert_dunes",
            Scene::Oasis => "oasis",
            Scene::Savanna => "savanna",
            Scene::Meadow => "meadow",
            Scene::Lavender => "lavender",
            Scene::Sunflower => "sunflower",
            Scene::Waterfall => "waterfall",
            Scene::MountainLake => "mountain_lake",
            Scene::Volcano => "volcano",
            Scene::Canyon => "canyon",
            Scene::Mangrove => "mangrove",
            Scene::RiceTerrace => "rice_terrace",
            Scene::TropicalIsland => "tropical_island",
            Scene::DeepSpace => "deep_space",
            Scene::Nebula => "nebula",
            Scene::MoonSurface => "moon_surface",
            Scene::Mars => "mars",
            Scene::Saturn => "saturn",
            Scene::BlackHole => "black_hole",
            Scene::SpaceStation => "space_station",
            Scene::Comet => "comet",
            Scene::Galaxy => "galaxy",
            Scene::MeteorShower => "meteor_shower",
            Scene::Village => "village",
            Scene::KampungNight => "kampung_night",
            Scene::Classroom => "classroom",
            Scene::SchoolYard => "school_yard",
            Scene::Library => "library",
            Scene::Cafe => "cafe",
            Scene::BedroomDay => "bedroom_day",
            Scene::StudyDesk => "study_desk",
            Scene::Rooftop => "rooftop",
            Scene::CyberCity => "cyber_city",
            Scene::OldTown => "old_town",
            Scene::TrainStation => "train_station",
            Scene::Harbor => "harbor",
            Scene::Lighthouse => "lighthouse",
            Scene::Temple => "temple",
            Scene::Castle => "castle",
            Scene::Pagoda => "pagoda",
            Scene::NightMarket => "night_market",
            Scene::Greenhouse => "greenhouse",
            Scene::Workshop => "workshop",
            Scene::Laboratory => "laboratory",
            Scene::Bakery => "bakery",
            Scene::MusicStudio => "music_studio",
            Scene::Campfire => "campfire",
            Scene::Treehouse => "treehouse",
            Scene::Sunrise => "sunrise",
            Scene::Morning => "morning",
            Scene::Sunny => "sunny",
            Scene::Afternoon => "afternoon",
            Scene::Twilight => "twilight",
            Scene::MidnightAurora => "midnight_aurora",
            Scene::Cloudy => "cloudy",
            Scene::Thunderstorm => "thunderstorm",
            Scene::Drizzle => "drizzle",
            Scene::Rainbow => "rainbow",
            Scene::Foggy => "foggy",
            Scene::Windy => "windy",
            Scene::Snowstorm => "snowstorm",
            Scene::SolarEclipse => "solar_eclipse",
            Scene::LunarEclipse => "lunar_eclipse",
            Scene::Heatwave => "heatwave",
            Scene::SpringDew => "spring_dew",
            Scene::FullMoon => "full_moon",
            Scene::StarryRain => "starry_rain",
            Scene::ZenGarden => "zen_garden",
        }
    }

    pub fn from_id(s: &str) -> Option<Scene> {
        Scene::ALL.into_iter().find(|x| x.id() == s)
    }

    /// Adegan diam tidak perlu digambar ulang per frame (biaya 0 saat diam).
    pub fn animated(self) -> bool {
        !matches!(self, Scene::Fuji | Scene::Sunset | Scene::Glacier | Scene::Canyon | Scene::ZenGarden)
    }
}

/// Adegan otomatis dari tanggal & jam lokal. Hujan sengaja tidak otomatis (butuh data cuaca; hanya manual).
pub fn auto_scene(month: u32, day: u32, hour: u32) -> Scene {
    if (month == 12 && day == 31 && hour >= 18) || (month == 1 && day == 1) {
        return Scene::Fireworks;
    }
    if month == 12 && (20..=30).contains(&day) && !(6..17).contains(&hour) {
        return Scene::Snow;
    }
    if month == 4 && (6..17).contains(&hour) {
        return Scene::Sakura;
    }
    match hour {
        5..=6 | 17..=18 => Scene::Sunset,
        7..=10 => Scene::Fuji,
        11..=14 => Scene::Beach,
        15..=16 => Scene::Reef,
        19..=20 => Scene::City,
        21..=22 => Scene::Aurora,
        23 | 0 => Scene::Room,
        _ => Scene::Stars,
    }
}

/// Pilihan pengaturan `chatBackdrop` → adegan efektif (None = mati).
pub fn resolve(setting: &str, month: u32, day: u32, hour: u32) -> Option<Scene> {
    match setting {
        "off" => None,
        "auto" => Some(auto_scene(month, day, hour)),
        s => Scene::from_id(s),
    }
}

/// Undi adegan dari `seed`, selain `prev` (agar suasana benar-benar berganti).
pub fn pick_other(seed: u32, prev: Option<Scene>) -> Scene {
    let pool: Vec<Scene> = Scene::ALL.into_iter().filter(|s| Some(*s) != prev).collect();
    pool[(rnd(seed, 991) * pool.len() as f32) as usize % pool.len()]
}

/// Tutup ulang keempat sudut `b` agar dekorasi tidak menyembul di luar sudut membulat panel: area di luar
/// seperempat lingkaran berjari-jari `r` diisi warna latar `bg`, lalu garis tepi panel (`line`) digambar ulang.
pub fn round_corners(b: Bounds<Pixels>, r: f32, bg: Hsla, line: Hsla, w: &mut Window) {
    if r <= 0. {
        return;
    }
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (x1, y1) = (x0 + f32::from(b.size.width), y0 + f32::from(b.size.height));
    // (sudut, pusat lingkaran, sudut awal busur)
    let corners = [((x0, y0), (x0 + r, y0 + r), std::f32::consts::PI), ((x1, y0), (x1 - r, y0 + r), -std::f32::consts::FRAC_PI_2), ((x1, y1), (x1 - r, y1 - r), 0.), ((x0, y1), (x0 + r, y1 - r), std::f32::consts::FRAC_PI_2)];
    let n = 12;
    for ((cx_, cy_), (ox, oy), a0) in corners {
        let arc: Vec<Point<Pixels>> = (0..=n)
            .map(|i| {
                let a = a0 + std::f32::consts::FRAC_PI_2 * i as f32 / n as f32;
                point(px(ox + a.cos() * r), px(oy + a.sin() * r))
            })
            .collect();
        let mut pts = vec![point(px(cx_), px(cy_))];
        pts.extend(arc.iter().copied());
        poly(w, &pts, bg);
        let mut pb = PathBuilder::stroke(px(1.));
        pb.move_to(arc[0]);
        for q in &arc[1..] {
            pb.line_to(*q);
        }
        if let Ok(p) = pb.build() {
            w.paint_path(p, line);
        }
    }
}

/// Bilangan semu-acak deterministik 0..1 dari indeks (tanpa state, stabil antar frame).
pub(crate) fn rnd(i: u32, salt: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0xFF_FFFF) as f32 / 0xFF_FFFF as f32
}

pub(crate) fn dot(w: &mut Window, c: Point<Pixels>, r: f32, color: impl Into<gpui::Background>) {
    let b = Bounds::new(point(c.x - px(r), c.y - px(r)), size(px(r * 2.), px(r * 2.)));
    w.paint_quad(fill(b, color).corner_radii(px(r)));
}

/// Elips terisi (28 segmen → cukup halus untuk ukuran dekorasi).
pub(crate) fn ellipse(w: &mut Window, c: Point<Pixels>, rx: f32, ry: f32, color: impl Into<gpui::Background>) {
    let mut pb = PathBuilder::fill();
    let n = 28;
    for s in 0..=n {
        let a = s as f32 / n as f32 * std::f32::consts::TAU;
        let q = point(c.x + px(a.cos() * rx), c.y + px(a.sin() * ry));
        if s == 0 {
            pb.move_to(q)
        } else {
            pb.line_to(q)
        }
    }
    pb.close();
    if let Ok(p) = pb.build() {
        w.paint_path(p, color);
    }
}

pub(crate) fn poly(w: &mut Window, pts: &[Point<Pixels>], color: impl Into<gpui::Background>) {
    let Some(first) = pts.first() else { return };
    let mut pb = PathBuilder::fill();
    pb.move_to(*first);
    for q in &pts[1..] {
        pb.line_to(*q);
    }
    pb.close();
    if let Ok(p) = pb.build() {
        w.paint_path(p, color);
    }
}

pub(super) fn clear(c: Hsla) -> Hsla {
    Hsla { a: 0., ..c }
}

/// Gradien vertikal halus agar tidak tampak tepi keras.
pub(super) fn vgrad(top: Hsla, bottom: Hsla) -> gpui::Background {
    linear_gradient(180., linear_color_stop(top, 0.), linear_color_stop(bottom, 1.))
}

/// Konteks gambar bersama untuk semua adegan prosedural (menjaga konsistensi gradasi halus & komposisi).
pub(super) struct Ctx {
    pub b: Bounds<Pixels>,
    pub x0: f32,
    pub y0: f32,
    pub bw: f32,
    pub bh: f32,
    pub m: f32,
    pub k: f32,
    pub dark: bool,
    pub secs: f32,
    pub star_col: Hsla,
}

impl Ctx {
    pub fn p(&self, fx: f32, fy: f32) -> Point<Pixels> {
        point(px(self.x0 + fx * self.bw), px(self.y0 + fy * self.bh))
    }

    pub fn sky(&self, w: &mut Window, top: Hsla, frac: f32) {
        let h1 = self.bh * frac * 0.5;
        let mid = Hsla { a: top.a * 0.45, ..top };
        w.paint_quad(fill(Bounds::new(self.b.origin, size(self.b.size.width, px(h1))), vgrad(top, mid)));
        w.paint_quad(fill(Bounds::new(point(self.b.origin.x, px(self.y0 + h1)), size(self.b.size.width, px(h1))), vgrad(mid, clear(top))));
    }

    pub fn ground(&self, w: &mut Window, bottom: Hsla, frac: f32) {
        let h1 = self.bh * frac * 0.5;
        let mid = Hsla { a: bottom.a * 0.45, ..bottom };
        w.paint_quad(fill(Bounds::new(point(self.b.origin.x, px(self.y0 + self.bh - 2. * h1)), size(self.b.size.width, px(h1))), vgrad(clear(bottom), mid)));
        w.paint_quad(fill(Bounds::new(point(self.b.origin.x, px(self.y0 + self.bh - h1)), size(self.b.size.width, px(h1))), vgrad(mid, bottom)));
    }

    pub fn glow(&self, w: &mut Window, c: Point<Pixels>, r: f32, col: Hsla) {
        let n = 28;
        for s in 0..n {
            let f = 1. - s as f32 / n as f32;
            dot(w, c, r * f * f.sqrt(), Hsla { a: col.a * 0.045, ..col });
        }
    }

    pub fn stars(&self, w: &mut Window, n: u32, maxy: f32, a: f32, salt: u32) {
        for i in 0..n {
            let (fx, fy) = (rnd(i, salt + 1), rnd(i, salt + 2).powf(1.5) * maxy);
            let tw = 0.55 + 0.45 * (self.secs * (0.6 + rnd(i, salt + 3) * 1.6) + rnd(i, salt + 4) * 6.28).sin();
            dot(w, self.p(fx, fy), 0.6 + rnd(i, salt + 5) * 1.0, Hsla { a: a * tw * self.k, ..self.star_col });
        }
    }

    pub fn cloud(&self, w: &mut Window, fx: f32, fy: f32, rx: f32, ry: f32, col: Hsla) {
        let c = self.p(fx, fy);
        for l in 0..5 {
            let f = 1. - l as f32 * 0.18;
            ellipse(w, c, rx * f, ry * f, Hsla { a: col.a * 0.25, ..col });
        }
    }

    pub fn sun_orb(&self, w: &mut Window, fx: f32, fy: f32, r: f32, col: Hsla) {
        let pt = self.p(fx, fy);
        self.glow(w, pt, r * 2.8, Hsla { a: col.a * 0.55, ..col });
        dot(w, pt, r, col);
    }

    /// Bulan sabit sejati (poligon dua busur) agar tetap bersih di latar transparan/gradien.
    pub fn crescent(&self, w: &mut Window, fx: f32, fy: f32, r: f32, col: Hsla) {
        let c = self.p(fx, fy);
        self.glow(w, c, r * 2.6, Hsla { a: col.a * 0.35, ..col });
        let n = 18;
        let mut pts = Vec::with_capacity(n * 2 + 2);
        for i in 0..=n {
            let a = -0.75 * std::f32::consts::PI + (1.5 * std::f32::consts::PI) * i as f32 / n as f32;
            pts.push(point(c.x + px(a.cos() * r), c.y + px(a.sin() * r)));
        }
        for i in (0..=n).rev() {
            let a = -0.62 * std::f32::consts::PI + (1.24 * std::f32::consts::PI) * i as f32 / n as f32;
            pts.push(point(c.x + px(r * 0.42 + a.cos() * r * 0.78), c.y + px(-r * 0.12 + a.sin() * r * 0.78)));
        }
        poly(w, &pts, col);
    }

    pub fn star_sparkle(&self, w: &mut Window, c: Point<Pixels>, r: f32, col: Hsla) {
        let ir = r * 0.24;
        poly(w, &[
            point(c.x, c.y - px(r)),
            point(c.x + px(ir), c.y - px(ir)),
            point(c.x + px(r), c.y),
            point(c.x + px(ir), c.y + px(ir)),
            point(c.x, c.y + px(r)),
            point(c.x - px(ir), c.y + px(ir)),
            point(c.x - px(r), c.y),
            point(c.x - px(ir), c.y - px(ir)),
        ], col);
    }

    pub fn pine(&self, w: &mut Window, fx: f32, hgt: f32, col: Hsla) {
        for t in 0..3 {
            let tf = t as f32;
            let ty = 1. - hgt + tf * hgt * 0.28;
            let wd = 0.025 + tf * 0.012;
            poly(w, &[self.p(fx, ty), self.p(fx - wd, ty + hgt * 0.42), self.p(fx + wd, ty + hgt * 0.42)], col);
        }
    }

    pub fn tree(&self, w: &mut Window, fx: f32, hgt: f32, trunk: Hsla, canopy: Hsla, salt: u32) {
        let mut pb = PathBuilder::stroke(px(6.));
        pb.move_to(self.p(fx, 1.0));
        pb.line_to(self.p(fx, 1.0 - hgt * 0.72));
        if let Ok(path) = pb.build() {
            w.paint_path(path, trunk);
        }
        let cy = 1.0 - hgt * 0.8;
        for i in 0..4u32 {
            let ox = (rnd(i, salt + 1) - 0.5) * 0.055;
            let oy = (rnd(i, salt + 2) - 0.5) * 0.05;
            self.cloud(w, fx + ox, cy + oy, self.bw * 0.055, self.bh * 0.045, canopy);
        }
    }

    pub fn palm(&self, w: &mut Window, fx: f32, lean: f32, hgt: f32, trunk: Hsla, frond: Hsla) {
        let base = self.p(fx, 0.98);
        let top = self.p(fx + lean, 1.0 - hgt);
        let mut pb = PathBuilder::stroke(px(7.));
        pb.move_to(base);
        pb.curve_to(top, self.p(fx + lean * 0.2, 1.0 - hgt * 0.55));
        if let Ok(path) = pb.build() {
            w.paint_path(path, trunk);
        }
        for j in 0..6 {
            let a = -2.8 + j as f32 * 0.62 + 0.05 * (self.secs * 0.9 + j as f32).sin();
            let len = self.m * 0.11;
            let tip = point(top.x + px(a.cos() * len), top.y + px(a.sin() * len * 0.55 + len * 0.22));
            let ctrl = point(top.x + px(a.cos() * len * 0.5), top.y + px(a.sin() * len * 0.5 - 10.));
            let mut pb = PathBuilder::stroke(px(4.5));
            pb.move_to(top);
            pb.curve_to(tip, ctrl);
            if let Ok(path) = pb.build() {
                w.paint_path(path, frond);
            }
        }
    }

    pub fn hill(&self, w: &mut Window, cx: f32, rx: f32, ry: f32, col: Hsla) {
        ellipse(w, self.p(cx, 1.02), self.bw * rx, self.bh * ry, vgrad(col, Hsla { a: col.a * 0.2, ..col }));
    }

    pub fn peak(&self, w: &mut Window, cx: f32, half: f32, top: f32, rock: Hsla, snow: Option<Hsla>) {
        poly(w, &[self.p(cx - half, 1.0), self.p(cx, top), self.p(cx + half, 1.0)], vgrad(rock, Hsla { a: rock.a * 0.15, ..rock }));
        if let Some(sn) = snow {
            let cap = top + (1.0 - top) * 0.24;
            let hw = half * 0.24;
            poly(w, &[self.p(cx, top), self.p(cx - hw, cap), self.p(cx - hw * 0.35, cap + 0.02), self.p(cx, cap - 0.005), self.p(cx + hw * 0.35, cap + 0.02), self.p(cx + hw, cap)], sn);
        }
    }

    pub fn wave(&self, w: &mut Window, base: f32, amp: f32, freq: f32, speed: f32, phase: f32, col: Hsla) {
        let mut pts = vec![self.p(0., 1.)];
        for s in 0..=44 {
            let fx = s as f32 / 44.;
            pts.push(self.p(fx, base + amp * (fx * freq + self.secs * speed + phase).sin()));
        }
        pts.push(self.p(1., 1.));
        poly(w, &pts, vgrad(col, Hsla { a: col.a * 0.3, ..col }));
    }

    pub fn lantern(&self, w: &mut Window, fx: f32, fy: f32, sz: f32, body: Hsla, glow_col: Hsla, phase: f32) {
        let sw = 0.008 * (self.secs * 0.9 + phase).sin();
        let top = self.p(fx, 0.);
        let c = self.p(fx + sw, fy);
        let mut pb = PathBuilder::stroke(px(1.2));
        pb.move_to(top);
        pb.line_to(point(c.x, c.y - px(sz)));
        if let Ok(path) = pb.build() {
            w.paint_path(path, Hsla { a: body.a * 0.7, ..body });
        }
        self.glow(w, c, sz * 2.6, glow_col);
        ellipse(w, c, sz * 0.72, sz, body);
        // rumbai bawah
        let mut pb = PathBuilder::stroke(px(2.));
        pb.move_to(point(c.x, c.y + px(sz)));
        pb.line_to(point(c.x + px(sw * 120.), c.y + px(sz * 1.65)));
        if let Ok(path) = pb.build() {
            w.paint_path(path, glow_col);
        }
    }

    pub fn ketupat(&self, w: &mut Window, fx: f32, fy: f32, sz: f32, c1: Hsla, c2: Hsla, phase: f32) {
        let sw = 0.007 * (self.secs * 1.0 + phase).sin();
        let pt = self.p(fx + sw, fy);
        let mut pb = PathBuilder::stroke(px(1.2));
        pb.move_to(self.p(fx, 0.));
        pb.line_to(point(pt.x, pt.y - px(sz)));
        if let Ok(path) = pb.build() {
            w.paint_path(path, c1);
        }
        poly(w, &[point(pt.x, pt.y - px(sz)), point(pt.x + px(sz * 0.85), pt.y), point(pt.x, pt.y + px(sz)), point(pt.x - px(sz * 0.85), pt.y)], c1);
        // anyaman silang
        let mut pb = PathBuilder::stroke(px(1.4));
        pb.move_to(point(pt.x - px(sz * 0.42), pt.y - px(sz * 0.48)));
        pb.line_to(point(pt.x + px(sz * 0.42), pt.y + px(sz * 0.48)));
        pb.move_to(point(pt.x + px(sz * 0.42), pt.y - px(sz * 0.48)));
        pb.line_to(point(pt.x - px(sz * 0.42), pt.y + px(sz * 0.48)));
        // dua pita di bawah
        pb.move_to(point(pt.x, pt.y + px(sz)));
        pb.line_to(point(pt.x - px(sz * 0.25), pt.y + px(sz * 1.55)));
        pb.move_to(point(pt.x, pt.y + px(sz)));
        pb.line_to(point(pt.x + px(sz * 0.25), pt.y + px(sz * 1.55)));
        if let Ok(path) = pb.build() {
            w.paint_path(path, c2);
        }
    }

    pub fn dome_sil(&self, w: &mut Window, cx: f32, base_y: f32, wf: f32, hf: f32, col: Hsla) {
        let r_x = self.bw * wf * 0.5;
        let r_y = self.bh * hf * 0.65;
        ellipse(w, self.p(cx, base_y - hf * 0.35), r_x, r_y, vgrad(col, clear(col)));
        w.paint_quad(fill(Bounds::new(self.p(cx - wf * 0.52, base_y - hf * 0.35), size(px(self.bw * wf * 1.04), px(self.bh * hf * 0.4))), vgrad(col, clear(col))));
        poly(w, &[self.p(cx - 0.008, base_y - hf * 0.96), self.p(cx, base_y - hf * 1.15), self.p(cx + 0.008, base_y - hf * 0.96)], col);
    }

    pub fn pagoda_roof(&self, w: &mut Window, cx: f32, fy: f32, wf: f32, hf: f32, col: Hsla) {
        poly(w, &[
            self.p(cx - wf * 0.58, fy - hf * 0.15),
            self.p(cx - wf * 0.35, fy - hf),
            self.p(cx + wf * 0.35, fy - hf),
            self.p(cx + wf * 0.58, fy - hf * 0.15),
            self.p(cx + wf * 0.42, fy),
            self.p(cx - wf * 0.42, fy),
        ], col);
    }

    pub fn string_lights(&self, w: &mut Window, y0: f32, dip: f32, count: u32, col_base: Hsla, multi: bool) {
        let wire = hsla(0., 0., if self.dark { 0.6 } else { 0.35 }, 0.32 * self.k);
        let mut pb = PathBuilder::stroke(px(1.2));
        pb.move_to(self.p(0., y0));
        pb.curve_to(self.p(1., y0), self.p(0.5, y0 + dip * 2.));
        if let Ok(path) = pb.build() {
            w.paint_path(path, wire);
        }
        for i in 1..count {
            let t = i as f32 / count as f32;
            let fy = y0 + dip * 4. * t * (1. - t);
            let tw = 0.65 + 0.35 * (self.secs * 1.3 + i as f32 * 0.9).sin();
            let col = if multi { hsla((i as f32 * 0.17) % 1.0, 0.85, 0.66, 0.65 * tw * self.k) } else { Hsla { a: 0.65 * tw * self.k, ..col_base } };
            let pt = self.p(t, fy + 0.008);
            self.glow(w, pt, 12., Hsla { a: col.a * 0.45, ..col });
            dot(w, pt, 2.8, col);
        }
    }

    pub fn falling(&self, w: &mut Window, n: u32, spd_min: f32, spd_rng: f32, r_min: f32, r_rng: f32, drift: f32, col: Hsla, salt: u32) {
        for i in 0..n {
            let spd = spd_min + rnd(i, salt + 1) * spd_rng;
            let fy = (rnd(i, salt + 2) + self.secs * spd) % 1.06 - 0.03;
            let fx = (rnd(i, salt + 3) + drift * (self.secs * (0.6 + rnd(i, salt + 4)) + i as f32).sin()).rem_euclid(1.0);
            dot(w, self.p(fx, fy), r_min + rnd(i, salt + 5) * r_rng, col);
        }
    }

    pub fn rising(&self, w: &mut Window, n: u32, spd_min: f32, spd_rng: f32, r_min: f32, r_rng: f32, col: Hsla, salt: u32) {
        for i in 0..n {
            let raw = rnd(i, salt + 3);
            // fokus di tepi kiri/kanan agar area teks tengah tenang
            let side = if raw < 0.5 { raw * 0.46 } else { 0.77 + (raw - 0.5) * 0.46 };
            let spd = spd_min + rnd(i, salt + 1) * spd_rng;
            let fy = 1.04 - (rnd(i, salt + 2) + self.secs * spd) % 1.08;
            let fx = side + 0.01 * (self.secs * 0.9 + i as f32).sin();
            let fade = (fy * 1.4).clamp(0., 1.);
            dot(w, self.p(fx, fy), r_min + rnd(i, salt + 4) * r_rng, Hsla { a: col.a * fade, ..col });
        }
    }

    pub fn fireflies(&self, w: &mut Window, n: u32, min_y: f32, max_y: f32, col: Hsla, salt: u32) {
        for i in 0..n {
            let side = if i % 2 == 0 { 0.03 + rnd(i, salt + 1) * 0.19 } else { 0.78 + rnd(i, salt + 1) * 0.19 };
            let fx = side + 0.016 * (self.secs * (0.4 + rnd(i, salt + 2) * 0.4) + i as f32).sin();
            let fy = min_y + rnd(i, salt + 3) * (max_y - min_y) + 0.015 * (self.secs * 0.5 + i as f32 * 1.3).cos();
            let tw = 0.25 + 0.75 * ((self.secs * (0.8 + rnd(i, salt + 4)) + i as f32 * 2.).sin() * 0.5 + 0.5);
            let pt = self.p(fx, fy);
            self.glow(w, pt, 10., Hsla { a: col.a * 0.45 * tw, ..col });
            dot(w, pt, 1.8, Hsla { a: col.a * tw, ..col });
        }
    }

    pub fn petals(&self, w: &mut Window, n: u32, col: Hsla, salt: u32) {
        for i in 0..n {
            let spd = 0.03 + rnd(i, salt + 1) * 0.04;
            let fy = (rnd(i, salt + 2) + self.secs * spd) % 1.1 - 0.05;
            let fx = (rnd(i, salt + 3) + self.secs * 0.012 + 0.025 * (self.secs * 0.7 + i as f32).sin()).rem_euclid(1.0);
            let spin = (self.secs * (1. + rnd(i, salt + 4)) + i as f32).sin();
            ellipse(w, self.p(fx, fy), 3.6 * spin.abs().max(0.3), 2.1, col);
        }
    }

    pub fn confetti(&self, w: &mut Window, n: u32, salt: u32) {
        for i in 0..n {
            let raw = rnd(i, salt + 3);
            let fx = if raw < 0.42 { raw * 0.52 } else if raw > 0.58 { 0.78 + (raw - 0.58) * 0.52 } else { raw };
            let spd = 0.035 + rnd(i, salt + 1) * 0.045;
            let fy = (rnd(i, salt + 2) + self.secs * spd) % 1.08 - 0.04;
            if fx > 0.22 && fx < 0.78 && fy > 0.24 {
                continue;
            }
            let col = hsla(rnd(i, salt + 4), 0.82, if self.dark { 0.65 } else { 0.55 }, 0.5 * self.k);
            let spin = (self.secs * 1.8 + i as f32).sin().abs().max(0.3);
            ellipse(w, self.p(fx, fy), 3.4 * spin, 2.2, col);
        }
    }

    pub fn bird(&self, w: &mut Window, fx: f32, fy: f32, s: f32, flap: f32, col: Hsla) {
        let c = self.p(fx, fy);
        let mut pb = PathBuilder::stroke(px(1.4));
        pb.move_to(point(c.x - px(s), c.y - px(s * flap)));
        pb.curve_to(c, point(c.x - px(s * 0.4), c.y - px(s * 0.6)));
        pb.curve_to(point(c.x + px(s), c.y - px(s * flap)), point(c.x + px(s * 0.4), c.y - px(s * 0.6)));
        if let Ok(path) = pb.build() {
            w.paint_path(path, col);
        }
    }

    pub fn butterfly_small(&self, w: &mut Window, fx: f32, fy: f32, s: f32, phase: f32, col: Hsla) {
        let c = self.p(fx, fy);
        let fl = 0.45 + 0.55 * (self.secs * 4.5 + phase).sin().abs();
        ellipse(w, point(c.x - px(s * 0.6 * fl), c.y - px(s * 0.2)), s * 0.7 * fl, s * 0.55, col);
        ellipse(w, point(c.x + px(s * 0.6 * fl), c.y - px(s * 0.2)), s * 0.7 * fl, s * 0.55, col);
    }

    pub fn rain(&self, w: &mut Window, div: f32, len_frac: f32, slant: f32, spd_base: f32, col: Hsla, salt: u32) {
        let n = ((self.bw * self.bh) / div).clamp(32., 200.) as u32;
        let len = self.bh * len_frac;
        let mut pb = PathBuilder::stroke(px(1.));
        for i in 0..n {
            let speed = spd_base + rnd(i, salt + 1) * 0.45;
            let fy = (rnd(i, salt + 2) + self.secs * speed) % 1.15 - 0.1;
            let fx = (rnd(i, salt + 3) * 1.2 - 0.1 + fy * slant * self.bh / self.bw).rem_euclid(1.1);
            let a = self.p(fx, fy);
            pb.move_to(a);
            pb.line_to(point(a.x + px(len * slant), a.y + px(len)));
        }
        if let Ok(path) = pb.build() {
            w.paint_path(path, col);
        }
    }

    pub fn rays(&self, w: &mut Window, x_start: f32, count: u32, step: f32, col: Hsla) {
        for i in 0..count {
            let fx = x_start + i as f32 * step + 0.02 * (self.secs * 0.2 + i as f32).sin();
            poly(w, &[self.p(fx, 0.), self.p(fx + 0.05, 0.), self.p(fx + 0.18, 0.7), self.p(fx + 0.08, 0.7)], vgrad(col, clear(col)));
        }
    }

    pub fn buildings(&self, w: &mut Window, col_base: Hsla, lit_col: Hsla, seed_off: u32, neon: bool) {
        let mut x: f32 = -0.01;
        let mut i = seed_off;
        while x < 1.0 {
            let wd = 0.036 + rnd(i, 921) * 0.048;
            let edge = ((x - 0.5).abs() * 2.).powf(1.5);
            let ht = (0.07 + rnd(i, 922) * 0.11) * (0.5 + edge * 0.95);
            w.paint_quad(fill(Bounds::new(self.p(x, 1. - ht), size(px(self.bw * wd), px(self.bh * ht))), vgrad(col_base, Hsla { a: col_base.a * 1.35, ..col_base })).corner_radii(px(1.5)));
            if neon && edge > 0.35 {
                let nc = hsla(if i % 2 == 0 { 0.52 } else { 0.88 }, 0.9, 0.65, 0.5 * self.k);
                w.paint_quad(fill(Bounds::new(self.p(x, 1. - ht), size(px(self.bw * wd), px(2.))), nc));
            }
            let rows = (ht * self.bh / 15.) as u32;
            let cols = (wd * self.bw / 13.) as u32;
            for r in 0..rows.min(16) {
                for c_i in 0..cols.min(5) {
                    let s = i * 971 + r * 29 + c_i;
                    if rnd(s, 923) < 0.32 {
                        let on = 0.7 + 0.3 * (self.secs * 0.35 + rnd(s, 924) * 6.).sin();
                        let q = self.p(x + (c_i as f32 * 13. + 4.) / self.bw, 1. - ht + (r as f32 * 15. + 5.) / self.bh);
                        w.paint_quad(fill(Bounds::new(q, size(px(4.), px(5.))), Hsla { a: 0.42 * on * self.k, ..lit_col }));
                    }
                }
            }
            x += wd + 0.004;
            i += 1;
        }
    }

    pub fn window_box(&self, w: &mut Window, wx: f32, wy: f32, ww: f32, wh: f32, top_col: Hsla, bot_col: Hsla, frame: Hsla, curtain: Hsla) {
        let wb = Bounds::new(self.p(wx, wy), size(px(self.bw * ww), px(self.bh * wh)));
        w.paint_quad(fill(wb, vgrad(top_col, bot_col)).corner_radii(px(6.)));
        w.paint_quad(fill(wb, gpui::transparent_black()).corner_radii(px(6.)).border_widths(px(3.)).border_color(frame));
        w.paint_quad(fill(Bounds::new(self.p(wx + ww * 0.5, wy), size(px(2.), px(self.bh * wh))), frame));
        w.paint_quad(fill(Bounds::new(self.p(wx, wy + wh * 0.5), size(px(self.bw * ww), px(2.))), frame));
        let sw = 0.004 * (self.secs * 0.6).sin();
        poly(w, &[self.p(wx - 0.015, wy - 0.015), self.p(wx + 0.025, wy - 0.015), self.p(wx + 0.005 + sw, wy + wh + 0.03), self.p(wx - 0.02, wy + wh + 0.03)], curtain);
        poly(w, &[self.p(wx + ww - 0.025, wy - 0.015), self.p(wx + ww + 0.015, wy - 0.015), self.p(wx + ww + 0.02, wy + wh + 0.03), self.p(wx + ww - 0.005 + sw, wy + wh + 0.03)], curtain);
    }

    pub fn balloon(&self, w: &mut Window, fx: f32, fy: f32, rx: f32, ry: f32, col: Hsla, str_col: Hsla) {
        let pt = self.p(fx, fy);
        ellipse(w, pt, rx, ry, col);
        let mut pb = PathBuilder::stroke(px(1.2));
        pb.move_to(point(pt.x, pt.y + px(ry)));
        pb.curve_to(point(pt.x + px(5. * (self.secs + fx * 10.).sin()), pt.y + px(ry * 2.4)), point(pt.x - px(4.), pt.y + px(ry * 1.7)));
        if let Ok(path) = pb.build() {
            w.paint_path(path, str_col);
        }
    }

    pub fn flag_wave(&self, w: &mut Window, fx: f32, fy: f32, wf: f32, hf: f32, top_col: Hsla, bot_col: Hsla, pole: Hsla) {
        w.paint_quad(fill(Bounds::new(self.p(fx, fy - 0.01), size(px(3.), px(self.bh * (1.0 - fy + 0.01)))), pole));
        let steps = 10;
        let mut top_pts = Vec::with_capacity(steps * 2 + 2);
        let mut mid_pts = Vec::with_capacity(steps + 1);
        let mut bot_pts = Vec::with_capacity(steps * 2 + 2);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let dy = 0.008 * t * (self.secs * 2.6 + t * 5. + fx * 6.).sin();
            top_pts.push(self.p(fx + t * wf, fy + dy));
            mid_pts.push(self.p(fx + t * wf, fy + hf * 0.5 + dy));
            bot_pts.push(self.p(fx + t * wf, fy + hf + dy));
        }
        let mut p1 = top_pts;
        p1.extend(mid_pts.iter().rev().copied());
        poly(w, &p1, top_col);
        let mut p2 = mid_pts;
        p2.extend(bot_pts.iter().rev().copied());
        poly(w, &p2, bot_col);
    }
}

/// Gambar adegan di `b`. `dark` = tema gelap; `secs` = waktu animasi (detik).
pub fn paint(scene: Scene, b: Bounds<Pixels>, dark: bool, secs: f32, w: &mut Window) {
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (bw, bh) = (f32::from(b.size.width), f32::from(b.size.height));
    if bw < 1. || bh < 1. {
        return;
    }
    // Kekuatan dasar: lebih lembut di tema terang agar teks gelap tetap kontras.
    let k = if dark { 1.0 } else { 0.75 };
    let m = bw.min(bh);
    let star_col = if dark { hsla(0.6, 0.3, 0.92, 1.) } else { hsla(0.64, 0.45, 0.42, 1.) };
    let ctx = Ctx { b, x0, y0, bw, bh, m, k, dark, secs, star_col };
    let p = |fx: f32, fy: f32| ctx.p(fx, fy);
    let sky = |w: &mut Window, top: Hsla, frac: f32| ctx.sky(w, top, frac);
    let ground = |w: &mut Window, bottom: Hsla, frac: f32| ctx.ground(w, bottom, frac);
    let glow = |w: &mut Window, c: Point<Pixels>, r: f32, col: Hsla| ctx.glow(w, c, r, col);
    let stars = |w: &mut Window, n: u32, maxy: f32, a: f32| ctx.stars(w, n, maxy, a, 0);

    match scene {
        Scene::Stars => {
            sky(w, hsla(0.64, 0.5, if dark { 0.25 } else { 0.55 }, 0.22 * k), 0.7);
            stars(w, ((bw * bh) / 9000.).clamp(30., 160.) as u32, 0.75, 0.6);
            let mc = p(0.86, 0.14);
            let mr = m * 0.045;
            glow(w, mc, mr * 3., hsla(0.13, 0.4, 0.85, 0.25 * k));
            dot(w, mc, mr, hsla(0.13, 0.35, if dark { 0.88 } else { 0.7 }, 0.75 * k));
            let cyc = 7.0;
            let ph = (secs % cyc) / cyc;
            if ph < 0.12 {
                let s = ph / 0.12;
                let seed = (secs / cyc) as u32;
                let (sx, sy) = (0.1 + rnd(seed, 9) * 0.7, 0.05 + rnd(seed, 10) * 0.2);
                let head = p(sx + s * 0.18, sy + s * 0.1);
                let tail = p(sx + s * 0.18 - 0.06, sy + s * 0.1 - 0.033);
                let mut pb = PathBuilder::stroke(px(1.2));
                pb.move_to(tail);
                pb.line_to(head);
                if let Ok(path) = pb.build() {
                    w.paint_path(path, Hsla { a: 0.6 * (1. - s) * k, ..star_col });
                }
            }
        }
        Scene::Aurora => {
            sky(w, hsla(0.6, 0.55, if dark { 0.18 } else { 0.6 }, 0.22 * k), 0.8);
            stars(w, 50, 0.55, 0.4);
            let bands = [(0.42, 0.03), (0.47, 0.1), (0.78, 0.06)];
            for (j, (hue, base)) in bands.into_iter().enumerate() {
                let jf = j as f32;
                let mut pb = PathBuilder::fill();
                let steps = 64;
                let top = |s: f32| base + 0.05 * ((s * 6.0 + secs * 0.35 + jf * 1.7).sin()) + 0.025 * ((s * 13.0 - secs * 0.5 + jf).sin());
                pb.move_to(p(0., top(0.)));
                for s in 1..=steps {
                    let fx = s as f32 / steps as f32;
                    pb.line_to(p(fx, top(fx)));
                }
                for s in (0..=steps).rev() {
                    let fx = s as f32 / steps as f32;
                    pb.line_to(p(fx, top(fx) + 0.2 + 0.05 * ((fx * 4.0 + secs * 0.25 + jf).sin())));
                }
                pb.close();
                if let Ok(path) = pb.build() {
                    let c = hsla(hue, 0.75, if dark { 0.5 } else { 0.6 }, if dark { 0.2 } else { 0.16 });
                    w.paint_path(path, linear_gradient(180., linear_color_stop(c, 0.), linear_color_stop(clear(c), 1.)));
                }
            }
            ground(w, hsla(0.55, 0.3, if dark { 0.12 } else { 0.5 }, 0.25 * k), 0.12);
        }
        Scene::Fuji => {
            sky(w, hsla(0.56, 0.6, if dark { 0.3 } else { 0.7 }, 0.2 * k), 0.6);
            let orb = if dark { hsla(0.12, 0.3, 0.85, 0.5 * k) } else { hsla(0.03, 0.85, 0.62, 0.45 * k) };
            glow(w, p(0.14, 0.2), m * 0.12, orb);
            dot(w, p(0.14, 0.2), m * 0.04, orb);
            let (cx, half, top, pk) = (0.9, 0.2, 0.6, 0.02);
            let xl = |fy: f32| cx - pk - (half - pk) * ((fy - top) / (1. - top)).powf(0.7);
            let xr = |fy: f32| cx + pk + (half - pk) * ((fy - top) / (1. - top)).powf(0.7);
            let slope = |w: &mut Window, color: gpui::Background, fy0: f32, fy1: f32| {
                let mut pts = vec![];
                for s in 0..=32 {
                    let fy = fy0 + (fy1 - fy0) * s as f32 / 32.;
                    pts.push(p(xl(fy), fy));
                }
                for s in (0..=32).rev() {
                    let fy = fy0 + (fy1 - fy0) * s as f32 / 32.;
                    pts.push(p(xr(fy), fy));
                }
                poly(w, &pts, color);
            };
            let rock = if dark { hsla(0.62, 0.25, 0.45, 0.26 * k) } else { hsla(0.62, 0.3, 0.5, 0.2 * k) };
            slope(w, vgrad(rock, Hsla { a: rock.a * 0.15, ..rock }), top, 1.);
            let snow = if dark { hsla(0.6, 0.2, 0.95, 0.3 * k) } else { hsla(0.6, 0.25, 0.99, 0.95) };
            let yb = top + 0.07;
            slope(w, snow.into(), top, yb);
            let teeth = 5;
            let mut pts = vec![p(xl(yb), yb)];
            for s in 1..teeth * 2 {
                let fx = xl(yb) + (xr(yb) - xl(yb)) * s as f32 / (teeth * 2) as f32;
                pts.push(p(fx, if s % 2 == 1 { yb + 0.03 + 0.015 * rnd(s, 31) } else { yb }));
            }
            pts.push(p(xr(yb), yb));
            poly(w, &pts, snow);
            let hill = hsla(0.4, 0.25, if dark { 0.3 } else { 0.5 }, 0.22 * k);
            ellipse(w, p(0.05, 1.02), bw * 0.25, bh * 0.12, hill);
            ground(w, hsla(0.4, 0.25, if dark { 0.25 } else { 0.55 }, 0.16 * k), 0.1);
        }
        Scene::Sunset => {
            sky(w, hsla(0.75, 0.45, if dark { 0.3 } else { 0.7 }, 0.18 * k), 0.5);
            ground(w, hsla(0.05, 0.85, 0.6, 0.3 * k), 0.6);
            let sun = hsla(0.08, 0.9, 0.62, 0.5 * k);
            let sc = p(0.13, 0.82);
            glow(w, sc, m * 0.2, sun);
            dot(w, sc, m * 0.07, sun);
            let sea = hsla(0.6, 0.4, if dark { 0.2 } else { 0.5 }, 0.26 * k);
            w.paint_quad(fill(Bounds::new(p(0., 0.86), size(b.size.width, px(bh * 0.14))), vgrad(Hsla { a: sea.a * 0.6, ..sea }, sea)));
            for i in 0..6 {
                let fy = 0.88 + i as f32 * 0.018;
                let half = 0.07 - i as f32 * 0.01;
                w.paint_quad(fill(Bounds::new(p(0.13 - half, fy), size(px(bw * half * 2.), px(1.5))), Hsla { a: 0.3 * k, ..sun }).corner_radii(px(1.)));
            }
            for i in 0..3u32 {
                let c = p(0.8 + i as f32 * 0.035, 0.28 + rnd(i, 71) * 0.05);
                let s = 6. + rnd(i, 72) * 3.;
                let mut pb = PathBuilder::stroke(px(1.3));
                pb.move_to(point(c.x - px(s), c.y - px(s * 0.3)));
                pb.curve_to(c, point(c.x - px(s * 0.4), c.y - px(s * 0.6)));
                pb.curve_to(point(c.x + px(s), c.y - px(s * 0.3)), point(c.x + px(s * 0.4), c.y - px(s * 0.6)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, Hsla { a: 0.45 * k, ..star_col });
                }
            }
        }
        Scene::Rain => {
            sky(w, hsla(0.6, 0.15, if dark { 0.35 } else { 0.5 }, 0.22 * k), 0.6);
            let cloud = hsla(0.6, 0.1, if dark { 0.45 } else { 0.6 }, 0.18 * k);
            for i in 0..18u32 {
                let fx = rnd(i, 82) * 1.1 - 0.05;
                for l in 0..5 {
                    let f = 1. - l as f32 * 0.18;
                    ellipse(w, p(fx, rnd(i, 81) * 0.06), bw * 0.09 * f, bh * 0.06 * f, Hsla { a: cloud.a * 0.25, ..cloud });
                }
            }
            let drop = if dark { hsla(0.58, 0.35, 0.8, 1.) } else { hsla(0.6, 0.35, 0.4, 1.) };
            let n = ((bw * bh) / 7000.).clamp(40., 220.) as u32;
            let (len, slant) = (bh * 0.035, 0.18);
            let mut pb = PathBuilder::stroke(px(1.));
            for i in 0..n {
                let speed = 0.55 + rnd(i, 41) * 0.5;
                let fy = (rnd(i, 42) + secs * speed) % 1.15 - 0.1;
                let fx = (rnd(i, 43) * 1.2 - 0.1 + fy * slant * bh / bw) % 1.1;
                let a = p(fx, fy);
                pb.move_to(a);
                pb.line_to(point(a.x + px(len * slant), a.y + px(len)));
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, Hsla { a: 0.35 * k, ..drop });
            }
            ground(w, hsla(0.6, 0.2, 0.5, 0.14 * k), 0.08);
        }
        Scene::Snow => {
            sky(w, hsla(0.6, 0.35, if dark { 0.3 } else { 0.75 }, 0.2 * k), 0.6);
            let flake = if dark { hsla(0.6, 0.2, 0.96, 1.) } else { hsla(0.6, 0.3, 0.55, 1.) };
            let pine = hsla(0.42, 0.3, if dark { 0.35 } else { 0.4 }, 0.3 * k);
            for (i, fx) in [0.04f32, 0.1, 0.9, 0.96].into_iter().enumerate() {
                let hgt = 0.16 + rnd(i as u32, 91) * 0.08;
                for t in 0..3 {
                    let tf = t as f32;
                    let ty = 1. - hgt + tf * hgt * 0.28;
                    let wd = 0.025 + tf * 0.012;
                    poly(w, &[p(fx, ty), p(fx - wd, ty + hgt * 0.4), p(fx + wd, ty + hgt * 0.4)], pine);
                }
            }
            let n = ((bw * bh) / 9000.).clamp(30., 150.) as u32;
            for i in 0..n {
                let speed = 0.04 + rnd(i, 51) * 0.06;
                let fy = (rnd(i, 52) + secs * speed) % 1.05 - 0.03;
                let fx = rnd(i, 53) + 0.015 * ((secs * (0.5 + rnd(i, 54)) + i as f32).sin());
                dot(w, p(fx, fy), 1.0 + rnd(i, 55) * 1.8, Hsla { a: 0.55 * k, ..flake });
            }
            ground(w, hsla(0.6, 0.2, if dark { 0.85 } else { 0.97 }, 0.22 * k), 0.08);
        }
        Scene::Fireworks => {
            sky(w, hsla(0.68, 0.5, if dark { 0.2 } else { 0.55 }, 0.22 * k), 0.7);
            let period = 2.6;
            let spots = [(0.12, 0.18), (0.85, 0.14), (0.3, 0.08), (0.7, 0.22)];
            for (slot, (bx, by)) in spots.into_iter().enumerate() {
                let slot = slot as u32;
                let tt = secs + slot as f32 * period / 4.;
                let cycle = (tt / period) as u32;
                let ph = (tt % period) / period;
                let seed = cycle * 7 + slot;
                let (cx, cy) = (bx + (rnd(seed, 61) - 0.5) * 0.08, by + rnd(seed, 62) * 0.08);
                let base = hsla(rnd(seed, 63), 0.85, if dark { 0.65 } else { 0.5 }, 1.);
                if ph < 0.22 {
                    let s = ph / 0.22;
                    dot(w, p(cx, 1. - (1. - cy) * s), 1.6, Hsla { a: 0.6 * k, ..base });
                } else {
                    let s = (ph - 0.22) / 0.78;
                    let rad = (m * 0.14) * (1. - (1. - s).powi(3));
                    let fade = (1. - s).powf(1.4);
                    let c0 = p(cx, cy);
                    glow(w, c0, rad * 0.8, Hsla { a: 0.12 * fade * k, ..base });
                    for j in 0..28 {
                        let ang = j as f32 / 28. * std::f32::consts::TAU + rnd(seed, 64);
                        let fall = s * s * bh * 0.05;
                        dot(w, point(c0.x + px(ang.cos() * rad), c0.y + px(ang.sin() * rad + fall)), 1.5, Hsla { a: 0.75 * fade * k, ..base });
                    }
                }
            }
        }
        Scene::Reef => {
            let top = hsla(0.52, 0.7, if dark { 0.3 } else { 0.6 }, 0.26 * k);
            let deep = hsla(0.6, 0.7, if dark { 0.15 } else { 0.45 }, 0.3 * k);
            w.paint_quad(fill(b, vgrad(top, deep)));
            for i in 0..4u32 {
                let fx = 0.15 + i as f32 * 0.22 + 0.03 * (secs * 0.2 + i as f32).sin();
                let ray = hsla(0.5, 0.6, 0.85, 0.07 * k);
                poly(w, &[p(fx, 0.), p(fx + 0.05, 0.), p(fx + 0.16, 0.75), p(fx + 0.06, 0.75)], vgrad(ray, clear(ray)));
            }
            let corals = [(0.05, 0.02, 0.95), (0.12, 0.92, 0.6), (0.88, 0.08, 0.3), (0.95, 0.98, 0.5)];
            for (j, (fx, hue, light)) in corals.into_iter().enumerate() {
                let c = hsla(hue, 0.6, if dark { 0.55 * light + 0.15 } else { 0.55 }, 0.4 * k);
                for br in 0..5u32 {
                    let seed = j as u32 * 10 + br;
                    let bx = fx + (rnd(seed, 101) - 0.5) * 0.06;
                    let bh_ = 0.08 + rnd(seed, 102) * 0.1;
                    let mut pb = PathBuilder::stroke(px(5. + rnd(seed, 103) * 4.));
                    pb.move_to(p(bx, 1.));
                    pb.curve_to(p(bx + (rnd(seed, 104) - 0.5) * 0.06, 1. - bh_), p(bx + (rnd(seed, 105) - 0.5) * 0.05, 1. - bh_ * 0.5));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, c);
                    }
                    dot(w, p(bx + (rnd(seed, 104) - 0.5) * 0.06, 1. - bh_), 4. + rnd(seed, 106) * 3., c);
                }
            }
            let weed = hsla(0.36, 0.5, if dark { 0.4 } else { 0.4 }, 0.4 * k);
            for i in 0..6u32 {
                let fx = if i < 3 { 0.17 + i as f32 * 0.02 } else { 0.78 + (i - 3) as f32 * 0.02 };
                let hgt = 0.18 + rnd(i, 111) * 0.1;
                let mut pb = PathBuilder::stroke(px(3.));
                pb.move_to(p(fx, 1.));
                let segs = 8;
                for s in 1..=segs {
                    let sf = s as f32 / segs as f32;
                    pb.line_to(p(fx + 0.012 * sf * (secs * 1.2 + sf * 4. + i as f32).sin(), 1. - hgt * sf));
                }
                if let Ok(path) = pb.build() {
                    w.paint_path(path, weed);
                }
            }
            for i in 0..5u32 {
                let speed = 0.025 + rnd(i, 121) * 0.03;
                let dir = if i % 2 == 0 { 1. } else { -1. };
                let ph = (rnd(i, 122) + secs * speed) % 1.2 - 0.1;
                let fx = if dir > 0. { ph } else { 1. - ph };
                let fy = 0.62 + rnd(i, 123) * 0.2 + 0.01 * (secs + i as f32).sin();
                let sz = m * (0.012 + rnd(i, 124) * 0.012);
                let col = hsla([0.08, 0.13, 0.95, 0.55, 0.1][i as usize], 0.8, if dark { 0.6 } else { 0.5 }, 0.55 * k);
                let c = p(fx, fy);
                ellipse(w, c, sz * 1.6, sz, col);
                let tx = c.x - px(dir * sz * 1.5);
                poly(w, &[point(tx, c.y), point(tx - px(dir * sz * 1.1), c.y - px(sz * 0.8)), point(tx - px(dir * sz * 1.1), c.y + px(sz * 0.8))], col);
                dot(w, point(c.x + px(dir * sz * 0.9), c.y - px(sz * 0.2)), (sz * 0.18).max(1.), Hsla { a: 0.7 * k, ..hsla(0., 0., 0.1, 1.) });
            }
            let bub = hsla(0.5, 0.5, 0.9, 1.);
            for i in 0..24u32 {
                let speed = 0.05 + rnd(i, 131) * 0.06;
                let fy = 1.05 - (rnd(i, 132) + secs * speed) % 1.1;
                let fx = rnd(i, 133) + 0.01 * (secs * 2. + i as f32).sin();
                let r = 1.5 + rnd(i, 134) * 3.;
                let c = p(fx, fy);
                let bb = Bounds::new(point(c.x - px(r), c.y - px(r)), size(px(r * 2.), px(r * 2.)));
                w.paint_quad(fill(bb, Hsla { a: 0.06 * k, ..bub }).corner_radii(px(r)).border_widths(px(1.)).border_color(Hsla { a: 0.35 * k, ..bub }));
            }
            ground(w, hsla(0.12, 0.4, if dark { 0.45 } else { 0.7 }, 0.25 * k), 0.06);
        }
        Scene::Room => {
            let wall = hsla(0.07, 0.25, if dark { 0.2 } else { 0.7 }, 0.2 * k);
            w.paint_quad(fill(b, vgrad(Hsla { a: wall.a * 0.5, ..wall }, wall)));
            let (wx, wy, ww, wh) = (0.8, 0.07, 0.15, 0.3);
            let wb = Bounds::new(p(wx, wy), size(px(bw * ww), px(bh * wh)));
            let night = hsla(0.64, 0.5, if dark { 0.22 } else { 0.45 }, if dark { 0.45 } else { 0.35 });
            w.paint_quad(fill(wb, vgrad(night, hsla(0.7, 0.45, if dark { 0.3 } else { 0.6 }, if dark { 0.35 } else { 0.25 }))).corner_radii(px(6.)));
            for i in 0..14u32 {
                dot(w, p(wx + rnd(i, 141) * ww, wy + rnd(i, 142) * wh * 0.8), 0.8, Hsla { a: (0.5 + 0.4 * (secs * 1.3 + i as f32).sin()) * k, ..hsla(0.6, 0.3, 0.95, 1.) });
            }
            dot(w, p(wx + ww * 0.68, wy + wh * 0.28), m * 0.025, hsla(0.13, 0.4, 0.9, 0.9 * k));
            let frame = hsla(0.07, 0.3, if dark { 0.45 } else { 0.5 }, 0.45 * k);
            w.paint_quad(fill(wb, gpui::transparent_black()).corner_radii(px(6.)).border_widths(px(3.)).border_color(frame));
            w.paint_quad(fill(Bounds::new(p(wx + ww / 2., wy), size(px(2.), px(bh * wh))), frame));
            w.paint_quad(fill(Bounds::new(p(wx, wy + wh / 2.), size(px(bw * ww), px(2.))), frame));
            let curtain = hsla(0.98, 0.4, if dark { 0.45 } else { 0.7 }, 0.22 * k);
            let sway = 0.004 * (secs * 0.6).sin();
            poly(w, &[p(wx - 0.02, wy - 0.02), p(wx + 0.03, wy - 0.02), p(wx + 0.005 + sway, wy + wh + 0.04), p(wx - 0.025, wy + wh + 0.04)], curtain);
            poly(w, &[p(wx + ww - 0.03, wy - 0.02), p(wx + ww + 0.02, wy - 0.02), p(wx + ww + 0.025, wy + wh + 0.04), p(wx + ww - 0.005 + sway, wy + wh + 0.04)], curtain);
            let shelf = hsla(0.07, 0.35, if dark { 0.4 } else { 0.4 }, 0.45 * k);
            w.paint_quad(fill(Bounds::new(p(0.03, 0.22), size(px(bw * 0.14), px(4.))), shelf).corner_radii(px(2.)));
            let mut bx = 0.035;
            for i in 0..7u32 {
                let bwid = 0.012 + rnd(i, 151) * 0.008;
                let bht = 0.06 + rnd(i, 152) * 0.04;
                let col = hsla(rnd(i, 153), 0.45, if dark { 0.5 } else { 0.55 }, 0.45 * k);
                w.paint_quad(fill(Bounds::new(p(bx, 0.22 - bht), size(px(bw * bwid), px(bh * bht))), col).corner_radii(px(1.5)));
                bx += bwid + 0.003;
            }
            let lamp = p(0.09, 0.7);
            let warm = hsla(0.1, 0.9, 0.65, (0.5 + 0.06 * (secs * 1.5).sin()) * k);
            glow(w, lamp, m * 0.3, warm);
            poly(w, &[p(0.07, 0.66), p(0.11, 0.66), p(0.125, 0.72), p(0.055, 0.72)], hsla(0.1, 0.6, if dark { 0.6 } else { 0.55 }, 0.6 * k));
            w.paint_quad(fill(Bounds::new(p(0.088, 0.72), size(px(3.), px(bh * 0.08))), shelf));
            ground(w, hsla(0.07, 0.35, if dark { 0.3 } else { 0.5 }, 0.3 * k), 0.12);
            let pot = p(0.9, 0.9);
            poly(w, &[point(pot.x - px(14.), pot.y), point(pot.x + px(14.), pot.y), point(pot.x + px(10.), pot.y + px(22.)), point(pot.x - px(10.), pot.y + px(22.))], hsla(0.05, 0.5, 0.5, 0.5 * k));
            let leaf = hsla(0.36, 0.45, if dark { 0.45 } else { 0.4 }, 0.5 * k);
            for j in 0..5 {
                let a = -1.2 - 0.18 * j as f32 + 0.05 * (secs * 0.8 + j as f32).sin();
                let tip = point(pot.x + px(a.cos() * 30. + (j as f32 - 2.) * 8.), pot.y + px(a.sin() * 30.));
                let mut pb = PathBuilder::stroke(px(5.));
                pb.move_to(pot);
                pb.curve_to(tip, point(pot.x + px((j as f32 - 2.) * 10.), pot.y - px(10.)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, leaf);
                }
            }
        }
        Scene::Beach => {
            sky(w, hsla(0.55, 0.7, if dark { 0.3 } else { 0.65 }, 0.24 * k), 0.55);
            let sun = if dark { hsla(0.13, 0.35, 0.88, 0.5 * k) } else { hsla(0.12, 0.95, 0.6, 0.55 * k) };
            glow(w, p(0.85, 0.15), m * 0.14, sun);
            dot(w, p(0.85, 0.15), m * 0.045, sun);
            for l in 0..3 {
                let lf = l as f32;
                let base = 0.74 + lf * 0.05;
                let col = hsla(0.52 - lf * 0.02, 0.6, if dark { 0.4 + lf * 0.05 } else { 0.55 + lf * 0.05 }, (if dark { 0.1 } else { 0.14 } + lf * 0.03) * k);
                let mut pts = vec![p(0., 1.)];
                for s in 0..=48 {
                    let fx = s as f32 / 48.;
                    pts.push(p(fx, base + 0.01 * (fx * 14. + secs * (0.6 + lf * 0.2) + lf).sin()));
                }
                pts.push(p(1., 1.));
                poly(w, &pts, vgrad(col, Hsla { a: col.a * 0.3, ..col }));
            }
            let sand = hsla(0.1, 0.5, if dark { 0.6 } else { 0.75 }, if dark { 0.16 } else { 0.35 });
            let mut pts = vec![p(0., 1.)];
            for s in 0..=48 {
                let fx = s as f32 / 48.;
                pts.push(p(fx, 0.9 + 0.012 * (fx * 5.).sin() + 0.006 * (secs * 0.8 + fx * 9.).sin()));
            }
            pts.push(p(1., 1.));
            poly(w, &pts, sand);
            let trunk = hsla(0.08, 0.35, if dark { 0.45 } else { 0.45 }, 0.4 * k);
            let base = p(0.05, 0.96);
            let top = p(0.1, 0.52);
            let mut pb = PathBuilder::stroke(px(8.));
            pb.move_to(base);
            pb.curve_to(top, p(0.04, 0.7));
            if let Ok(path) = pb.build() {
                w.paint_path(path, trunk);
            }
            let frond = hsla(0.35, 0.45, if dark { 0.45 } else { 0.4 }, 0.42 * k);
            for j in 0..7 {
                let a = -2.9 + j as f32 * 0.55 + 0.05 * (secs * 0.9 + j as f32).sin();
                let len = m * 0.13;
                let tip = point(top.x + px(a.cos() * len), top.y + px(a.sin() * len * 0.6 + len * 0.25));
                let ctrl = point(top.x + px(a.cos() * len * 0.5), top.y + px(a.sin() * len * 0.5 - 12.));
                let mut pb = PathBuilder::stroke(px(5.));
                pb.move_to(top);
                pb.curve_to(tip, ctrl);
                if let Ok(path) = pb.build() {
                    w.paint_path(path, frond);
                }
            }
            for i in 0..2u32 {
                let c = p(0.72 + i as f32 * 0.06 + 0.01 * (secs * 0.4).sin(), 0.3 + i as f32 * 0.04);
                let flap = 0.4 + 0.3 * (secs * 4. + i as f32).sin();
                let s = 7.;
                let mut pb = PathBuilder::stroke(px(1.4));
                pb.move_to(point(c.x - px(s), c.y - px(s * flap)));
                pb.curve_to(c, point(c.x - px(s * 0.4), c.y - px(s * 0.6)));
                pb.curve_to(point(c.x + px(s), c.y - px(s * flap)), point(c.x + px(s * 0.4), c.y - px(s * 0.6)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, Hsla { a: 0.5 * k, ..star_col });
                }
            }
        }
        Scene::Sakura => {
            sky(w, hsla(0.95, 0.6, if dark { 0.3 } else { 0.85 }, 0.2 * k), 0.6);
            let branch = hsla(0.05, 0.3, if dark { 0.45 } else { 0.35 }, 0.5 * k);
            let blossom = hsla(0.95, 0.7, if dark { 0.78 } else { 0.8 }, 0.55 * k);
            for (sx, dir) in [(0.0f32, 1.0f32), (1.0, -1.0)] {
                let mut pb = PathBuilder::stroke(px(6.));
                let a = p(sx, 0.05);
                let bpt = p(sx + dir * 0.2, 0.14);
                pb.move_to(a);
                pb.curve_to(bpt, p(sx + dir * 0.1, 0.02));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, branch);
                }
                for i in 0..16u32 {
                    let seed = i + if dir > 0. { 0 } else { 50 };
                    let t = rnd(seed, 161);
                    let fx = sx + dir * (0.02 + t * 0.2);
                    let fy = 0.03 + t * 0.1 + (rnd(seed, 162) - 0.5) * 0.08;
                    dot(w, p(fx, fy), 4. + rnd(seed, 163) * 5., blossom);
                }
            }
            for i in 0..40u32 {
                let speed = 0.03 + rnd(i, 171) * 0.04;
                let fy = (rnd(i, 172) + secs * speed) % 1.1 - 0.05;
                let fx = (rnd(i, 173) + secs * 0.01 + 0.03 * (secs * 0.7 + i as f32).sin()) % 1.;
                let spin = (secs * (1. + rnd(i, 174)) + i as f32).sin();
                ellipse(w, p(fx, fy), 3.5 * spin.abs().max(0.3), 2.2, Hsla { a: 0.5 * k, ..blossom });
            }
            ground(w, hsla(0.95, 0.5, if dark { 0.6 } else { 0.85 }, 0.18 * k), 0.06);
        }
        Scene::City => {
            sky(w, hsla(0.7, 0.5, if dark { 0.22 } else { 0.55 }, 0.24 * k), 0.75);
            stars(w, 40, 0.35, 0.4);
            dot(w, p(0.15, 0.12), m * 0.035, hsla(0.13, 0.35, if dark { 0.88 } else { 0.7 }, 0.7 * k));
            for layer in 0..2u32 {
                let lf = layer as f32;
                let col = hsla(0.66, 0.3, if dark { 0.25 + lf * 0.06 } else { 0.6 - lf * 0.08 }, if dark { 0.22 + lf * 0.12 } else { 0.1 + lf * 0.08 });
                let mut x: f32 = -0.01;
                let mut i = layer * 100;
                while x < 1.0 {
                    let wd = 0.035 + rnd(i, 181) * 0.05;
                    let edge = ((x - 0.5).abs() * 2.).powf(1.5);
                    let ht = (0.08 + rnd(i, 182) * 0.12) * (0.55 + edge * 0.9) * (1. - lf * 0.25);
                    w.paint_quad(fill(Bounds::new(p(x, 1. - ht), size(px(bw * wd), px(bh * ht))), vgrad(col, Hsla { a: col.a * 1.4, ..col })).corner_radii(px(1.5)));
                    if layer == 1 {
                        let lit = hsla(0.12, 0.85, 0.7, 1.);
                        let rows = (ht * bh / 14.) as u32;
                        let cols = (wd * bw / 12.) as u32;
                        for r in 0..rows.min(20) {
                            for c in 0..cols.min(6) {
                                let s = i * 997 + r * 31 + c;
                                if rnd(s, 183) < 0.35 {
                                    let on = 0.7 + 0.3 * (secs * 0.3 + rnd(s, 184) * 6.).sin();
                                    let q = p(x + (c as f32 * 12. + 4.) / bw, 1. - ht + (r as f32 * 14. + 5.) / bh);
                                    w.paint_quad(fill(Bounds::new(q, size(px(4.), px(5.))), Hsla { a: 0.45 * on * k, ..lit }));
                                }
                            }
                        }
                    }
                    x += wd + 0.004;
                    i += 1;
                }
            }
        }
        other => {
            let _ = festivals::paint(other, &ctx, w)
                || nature::paint(other, &ctx, w)
                || space::paint(other, &ctx, w)
                || places::paint(other, &ctx, w)
                || weather::paint(other, &ctx, w);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_tahun_baru_dan_jam() {
        assert_eq!(auto_scene(12, 31, 20), Scene::Fireworks);
        assert_eq!(auto_scene(1, 1, 10), Scene::Fireworks);
        assert_eq!(auto_scene(12, 24, 21), Scene::Snow);
        assert_eq!(auto_scene(4, 10, 10), Scene::Sakura);
        assert_eq!(auto_scene(6, 10, 9), Scene::Fuji);
        assert_eq!(auto_scene(6, 10, 12), Scene::Beach);
        assert_eq!(auto_scene(6, 10, 18), Scene::Sunset);
        assert_eq!(auto_scene(6, 10, 22), Scene::Aurora);
        assert_eq!(auto_scene(6, 10, 2), Scene::Stars);
    }

    #[test]
    fn resolve_pengaturan() {
        assert_eq!(resolve("off", 1, 1, 1), None);
        assert_eq!(resolve("rain", 1, 1, 1), Some(Scene::Rain));
        assert_eq!(resolve("eid", 1, 1, 1), Some(Scene::Eid));
        assert_eq!(resolve("midnight_aurora", 1, 1, 1), Some(Scene::MidnightAurora));
        assert_eq!(resolve("tidak-ada", 1, 1, 1), None);
        assert!(Scene::ALL.len() >= 112);
        // semua id unik dan round-trip
        let mut ids = std::collections::HashSet::new();
        for s in Scene::ALL {
            assert!(ids.insert(s.id()), "id latar duplikat: {}", s.id());
            assert_eq!(Scene::from_id(s.id()), Some(s));
        }
        assert!(!Scene::Fuji.animated() && !Scene::ZenGarden.animated() && Scene::Aurora.animated());
    }

    #[test]
    fn undian_selalu_berganti() {
        for seed in 0..200 {
            let prev = Scene::ALL[(seed as usize) % Scene::ALL.len()];
            assert_ne!(pick_other(seed, Some(prev)), prev);
        }
    }

    #[test]
    fn rnd_dalam_rentang() {
        assert!((0..500).all(|i| (0. ..=1.).contains(&rnd(i, 7))));
    }
}
