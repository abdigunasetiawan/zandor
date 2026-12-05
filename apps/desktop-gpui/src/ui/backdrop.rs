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
#[path = "backdrop_countries.rs"]
mod countries;
#[path = "backdrop_monuments.rs"]
mod monuments;
#[path = "backdrop_cartoons.rs"]
mod cartoons;
#[path = "backdrop_fantasy.rs"]
mod fantasy;
#[path = "backdrop_relax.rs"]
mod relax;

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
    // Negara & wisata populer dunia (20)
    ParisEiffel,
    TokyoShibuya,
    KyotoTorii,
    SeoulNamsan,
    LondonBigBen,
    NewYorkSkyline,
    VeniceCanal,
    Santorini,
    AmsterdamCanal,
    SydneyHarbor,
    RioChrist,
    BaliUlunDanu,
    RajaAmpat,
    BromoSunrise,
    Cappadocia,
    DubaiSkyline,
    SingaporeMarina,
    IstanbulBosphorus,
    ReykjavikIceland,
    NewZealandMilford,
    // Bangunan bersejarah & keajaiban dunia (20)
    Borobudur,
    Prambanan,
    GizaPyramids,
    TajMahal,
    GreatWall,
    Colosseum,
    MachuPicchu,
    Petra,
    AngkorWat,
    Acropolis,
    Stonehenge,
    HimejiCastle,
    Neuschwanstein,
    ChichenItza,
    Alhambra,
    MoaiEaster,
    PotalaPalace,
    GoldenGate,
    SagradaFamilia,
    ForbiddenCity,
    // Kartun, komik & film ikonik (20)
    SpongeBikini,
    MinionLab,
    SpiderCity,
    GothamNight,
    HogwartsHall,
    StarWarsTatooine,
    JurassicValley,
    ToyBedroom,
    UpBalloons,
    PirateCove,
    CandyKingdom,
    RetroArcade,
    SynthwaveGrid,
    GhibliMeadow,
    AnimeShrine,
    MechaHangar,
    CyberpunkAlley,
    SteampunkClock,
    NoirDetective,
    CinemaDriveIn,
    // Dunia fiksi, fantasi & sci-fi (20)
    FloatingIslands,
    AtlantisRuins,
    ElvenForest,
    DragonPeak,
    CrystalPalace,
    CloudKingdom,
    MushroomVillage,
    EnchantedLibrary,
    AlchemistTower,
    SkyShip,
    FairyGlade,
    SamuraiMoon,
    NeonTokyoDrift,
    PortalDimension,
    DystopianRuins,
    SolarpunkCity,
    UnderwaterCity,
    CrystalDesert,
    BiolumBeach,
    AstralObservatory,
    // Pemandangan relaksasi: Swiss, gunung, lautan & pantai tenang (20)
    SwissAlps,
    SwissLake,
    SwissTrain,
    TuscanyHills,
    ScottishHighlands,
    NorwayFjord,
    MaldivesLagoon,
    AmalfiCoast,
    Dolomites,
    TeaPlantation,
    PineValley,
    HiddenCove,
    CoralAtoll,
    SunsetPier,
    CliffOcean,
    BambooSpa,
    CherryRiver,
    GoldenWheat,
    MistyFjordDawn,
    StarryOcean,
}

impl Scene {
    pub const ALL: [Scene; 212] = [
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
        Scene::ParisEiffel,
        Scene::TokyoShibuya,
        Scene::KyotoTorii,
        Scene::SeoulNamsan,
        Scene::LondonBigBen,
        Scene::NewYorkSkyline,
        Scene::VeniceCanal,
        Scene::Santorini,
        Scene::AmsterdamCanal,
        Scene::SydneyHarbor,
        Scene::RioChrist,
        Scene::BaliUlunDanu,
        Scene::RajaAmpat,
        Scene::BromoSunrise,
        Scene::Cappadocia,
        Scene::DubaiSkyline,
        Scene::SingaporeMarina,
        Scene::IstanbulBosphorus,
        Scene::ReykjavikIceland,
        Scene::NewZealandMilford,
        Scene::Borobudur,
        Scene::Prambanan,
        Scene::GizaPyramids,
        Scene::TajMahal,
        Scene::GreatWall,
        Scene::Colosseum,
        Scene::MachuPicchu,
        Scene::Petra,
        Scene::AngkorWat,
        Scene::Acropolis,
        Scene::Stonehenge,
        Scene::HimejiCastle,
        Scene::Neuschwanstein,
        Scene::ChichenItza,
        Scene::Alhambra,
        Scene::MoaiEaster,
        Scene::PotalaPalace,
        Scene::GoldenGate,
        Scene::SagradaFamilia,
        Scene::ForbiddenCity,
        Scene::SpongeBikini,
        Scene::MinionLab,
        Scene::SpiderCity,
        Scene::GothamNight,
        Scene::HogwartsHall,
        Scene::StarWarsTatooine,
        Scene::JurassicValley,
        Scene::ToyBedroom,
        Scene::UpBalloons,
        Scene::PirateCove,
        Scene::CandyKingdom,
        Scene::RetroArcade,
        Scene::SynthwaveGrid,
        Scene::GhibliMeadow,
        Scene::AnimeShrine,
        Scene::MechaHangar,
        Scene::CyberpunkAlley,
        Scene::SteampunkClock,
        Scene::NoirDetective,
        Scene::CinemaDriveIn,
        Scene::FloatingIslands,
        Scene::AtlantisRuins,
        Scene::ElvenForest,
        Scene::DragonPeak,
        Scene::CrystalPalace,
        Scene::CloudKingdom,
        Scene::MushroomVillage,
        Scene::EnchantedLibrary,
        Scene::AlchemistTower,
        Scene::SkyShip,
        Scene::FairyGlade,
        Scene::SamuraiMoon,
        Scene::NeonTokyoDrift,
        Scene::PortalDimension,
        Scene::DystopianRuins,
        Scene::SolarpunkCity,
        Scene::UnderwaterCity,
        Scene::CrystalDesert,
        Scene::BiolumBeach,
        Scene::AstralObservatory,
        Scene::SwissAlps,
        Scene::SwissLake,
        Scene::SwissTrain,
        Scene::TuscanyHills,
        Scene::ScottishHighlands,
        Scene::NorwayFjord,
        Scene::MaldivesLagoon,
        Scene::AmalfiCoast,
        Scene::Dolomites,
        Scene::TeaPlantation,
        Scene::PineValley,
        Scene::HiddenCove,
        Scene::CoralAtoll,
        Scene::SunsetPier,
        Scene::CliffOcean,
        Scene::BambooSpa,
        Scene::CherryRiver,
        Scene::GoldenWheat,
        Scene::MistyFjordDawn,
        Scene::StarryOcean,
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
            Scene::ParisEiffel => "paris_eiffel",
            Scene::TokyoShibuya => "tokyo_shibuya",
            Scene::KyotoTorii => "kyoto_torii",
            Scene::SeoulNamsan => "seoul_namsan",
            Scene::LondonBigBen => "london_big_ben",
            Scene::NewYorkSkyline => "new_york_skyline",
            Scene::VeniceCanal => "venice_canal",
            Scene::Santorini => "santorini",
            Scene::AmsterdamCanal => "amsterdam_canal",
            Scene::SydneyHarbor => "sydney_harbor",
            Scene::RioChrist => "rio_christ",
            Scene::BaliUlunDanu => "bali_ulun_danu",
            Scene::RajaAmpat => "raja_ampat",
            Scene::BromoSunrise => "bromo_sunrise",
            Scene::Cappadocia => "cappadocia",
            Scene::DubaiSkyline => "dubai_skyline",
            Scene::SingaporeMarina => "singapore_marina",
            Scene::IstanbulBosphorus => "istanbul_bosphorus",
            Scene::ReykjavikIceland => "reykjavik_iceland",
            Scene::NewZealandMilford => "new_zealand_milford",
            Scene::Borobudur => "borobudur",
            Scene::Prambanan => "prambanan",
            Scene::GizaPyramids => "giza_pyramids",
            Scene::TajMahal => "taj_mahal",
            Scene::GreatWall => "great_wall",
            Scene::Colosseum => "colosseum",
            Scene::MachuPicchu => "machu_picchu",
            Scene::Petra => "petra",
            Scene::AngkorWat => "angkor_wat",
            Scene::Acropolis => "acropolis",
            Scene::Stonehenge => "stonehenge",
            Scene::HimejiCastle => "himeji_castle",
            Scene::Neuschwanstein => "neuschwanstein",
            Scene::ChichenItza => "chichen_itza",
            Scene::Alhambra => "alhambra",
            Scene::MoaiEaster => "moai_easter",
            Scene::PotalaPalace => "potala_palace",
            Scene::GoldenGate => "golden_gate",
            Scene::SagradaFamilia => "sagrada_familia",
            Scene::ForbiddenCity => "forbidden_city",
            Scene::SpongeBikini => "sponge_bikini",
            Scene::MinionLab => "minion_lab",
            Scene::SpiderCity => "spider_city",
            Scene::GothamNight => "gotham_night",
            Scene::HogwartsHall => "hogwarts_hall",
            Scene::StarWarsTatooine => "star_wars_tatooine",
            Scene::JurassicValley => "jurassic_valley",
            Scene::ToyBedroom => "toy_bedroom",
            Scene::UpBalloons => "up_balloons",
            Scene::PirateCove => "pirate_cove",
            Scene::CandyKingdom => "candy_kingdom",
            Scene::RetroArcade => "retro_arcade",
            Scene::SynthwaveGrid => "synthwave_grid",
            Scene::GhibliMeadow => "ghibli_meadow",
            Scene::AnimeShrine => "anime_shrine",
            Scene::MechaHangar => "mecha_hangar",
            Scene::CyberpunkAlley => "cyberpunk_alley",
            Scene::SteampunkClock => "steampunk_clock",
            Scene::NoirDetective => "noir_detective",
            Scene::CinemaDriveIn => "cinema_drive_in",
            Scene::FloatingIslands => "floating_islands",
            Scene::AtlantisRuins => "atlantis_ruins",
            Scene::ElvenForest => "elven_forest",
            Scene::DragonPeak => "dragon_peak",
            Scene::CrystalPalace => "crystal_palace",
            Scene::CloudKingdom => "cloud_kingdom",
            Scene::MushroomVillage => "mushroom_village",
            Scene::EnchantedLibrary => "enchanted_library",
            Scene::AlchemistTower => "alchemist_tower",
            Scene::SkyShip => "sky_ship",
            Scene::FairyGlade => "fairy_glade",
            Scene::SamuraiMoon => "samurai_moon",
            Scene::NeonTokyoDrift => "neon_tokyo_drift",
            Scene::PortalDimension => "portal_dimension",
            Scene::DystopianRuins => "dystopian_ruins",
            Scene::SolarpunkCity => "solarpunk_city",
            Scene::UnderwaterCity => "underwater_city",
            Scene::CrystalDesert => "crystal_desert",
            Scene::BiolumBeach => "biolum_beach",
            Scene::AstralObservatory => "astral_observatory",
            Scene::SwissAlps => "swiss_alps",
            Scene::SwissLake => "swiss_lake",
            Scene::SwissTrain => "swiss_train",
            Scene::TuscanyHills => "tuscany_hills",
            Scene::ScottishHighlands => "scottish_highlands",
            Scene::NorwayFjord => "norway_fjord",
            Scene::MaldivesLagoon => "maldives_lagoon",
            Scene::AmalfiCoast => "amalfi_coast",
            Scene::Dolomites => "dolomites",
            Scene::TeaPlantation => "tea_plantation",
            Scene::PineValley => "pine_valley",
            Scene::HiddenCove => "hidden_cove",
            Scene::CoralAtoll => "coral_atoll",
            Scene::SunsetPier => "sunset_pier",
            Scene::CliffOcean => "cliff_ocean",
            Scene::BambooSpa => "bamboo_spa",
            Scene::CherryRiver => "cherry_river",
            Scene::GoldenWheat => "golden_wheat",
            Scene::MistyFjordDawn => "misty_fjord_dawn",
            Scene::StarryOcean => "starry_ocean",
        }
    }

    pub fn from_id(s: &str) -> Option<Scene> {
        Scene::ALL.into_iter().find(|x| x.id() == s)
    }

    /// Semua adegan memiliki kehidupan/animasi halus (mode Hemat 0 fps tetap dapat membekukannya).
    pub fn animated(self) -> bool {
        true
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
    if r < 0.05 {
        return;
    }
    let b = Bounds::new(point(c.x - px(r), c.y - px(r)), size(px(r * 2.), px(r * 2.)));
    w.paint_quad(fill(b, color).corner_radii(px(r)));
}

/// Jumlah segmen elips sesuai ukuran: elips kecil (mata, partikel) tak butuh 28 titik — hemat tesselasi per frame.
fn segs(r: f32, max: u32) -> u32 {
    ((r * 0.9) as u32).clamp(10, max)
}

/// Elips terisi (≤28 segmen, adaptif ukuran → cukup halus untuk dekorasi).
pub(crate) fn ellipse(w: &mut Window, c: Point<Pixels>, rx: f32, ry: f32, color: impl Into<gpui::Background>) {
    if rx < 0.05 || ry < 0.05 {
        return;
    }
    let mut pb = PathBuilder::fill();
    let n = segs(rx.max(ry), 28);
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

/// Gradien horizontal (kiri ke kanan).
pub(super) fn hgrad(left: Hsla, right: Hsla) -> gpui::Background {
    linear_gradient(90., linear_color_stop(left, 0.), linear_color_stop(right, 1.))
}

/// Gradien dengan sudut bebas (derajat).
pub(super) fn agrad(angle: f32, a: Hsla, b: Hsla) -> gpui::Background {
    linear_gradient(angle, linear_color_stop(a, 0.), linear_color_stop(b, 1.))
}

/// Elips terisi dengan rotasi (radian) untuk daun, kelopak, cincin, sayap, dan objek organik.
pub(super) fn rot_ellipse(w: &mut Window, c: Point<Pixels>, rx: f32, ry: f32, rot: f32, color: impl Into<gpui::Background>) {
    if rx < 0.05 || ry < 0.05 {
        return;
    }
    let mut pb = PathBuilder::fill();
    let n = segs(rx.max(ry), 24);
    let (cr, sr) = (rot.cos(), rot.sin());
    for s in 0..=n {
        let a = s as f32 / n as f32 * std::f32::consts::TAU;
        let (x, y) = (a.cos() * rx, a.sin() * ry);
        let q = point(c.x + px(x * cr - y * sr), c.y + px(x * sr + y * cr));
        if s == 0 {
            pb.move_to(q);
        } else {
            pb.line_to(q);
        }
    }
    pb.close();
    if let Ok(p) = pb.build() {
        w.paint_path(p, color);
    }
}

/// Busur elips bergaris (stroke) dengan rotasi — cocok untuk cincin depan/belakang planet, pelangi, riak, lensa gravitasi.
pub(crate) fn arc_stroke(w: &mut Window, c: Point<Pixels>, rx: f32, ry: f32, a0: f32, a1: f32, rot: f32, width: f32, color: Hsla) {
    let mut pb = PathBuilder::stroke(px(width));
    let n = 32;
    let (cr, sr) = (rot.cos(), rot.sin());
    for s in 0..=n {
        let a = a0 + (a1 - a0) * s as f32 / n as f32;
        let (x, y) = (a.cos() * rx, a.sin() * ry);
        let q = point(c.x + px(x * cr - y * sr), c.y + px(x * sr + y * cr));
        if s == 0 {
            pb.move_to(q);
        } else {
            pb.line_to(q);
        }
    }
    if let Ok(p) = pb.build() {
        w.paint_path(p, color);
    }
}

/// Poligon bintang segi-N (5, 6, 8 sudut) untuk ornamen budaya, Natal, kosmos, dan kilau.
pub(super) fn star_poly(w: &mut Window, c: Point<Pixels>, r_out: f32, r_in: f32, pts_n: u32, rot: f32, color: impl Into<gpui::Background>) {
    let total = (pts_n * 2) as usize;
    let mut pts = Vec::with_capacity(total);
    for i in 0..total {
        let a = rot + i as f32 * std::f32::consts::TAU / total as f32;
        let r = if i % 2 == 0 { r_out } else { r_in };
        pts.push(point(c.x + px(a.cos() * r), c.y + px(a.sin() * r)));
    }
    poly(w, &pts, color);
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

    /// Halo elips lembut 20 lapis untuk pantulan air, nebula, cahaya lantai, atau sinar miring.
    pub fn glow_ellipse(&self, w: &mut Window, c: Point<Pixels>, rx: f32, ry: f32, col: Hsla) {
        let n = 20;
        for s in 0..n {
            let f = 1. - s as f32 / n as f32;
            let k = f * f.sqrt();
            ellipse(w, c, rx * k, ry * k, Hsla { a: col.a * 0.06, ..col });
        }
    }

    pub fn stars(&self, w: &mut Window, n: u32, maxy: f32, a: f32, salt: u32) {
        for i in 0..n {
            let (fx, fy) = (rnd(i, salt + 1), rnd(i, salt + 2).powf(1.5) * maxy);
            let tw = 0.55 + 0.45 * (self.secs * (0.6 + rnd(i, salt + 3) * 1.6) + rnd(i, salt + 4) * 6.28).sin();
            dot(w, self.p(fx, fy), 0.6 + rnd(i, salt + 5) * 1.0, Hsla { a: a * tw * self.k, ..self.star_col });
        }
    }

    /// Bintang kaya detail: variasi warna hangat/dingin halus + bintang terang berkilau silang 4-ujung.
    pub fn stars_rich(&self, w: &mut Window, n: u32, maxy: f32, a: f32, salt: u32) {
        for i in 0..n {
            let (fx, fy) = (rnd(i, salt + 1), rnd(i, salt + 2).powf(1.45) * maxy);
            let tw = 0.5 + 0.5 * (self.secs * (0.5 + rnd(i, salt + 3) * 1.5) + rnd(i, salt + 4) * 6.28).sin();
            let hue_shift = if i % 7 == 0 { 0.12 } else if i % 5 == 0 { 0.56 } else { self.star_col.h };
            let col = Hsla { h: hue_shift, a: a * tw * self.k, ..self.star_col };
            let pt = self.p(fx, fy);
            let r = 0.55 + rnd(i, salt + 5) * 1.15;
            dot(w, pt, r, col);
            if i % 11 == 0 && (fx < 0.24 || fx > 0.76 || fy < 0.24) {
                self.star_sparkle(w, pt, 3.2 + rnd(i, salt + 6) * 2.8, Hsla { a: col.a * 0.65, ..col });
            }
        }
    }

    pub fn cloud(&self, w: &mut Window, fx: f32, fy: f32, rx: f32, ry: f32, col: Hsla) {
        let c = self.p(fx, fy);
        for l in 0..5 {
            let f = 1. - l as f32 * 0.18;
            ellipse(w, c, rx * f, ry * f, Hsla { a: col.a * 0.25, ..col });
        }
    }

    /// Gugusan awan organik bertumpuk (4 puff bertingkat + highlight atas lembut).
    pub fn fluffy_cloud(&self, w: &mut Window, fx: f32, fy: f32, rx: f32, ry: f32, col: Hsla) {
        let base_a = col.a * 0.22;
        let puffs = [
            (-0.38, 0.16, 0.62, 0.68),
            (0.36, 0.18, 0.58, 0.65),
            (-0.08, -0.18, 0.72, 0.82),
            (0.16, -0.05, 0.64, 0.72),
        ];
        for (ox, oy, sx, sy) in puffs {
            let pt = point(px(self.x0 + fx * self.bw + ox * rx), px(self.y0 + fy * self.bh + oy * ry));
            for l in 0..5 {
                let f = 1. - l as f32 * 0.17;
                ellipse(w, pt, rx * sx * f, ry * sy * f, Hsla { a: base_a, ..col });
            }
        }
    }

    /// Pita kabut organik berombak halus memanjang.
    pub fn mist_band(&self, w: &mut Window, fy: f32, amp: f32, thickness: f32, speed: f32, col: Hsla, phase: f32) {
        let steps = 36;
        let mut pts = Vec::with_capacity((steps + 1) * 2);
        for s in 0..=steps {
            let fx = s as f32 / steps as f32;
            let wave = amp * (fx * 5. + self.secs * speed + phase).sin() + amp * 0.45 * (fx * 11. - self.secs * speed * 0.7).cos();
            pts.push(self.p(fx, fy + wave));
        }
        for s in (0..=steps).rev() {
            let fx = s as f32 / steps as f32;
            let wave = amp * 0.7 * (fx * 4. + self.secs * speed * 0.8 + phase + 1.2).sin();
            pts.push(self.p(fx, fy + thickness + wave));
        }
        poly(w, &pts, vgrad(clear(col), Hsla { a: col.a * 0.85, ..col }));
    }

    /// Kilau pantulan cahaya pada permukaan air (ombak/danau/pelabuhan).
    pub fn water_shimmer(&self, w: &mut Window, fx: f32, y_start: f32, y_end: f32, half_w: f32, count: u32, col: Hsla, salt: u32) {
        for i in 0..count {
            let t = i as f32 / (count.max(1) as f32);
            let fy = y_start + t * (y_end - y_start);
            let hw = half_w * (1. - t * 0.55) * (0.7 + 0.3 * (self.secs * 1.4 + i as f32 * 1.3 + rnd(i, salt)).sin());
            let dx = 0.008 * (self.secs * 1.2 + i as f32 * 1.7).sin();
            let a = col.a * (1. - t * 0.55) * (0.65 + 0.35 * (self.secs * 1.8 + i as f32).cos());
            w.paint_quad(
                fill(Bounds::new(self.p(fx + dx - hw, fy), size(px(self.bw * hw * 2.), px(1.6))), Hsla { a, ..col })
                    .corner_radii(px(1.)),
            );
        }
    }

    /// Punggungan gunung/bukit organik berlapis dari daftar koordinat (fx, fy) kiri ke kanan.
    pub fn mountain_ridge(&self, w: &mut Window, ridge: &[(f32, f32)], top_col: Hsla, bot_col: Hsla) {
        if ridge.is_empty() {
            return;
        }
        let mut pts = Vec::with_capacity(ridge.len() + 2);
        pts.push(self.p(ridge[0].0, 1.0));
        for &(fx, fy) in ridge {
            pts.push(self.p(fx, fy));
        }
        pts.push(self.p(ridge[ridge.len() - 1].0, 1.0));
        poly(w, &pts, vgrad(top_col, bot_col));
    }

    /// Bulan purnama dengan kawah organik dan halo halus.
    pub fn moon_detailed(&self, w: &mut Window, fx: f32, fy: f32, r: f32, col: Hsla, crater_col: Hsla) {
        let c = self.p(fx, fy);
        self.glow(w, c, r * 3.0, Hsla { a: col.a * 0.42, ..col });
        dot(w, c, r, col);
        for (ox, oy, cr) in [(-0.28f32, -0.18f32, 0.22f32), (0.24, 0.16, 0.17), (-0.08, 0.32, 0.13), (0.3, -0.26, 0.11)] {
            dot(w, point(c.x + px(r * ox), c.y + px(r * oy)), r * cr, crater_col);
        }
    }

    pub fn sun_orb(&self, w: &mut Window, fx: f32, fy: f32, r: f32, col: Hsla) {
        let pt = self.p(fx, fy);
        self.glow(w, pt, r * 2.8, Hsla { a: col.a * 0.55, ..col });
        dot(w, pt, r, col);
    }

    /// Titik-titik poligon bulan sabit sejati dari perpotongan dua lingkaran eksak (bebas potongan diri).
    /// Lingkaran luar pusat (0, 0) berjari-jari `r`; lingkaran pemotong bergeser `(dx, dy)` berjari-jari `r2`.
    pub(crate) fn crescent_local_points(r: f32) -> Vec<(f32, f32)> {
        let r1 = r;
        let dx = 0.42 * r;
        let dy = -0.14 * r;
        let r2 = 0.86 * r;
        let d = (dx * dx + dy * dy).sqrt();
        let (ux, uy) = (dx / d, dy / d);
        let (vx, vy) = (-uy, ux);
        let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
        let h = (r1 * r1 - a * a).max(0.0).sqrt();
        let p1 = (a * ux + h * vx, a * uy + h * vy);
        let p2 = (a * ux - h * vx, a * uy - h * vy);

        let tau = std::f32::consts::TAU;
        // Busur luar dari p1 ke p2 di sisi berlawanan dengan pusat pemotong (dot(mid, u) < 0)
        let oa1 = p1.1.atan2(p1.0);
        let oa2 = p2.1.atan2(p2.0);
        let mut d_out = (oa2 - oa1).rem_euclid(tau);
        let omid = oa1 + d_out * 0.5;
        if omid.cos() * ux + omid.sin() * uy > 0.0 {
            d_out -= tau;
        }
        // Busur dalam dari p2 kembali ke p1 yang berada DI DALAM lingkaran luar (dist(mid, 0) < r1)
        let ia2 = (p2.1 - dy).atan2(p2.0 - dx);
        let ia1 = (p1.1 - dy).atan2(p1.0 - dx);
        let mut d_in = (ia1 - ia2).rem_euclid(tau);
        let imid = ia2 + d_in * 0.5;
        let (mx, my) = (dx + imid.cos() * r2, dy + imid.sin() * r2);
        if mx * mx + my * my > r1 * r1 {
            d_in -= tau;
        }

        let n = 22usize;
        let mut out = Vec::with_capacity(n * 2);
        for i in 0..=n {
            let ang = oa1 + d_out * (i as f32 / n as f32);
            out.push((ang.cos() * r1, ang.sin() * r1));
        }
        for i in 1..n {
            let ang = ia2 + d_in * (i as f32 / n as f32);
            out.push((dx + ang.cos() * r2, dy + ang.sin() * r2));
        }
        out
    }

    /// Bulan sabit sejati (perpotongan dua lingkaran eksak) — halus, runcing di kedua ujung, bebas silang.
    pub fn crescent(&self, w: &mut Window, fx: f32, fy: f32, r: f32, col: Hsla) {
        let c = self.p(fx, fy);
        self.glow(w, c, r * 2.6, Hsla { a: col.a * 0.35, ..col });
        let pts: Vec<Point<Pixels>> = Self::crescent_local_points(r)
            .into_iter()
            .map(|(lx, ly)| point(c.x + px(lx), c.y + px(ly)))
            .collect();
        poly(w, &pts, col);
    }

    /// Posisi horizontal melingkar mulus dari `-margin` hingga `1.0 + margin` (bebas teleportasi & bebas `%` negatif).
    pub fn wrap_x(&self, offset: f32, speed: f32, margin: f32) -> f32 {
        let span = 1.0 + 2.0 * margin;
        (offset + self.secs * speed).rem_euclid(span) - margin
    }

    /// Gugusan awan organik yang melintas mulus satu arah dari luar kiri ke luar kanan (atau sebaliknya).
    pub fn cloud_drift(&self, w: &mut Window, offset: f32, fy: f32, speed: f32, rx: f32, ry: f32, col: Hsla) {
        let margin = (rx / self.bw.max(1.0)) * 1.45 + 0.06;
        let fx = self.wrap_x(offset, speed, margin);
        self.fluffy_cloud(w, fx, fy, rx, ry, col);
    }

    /// Kawanan burung terbang mulus melintasi langit dengan fase kepakan berbeda dan wrap di luar layar.
    pub fn birds_flock(&self, w: &mut Window, count: u32, y_base: f32, speed: f32, dir: f32, sz: f32, col: Hsla, salt: u32) {
        let v = speed.abs() * if dir >= 0.0 { 1.0 } else { -1.0 };
        let lead = self.wrap_x(rnd(salt, 11) * 1.2, v, 0.14);
        for i in 0..count {
            let fi = i as f32;
            let dx = -dir.signum() * fi * (0.022 + rnd(i, salt + 1) * 0.014);
            let dy = (rnd(i, salt + 2) - 0.5) * 0.048 + 0.008 * (self.secs * 1.1 + fi * 1.3).sin();
            let fx = (lead + dx + 0.14).rem_euclid(1.28) - 0.14;
            let fy = y_base + dy;
            let flap = 0.25 + 0.35 * (self.secs * (3.6 + rnd(i, salt + 3) * 1.4) + fi * 1.5).sin();
            let s = sz * (0.8 + rnd(i, salt + 4) * 0.4);
            self.bird(w, fx, fy, s, flap, col);
        }
    }

    /// Perahu layar realistis dengan lambung, tiang, layar utama + jib menghadap arah gerak (`dir`), dan riak air.
    pub fn sailboat(&self, w: &mut Window, fx: f32, fy: f32, sc: f32, dir: f32, hull: Hsla, sail: Hsla, phase: f32) {
        let d = if dir >= 0.0 { 1.0 } else { -1.0 };
        let bob = 0.003 * (self.secs * 1.5 + phase).sin();
        let c = self.p(fx, fy + bob);
        let u = sc;
        // Riak air di bawah lambung
        w.paint_quad(
            fill(Bounds::new(point(c.x - px(u * 1.45), c.y + px(u * 0.34)), size(px(u * 2.9), px(1.5))), Hsla { a: sail.a * 0.45, ..sail })
                .corner_radii(px(1.0)),
        );
        // Lambung perahu
        poly(
            w,
            &[
                point(c.x - px(u * 1.15 * d), c.y - px(u * 0.02)),
                point(c.x + px(u * 1.32 * d), c.y - px(u * 0.08)),
                point(c.x + px(u * 0.85 * d), c.y + px(u * 0.34)),
                point(c.x - px(u * 0.92 * d), c.y + px(u * 0.34)),
            ],
            hull,
        );
        // Tiang layar
        let mut mast = PathBuilder::stroke(px((u * 0.1).max(1.2)));
        mast.move_to(point(c.x, c.y));
        mast.line_to(point(c.x, c.y - px(u * 1.95)));
        if let Ok(path) = mast.build() {
            w.paint_path(path, hull);
        }
        // Layar utama (belakang tiang) + layar jib (depan tiang menghadap arah gerak)
        poly(
            w,
            &[
                point(c.x - px(u * 0.06 * d), c.y - px(u * 1.88)),
                point(c.x - px(u * 0.06 * d), c.y - px(u * 0.16)),
                point(c.x - px(u * 1.05 * d), c.y - px(u * 0.22)),
            ],
            sail,
        );
        poly(
            w,
            &[
                point(c.x + px(u * 0.06 * d), c.y - px(u * 1.65)),
                point(c.x + px(u * 0.06 * d), c.y - px(u * 0.18)),
                point(c.x + px(u * 1.02 * d), c.y - px(u * 0.2)),
            ],
            Hsla { a: sail.a * 0.84, ..sail },
        );
    }

    /// Bintang jatuh berkala dengan ekor bercahaya mulus (untuk langit malam & luar angkasa).
    pub fn shooting_star(&self, w: &mut Window, period: f32, col: Hsla, salt: u32) {
        let t = self.secs + rnd(salt, 2) * period;
        let cyc = (t / period).floor() as u32;
        let ph = (t % period) / period;
        if ph < 0.14 {
            let s = ph / 0.14;
            let seed = cyc.wrapping_mul(17).wrapping_add(salt);
            let dir = if seed % 3 == 0 { -1.0 } else { 1.0 };
            let sx = if dir > 0.0 { 0.08 + rnd(seed, 3) * 0.56 } else { 0.36 + rnd(seed, 3) * 0.56 };
            let sy = 0.04 + rnd(seed, 4) * 0.22;
            let hx = sx + dir * s * 0.22;
            let hy = sy + s * 0.11;
            let head = self.p(hx, hy);
            let tail = self.p(hx - dir * 0.075 * (1.0 - s * 0.3), hy - 0.038 * (1.0 - s * 0.3));
            let fade = (s * 4.0).min(1.0) * (1.0 - s).powf(0.8);
            let mut pb = PathBuilder::stroke(px(1.5));
            pb.move_to(tail);
            pb.line_to(head);
            if let Ok(path) = pb.build() {
                w.paint_path(path, Hsla { a: col.a * 0.72 * fade, ..col });
            }
            dot(w, head, 1.8 * fade.max(0.2), Hsla { a: col.a * fade, ..col });
        }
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
        self.pine_detailed(w, fx, hgt, col, None);
    }

    /// Pohon cemara berlapis 4 tingkat dengan batang dan opsional aksen salju/highlight di ujung dahan.
    pub fn pine_detailed(&self, w: &mut Window, fx: f32, hgt: f32, col: Hsla, snow: Option<Hsla>) {
        // batang pendek di dasar
        let trunk = Hsla { l: (col.l * 0.7).clamp(0.1, 0.8), a: col.a * 0.9, ..col };
        w.paint_quad(fill(Bounds::new(self.p(fx - 0.004, 1. - hgt * 0.16), size(px(self.bw * 0.008), px(self.bh * hgt * 0.16))), trunk));
        for t in 0..4 {
            let tf = t as f32;
            let ty = 1. - hgt + tf * hgt * 0.21;
            let wd = 0.017 + tf * 0.01;
            let bot = ty + hgt * 0.34;
            poly(
                w,
                &[
                    self.p(fx, ty),
                    self.p(fx - wd, bot),
                    self.p(fx - wd * 0.45, bot - hgt * 0.03),
                    self.p(fx, bot + hgt * 0.015),
                    self.p(fx + wd * 0.45, bot - hgt * 0.03),
                    self.p(fx + wd, bot),
                ],
                vgrad(col, Hsla { a: col.a * 0.78, ..col }),
            );
            if let Some(sn) = snow {
                let sw = wd * 0.62;
                let sb = ty + hgt * 0.14;
                poly(w, &[self.p(fx, ty), self.p(fx - sw, sb), self.p(fx, sb - hgt * 0.025), self.p(fx + sw, sb)], sn);
            }
        }
    }

    pub fn tree(&self, w: &mut Window, fx: f32, hgt: f32, trunk: Hsla, canopy: Hsla, salt: u32) {
        // batang meruncing + 2 cabang Y
        poly(w, &[self.p(fx - 0.007, 1.0), self.p(fx - 0.003, 1.0 - hgt * 0.72), self.p(fx + 0.003, 1.0 - hgt * 0.72), self.p(fx + 0.007, 1.0)], trunk);
        let mut pb = PathBuilder::stroke(px(2.8));
        pb.move_to(self.p(fx, 1.0 - hgt * 0.56));
        pb.line_to(self.p(fx - 0.022, 1.0 - hgt * 0.75));
        pb.move_to(self.p(fx, 1.0 - hgt * 0.62));
        pb.line_to(self.p(fx + 0.024, 1.0 - hgt * 0.78));
        if let Ok(path) = pb.build() {
            w.paint_path(path, trunk);
        }
        let cy = 1.0 - hgt * 0.8;
        let shade = Hsla { l: (canopy.l * 0.82).clamp(0.1, 0.9), ..canopy };
        let hi = Hsla { l: (canopy.l * 1.18).min(0.92), a: canopy.a * 0.85, ..canopy };
        for i in 0..6u32 {
            let ox = (rnd(i, salt + 1) - 0.5) * 0.068;
            let oy = (rnd(i, salt + 2) - 0.5) * 0.058;
            let col = if oy > 0.008 { shade } else if oy < -0.012 { hi } else { canopy };
            self.cloud(w, fx + ox, cy + oy, self.bw * (0.044 + rnd(i, salt + 3) * 0.022), self.bh * (0.036 + rnd(i, salt + 4) * 0.016), col);
        }
    }

    pub fn palm(&self, w: &mut Window, fx: f32, lean: f32, hgt: f32, trunk: Hsla, frond: Hsla) {
        let base = self.p(fx, 0.99);
        let top = self.p(fx + lean, 1.0 - hgt);
        let ctrl = self.p(fx + lean * 0.25, 1.0 - hgt * 0.55);
        // batang melengkung meruncing (poligon ruas)
        let segs = 10;
        let mut left_pts = Vec::with_capacity(segs + 1);
        let mut right_pts = Vec::with_capacity(segs + 1);
        for s in 0..=segs {
            let t = s as f32 / segs as f32;
            let omt = 1. - t;
            let px_f = omt * omt * f32::from(base.x) + 2. * omt * t * f32::from(ctrl.x) + t * t * f32::from(top.x);
            let py_f = omt * omt * f32::from(base.y) + 2. * omt * t * f32::from(ctrl.y) + t * t * f32::from(top.y);
            let half_w = 5.5 - t * 2.7;
            left_pts.push(point(px(px_f - half_w), px(py_f)));
            right_pts.push(point(px(px_f + half_w), px(py_f)));
        }
        left_pts.extend(right_pts.into_iter().rev());
        poly(w, &left_pts, vgrad(trunk, Hsla { a: trunk.a * 0.65, ..trunk }));
        // 3 buah kelapa di mahkota
        let nut = Hsla { l: (trunk.l * 0.78).clamp(0.1, 0.8), ..trunk };
        dot(w, point(top.x - px(4.), top.y + px(5.)), 3.6, nut);
        dot(w, point(top.x + px(4.), top.y + px(5.)), 3.6, nut);
        dot(w, point(top.x, top.y + px(8.)), 3.4, nut);
        // 8 pelepah melengkung ganda yang bergoyang pelan
        for j in 0..8 {
            let a = -3.0 + j as f32 * 0.46 + 0.045 * (self.secs * 0.9 + j as f32 * 0.7).sin();
            let len = self.m * (0.095 + (j % 2) as f32 * 0.025);
            let tip = point(top.x + px(a.cos() * len), top.y + px(a.sin() * len * 0.55 + len * 0.28));
            let c1 = point(top.x + px(a.cos() * len * 0.48), top.y + px(a.sin() * len * 0.45 - 12.));
            let mut pb = PathBuilder::stroke(px(4.2));
            pb.move_to(top);
            pb.curve_to(tip, c1);
            if let Ok(path) = pb.build() {
                w.paint_path(path, frond);
            }
            // helai daun tipis menjuntai dari pelepah
            let mut pb2 = PathBuilder::stroke(px(1.4));
            for k in 1..=4 {
                let u = k as f32 / 5.;
                let lx = f32::from(top.x) + (f32::from(tip.x) - f32::from(top.x)) * u;
                let ly = f32::from(top.y) + (f32::from(tip.y) - f32::from(top.y)) * u - (1. - u) * u * 16.;
                pb2.move_to(point(px(lx), px(ly)));
                pb2.line_to(point(px(lx + a.cos() * 4.), px(ly + 8.)));
            }
            if let Ok(path) = pb2.build() {
                w.paint_path(path, Hsla { a: frond.a * 0.75, ..frond });
            }
        }
    }

    /// Semak pakis/tumbuhan bertangkai melengkung dengan anak-daun berpasangan.
    pub fn fern(&self, w: &mut Window, fx: f32, fy: f32, dir: f32, len: f32, col: Hsla, phase: f32) {
        let sway = 0.008 * (self.secs * 0.85 + phase).sin();
        let root = self.p(fx, fy);
        let tip = self.p(fx + dir * len + sway, fy - len * 0.65);
        let ctrl = self.p(fx + dir * len * 0.35, fy - len * 0.55);
        let mut pb = PathBuilder::stroke(px(2.2));
        pb.move_to(root);
        pb.curve_to(tip, ctrl);
        if let Ok(path) = pb.build() {
            w.paint_path(path, col);
        }
        for i in 1..=6 {
            let t = i as f32 / 7.;
            let omt = 1. - t;
            let sx = omt * omt * f32::from(root.x) + 2. * omt * t * f32::from(ctrl.x) + t * t * f32::from(tip.x);
            let sy = omt * omt * f32::from(root.y) + 2. * omt * t * f32::from(ctrl.y) + t * t * f32::from(tip.y);
            let sz = (1. - t * 0.55) * 9.5;
            rot_ellipse(w, point(px(sx + dir * 2.), px(sy - sz * 0.5)), sz, sz * 0.36, -0.7 * dir, col);
            rot_ellipse(w, point(px(sx - dir * 1.), px(sy + sz * 0.45)), sz * 0.85, sz * 0.34, 0.5 * dir, Hsla { a: col.a * 0.85, ..col });
        }
    }

    pub fn hill(&self, w: &mut Window, cx: f32, rx: f32, ry: f32, col: Hsla) {
        ellipse(w, self.p(cx, 1.02), self.bw * rx, self.bh * ry, vgrad(col, Hsla { a: col.a * 0.2, ..col }));
    }

    pub fn peak(&self, w: &mut Window, cx: f32, half: f32, top: f32, rock: Hsla, snow: Option<Hsla>) {
        // sisi terang & sisi bayangan untuk kedalaman 3D
        poly(w, &[self.p(cx - half, 1.0), self.p(cx, top), self.p(cx + half, 1.0)], vgrad(rock, Hsla { a: rock.a * 0.15, ..rock }));
        let shade = Hsla { l: (rock.l * 0.72).clamp(0.08, 0.85), a: rock.a * 0.65, ..rock };
        poly(w, &[self.p(cx, top), self.p(cx + half * 0.14, (top + 1.0) * 0.55), self.p(cx + half, 1.0), self.p(cx, 1.0)], vgrad(shade, clear(shade)));
        if let Some(sn) = snow {
            let cap = top + (1.0 - top) * 0.24;
            let hw = half * 0.24;
            poly(w, &[self.p(cx, top), self.p(cx - hw, cap), self.p(cx - hw * 0.35, cap + 0.022), self.p(cx, cap - 0.005), self.p(cx + hw * 0.35, cap + 0.022), self.p(cx + hw, cap)], sn);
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

    /// Lentera/lampion rinci: tali dari tepi atas (`0.0`), tutup logam, rusuk melengkung, inti cahaya, dan 3 rumbai.
    pub fn lantern(&self, w: &mut Window, fx: f32, fy: f32, sz: f32, body: Hsla, glow_col: Hsla, phase: f32) {
        self.lantern_from(w, fx, fy, 0.0, sz, body, glow_col, phase);
    }

    /// Lentera/lampion rinci dengan titik gantung eksplisit `anchor_y` (dahan/atap/kabel, bukan selalu langit atas).
    pub fn lantern_from(&self, w: &mut Window, fx: f32, fy: f32, anchor_y: f32, sz: f32, body: Hsla, glow_col: Hsla, phase: f32) {
        let sw = 0.008 * (self.secs * 0.9 + phase).sin();
        let top = self.p(fx, anchor_y);
        let c = self.p(fx + sw, fy);
        let cap_col = Hsla { h: 0.12, s: 0.78, l: if self.dark { 0.62 } else { 0.45 }, a: (body.a * 1.15).min(0.85) };
        let mut pb = PathBuilder::stroke(px(1.2));
        pb.move_to(top);
        pb.line_to(point(c.x, c.y - px(sz * 1.05)));
        if let Ok(path) = pb.build() {
            w.paint_path(path, cap_col);
        }
        self.glow(w, c, sz * 2.8, glow_col);
        ellipse(w, c, sz * 0.76, sz, vgrad(body, Hsla { l: (body.l * 0.76).clamp(0.15, 0.85), ..body }));
        // inti cahaya hangat di tengah lentera
        ellipse(w, c, sz * 0.42, sz * 0.68, Hsla { a: (glow_col.a * 0.85).min(0.65), ..glow_col });
        // rusuk lentera melengkung
        let mut rib = PathBuilder::stroke(px(1.));
        for r_dir in [-1.0f32, 1.0] {
            rib.move_to(point(c.x, c.y - px(sz * 0.96)));
            rib.curve_to(point(c.x, c.y + px(sz * 0.96)), point(c.x + px(r_dir * sz * 0.65), c.y));
        }
        if let Ok(path) = rib.build() {
            w.paint_path(path, Hsla { a: cap_col.a * 0.6, ..cap_col });
        }
        // tutup atas & bawah
        w.paint_quad(fill(Bounds::new(point(c.x - px(sz * 0.36), c.y - px(sz * 1.08)), size(px(sz * 0.72), px(sz * 0.18))), cap_col).corner_radii(px(2.)));
        w.paint_quad(fill(Bounds::new(point(c.x - px(sz * 0.32), c.y + px(sz * 0.9)), size(px(sz * 0.64), px(sz * 0.18))), cap_col).corner_radii(px(2.)));
        // 3 helai rumbai bawah bergoyang
        let mut tas = PathBuilder::stroke(px(1.5));
        for j in -1..=1 {
            let jf = j as f32;
            tas.move_to(point(c.x + px(jf * sz * 0.14), c.y + px(sz * 1.06)));
            tas.curve_to(
                point(c.x + px(jf * sz * 0.22 + sw * 140.), c.y + px(sz * (1.72 - jf.abs() * 0.12))),
                point(c.x + px(jf * sz * 0.16 + sw * 60.), c.y + px(sz * 1.38)),
            );
        }
        if let Ok(path) = tas.build() {
            w.paint_path(path, cap_col);
        }
    }

    /// Ketupat rinci dengan ikatan pucuk, 2 sisi terang-gelap, anyaman silang 3×3, dan pita ekor melengkung.
    pub fn ketupat(&self, w: &mut Window, fx: f32, fy: f32, sz: f32, c1: Hsla, c2: Hsla, phase: f32) {
        let sw = 0.007 * (self.secs * 1.0 + phase).sin();
        let pt = self.p(fx + sw, fy);
        let mut pb = PathBuilder::stroke(px(1.3));
        pb.move_to(self.p(fx, 0.));
        pb.line_to(point(pt.x, pt.y - px(sz)));
        if let Ok(path) = pb.build() {
            w.paint_path(path, c1);
        }
        let top = point(pt.x, pt.y - px(sz));
        let right = point(pt.x + px(sz * 0.88), pt.y);
        let bot = point(pt.x, pt.y + px(sz));
        let left = point(pt.x - px(sz * 0.88), pt.y);
        poly(w, &[top, right, bot, left], vgrad(c1, Hsla { l: (c1.l * 0.82).clamp(0.15, 0.85), ..c1 }));
        // sisi kanan sedikit lebih hangat/terang
        poly(w, &[top, right, bot, pt], Hsla { a: c2.a * 0.22, ..c2 });
        // anyaman silang 3×3
        let mut weave = PathBuilder::stroke(px(1.3));
        for step in [-0.36f32, 0.0, 0.36] {
            let ox = sz * 0.44 * step;
            let oy = sz * 0.5 * step;
            weave.move_to(point(pt.x - px(sz * 0.44) + px(ox), pt.y - px(sz * 0.5) - px(oy)));
            weave.line_to(point(pt.x + px(sz * 0.44) + px(ox), pt.y + px(sz * 0.5) - px(oy)));
            weave.move_to(point(pt.x + px(sz * 0.44) - px(ox), pt.y - px(sz * 0.5) - px(oy)));
            weave.line_to(point(pt.x - px(sz * 0.44) - px(ox), pt.y + px(sz * 0.5) - px(oy)));
        }
        // dua pita janur melengkung di bawah
        weave.move_to(bot);
        weave.curve_to(point(pt.x - px(sz * 0.38 - sw * 90.), pt.y + px(sz * 1.65)), point(pt.x - px(sz * 0.12), pt.y + px(sz * 1.32)));
        weave.move_to(bot);
        weave.curve_to(point(pt.x + px(sz * 0.38 + sw * 90.), pt.y + px(sz * 1.65)), point(pt.x + px(sz * 0.12), pt.y + px(sz * 1.32)));
        if let Ok(path) = weave.build() {
            w.paint_path(path, c2);
        }
    }

    /// Siluet kubah masjid/arsitektur lengkap dengan puncak lancip, sabit kecil, dan deretan jendela lengkung bercahaya.
    pub fn dome_sil(&self, w: &mut Window, cx: f32, base_y: f32, wf: f32, hf: f32, col: Hsla) {
        let r_x = self.bw * wf * 0.48;
        let r_y = self.bh * hf * 0.58;
        let dome_cy = base_y - hf * 0.38;
        // kubah utama + punuk puncak (kubah bawang halus)
        ellipse(w, self.p(cx, dome_cy), r_x, r_y, vgrad(col, Hsla { a: col.a * 0.72, ..col }));
        poly(w, &[self.p(cx - wf * 0.14, dome_cy - hf * 0.42), self.p(cx, dome_cy - hf * 0.74), self.p(cx + wf * 0.14, dome_cy - hf * 0.42)], col);
        // badan bangunan di bawah kubah
        w.paint_quad(fill(Bounds::new(self.p(cx - wf * 0.54, dome_cy), size(px(self.bw * wf * 1.08), px(self.bh * hf * 0.42))), vgrad(col, clear(col))));
        // lis sabuk kubah
        w.paint_quad(fill(Bounds::new(self.p(cx - wf * 0.56, dome_cy - 0.005), size(px(self.bw * wf * 1.12), px(3.))), Hsla { l: (col.l * 1.25).min(0.88), ..col }));
        // 3 jendela lengkung bercahaya lembut di badan masjid
        let lit = hsla(0.12, 0.85, if self.dark { 0.72 } else { 0.62 }, 0.38 * self.k);
        for j in -1..=1 {
            let jx = cx + j as f32 * wf * 0.28;
            let jy = dome_cy + hf * 0.12;
            ellipse(w, self.p(jx, jy), self.bw * wf * 0.065, self.bh * hf * 0.08, lit);
            w.paint_quad(fill(Bounds::new(self.p(jx - wf * 0.065, jy), size(px(self.bw * wf * 0.13), px(self.bh * hf * 0.16))), vgrad(lit, clear(lit))));
        }
        // ujung tiang finial
        poly(w, &[self.p(cx - 0.005, dome_cy - hf * 0.68), self.p(cx, dome_cy - hf * 0.92), self.p(cx + 0.005, dome_cy - hf * 0.68)], col);
    }

    /// Atap pagoda rinci dengan ujung melengkung naik (eaves), pilar tipis, dan balok penyangga.
    pub fn pagoda_roof(&self, w: &mut Window, cx: f32, fy: f32, wf: f32, hf: f32, col: Hsla) {
        let wall = Hsla { l: (col.l * 0.85).clamp(0.15, 0.85), a: col.a * 0.82, ..col };
        // pilar & badan lantai di bawah atap
        w.paint_quad(fill(Bounds::new(self.p(cx - wf * 0.34, fy), size(px(self.bw * wf * 0.68), px(self.bh * hf * 0.75))), vgrad(wall, clear(wall))));
        // atap melengkung dengan ujung mencuat
        poly(w, &[
            self.p(cx - wf * 0.62, fy - hf * 0.26),
            self.p(cx - wf * 0.36, fy - hf * 0.55),
            self.p(cx - wf * 0.28, fy - hf),
            self.p(cx + wf * 0.28, fy - hf),
            self.p(cx + wf * 0.36, fy - hf * 0.55),
            self.p(cx + wf * 0.62, fy - hf * 0.26),
            self.p(cx + wf * 0.44, fy),
            self.p(cx - wf * 0.44, fy),
        ], vgrad(col, Hsla { l: (col.l * 0.75).clamp(0.12, 0.85), ..col }));
    }

    /// Bendera segitiga pesta (bunting) menggantung pada tali lengkung di bagian atas.
    pub fn bunting(&self, w: &mut Window, x0: f32, x1: f32, y0: f32, dip: f32, count: u32, colors: &[Hsla]) {
        if colors.is_empty() || count == 0 {
            return;
        }
        let wire = hsla(0., 0., if self.dark { 0.65 } else { 0.35 }, 0.32 * self.k);
        let mut pb = PathBuilder::stroke(px(1.2));
        pb.move_to(self.p(x0, y0));
        pb.curve_to(self.p(x1, y0), self.p((x0 + x1) * 0.5, y0 + dip * 2.));
        if let Ok(path) = pb.build() {
            w.paint_path(path, wire);
        }
        for i in 0..count {
            let t0 = i as f32 / count as f32;
            let t1 = (i + 1) as f32 / count as f32;
            let tm = (t0 + t1) * 0.5;
            let fx0 = x0 + (x1 - x0) * t0;
            let fx1 = x0 + (x1 - x0) * t1;
            let fxm = x0 + (x1 - x0) * tm;
            let fy0 = y0 + dip * 4. * t0 * (1. - t0);
            let fy1 = y0 + dip * 4. * t1 * (1. - t1);
            let fym = y0 + dip * 4. * tm * (1. - tm);
            let sway = 0.004 * (self.secs * 1.4 + i as f32 * 0.8).sin();
            poly(
                w,
                &[self.p(fx0 + 0.002, fy0), self.p(fx1 - 0.002, fy1), self.p(fxm + sway, fym + 0.036)],
                colors[i as usize % colors.len()],
            );
        }
    }

    /// Jendela lengkung gotik/klasik untuk kastil, perpustakaan, masjid, atau kota tua.
    pub fn arch_window(&self, w: &mut Window, fx: f32, fy: f32, wf: f32, hf: f32, top_col: Hsla, bot_col: Hsla, frame: Hsla) {
        let cx = fx + wf * 0.5;
        let arch_h = hf * 0.32;
        let rx = self.bw * wf * 0.5;
        let ry = self.bh * arch_h;
        ellipse(w, self.p(cx, fy + arch_h), rx, ry, top_col);
        w.paint_quad(fill(Bounds::new(self.p(fx, fy + arch_h), size(px(self.bw * wf), px(self.bh * (hf - arch_h)))), vgrad(top_col, bot_col)));
        // bingkai luar + palang mullion
        arc_stroke(w, self.p(cx, fy + arch_h), rx, ry, std::f32::consts::PI, std::f32::consts::TAU, 0., 2.2, frame);
        let mut pb = PathBuilder::stroke(px(2.));
        pb.move_to(self.p(fx, fy + arch_h));
        pb.line_to(self.p(fx, fy + hf));
        pb.line_to(self.p(fx + wf, fy + hf));
        pb.line_to(self.p(fx + wf, fy + arch_h));
        pb.move_to(self.p(cx, fy));
        pb.line_to(self.p(cx, fy + hf));
        pb.move_to(self.p(fx, fy + hf * 0.58));
        pb.line_to(self.p(fx + wf, fy + hf * 0.58));
        if let Ok(path) = pb.build() {
            w.paint_path(path, frame);
        }
    }

    /// Letupan kembang api halus berlapis (inti + 2 cincin percik + gravitasi).
    pub fn firework_burst(&self, w: &mut Window, cx: f32, cy: f32, rad: f32, s: f32, fade: f32, col: Hsla, seed: u32) {
        let c0 = self.p(cx, cy);
        self.glow(w, c0, rad * 0.9, Hsla { a: 0.16 * fade * self.k, ..col });
        let core_col = Hsla { l: (col.l + 0.18).min(0.95), a: 0.8 * fade * self.k, ..col };
        for j in 0..22u32 {
            let ang = j as f32 / 22. * std::f32::consts::TAU + rnd(seed, 64);
            let fall = s * s * self.bh * 0.045;
            let p_out = point(c0.x + px(ang.cos() * rad), c0.y + px(ang.sin() * rad + fall));
            let p_in = point(c0.x + px(ang.cos() * rad * 0.62), c0.y + px(ang.sin() * rad * 0.62 + fall * 0.65));
            dot(w, p_out, 1.6, Hsla { a: 0.72 * fade * self.k, ..col });
            if j % 2 == 0 {
                dot(w, p_in, 1.2, core_col);
            }
        }
    }

    /// Kepulan asap organik naik membesar dan memudar lembut.
    pub fn smoke_plume(&self, w: &mut Window, fx: f32, fy: f32, drift_x: f32, height: f32, count: u32, col: Hsla, speed: f32, salt: u32) {
        for i in 0..count {
            let ph = (self.secs * speed + i as f32 / count.max(1) as f32 + rnd(i, salt) * 0.08) % 1.0;
            let sway = 0.012 * (self.secs * 0.8 + ph * 5. + i as f32).sin();
            let px_f = fx + drift_x * ph + sway * ph;
            let py_f = fy - height * ph;
            let fade = (1. - ph).powf(1.3) * (ph * 6.).min(1.);
            self.cloud(w, px_f, py_f, self.bw * (0.014 + ph * 0.042), self.bh * (0.01 + ph * 0.025), Hsla { a: col.a * fade, ..col });
        }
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
            // Sebagian besar di tepi kiri/kanan; sebagian melintas lembut di sepertiga atas tanpa putus mendadak
            let fx = if raw < 0.44 {
                raw * 0.48
            } else if raw > 0.56 {
                0.79 + (raw - 0.56) * 0.48
            } else {
                raw
            };
            let spd = 0.035 + rnd(i, salt + 1) * 0.045;
            let fy = (rnd(i, salt + 2) + self.secs * spd).rem_euclid(1.08) - 0.04;
            // Memudar halus saat mendekati kolom baca tengah (bukan menghilang mendadak dalam 1 frame)
            let center_fade = if fx > 0.22 && fx < 0.78 {
                ((0.26 - fy) / 0.10).clamp(0.0, 1.0)
            } else {
                1.0
            };
            if center_fade <= 0.01 {
                continue;
            }
            let col = hsla(rnd(i, salt + 4), 0.82, if self.dark { 0.65 } else { 0.55 }, 0.5 * center_fade * self.k);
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

    /// Berkas sinar menyebar logis dari titik sumber `(ox, oy)` (matahari atau jendela) ke arah `(dx, dy)`.
    pub fn rays_from(&self, w: &mut Window, ox: f32, oy: f32, dx: f32, dy: f32, count: u32, spread: f32, col: Hsla) {
        let base_ang = dy.atan2(dx);
        let len = (dx * dx + dy * dy).sqrt();
        for i in 0..count {
            let t = if count <= 1 { 0.0 } else { i as f32 / (count - 1) as f32 - 0.5 };
            let ang = base_ang + t * spread + 0.02 * (self.secs * 0.28 + i as f32).sin();
            let half = 0.065;
            let a0 = ang - half;
            let a1 = ang + half;
            let p1 = self.p(ox + a0.cos() * len, oy + a0.sin() * len);
            let p2 = self.p(ox + a1.cos() * len, oy + a1.sin() * len);
            poly(w, &[self.p(ox, oy), p1, p2], agrad(ang.to_degrees() + 90.0, col, clear(col)));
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
            // atap parapet / ruang mesin & antena menara di gedung tepi
            if edge > 0.35 && rnd(i, 925) < 0.55 {
                let rw = wd * 0.45;
                w.paint_quad(fill(Bounds::new(self.p(x + wd * 0.28, 1. - ht - 0.014), size(px(self.bw * rw), px(self.bh * 0.014))), col_base));
            }
            if edge > 0.45 && rnd(i, 926) < 0.4 {
                let ax = x + wd * 0.5;
                let top_y = 1. - ht - 0.055;
                let mut pb = PathBuilder::stroke(px(1.2));
                pb.move_to(self.p(ax, 1. - ht));
                pb.line_to(self.p(ax, top_y));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, col_base);
                }
                let blink = 0.35 + 0.65 * ((self.secs * 1.8 + i as f32).sin() * 0.5 + 0.5);
                let red = hsla(0.0, 0.9, 0.6, 0.65 * blink * self.k);
                dot(w, self.p(ax, top_y), 2.0, red);
            }
            if neon && edge > 0.35 {
                let nc = hsla(if i % 2 == 0 { 0.52 } else { 0.88 }, 0.9, 0.65, 0.5 * self.k);
                w.paint_quad(fill(Bounds::new(self.p(x, 1. - ht), size(px(self.bw * wd), px(2.))), nc));
            }
            let rows = (ht * self.bh / 15.) as u32;
            let cols = (wd * self.bw / 13.) as u32;
            for r in 0..rows.min(16) {
                for c_i in 0..cols.min(5) {
                    let s = i * 971 + r * 29 + c_i;
                    if rnd(s, 923) < 0.34 {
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
        // kilau kaca diagonal samar
        poly(w, &[self.p(wx + ww * 0.12, wy), self.p(wx + ww * 0.28, wy), self.p(wx, wy + wh * 0.42), self.p(wx, wy + wh * 0.22)], hsla(0.55, 0.2, 0.98, 0.08 * self.k));
        w.paint_quad(fill(wb, gpui::transparent_black()).corner_radii(px(6.)).border_widths(px(3.)).border_color(frame));
        w.paint_quad(fill(Bounds::new(self.p(wx + ww * 0.5, wy), size(px(2.), px(self.bh * wh))), frame));
        w.paint_quad(fill(Bounds::new(self.p(wx, wy + wh * 0.5), size(px(self.bw * ww), px(2.))), frame));
        // ambang kusen bawah & rel tirai atas
        w.paint_quad(fill(Bounds::new(self.p(wx - 0.012, wy + wh), size(px(self.bw * (ww + 0.024)), px(5.))), frame).corner_radii(px(2.)));
        w.paint_quad(fill(Bounds::new(self.p(wx - 0.022, wy - 0.016), size(px(self.bw * (ww + 0.044)), px(3.))), frame).corner_radii(px(1.5)));
        let sw = 0.004 * (self.secs * 0.6).sin();
        poly(w, &[self.p(wx - 0.015, wy - 0.015), self.p(wx + 0.028, wy - 0.015), self.p(wx + 0.006 + sw, wy + wh + 0.03), self.p(wx - 0.022, wy + wh + 0.03)], curtain);
        poly(w, &[self.p(wx + ww - 0.028, wy - 0.015), self.p(wx + ww + 0.015, wy - 0.015), self.p(wx + ww + 0.022, wy + wh + 0.03), self.p(wx + ww - 0.006 + sw, wy + wh + 0.03)], curtain);
    }

    pub fn balloon(&self, w: &mut Window, fx: f32, fy: f32, rx: f32, ry: f32, col: Hsla, str_col: Hsla) {
        let pt = self.p(fx, fy);
        ellipse(w, pt, rx, ry, vgrad(Hsla { l: (col.l * 1.15).min(0.92), ..col }, col));
        // kilau cahaya di kiri atas balon
        rot_ellipse(w, point(pt.x - px(rx * 0.32), pt.y - px(ry * 0.34)), rx * 0.22, ry * 0.12, -0.5, hsla(0., 0., 1., 0.35 * self.k));
        // simpul balon di bawah
        poly(w, &[point(pt.x, pt.y + px(ry * 0.96)), point(pt.x - px(3.5), pt.y + px(ry + 4.)), point(pt.x + px(3.5), pt.y + px(ry + 4.))], col);
        let mut pb = PathBuilder::stroke(px(1.2));
        pb.move_to(point(pt.x, pt.y + px(ry + 3.)));
        pb.curve_to(point(pt.x + px(5. * (self.secs + fx * 10.).sin()), pt.y + px(ry * 2.5)), point(pt.x - px(4.), pt.y + px(ry * 1.75)));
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
            // Tambahan satelit kecil melintas halus, awan tipis malam, dan kunang-kunang di tepi bawah
            ctx.shooting_star(w, 11.0, star_col, 19);
            let sat_x = ctx.wrap_x(0.32, 0.016, 0.05);
            let sat_y = 0.24 - 0.06 * sat_x;
            dot(w, p(sat_x, sat_y), 1.4, Hsla { a: 0.62 * k, ..star_col });
            ctx.cloud_drift(w, 0.22, 0.28, 0.0045, bw * 0.11, bh * 0.025, hsla(0.64, 0.35, if dark { 0.55 } else { 0.78 }, 0.14 * k));
            ctx.fireflies(w, 10, 0.82, 0.96, hsla(0.16, 0.9, 0.72, 0.55 * k), 14);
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
            // Pohon cemara kutub berakar di tepi + butiran cahaya salju lembut + bintang jatuh
            let pine_a = hsla(0.55, 0.32, if dark { 0.16 } else { 0.34 }, 0.42 * k);
            for (fx, h) in [(0.04f32, 0.18f32), (0.095, 0.13), (0.91, 0.14), (0.965, 0.2)] {
                ctx.pine_detailed(w, fx, h, pine_a, None);
            }
            ctx.shooting_star(w, 13.0, hsla(0.45, 0.8, 0.85, 0.7 * k), 27);
            ctx.falling(w, 18, 0.02, 0.025, 0.9, 1.1, 0.012, hsla(0.48, 0.4, 0.92, 0.35 * k), 28);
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
            // Awan tipis melintas mulus di sekitar Fuji, kabut lembah, dan kawanan bangau
            let cl_f = hsla(0.58, 0.25, if dark { 0.72 } else { 0.98 }, if dark { 0.14 } else { 0.24 });
            ctx.cloud_drift(w, 0.18, 0.22, 0.0045, bw * 0.11, bh * 0.024, cl_f);
            ctx.cloud_drift(w, 0.68, 0.34, 0.0032, bw * 0.09, bh * 0.02, Hsla { a: cl_f.a * 0.8, ..cl_f });
            ctx.mist_band(w, 0.86, 0.01, 0.055, 0.18, hsla(0.58, 0.25, if dark { 0.76 } else { 0.96 }, 0.12 * k), 0.7);
            ctx.birds_flock(w, 4, 0.26, 0.014, 1.0, 6.2, Hsla { a: 0.48 * k, ..star_col }, 33);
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
            // Awan senja melintas, kawanan burung terbang mulus, dan perahu layar di cakrawala
            ctx.cloud_drift(w, 0.22, 0.18, 0.005, bw * 0.13, bh * 0.026, hsla(0.06, 0.72, if dark { 0.56 } else { 0.76 }, 0.18 * k));
            ctx.cloud_drift(w, 0.74, 0.27, 0.0038, bw * 0.1, bh * 0.022, hsla(0.92, 0.52, if dark { 0.5 } else { 0.74 }, 0.15 * k));
            ctx.birds_flock(w, 5, 0.28, 0.016, -1.0, 6.5, Hsla { a: 0.5 * k, ..star_col }, 71);
            let bx = ctx.wrap_x(0.76, -0.007, 0.07);
            ctx.sailboat(w, bx, 0.855, (m * 0.02).clamp(9., 15.), -1.0, hsla(0.72, 0.35, 0.18, 0.55 * k), hsla(0.09, 0.78, 0.82, 0.52 * k), 0.4);
        }
        Scene::Rain => {
            sky(w, hsla(0.6, 0.15, if dark { 0.35 } else { 0.5 }, 0.22 * k), 0.6);
            let cloud = hsla(0.6, 0.1, if dark { 0.45 } else { 0.6 }, 0.18 * k);
            for i in 0..18u32 {
                let fx = ctx.wrap_x(rnd(i, 82), 0.004 + rnd(i, 83) * 0.004, 0.12);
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
                let fy = (rnd(i, 42) + secs * speed).rem_euclid(1.15) - 0.1;
                let fx = (rnd(i, 43) * 1.2 - 0.1 + fy * slant * bh / bw).rem_euclid(1.16) - 0.08;
                let a = p(fx, fy);
                pb.move_to(a);
                pb.line_to(point(a.x + px(len * slant), a.y + px(len)));
            }
            if let Ok(path) = pb.build() {
                w.paint_path(path, Hsla { a: 0.35 * k, ..drop });
            }
            ground(w, hsla(0.6, 0.2, 0.5, 0.14 * k), 0.08);
            // Riak percikan air hujan di genangan bawah
            for i in 0..8u32 {
                let ph = (secs * 0.9 + rnd(i, 45) * 3.0).rem_euclid(1.0);
                let rx_f = if i % 2 == 0 { 0.04 + rnd(i, 46) * 0.18 } else { 0.78 + rnd(i, 46) * 0.18 };
                let ry_f = 0.94 + rnd(i, 47) * 0.045;
                arc_stroke(w, p(rx_f, ry_f), 3. + ph * 11., 1. + ph * 3.2, 0., std::f32::consts::TAU, 0., 1., Hsla { a: 0.35 * (1. - ph) * k, ..drop });
            }
        }
        Scene::Snow => {
            sky(w, hsla(0.6, 0.35, if dark { 0.3 } else { 0.75 }, 0.2 * k), 0.6);
            let flake = if dark { hsla(0.6, 0.2, 0.96, 1.) } else { hsla(0.6, 0.3, 0.55, 1.) };
            let pine = hsla(0.42, 0.3, if dark { 0.35 } else { 0.4 }, 0.36 * k);
            let snow_cap = hsla(0.6, 0.2, if dark { 0.95 } else { 0.99 }, 0.55 * k);
            // Pohon cemara berakar utuh dengan batang & salju di dahan (tidak lagi mengambang)
            for (i, fx) in [0.035f32, 0.095, 0.145, 0.86, 0.91, 0.965].into_iter().enumerate() {
                let hgt = 0.14 + rnd(i as u32, 91) * 0.1;
                ctx.pine_detailed(w, fx, hgt, pine, Some(snow_cap));
            }
            ctx.cloud_drift(w, 0.14, 0.14, 0.004, bw * 0.12, bh * 0.028, hsla(0.6, 0.2, if dark { 0.72 } else { 0.95 }, 0.16 * k));
            let n = ((bw * bh) / 9000.).clamp(30., 150.) as u32;
            for i in 0..n {
                let speed = 0.04 + rnd(i, 51) * 0.06;
                let fy = (rnd(i, 52) + secs * speed).rem_euclid(1.06) - 0.03;
                let fx = (rnd(i, 53) + 0.015 * ((secs * (0.5 + rnd(i, 54)) + i as f32).sin())).rem_euclid(1.0);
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
            // Siku penyangga rak dinding kiri & kanan agar rak menempel logis di dinding
            for bx_b in [0.045f32, 0.155f32] {
                poly(w, &[p(bx_b, 0.225), p(bx_b + 0.012, 0.225), p(bx_b, 0.252)], shelf);
            }
            let mut bx = 0.035;
            for i in 0..7u32 {
                let bwid = 0.012 + rnd(i, 151) * 0.008;
                let bht = 0.06 + rnd(i, 152) * 0.04;
                let col = hsla(rnd(i, 153), 0.45, if dark { 0.5 } else { 0.55 }, 0.45 * k);
                w.paint_quad(fill(Bounds::new(p(bx, 0.22 - bht), size(px(bw * bwid), px(bh * bht))), col).corner_radii(px(1.5)));
                bx += bwid + 0.003;
            }
            ground(w, hsla(0.07, 0.35, if dark { 0.3 } else { 0.5 }, 0.3 * k), 0.12);
            // Meja nakas kayu solid di bawah lampu (lampu berdiri di atas meja, tidak mengambang!)
            let table = hsla(0.07, 0.34, if dark { 0.28 } else { 0.42 }, 0.55 * k);
            w.paint_quad(fill(Bounds::new(p(0.03, 0.80), size(px(bw * 0.13), px(bh * 0.018))), table).corner_radii(px(2.)));
            w.paint_quad(fill(Bounds::new(p(0.042, 0.818), size(px(bw * 0.01), px(bh * 0.182))), table));
            w.paint_quad(fill(Bounds::new(p(0.138, 0.818), size(px(bw * 0.01), px(bh * 0.182))), table));
            w.paint_quad(fill(Bounds::new(p(0.048, 0.895), size(px(bw * 0.095), px(bh * 0.012))), Hsla { a: table.a * 0.75, ..table }));
            let lamp = p(0.09, 0.7);
            let warm = hsla(0.1, 0.9, 0.65, (0.5 + 0.06 * (secs * 1.5).sin()) * k);
            glow(w, lamp, m * 0.3, warm);
            poly(w, &[p(0.07, 0.66), p(0.11, 0.66), p(0.125, 0.72), p(0.055, 0.72)], hsla(0.1, 0.6, if dark { 0.6 } else { 0.55 }, 0.6 * k));
            w.paint_quad(fill(Bounds::new(p(0.088, 0.72), size(px(3.), px(bh * 0.075))), shelf));
            w.paint_quad(fill(Bounds::new(p(0.074, 0.79), size(px(bw * 0.032), px(bh * 0.012))), shelf).corner_radii(px(2.)));
            // Debu cahaya hangat melayang pelan di sekitar sinar lampu
            ctx.rising(w, 12, 0.014, 0.018, 0.9, 1.1, hsla(0.11, 0.85, 0.82, 0.38 * k), 159);
            // Pot tanaman menapak kokoh di lantai (`fy = 0.93..1.0`), tidak mengambang di layar tinggi
            let pot_top = 0.935;
            poly(w, &[p(0.882, pot_top), p(0.918, pot_top), p(0.912, 1.0), p(0.888, 1.0)], hsla(0.05, 0.5, 0.5, 0.54 * k));
            w.paint_quad(fill(Bounds::new(p(0.879, pot_top - 0.01), size(px(bw * 0.042), px(bh * 0.012))), hsla(0.05, 0.55, 0.56, 0.56 * k)).corner_radii(px(2.)));
            let pot = p(0.9, pot_top);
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
            // Awan pantai, perahu layar satu arah di cakrawala, dan kawanan camar melintas mulus
            ctx.cloud_drift(w, 0.16, 0.15, 0.005, bw * 0.12, bh * 0.028, hsla(0.55, 0.25, 0.98, 0.22 * k));
            ctx.cloud_drift(w, 0.64, 0.23, 0.0036, bw * 0.09, bh * 0.022, hsla(0.55, 0.22, 0.98, 0.17 * k));
            let sail_x = ctx.wrap_x(0.72, -0.008, 0.07);
            ctx.sailboat(w, sail_x, 0.745, (m * 0.022).clamp(9., 16.), -1.0, hsla(0.07, 0.45, 0.36, 0.55 * k), hsla(0.0, 0.0, 0.96, 0.6 * k), 1.1);
            ctx.birds_flock(w, 4, 0.26, 0.017, -1.0, 7.0, Hsla { a: 0.5 * k, ..star_col }, 165);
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
                let fy = (rnd(i, 172) + secs * speed).rem_euclid(1.1) - 0.05;
                let fx = (rnd(i, 173) + secs * 0.01 + 0.03 * (secs * 0.7 + i as f32).sin()).rem_euclid(1.0);
                let spin = (secs * (1. + rnd(i, 174)) + i as f32).sin();
                ellipse(w, p(fx, fy), 3.5 * spin.abs().max(0.3), 2.2, Hsla { a: 0.5 * k, ..blossom });
            }
            // Kupu-kupu musim semi dan kawanan burung kecil melintas lembut
            for bi in 0..2u32 {
                let bx = ctx.wrap_x(0.2 + bi as f32 * 0.45, 0.018 + bi as f32 * 0.005, 0.06);
                let by = 0.3 + bi as f32 * 0.14 + 0.035 * (secs * 1.4 + bi as f32 * 2.1).sin();
                ctx.butterfly_small(w, bx, by, 5.2, bi as f32 * 1.9, hsla(0.95, 0.75, 0.82, 0.62 * k));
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
            // Pesawat malam berlampu berkedip & jejak lampu kendaraan melintas mulus di jalan bawah
            let plane_x = ctx.wrap_x(0.18, 0.018, 0.08);
            let plane_y = 0.11 + 0.006 * (secs * 0.3).sin();
            let blink = 0.35 + 0.65 * ((secs * 2.8).sin() * 0.5 + 0.5);
            dot(w, p(plane_x, plane_y), 1.8, hsla(0.0, 0.9, 0.66, 0.7 * blink * k));
            dot(w, p(plane_x - 0.008, plane_y), 1.3, hsla(0.55, 0.4, 0.94, 0.55 * k));
            for ci in 0..4u32 {
                let dir = if ci % 2 == 0 { 1.0 } else { -1.0 };
                let cx_car = ctx.wrap_x(ci as f32 * 0.27, dir * (0.045 + ci as f32 * 0.008), 0.06);
                let col_c = if dir > 0.0 { hsla(0.12, 0.92, 0.78, 0.52 * k) } else { hsla(0.0, 0.88, 0.62, 0.48 * k) };
                w.paint_quad(fill(Bounds::new(p(cx_car, 0.986), size(px(14.), px(2.))), col_c).corner_radii(px(1.)));
            }
        }
        other => {
            let _ = festivals::paint(other, &ctx, w)
                || nature::paint(other, &ctx, w)
                || space::paint(other, &ctx, w)
                || places::paint(other, &ctx, w)
                || weather::paint(other, &ctx, w)
                || countries::paint(other, &ctx, w)
                || monuments::paint(other, &ctx, w)
                || cartoons::paint(other, &ctx, w)
                || fantasy::paint(other, &ctx, w)
                || relax::paint(other, &ctx, w);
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
        assert_eq!(resolve("swiss_alps", 1, 1, 1), Some(Scene::SwissAlps));
        assert_eq!(resolve("sponge_bikini", 1, 1, 1), Some(Scene::SpongeBikini));
        assert_eq!(resolve("spider_city", 1, 1, 1), Some(Scene::SpiderCity));
        assert_eq!(resolve("tidak-ada", 1, 1, 1), None);
        assert!(Scene::ALL.len() >= 212);
        // semua id unik dan round-trip
        let mut ids = std::collections::HashSet::new();
        for s in Scene::ALL {
            assert!(ids.insert(s.id()), "id latar duplikat: {}", s.id());
            assert_eq!(Scene::from_id(s.id()), Some(s));
        }
        assert!(Scene::Fuji.animated() && Scene::ZenGarden.animated() && Scene::Aurora.animated());
    }

    #[test]
    fn bulan_sabit_tidak_saling_memotong() {
        let pts = Ctx::crescent_local_points(40.0);
        assert!(pts.len() >= 20);
        // Periksa tidak ada dua segmen bukan-tetangga yang saling berpotongan
        let seg_intersect = |a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)| -> bool {
            let cross = |o: (f32, f32), p: (f32, f32), q: (f32, f32)| (p.0 - o.0) * (q.1 - o.1) - (p.1 - o.1) * (q.0 - o.0);
            let c1 = cross(a, b, c);
            let c2 = cross(a, b, d);
            let c3 = cross(c, d, a);
            let c4 = cross(c, d, b);
            (c1 * c2 < -1e-4) && (c3 * c4 < -1e-4)
        };
        let n = pts.len();
        for i in 0..n {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            for j in (i + 2)..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                let c = pts[j];
                let d = pts[(j + 1) % n];
                assert!(!seg_intersect(a, b, c, d), "segmen sabit {i} dan {j} saling memotong!");
            }
        }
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
