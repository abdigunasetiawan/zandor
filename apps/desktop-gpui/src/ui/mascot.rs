//! Maskot kecil yang mengintip & hidup di tepi atas composer (161 maskot prosedural: hewan, satwa Nusantara, kosmos, perayaan, karakter).
//! Hanya ±65% bagian atas yang tampak (sisanya di balik composer), jadi wajah selalu di bagian atas (fy < 0.58).
//! Seluruh maskot berbagi mesin animasi hidup universal: jalan-jalan sepanjang composer, makan, minum, tidur, bermain,
//! menikmati musik, membaca/berpikir, berkedip & menoleh. Warna ilustrasi menyesuaikan tema terang/gelap.
use super::backdrop::{dot, ellipse, poly, Scene};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Pixels, Point, Window};

#[path = "mascot_festivals.rs"]
mod festivals;
#[path = "mascot_nature.rs"]
mod nature;
#[path = "mascot_space_places.rs"]
mod space_places;
#[path = "mascot_weather.rs"]
mod weather;
#[path = "mascot_worlds.rs"]
mod worlds;
#[path = "mascot_more.rs"]
mod more;
#[path = "mascot_activities.rs"]
mod activities;
#[path = "mascot_troupe.rs"]
mod troupe;

pub use activities::{Diet, EyeMode, MascotActivity, MascotLife, MascotMood, MascotPose};
pub use troupe::{
    paint_troupe, paint_troupe_overflow, ChatSignal, ComposerLedge, CrowdPreset, GroupEventKind, MascotTrait,
    MascotTroupe, TroupeFrame, MAX_MASCOTS, MIN_MASCOTS,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mascot {
    // 6 maskot bawaan
    Owl,
    Cat,
    Penguin,
    Crab,
    Turtle,
    Frog,
    // Hari perayaan & festival (20)
    PartyBear,
    Lamb,
    Camel,
    Dragon,
    Reindeer,
    Garuda,
    WhiteElephant,
    BaliStarling,
    Peacock,
    Bat,
    Lovebird,
    Bunny,
    Crane,
    MoonRabbit,
    Turkey,
    SproutSpirit,
    Puppy,
    Monkey,
    Koi,
    ScholarOwl,
    // Alam & lanskap (25)
    Fox,
    Orangutan,
    Panda,
    Squirrel,
    Mole,
    Axolotl,
    Salamander,
    Jellyfish,
    Whale,
    Otter,
    PolarBear,
    Seal,
    Fennec,
    Gecko,
    Lion,
    Deer,
    Bee,
    Ladybug,
    Kingfisher,
    Swan,
    Komodo,
    Eagle,
    Proboscis,
    Buffalo,
    Parrot,
    // Luar angkasa & kosmos (10)
    Astronaut,
    Alien,
    MoonCat,
    Rover,
    StarSpirit,
    VoidCat,
    Robot,
    Phoenix,
    Ufo,
    Husky,
    // Tempat, arsitektur & ruang sehari-hari (25)
    Rooster,
    Firefly,
    Hamster,
    Sparrow,
    Hedgehog,
    Shiba,
    Corgi,
    RedPanda,
    Pigeon,
    CyberCat,
    Dachshund,
    Raccoon,
    Seagull,
    Puffin,
    JavanEagle,
    Griffin,
    Tanuki,
    CalicoCat,
    Chameleon,
    Beaver,
    Mouse,
    Bear,
    Canary,
    Wolf,
    Koala,
    // Situasi, waktu & cuaca (20)
    Robin,
    Chick,
    Duck,
    Capybara,
    Moth,
    ArcticFox,
    Sheep,
    Raven,
    Snail,
    Unicorn,
    Badger,
    Swallow,
    SnowLeopard,
    Crow,
    Lynx,
    Iguana,
    Butterfly,
    WhiteOwl,
    Sloth,
    Heron,
    // Negara, wisata, sejarah, kartun, fantasi & relaksasi (25)
    Poodle,
    Kitsune,
    Kangaroo,
    Toucan,
    Cendrawasih,
    Kiwi,
    SphynxCat,
    Llama,
    SpongeBuddy,
    YellowMinion,
    SpiderHero,
    DinoRex,
    PirateParrot,
    PixelBot,
    ForestSpirit,
    AnimeCat,
    MiniMecha,
    CyberFox,
    ClockworkOwl,
    Pegasus,
    SamuraiShiba,
    AlpineCow,
    StBernard,
    HighlandCow,
    Starfish,
    // 30 maskot tambahan (satwa lucu, Nusantara, fantasi & keseharian)
    BobaCat,
    MochiBunny,
    BabyElephant,
    BabyGiraffe,
    BabyHippo,
    Flamingo,
    Narwhal,
    Octopus,
    Clownfish,
    Dolphin,
    Meerkat,
    Platypus,
    Quokka,
    Chinchilla,
    Ferret,
    Alpaca,
    SugarGlider,
    Tarsier,
    RhinoJava,
    SunBear,
    Anoa,
    CloudSpirit,
    MiniWizard,
    BabyDragon,
    SakuraFox,
    AstroDog,
    RetroTv,
    CoffeeCup,
    Onigiri,
    CatWitch,
}

impl Mascot {
    pub const ALL: [Mascot; 161] = [
        Mascot::Owl,
        Mascot::Cat,
        Mascot::Penguin,
        Mascot::Crab,
        Mascot::Turtle,
        Mascot::Frog,
        Mascot::PartyBear,
        Mascot::Lamb,
        Mascot::Camel,
        Mascot::Dragon,
        Mascot::Reindeer,
        Mascot::Garuda,
        Mascot::WhiteElephant,
        Mascot::BaliStarling,
        Mascot::Peacock,
        Mascot::Bat,
        Mascot::Lovebird,
        Mascot::Bunny,
        Mascot::Crane,
        Mascot::MoonRabbit,
        Mascot::Turkey,
        Mascot::SproutSpirit,
        Mascot::Puppy,
        Mascot::Monkey,
        Mascot::Koi,
        Mascot::ScholarOwl,
        Mascot::Fox,
        Mascot::Orangutan,
        Mascot::Panda,
        Mascot::Squirrel,
        Mascot::Mole,
        Mascot::Axolotl,
        Mascot::Salamander,
        Mascot::Jellyfish,
        Mascot::Whale,
        Mascot::Otter,
        Mascot::PolarBear,
        Mascot::Seal,
        Mascot::Fennec,
        Mascot::Gecko,
        Mascot::Lion,
        Mascot::Deer,
        Mascot::Bee,
        Mascot::Ladybug,
        Mascot::Kingfisher,
        Mascot::Swan,
        Mascot::Komodo,
        Mascot::Eagle,
        Mascot::Proboscis,
        Mascot::Buffalo,
        Mascot::Parrot,
        Mascot::Astronaut,
        Mascot::Alien,
        Mascot::MoonCat,
        Mascot::Rover,
        Mascot::StarSpirit,
        Mascot::VoidCat,
        Mascot::Robot,
        Mascot::Phoenix,
        Mascot::Ufo,
        Mascot::Husky,
        Mascot::Rooster,
        Mascot::Firefly,
        Mascot::Hamster,
        Mascot::Sparrow,
        Mascot::Hedgehog,
        Mascot::Shiba,
        Mascot::Corgi,
        Mascot::RedPanda,
        Mascot::Pigeon,
        Mascot::CyberCat,
        Mascot::Dachshund,
        Mascot::Raccoon,
        Mascot::Seagull,
        Mascot::Puffin,
        Mascot::JavanEagle,
        Mascot::Griffin,
        Mascot::Tanuki,
        Mascot::CalicoCat,
        Mascot::Chameleon,
        Mascot::Beaver,
        Mascot::Mouse,
        Mascot::Bear,
        Mascot::Canary,
        Mascot::Wolf,
        Mascot::Koala,
        Mascot::Robin,
        Mascot::Chick,
        Mascot::Duck,
        Mascot::Capybara,
        Mascot::Moth,
        Mascot::ArcticFox,
        Mascot::Sheep,
        Mascot::Raven,
        Mascot::Snail,
        Mascot::Unicorn,
        Mascot::Badger,
        Mascot::Swallow,
        Mascot::SnowLeopard,
        Mascot::Crow,
        Mascot::Lynx,
        Mascot::Iguana,
        Mascot::Butterfly,
        Mascot::WhiteOwl,
        Mascot::Sloth,
        Mascot::Heron,
        Mascot::Poodle,
        Mascot::Kitsune,
        Mascot::Kangaroo,
        Mascot::Toucan,
        Mascot::Cendrawasih,
        Mascot::Kiwi,
        Mascot::SphynxCat,
        Mascot::Llama,
        Mascot::SpongeBuddy,
        Mascot::YellowMinion,
        Mascot::SpiderHero,
        Mascot::DinoRex,
        Mascot::PirateParrot,
        Mascot::PixelBot,
        Mascot::ForestSpirit,
        Mascot::AnimeCat,
        Mascot::MiniMecha,
        Mascot::CyberFox,
        Mascot::ClockworkOwl,
        Mascot::Pegasus,
        Mascot::SamuraiShiba,
        Mascot::AlpineCow,
        Mascot::StBernard,
        Mascot::HighlandCow,
        Mascot::Starfish,
        Mascot::BobaCat,
        Mascot::MochiBunny,
        Mascot::BabyElephant,
        Mascot::BabyGiraffe,
        Mascot::BabyHippo,
        Mascot::Flamingo,
        Mascot::Narwhal,
        Mascot::Octopus,
        Mascot::Clownfish,
        Mascot::Dolphin,
        Mascot::Meerkat,
        Mascot::Platypus,
        Mascot::Quokka,
        Mascot::Chinchilla,
        Mascot::Ferret,
        Mascot::Alpaca,
        Mascot::SugarGlider,
        Mascot::Tarsier,
        Mascot::RhinoJava,
        Mascot::SunBear,
        Mascot::Anoa,
        Mascot::CloudSpirit,
        Mascot::MiniWizard,
        Mascot::BabyDragon,
        Mascot::SakuraFox,
        Mascot::AstroDog,
        Mascot::RetroTv,
        Mascot::CoffeeCup,
        Mascot::Onigiri,
        Mascot::CatWitch,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Mascot::Owl => "owl",
            Mascot::Cat => "cat",
            Mascot::Penguin => "penguin",
            Mascot::Crab => "crab",
            Mascot::Turtle => "turtle",
            Mascot::Frog => "frog",
            Mascot::PartyBear => "party_bear",
            Mascot::Lamb => "lamb",
            Mascot::Camel => "camel",
            Mascot::Dragon => "dragon",
            Mascot::Reindeer => "reindeer",
            Mascot::Garuda => "garuda",
            Mascot::WhiteElephant => "white_elephant",
            Mascot::BaliStarling => "bali_starling",
            Mascot::Peacock => "peacock",
            Mascot::Bat => "bat",
            Mascot::Lovebird => "lovebird",
            Mascot::Bunny => "bunny",
            Mascot::Crane => "crane",
            Mascot::MoonRabbit => "moon_rabbit",
            Mascot::Turkey => "turkey",
            Mascot::SproutSpirit => "sprout_spirit",
            Mascot::Puppy => "puppy",
            Mascot::Monkey => "monkey",
            Mascot::Koi => "koi",
            Mascot::ScholarOwl => "scholar_owl",
            Mascot::Fox => "fox",
            Mascot::Orangutan => "orangutan",
            Mascot::Panda => "panda",
            Mascot::Squirrel => "squirrel",
            Mascot::Mole => "mole",
            Mascot::Axolotl => "axolotl",
            Mascot::Salamander => "salamander",
            Mascot::Jellyfish => "jellyfish",
            Mascot::Whale => "whale",
            Mascot::Otter => "otter",
            Mascot::PolarBear => "polar_bear",
            Mascot::Seal => "seal",
            Mascot::Fennec => "fennec",
            Mascot::Gecko => "gecko",
            Mascot::Lion => "lion",
            Mascot::Deer => "deer",
            Mascot::Bee => "bee",
            Mascot::Ladybug => "ladybug",
            Mascot::Kingfisher => "kingfisher",
            Mascot::Swan => "swan",
            Mascot::Komodo => "komodo",
            Mascot::Eagle => "eagle",
            Mascot::Proboscis => "proboscis",
            Mascot::Buffalo => "buffalo",
            Mascot::Parrot => "parrot",
            Mascot::Astronaut => "astronaut",
            Mascot::Alien => "alien",
            Mascot::MoonCat => "moon_cat",
            Mascot::Rover => "rover",
            Mascot::StarSpirit => "star_spirit",
            Mascot::VoidCat => "void_cat",
            Mascot::Robot => "robot",
            Mascot::Phoenix => "phoenix",
            Mascot::Ufo => "ufo",
            Mascot::Husky => "husky",
            Mascot::Rooster => "rooster",
            Mascot::Firefly => "firefly",
            Mascot::Hamster => "hamster",
            Mascot::Sparrow => "sparrow",
            Mascot::Hedgehog => "hedgehog",
            Mascot::Shiba => "shiba",
            Mascot::Corgi => "corgi",
            Mascot::RedPanda => "red_panda",
            Mascot::Pigeon => "pigeon",
            Mascot::CyberCat => "cyber_cat",
            Mascot::Dachshund => "dachshund",
            Mascot::Raccoon => "raccoon",
            Mascot::Seagull => "seagull",
            Mascot::Puffin => "puffin",
            Mascot::JavanEagle => "javan_eagle",
            Mascot::Griffin => "griffin",
            Mascot::Tanuki => "tanuki",
            Mascot::CalicoCat => "calico_cat",
            Mascot::Chameleon => "chameleon",
            Mascot::Beaver => "beaver",
            Mascot::Mouse => "mouse",
            Mascot::Bear => "bear",
            Mascot::Canary => "canary",
            Mascot::Wolf => "wolf",
            Mascot::Koala => "koala",
            Mascot::Robin => "robin",
            Mascot::Chick => "chick",
            Mascot::Duck => "duck",
            Mascot::Capybara => "capybara",
            Mascot::Moth => "moth",
            Mascot::ArcticFox => "arctic_fox",
            Mascot::Sheep => "sheep",
            Mascot::Raven => "raven",
            Mascot::Snail => "snail",
            Mascot::Unicorn => "unicorn",
            Mascot::Badger => "badger",
            Mascot::Swallow => "swallow",
            Mascot::SnowLeopard => "snow_leopard",
            Mascot::Crow => "crow",
            Mascot::Lynx => "lynx",
            Mascot::Iguana => "iguana",
            Mascot::Butterfly => "butterfly",
            Mascot::WhiteOwl => "white_owl",
            Mascot::Sloth => "sloth",
            Mascot::Heron => "heron",
            Mascot::Poodle => "poodle",
            Mascot::Kitsune => "kitsune",
            Mascot::Kangaroo => "kangaroo",
            Mascot::Toucan => "toucan",
            Mascot::Cendrawasih => "cendrawasih",
            Mascot::Kiwi => "kiwi",
            Mascot::SphynxCat => "sphynx_cat",
            Mascot::Llama => "llama",
            Mascot::SpongeBuddy => "sponge_buddy",
            Mascot::YellowMinion => "yellow_minion",
            Mascot::SpiderHero => "spider_hero",
            Mascot::DinoRex => "dino_rex",
            Mascot::PirateParrot => "pirate_parrot",
            Mascot::PixelBot => "pixel_bot",
            Mascot::ForestSpirit => "forest_spirit",
            Mascot::AnimeCat => "anime_cat",
            Mascot::MiniMecha => "mini_mecha",
            Mascot::CyberFox => "cyber_fox",
            Mascot::ClockworkOwl => "clockwork_owl",
            Mascot::Pegasus => "pegasus",
            Mascot::SamuraiShiba => "samurai_shiba",
            Mascot::AlpineCow => "alpine_cow",
            Mascot::StBernard => "st_bernard",
            Mascot::HighlandCow => "highland_cow",
            Mascot::Starfish => "starfish",
            Mascot::BobaCat => "boba_cat",
            Mascot::MochiBunny => "mochi_bunny",
            Mascot::BabyElephant => "baby_elephant",
            Mascot::BabyGiraffe => "baby_giraffe",
            Mascot::BabyHippo => "baby_hippo",
            Mascot::Flamingo => "flamingo",
            Mascot::Narwhal => "narwhal",
            Mascot::Octopus => "octopus",
            Mascot::Clownfish => "clownfish",
            Mascot::Dolphin => "dolphin",
            Mascot::Meerkat => "meerkat",
            Mascot::Platypus => "platypus",
            Mascot::Quokka => "quokka",
            Mascot::Chinchilla => "chinchilla",
            Mascot::Ferret => "ferret",
            Mascot::Alpaca => "alpaca",
            Mascot::SugarGlider => "sugar_glider",
            Mascot::Tarsier => "tarsier",
            Mascot::RhinoJava => "rhino_java",
            Mascot::SunBear => "sun_bear",
            Mascot::Anoa => "anoa",
            Mascot::CloudSpirit => "cloud_spirit",
            Mascot::MiniWizard => "mini_wizard",
            Mascot::BabyDragon => "baby_dragon",
            Mascot::SakuraFox => "sakura_fox",
            Mascot::AstroDog => "astro_dog",
            Mascot::RetroTv => "retro_tv",
            Mascot::CoffeeCup => "coffee_cup",
            Mascot::Onigiri => "onigiri",
            Mascot::CatWitch => "cat_witch",
        }
    }

    /// Pasangan bawaan tiap latar (paket "Ikuti latar"): hewan/teman yang memang cocok dengan suasana itu.
    pub fn for_scene(s: Scene) -> Mascot {
        match s {
            // 12 latar bawaan (tetap utuh)
            Scene::Stars | Scene::Fireworks | Scene::City => Mascot::Owl,
            Scene::Fuji | Scene::Room | Scene::Sakura => Mascot::Cat,
            Scene::Aurora | Scene::Snow => Mascot::Penguin,
            Scene::Beach | Scene::Sunset => Mascot::Crab,
            Scene::Reef => Mascot::Turtle,
            Scene::Rain => Mascot::Frog,
            // Hari perayaan & festival
            Scene::NewYear => Mascot::PartyBear,
            Scene::Eid => Mascot::Lamb,
            Scene::Ramadan => Mascot::Camel,
            Scene::LunarNewYear => Mascot::Dragon,
            Scene::Christmas => Mascot::Reindeer,
            Scene::Independence => Mascot::Garuda,
            Scene::Vesak => Mascot::WhiteElephant,
            Scene::Nyepi => Mascot::BaliStarling,
            Scene::Diwali => Mascot::Peacock,
            Scene::Halloween => Mascot::Bat,
            Scene::Valentine => Mascot::Lovebird,
            Scene::Easter => Mascot::Bunny,
            Scene::Tanabata => Mascot::Crane,
            Scene::MidAutumn => Mascot::MoonRabbit,
            Scene::Thanksgiving => Mascot::Turkey,
            Scene::EarthDay => Mascot::SproutSpirit,
            Scene::Birthday => Mascot::Puppy,
            Scene::Carnival => Mascot::Monkey,
            Scene::LanternFest => Mascot::Koi,
            Scene::Graduation => Mascot::ScholarOwl,
            // Alam & lanskap
            Scene::MistyForest => Mascot::Fox,
            Scene::Rainforest => Mascot::Orangutan,
            Scene::BambooGrove => Mascot::Panda,
            Scene::AutumnWoods => Mascot::Squirrel,
            Scene::CrystalCave => Mascot::Mole,
            Scene::GlowwormCave => Mascot::Axolotl,
            Scene::LavaCave => Mascot::Salamander,
            Scene::DeepOcean => Mascot::Jellyfish,
            Scene::OpenSea => Mascot::Whale,
            Scene::KelpForest => Mascot::Otter,
            Scene::ArcticIce => Mascot::PolarBear,
            Scene::Glacier => Mascot::Seal,
            Scene::DesertDunes => Mascot::Fennec,
            Scene::Oasis => Mascot::Gecko,
            Scene::Savanna => Mascot::Lion,
            Scene::Meadow => Mascot::Deer,
            Scene::Lavender => Mascot::Bee,
            Scene::Sunflower => Mascot::Ladybug,
            Scene::Waterfall => Mascot::Kingfisher,
            Scene::MountainLake => Mascot::Swan,
            Scene::Volcano => Mascot::Komodo,
            Scene::Canyon => Mascot::Eagle,
            Scene::Mangrove => Mascot::Proboscis,
            Scene::RiceTerrace => Mascot::Buffalo,
            Scene::TropicalIsland => Mascot::Parrot,
            // Luar angkasa & kosmos
            Scene::DeepSpace => Mascot::Astronaut,
            Scene::Nebula => Mascot::Alien,
            Scene::MoonSurface => Mascot::MoonCat,
            Scene::Mars => Mascot::Rover,
            Scene::Saturn => Mascot::StarSpirit,
            Scene::BlackHole => Mascot::VoidCat,
            Scene::SpaceStation => Mascot::Robot,
            Scene::Comet => Mascot::Phoenix,
            Scene::Galaxy => Mascot::Ufo,
            Scene::MeteorShower => Mascot::Husky,
            // Tempat, arsitektur & ruang sehari-hari
            Scene::Village => Mascot::Rooster,
            Scene::KampungNight => Mascot::Firefly,
            Scene::Classroom => Mascot::Hamster,
            Scene::SchoolYard => Mascot::Sparrow,
            Scene::Library => Mascot::Hedgehog,
            Scene::Cafe => Mascot::Shiba,
            Scene::BedroomDay => Mascot::Corgi,
            Scene::StudyDesk => Mascot::RedPanda,
            Scene::Rooftop => Mascot::Pigeon,
            Scene::CyberCity => Mascot::CyberCat,
            Scene::OldTown => Mascot::Dachshund,
            Scene::TrainStation => Mascot::Raccoon,
            Scene::Harbor => Mascot::Seagull,
            Scene::Lighthouse => Mascot::Puffin,
            Scene::Temple => Mascot::JavanEagle,
            Scene::Castle => Mascot::Griffin,
            Scene::Pagoda => Mascot::Tanuki,
            Scene::NightMarket => Mascot::CalicoCat,
            Scene::Greenhouse => Mascot::Chameleon,
            Scene::Workshop => Mascot::Beaver,
            Scene::Laboratory => Mascot::Mouse,
            Scene::Bakery => Mascot::Bear,
            Scene::MusicStudio => Mascot::Canary,
            Scene::Campfire => Mascot::Wolf,
            Scene::Treehouse => Mascot::Koala,
            // Situasi, waktu & cuaca
            Scene::Sunrise => Mascot::Robin,
            Scene::Morning => Mascot::Chick,
            Scene::Sunny => Mascot::Duck,
            Scene::Afternoon => Mascot::Capybara,
            Scene::Twilight => Mascot::Moth,
            Scene::MidnightAurora => Mascot::ArcticFox,
            Scene::Cloudy => Mascot::Sheep,
            Scene::Thunderstorm => Mascot::Raven,
            Scene::Drizzle => Mascot::Snail,
            Scene::Rainbow => Mascot::Unicorn,
            Scene::Foggy => Mascot::Badger,
            Scene::Windy => Mascot::Swallow,
            Scene::Snowstorm => Mascot::SnowLeopard,
            Scene::SolarEclipse => Mascot::Crow,
            Scene::LunarEclipse => Mascot::Lynx,
            Scene::Heatwave => Mascot::Iguana,
            Scene::SpringDew => Mascot::Butterfly,
            Scene::FullMoon => Mascot::WhiteOwl,
            Scene::StarryRain => Mascot::Sloth,
            Scene::ZenGarden => Mascot::Heron,
            // Negara & wisata populer dunia
            Scene::ParisEiffel => Mascot::Poodle,
            Scene::TokyoShibuya => Mascot::Shiba,
            Scene::KyotoTorii => Mascot::Kitsune,
            Scene::SeoulNamsan => Mascot::RedPanda,
            Scene::LondonBigBen => Mascot::Corgi,
            Scene::NewYorkSkyline => Mascot::Eagle,
            Scene::VeniceCanal => Mascot::Swan,
            Scene::Santorini => Mascot::Cat,
            Scene::AmsterdamCanal => Mascot::Duck,
            Scene::SydneyHarbor => Mascot::Kangaroo,
            Scene::RioChrist => Mascot::Toucan,
            Scene::BaliUlunDanu => Mascot::BaliStarling,
            Scene::RajaAmpat => Mascot::Cendrawasih,
            Scene::BromoSunrise => Mascot::JavanEagle,
            Scene::Cappadocia => Mascot::Fox,
            Scene::DubaiSkyline => Mascot::Camel,
            Scene::SingaporeMarina => Mascot::Lion,
            Scene::IstanbulBosphorus => Mascot::CalicoCat,
            Scene::ReykjavikIceland => Mascot::Puffin,
            Scene::NewZealandMilford => Mascot::Kiwi,
            // Bangunan bersejarah & keajaiban dunia
            Scene::Borobudur => Mascot::WhiteElephant,
            Scene::Prambanan => Mascot::Garuda,
            Scene::GizaPyramids => Mascot::SphynxCat,
            Scene::TajMahal => Mascot::Peacock,
            Scene::GreatWall => Mascot::Panda,
            Scene::Colosseum => Mascot::Wolf,
            Scene::MachuPicchu => Mascot::Llama,
            Scene::Petra => Mascot::Fennec,
            Scene::AngkorWat => Mascot::Monkey,
            Scene::Acropolis => Mascot::Owl,
            Scene::Stonehenge => Mascot::Badger,
            Scene::HimejiCastle => Mascot::Crane,
            Scene::Neuschwanstein => Mascot::Deer,
            Scene::ChichenItza => Mascot::Chameleon,
            Scene::Alhambra => Mascot::Cat,
            Scene::MoaiEaster => Mascot::Seagull,
            Scene::PotalaPalace => Mascot::SnowLeopard,
            Scene::GoldenGate => Mascot::Seal,
            Scene::SagradaFamilia => Mascot::Sparrow,
            Scene::ForbiddenCity => Mascot::Dragon,
            // Kartun, komik & film ikonik
            Scene::SpongeBikini => Mascot::SpongeBuddy,
            Scene::MinionLab => Mascot::YellowMinion,
            Scene::SpiderCity => Mascot::SpiderHero,
            Scene::GothamNight => Mascot::Bat,
            Scene::HogwartsHall => Mascot::WhiteOwl,
            Scene::StarWarsTatooine => Mascot::Robot,
            Scene::JurassicValley => Mascot::DinoRex,
            Scene::ToyBedroom => Mascot::Puppy,
            Scene::UpBalloons => Mascot::Parrot,
            Scene::PirateCove => Mascot::PirateParrot,
            Scene::CandyKingdom => Mascot::Bunny,
            Scene::RetroArcade => Mascot::PixelBot,
            Scene::SynthwaveGrid => Mascot::CyberCat,
            Scene::GhibliMeadow => Mascot::ForestSpirit,
            Scene::AnimeShrine => Mascot::AnimeCat,
            Scene::MechaHangar => Mascot::MiniMecha,
            Scene::CyberpunkAlley => Mascot::CyberFox,
            Scene::SteampunkClock => Mascot::ClockworkOwl,
            Scene::NoirDetective => Mascot::Raven,
            Scene::CinemaDriveIn => Mascot::Raccoon,
            // Dunia fiksi, fantasi & sci-fi
            Scene::FloatingIslands => Mascot::Griffin,
            Scene::AtlantisRuins => Mascot::Turtle,
            Scene::ElvenForest => Mascot::Deer,
            Scene::DragonPeak => Mascot::Dragon,
            Scene::CrystalPalace => Mascot::PolarBear,
            Scene::CloudKingdom => Mascot::Pegasus,
            Scene::MushroomVillage => Mascot::Frog,
            Scene::EnchantedLibrary => Mascot::ScholarOwl,
            Scene::AlchemistTower => Mascot::VoidCat,
            Scene::SkyShip => Mascot::Fox,
            Scene::FairyGlade => Mascot::Butterfly,
            Scene::SamuraiMoon => Mascot::SamuraiShiba,
            Scene::NeonTokyoDrift => Mascot::Tanuki,
            Scene::PortalDimension => Mascot::StarSpirit,
            Scene::DystopianRuins => Mascot::Robin,
            Scene::SolarpunkCity => Mascot::Bee,
            Scene::UnderwaterCity => Mascot::Whale,
            Scene::CrystalDesert => Mascot::Gecko,
            Scene::BiolumBeach => Mascot::Jellyfish,
            Scene::AstralObservatory => Mascot::Astronaut,
            // Pemandangan relaksasi
            Scene::SwissAlps => Mascot::AlpineCow,
            Scene::SwissLake => Mascot::StBernard,
            Scene::SwissTrain => Mascot::Sheep,
            Scene::TuscanyHills => Mascot::Swallow,
            Scene::ScottishHighlands => Mascot::HighlandCow,
            Scene::NorwayFjord => Mascot::Otter,
            Scene::MaldivesLagoon => Mascot::Turtle,
            Scene::AmalfiCoast => Mascot::Seagull,
            Scene::Dolomites => Mascot::Eagle,
            Scene::TeaPlantation => Mascot::Kingfisher,
            Scene::PineValley => Mascot::Bear,
            Scene::HiddenCove => Mascot::Starfish,
            Scene::CoralAtoll => Mascot::Crab,
            Scene::SunsetPier => Mascot::Heron,
            Scene::CliffOcean => Mascot::Puffin,
            Scene::BambooSpa => Mascot::Capybara,
            Scene::CherryRiver => Mascot::Koi,
            Scene::GoldenWheat => Mascot::Hamster,
            Scene::MistyFjordDawn => Mascot::Swan,
            Scene::StarryOcean => Mascot::Whale,
        }
    }

    /// `chatMascot`: "auto" → pasangan latar; nama maskot → bebas dipilih; selain itu mati.
    pub fn resolve(setting: &str, scene: Option<Scene>) -> Option<Mascot> {
        match setting {
            "auto" => scene.map(Mascot::for_scene),
            s => Mascot::ALL.into_iter().find(|m| m.id() == s),
        }
    }

    /// Jenis makanan favorit maskot untuk animasi makan (`MascotActivity::Eat`).
    pub fn diet(self) -> Diet {
        match self {
            Mascot::Cat
            | Mascot::CalicoCat
            | Mascot::AnimeCat
            | Mascot::SphynxCat
            | Mascot::MoonCat
            | Mascot::VoidCat
            | Mascot::CyberCat
            | Mascot::CatWitch
            | Mascot::BobaCat
            | Mascot::Penguin
            | Mascot::Otter
            | Mascot::Seal
            | Mascot::PolarBear
            | Mascot::Whale
            | Mascot::Narwhal
            | Mascot::Dolphin
            | Mascot::Seagull
            | Mascot::Puffin
            | Mascot::Kingfisher
            | Mascot::Heron => Diet::Snack,
            _ => self.diet_detail(),
        }
    }

    fn diet_detail(self) -> Diet {
        match self {
            Mascot::Panda | Mascot::RedPanda | Mascot::Koala => Diet::Bamboo,
            Mascot::Bunny | Mascot::MoonRabbit | Mascot::MochiBunny | Mascot::Hamster | Mascot::Chinchilla | Mascot::Quokka => Diet::Carrot,
            Mascot::Monkey | Mascot::Orangutan | Mascot::Proboscis | Mascot::YellowMinion | Mascot::Toucan | Mascot::Parrot | Mascot::PirateParrot | Mascot::Cendrawasih => Diet::Banana,
            Mascot::SpongeBuddy | Mascot::DinoRex | Mascot::Lion | Mascot::Wolf | Mascot::Husky | Mascot::Shiba | Mascot::SamuraiShiba | Mascot::Corgi | Mascot::Puppy | Mascot::Poodle | Mascot::Dachshund | Mascot::StBernard | Mascot::AstroDog => Diet::Burger,
            Mascot::Squirrel | Mascot::Hedgehog | Mascot::Raccoon | Mascot::Tanuki | Mascot::Beaver | Mascot::Badger | Mascot::Ferret => Diet::Acorn,
            Mascot::Fox | Mascot::ArcticFox | Mascot::Fennec | Mascot::Kitsune | Mascot::SakuraFox | Mascot::CyberFox | Mascot::SugarGlider | Mascot::Tarsier | Mascot::Meerkat | Mascot::Bat => Diet::Berry,
            Mascot::Mouse | Mascot::Mole => Diet::Cheese,
            Mascot::Bear | Mascot::PartyBear | Mascot::SunBear | Mascot::Bee | Mascot::Butterfly | Mascot::Moth | Mascot::Firefly => Diet::Honey,
            Mascot::Deer | Mascot::Reindeer | Mascot::Lamb | Mascot::Sheep | Mascot::Camel | Mascot::Buffalo | Mascot::AlpineCow | Mascot::HighlandCow | Mascot::Llama | Mascot::Alpaca | Mascot::BabyElephant | Mascot::WhiteElephant | Mascot::BabyGiraffe | Mascot::BabyHippo | Mascot::RhinoJava | Mascot::Anoa | Mascot::Turtle | Mascot::Sloth | Mascot::Capybara | Mascot::Snail | Mascot::Iguana | Mascot::Chameleon | Mascot::Gecko | Mascot::Kangaroo | Mascot::SproutSpirit | Mascot::ForestSpirit => Diet::Leaf,
            Mascot::Owl | Mascot::ScholarOwl | Mascot::WhiteOwl | Mascot::ClockworkOwl | Mascot::Robin | Mascot::Chick | Mascot::Duck | Mascot::Swan | Mascot::Crane | Mascot::Sparrow | Mascot::Pigeon | Mascot::Canary | Mascot::Swallow | Mascot::Lovebird | Mascot::BaliStarling | Mascot::Peacock | Mascot::Turkey | Mascot::Rooster | Mascot::Garuda | Mascot::Eagle | Mascot::JavanEagle | Mascot::Raven | Mascot::Crow | Mascot::Kiwi | Mascot::Flamingo | Mascot::Platypus => Diet::Seed,
            Mascot::Robot | Mascot::Rover | Mascot::PixelBot | Mascot::MiniMecha | Mascot::RetroTv | Mascot::Ufo => Diet::Battery,
            Mascot::StarSpirit | Mascot::Unicorn | Mascot::Pegasus | Mascot::Phoenix | Mascot::Dragon | Mascot::BabyDragon | Mascot::Griffin | Mascot::CloudSpirit | Mascot::MiniWizard | Mascot::Astronaut | Mascot::Alien => Diet::StarCandy,
            Mascot::Onigiri | Mascot::Koi | Mascot::Axolotl | Mascot::Crab | Mascot::Frog | Mascot::Octopus | Mascot::Clownfish | Mascot::Jellyfish | Mascot::Starfish => Diet::Onigiri,
            _ => Diet::Cookie,
        }
    }
}

/// Undi maskot dari `seed`, selain `prev` (agar maskot benar-benar berganti).
pub fn pick_other(seed: u32, prev: Option<Mascot>) -> Mascot {
    let pool: Vec<Mascot> = Mascot::ALL.into_iter().filter(|m| Some(*m) != prev).collect();
    pool[(super::backdrop::rnd(seed, 1307) * pool.len() as f32) as usize % pool.len()]
}

/// Kedipan: mata tertutup ±0,15 dtk tiap ~4 dtk (fase berbeda per maskot).
pub(super) fn eye_open(secs: f32, phase: f32) -> f32 {
    let t = (secs + phase) % 4.2;
    if t < 0.15 { (t / 0.075 - 1.).abs().max(0.08) } else { 1. }
}

/// Konteks gambar bersama untuk maskot prosedural.
pub(super) struct MCtx {
    pub x0: f32,
    pub y0: f32,
    pub bw: f32,
    pub bh: f32,
    pub s: f32,
    pub dark: bool,
    pub secs: f32,
    pub pose: MascotPose,
}

impl MCtx {
    /// Titik normalized yang otomatis ikut transformasi animasi hidup (squash/stretch, tilt, bounce, flip horizontal).
    pub fn p(&self, fx: f32, fy: f32) -> Point<Pixels> {
        let mut x = 0.5 + (fx - 0.5) * self.pose.sx + self.pose.tilt * (0.65 - fy);
        let y = 0.65 + (fy - 0.65) * self.pose.sy + self.pose.dy;
        if self.pose.flip_x {
            x = 1.0 - x;
        }
        point(px(self.x0 + x * self.bw), px(self.y0 + y * self.bh))
    }

    /// Titik mentah dalam kotak maskot tanpa flip/squash (untuk prop aktivitas yang diposisikan eksplisit).
    pub fn raw(&self, fx: f32, fy: f32) -> Point<Pixels> {
        point(px(self.x0 + fx * self.bw), px(self.y0 + fy * self.bh))
    }

    /// Arah hadap horizontal (`-1.0` = hadap kiri, `+1.0` = hadap kanan).
    pub fn facing_sign(&self) -> f32 {
        if self.pose.flip_x { -1.0 } else { 1.0 }
    }

    fn c(&self, sway: f32, fx: f32, fy: f32) -> Point<Pixels> {
        self.p(fx + sway * (1. - fy), fy)
    }

    /// Kotak berpusat di `center` (aman saat maskot di-flip horizontal).
    pub fn rect_centered(&self, w: &mut Window, center: Point<Pixels>, rw: f32, rh: f32, radius: f32, col: Hsla) {
        let b = Bounds::new(point(center.x - px(rw * 0.5), center.y - px(rh * 0.5)), size(px(rw), px(rh)));
        w.paint_quad(fill(b, col).corner_radii(px(radius)));
    }

    /// Keterbukaan mata efektif — otomatis menyesuaikan semua `EyeMode` (tidur, senang, sedih, nangis, sayu, usil, pusing, kaget, marah).
    pub fn eye_open(&self, phase: f32) -> f32 {
        match self.pose.eye_mode {
            EyeMode::Sleep | EyeMode::Happy | EyeMode::Crying => 0.08,
            EyeMode::Surprised | EyeMode::Sparkle => 1.22,
            EyeMode::Fierce => 0.85,
            EyeMode::Sad => 0.82,
            EyeMode::Sleepy => 0.52,
            EyeMode::Smug => 0.58,
            EyeMode::Dizzy => 1.0,
            _ => eye_open(self.secs, phase),
        }
    }

    /// Pergeseran lirikan pupil (normalized `fx`/`fy`).
    pub fn look_dx(&self) -> f32 {
        match self.pose.eye_mode {
            EyeMode::Look(dx, _) => dx * 0.016,
            _ => 0.,
        }
    }

    pub fn look_dy(&self) -> f32 {
        match self.pose.eye_mode {
            EyeMode::Look(_, dy) => dy * 0.014,
            _ => 0.,
        }
    }

    /// Garis mata tertutup ekspresif: tidur (`◡`), senang (`◠`), nangis (`>_<` melengkung sedih), atau kedip biasa (`—`).
    pub fn closed_eye(&self, w: &mut Window, pt: Point<Pixels>, r: f32, col: Hsla) {
        let mut pb = PathBuilder::stroke(px(1.6));
        match self.pose.eye_mode {
            EyeMode::Happy => {
                pb.move_to(point(pt.x - px(r), pt.y + px(r * 0.25)));
                pb.curve_to(point(pt.x + px(r), pt.y + px(r * 0.25)), point(pt.x, pt.y - px(r * 0.75)));
            }
            EyeMode::Sleep => {
                pb.move_to(point(pt.x - px(r), pt.y - px(r * 0.15)));
                pb.curve_to(point(pt.x + px(r), pt.y - px(r * 0.15)), point(pt.x, pt.y + px(r * 0.65)));
            }
            EyeMode::Crying => {
                pb.move_to(point(pt.x - px(r), pt.y + px(r * 0.35)));
                pb.line_to(point(pt.x, pt.y - px(r * 0.35)));
                pb.line_to(point(pt.x + px(r), pt.y + px(r * 0.35)));
            }
            _ => {
                pb.move_to(point(pt.x - px(r), pt.y));
                pb.line_to(point(pt.x + px(r), pt.y));
            }
        }
        if let Ok(path) = pb.build() {
            w.paint_path(path, col);
        }
    }

    pub fn eyes(&self, w: &mut Window, sway: f32, lx: f32, rx: f32, fy: f32, r: f32, phase: f32, iris: Option<Hsla>) {
        let open = self.eye_open(phase);
        let pupil = hsla(0., 0., 0.08, 1.);
        // Bila iris terang/putih (wajah/topeng gelap seperti Panda/Raccoon/VoidCat), kelopak tertutup pakai garis terang kontras!
        let lid_col = match iris {
            Some(ir) if ir.l > 0.78 => hsla(0., 0., 0.92, 0.9),
            _ => pupil,
        };
        let (ldx, ldy) = (self.look_dx(), self.look_dy());
        let surprised = matches!(self.pose.eye_mode, EyeMode::Surprised | EyeMode::Sparkle);
        let sparkle = matches!(self.pose.eye_mode, EyeMode::Sparkle);
        let fierce = matches!(self.pose.eye_mode, EyeMode::Fierce);
        let sad = matches!(self.pose.eye_mode, EyeMode::Sad);
        let smug = matches!(self.pose.eye_mode, EyeMode::Smug);
        let dizzy = matches!(self.pose.eye_mode, EyeMode::Dizzy);
        let r_eff = if surprised { r * 1.15 } else { r };
        for (idx, fx) in [lx, rx].into_iter().enumerate() {
            let pt = self.c(sway, fx, fy);
            if dizzy {
                // Mata pusing berputar (lingkaran kontras + titik pusat bergeser)
                let spin = self.secs * 7.5 + idx as f32 * 1.5;
                ellipse(w, pt, r * 1.05, r * 1.05, lid_col);
                ellipse(w, pt, r * 0.65, r * 0.65, hsla(0., 0., 0.96, 0.95));
                dot(w, point(pt.x + px(spin.cos() * r * 0.28), pt.y + px(spin.sin() * r * 0.28)), (r * 0.34).max(1.0), pupil);
            } else if open > 0.35 {
                let look_pt = self.c(sway, fx + ldx, fy + ldy);
                if let Some(ir) = iris {
                    ellipse(w, pt, r_eff * 1.15, r_eff * 1.15 * open.min(1.15), ir);
                    ellipse(w, look_pt, r_eff * 0.62, r_eff * 0.65 * open.min(1.15), pupil);
                } else {
                    ellipse(w, look_pt, r_eff, r_eff * 1.08 * open.min(1.15), pupil);
                }
                let shine = if surprised { (r_eff * 0.44).max(1.2) } else { (r_eff * 0.32).max(1.) };
                dot(w, point(look_pt.x - px(r_eff * 0.3), look_pt.y - px(r_eff * 0.3)), shine, hsla(0., 0., 1., 0.94));
                if sparkle {
                    dot(w, point(look_pt.x + px(r_eff * 0.32), look_pt.y + px(r_eff * 0.26)), (r_eff * 0.24).max(0.9), hsla(0.14, 0.98, 0.86, 0.95));
                }
                if fierce || sad {
                    // Fierce: alis miring ke dalam (`\` `/`); Sad: alis miring ke luar (`/` `\`)
                    let base_dir = if (idx == 0) ^ self.pose.flip_x { 1.0 } else { -1.0 };
                    let dir = if fierce { base_dir } else { -base_dir };
                    let mut pb = PathBuilder::stroke(px(1.5));
                    pb.move_to(point(pt.x - px(r * 1.05), pt.y - px(r * (1.28 - 0.38 * dir))));
                    pb.line_to(point(pt.x + px(r * 1.05), pt.y - px(r * (1.28 + 0.38 * dir))));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, lid_col);
                    }
                } else if smug {
                    // Garis kelopak datar usil/tengil di bagian atas mata
                    let mut pb = PathBuilder::stroke(px(1.6));
                    pb.move_to(point(pt.x - px(r * 1.1), pt.y - px(r * 0.45)));
                    pb.line_to(point(pt.x + px(r * 1.1), pt.y - px(r * 0.45)));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, lid_col);
                    }
                }
            } else {
                self.closed_eye(w, pt, r * 1.05, lid_col);
            }
        }
    }

    pub fn smile(&self, w: &mut Window, sway: f32, cx: f32, fy: f32, hw: f32, depth: f32) {
        if self.pose.munch > 0.35 {
            // Mulut kecil terbuka saat mengunyah/menyeruput
            ellipse(w, self.c(sway, cx, fy + depth * 0.4), self.bw * hw * 0.48, self.s * 0.028 * self.pose.munch, hsla(0.98, 0.55, 0.32, 0.88));
            return;
        }
        let mut pb = PathBuilder::stroke(px(1.3));
        pb.move_to(self.c(sway, cx - hw, fy));
        pb.curve_to(self.c(sway, cx + hw, fy), self.c(sway, cx, fy + depth));
        if let Ok(path) = pb.build() {
            w.paint_path(path, hsla(0., 0., 0.12, 0.85));
        }
    }

    pub fn nose_tri(&self, w: &mut Window, sway: f32, cx: f32, fy: f32, hw: f32, h: f32, col: Hsla) {
        poly(w, &[self.c(sway, cx - hw, fy), self.c(sway, cx + hw, fy), self.c(sway, cx, fy + h)], col);
    }

    pub fn beak(&self, w: &mut Window, sway: f32, cx: f32, fy: f32, hw: f32, h: f32, col: Hsla) {
        poly(w, &[self.c(sway, cx - hw, fy), self.c(sway, cx + hw, fy), self.c(sway, cx, fy + h)], col);
    }

    pub fn blush(&self, w: &mut Window, sway: f32, lx: f32, rx: f32, fy: f32, r: f32) {
        let c = hsla(0.97, 0.72, 0.74, 0.58);
        dot(w, self.c(sway, lx, fy), r, c);
        dot(w, self.c(sway, rx, fy), r, c);
    }

    pub fn round_ears(&self, w: &mut Window, sway: f32, dx: f32, fy: f32, r: f32, outer: Hsla, inner: Hsla) {
        for dir in [-1.0f32, 1.0] {
            dot(w, self.c(sway, 0.5 + dir * dx, fy), r, outer);
            dot(w, self.c(sway, 0.5 + dir * dx, fy), r * 0.56, inner);
        }
    }

    pub fn pointy_ears(&self, w: &mut Window, sway: f32, dx: f32, top_y: f32, base_y: f32, outer: Hsla, inner: Hsla) {
        for dir in [-1.0f32, 1.0] {
            let x_out = 0.5 + dir * (dx + 0.04);
            let x_tip = 0.5 + dir * dx;
            let x_in = 0.5 + dir * (dx - 0.09);
            poly(w, &[self.c(sway, x_out, base_y), self.c(sway, x_tip, top_y), self.c(sway, x_in, base_y - 0.06)], outer);
            poly(w, &[self.c(sway, x_out - dir * 0.03, base_y - 0.04), self.c(sway, x_tip, top_y + 0.06), self.c(sway, x_in + dir * 0.02, base_y - 0.06)], inner);
        }
    }

    pub fn floppy_ears(&self, w: &mut Window, sway: f32, dx: f32, fy: f32, rx: f32, ry: f32, col: Hsla) {
        let wag = 0.01 * (self.secs * 1.6).sin();
        ellipse(w, self.c(sway, 0.5 - dx, fy + wag), rx, ry, col);
        ellipse(w, self.c(sway, 0.5 + dx, fy - wag), rx, ry, col);
    }

    pub fn long_ears(&self, w: &mut Window, sway: f32, dx: f32, fy: f32, rx: f32, ry: f32, outer: Hsla, inner: Hsla) {
        let tw = 0.015 * (self.secs * 1.3).sin();
        for dir in [-1.0f32, 1.0] {
            ellipse(w, self.c(sway, 0.5 + dir * dx + tw * dir, fy), rx, ry, outer);
            ellipse(w, self.c(sway, 0.5 + dir * dx + tw * dir, fy + 0.01), rx * 0.52, ry * 0.68, inner);
        }
    }

    pub fn antlers(&self, w: &mut Window, sway: f32, col: Hsla) {
        for dir in [-1.0f32, 1.0] {
            let mut pb = PathBuilder::stroke(px(2.5));
            pb.move_to(self.c(sway, 0.5 + dir * 0.1, 0.28));
            pb.line_to(self.c(sway, 0.5 + dir * 0.22, 0.1));
            pb.move_to(self.c(sway, 0.5 + dir * 0.16, 0.19));
            pb.line_to(self.c(sway, 0.5 + dir * 0.26, 0.17));
            pb.move_to(self.c(sway, 0.5 + dir * 0.14, 0.22));
            pb.line_to(self.c(sway, 0.5 + dir * 0.12, 0.1));
            if let Ok(path) = pb.build() {
                w.paint_path(path, col);
            }
        }
    }

    pub fn horns(&self, w: &mut Window, sway: f32, col: Hsla) {
        for dir in [-1.0f32, 1.0] {
            poly(w, &[self.c(sway, 0.5 + dir * 0.09, 0.28), self.c(sway, 0.5 + dir * 0.22, 0.1), self.c(sway, 0.5 + dir * 0.17, 0.3)], col);
        }
    }

    pub fn crest(&self, w: &mut Window, sway: f32, col: Hsla) {
        poly(w, &[self.c(sway, 0.44, 0.27), self.c(sway, 0.48, 0.12), self.c(sway, 0.53, 0.26)], col);
        poly(w, &[self.c(sway, 0.49, 0.26), self.c(sway, 0.55, 0.14), self.c(sway, 0.58, 0.28)], col);
    }

    pub fn whiskers(&self, w: &mut Window, sway: f32, fy: f32) {
        let col = hsla(0., 0., if self.dark { 0.88 } else { 0.35 }, 0.65);
        for (dx, dy) in [(-1.0f32, -0.02f32), (-1.0, 0.02), (1.0, -0.02), (1.0, 0.02)] {
            let mut pb = PathBuilder::stroke(px(0.9));
            pb.move_to(self.c(sway, 0.5 + dx * 0.08, fy));
            pb.line_to(self.c(sway, 0.5 + dx * 0.24, fy + dy * 1.8));
            if let Ok(path) = pb.build() {
                w.paint_path(path, col);
            }
        }
    }

    pub fn wings(&self, w: &mut Window, sway: f32, fy: f32, flap: f32, col: Hsla) {
        poly(w, &[self.c(sway, 0.28, fy), self.c(sway, 0.16, fy + 0.2 + flap), self.c(sway, 0.31, fy + 0.18)], col);
        poly(w, &[self.c(sway, 0.72, fy), self.c(sway, 0.84, fy + 0.2 + flap), self.c(sway, 0.69, fy + 0.18)], col);
    }

    pub fn mane(&self, w: &mut Window, sway: f32, fy: f32, r: f32, col: Hsla) {
        let cc = self.c(sway, 0.5, fy);
        for i in 0..10 {
            let a = i as f32 * std::f32::consts::TAU / 10.;
            dot(w, point(cc.x + px(a.cos() * r * 0.82), cc.y + px(a.sin() * r * 0.76)), r * 0.42, col);
        }
    }

    pub fn party_hat(&self, w: &mut Window, sway: f32, col: Hsla, pom: Hsla) {
        poly(w, &[self.c(sway, 0.38, 0.28), self.c(sway, 0.5, 0.06), self.c(sway, 0.62, 0.28)], col);
        dot(w, self.c(sway, 0.5, 0.06), self.s * 0.042, pom);
    }

    pub fn grad_cap(&self, w: &mut Window, sway: f32, col: Hsla, tassel: Hsla) {
        poly(w, &[self.c(sway, 0.5, 0.14), self.c(sway, 0.72, 0.24), self.c(sway, 0.5, 0.32), self.c(sway, 0.28, 0.24)], col);
        let mut pb = PathBuilder::stroke(px(1.8));
        pb.move_to(self.c(sway, 0.5, 0.23));
        pb.line_to(self.c(sway, 0.7, 0.36));
        if let Ok(path) = pb.build() {
            w.paint_path(path, tassel);
        }
        dot(w, self.c(sway, 0.7, 0.37), self.s * 0.025, tassel);
    }

    pub fn tail_wag(&self, w: &mut Window, col: Hsla, speed: f32) {
        let wag = (self.secs * speed).sin();
        let mut pb = PathBuilder::stroke(px((self.s * 0.07).max(3.)));
        pb.move_to(self.p(0.68, 0.92));
        pb.curve_to(self.p(0.88 + 0.06 * wag, 0.48), self.p(0.94, 0.92));
        if let Ok(path) = pb.build() {
            w.paint_path(path, col);
        }
    }

    pub fn collar_bow(&self, w: &mut Window, sway: f32, fy: f32, col: Hsla) {
        poly(w, &[self.c(sway, 0.5, fy), self.c(sway, 0.42, fy - 0.04), self.c(sway, 0.42, fy + 0.04)], col);
        poly(w, &[self.c(sway, 0.5, fy), self.c(sway, 0.58, fy - 0.04), self.c(sway, 0.58, fy + 0.04)], col);
        dot(w, self.c(sway, 0.5, fy), self.s * 0.026, col);
    }
}

pub fn paint(kind: Mascot, b: Bounds<Pixels>, dark: bool, secs: f32, w: &mut Window) {
    paint_animated(kind, b, MascotPose::idle(), dark, secs, w);
}

/// Gambar maskot dengan pose & aktivitas hidup (jalan-jalan, makan, minum, tidur, bermain, musik, membaca).
pub fn paint_animated(kind: Mascot, b: Bounds<Pixels>, pose: MascotPose, dark: bool, secs: f32, w: &mut Window) {
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (bw, bh) = (f32::from(b.size.width), f32::from(b.size.height));
    let mctx = MCtx { x0, y0, bw, bh, s: bh, dark, secs, pose };
    let p = |fx: f32, fy: f32| mctx.p(fx, fy);
    let s = bh;
    match kind {
        Mascot::Owl => {
            let body = if dark { hsla(0.07, 0.35, 0.42, 1.) } else { hsla(0.07, 0.4, 0.38, 1.) };
            let belly = if dark { hsla(0.09, 0.35, 0.72, 1.) } else { hsla(0.09, 0.45, 0.78, 1.) };
            let face = if dark { hsla(0.09, 0.3, 0.62, 1.) } else { hsla(0.09, 0.4, 0.7, 1.) };
            let sway = 0.015 * (secs * 1.1).sin();
            let c = |fx: f32, fy: f32| p(fx + sway * (1. - fy), fy);
            poly(w, &[c(0.3, 0.3), c(0.34, 0.08), c(0.44, 0.24)], body);
            poly(w, &[c(0.7, 0.3), c(0.66, 0.08), c(0.56, 0.24)], body);
            ellipse(w, c(0.5, 0.62), bw * 0.24, s * 0.38, body);
            ellipse(w, c(0.5, 0.74), bw * 0.15, s * 0.22, belly);
            for i in 0..3 {
                let fy = 0.66 + i as f32 * 0.08;
                let mut pb = PathBuilder::stroke(px(1.));
                pb.move_to(c(0.44, fy));
                pb.curve_to(c(0.56, fy), c(0.5, fy + 0.04));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, Hsla { a: 0.5, ..body });
                }
            }
            let er = s * 0.12;
            let open = mctx.eye_open(0.0);
            for fx in [0.4, 0.6] {
                ellipse(w, c(fx, 0.4), er * 1.25, er * 1.25, face);
                if open > 0.35 {
                    ellipse(w, c(fx, 0.4), er, er * open, hsla(0.14, 0.9, 0.62, 1.));
                    let look = mctx.look_dx() + 0.008 * (secs * 0.5).sin();
                    dot(w, c(fx + look, 0.4 + mctx.look_dy()), er * 0.5, hsla(0., 0., 0.08, 1.));
                    dot(w, c(fx + look - 0.015, 0.37 + mctx.look_dy()), er * 0.16, hsla(0., 0., 1., 0.9));
                } else {
                    mctx.closed_eye(w, c(fx, 0.4), er * 0.85, hsla(0., 0., 0.12, 1.));
                }
            }
            poly(w, &[c(0.47, 0.47), c(0.53, 0.47), c(0.5, 0.56)], hsla(0.1, 0.85, 0.5, 1.));
            for fx in [0.43, 0.57] {
                for d in [-0.025f32, 0., 0.025] {
                    dot(w, p(fx + d, 0.98), s * 0.03, hsla(0.1, 0.8, 0.5, 1.));
                }
            }
        }
        Mascot::Penguin => {
            let back = if dark { hsla(0.62, 0.2, 0.3, 1.) } else { hsla(0.62, 0.25, 0.18, 1.) };
            let white = hsla(0.6, 0.1, 0.96, 1.);
            let sway = 0.02 * (secs * 1.4).sin();
            let c = |fx: f32, fy: f32| p(fx + sway * (1. - fy), fy);
            ellipse(w, c(0.5, 0.62), bw * 0.24, s * 0.44, back);
            ellipse(w, c(0.5, 0.7), bw * 0.16, s * 0.34, white);
            ellipse(w, c(0.5, 0.36), bw * 0.15, s * 0.14, white);
            let open = mctx.eye_open(0.9);
            for fx in [0.43, 0.57] {
                if open > 0.35 {
                    ellipse(w, c(fx + mctx.look_dx(), 0.34 + mctx.look_dy()), s * 0.04, s * 0.045 * open, hsla(0., 0., 0.08, 1.));
                } else {
                    mctx.closed_eye(w, c(fx, 0.34), s * 0.045, hsla(0., 0., 0.08, 1.));
                }
            }
            poly(w, &[c(0.46, 0.41), c(0.54, 0.41), c(0.5, 0.48)], hsla(0.09, 0.9, 0.55, 1.));
            for fx in [0.38, 0.62] {
                dot(w, c(fx, 0.44), s * 0.03, hsla(0.97, 0.7, 0.75, 0.6));
            }
            let flap = 0.05 * (secs * 2.2).sin();
            poly(w, &[c(0.27, 0.5), c(0.2, 0.78 + flap), c(0.3, 0.75)], back);
            poly(w, &[c(0.73, 0.5), c(0.8, 0.78 + flap), c(0.7, 0.75)], back);
        }
        Mascot::Crab => {
            let shell = hsla(0.02, 0.75, if dark { 0.58 } else { 0.52 }, 1.);
            let side = 0.03 * (secs * 0.9).sin();
            let c = |fx: f32, fy: f32| p(fx + side, fy);
            for (dir, ph) in [(-1.0f32, 0.0f32), (1.0, 1.6)] {
                let lift = 0.06 * (secs * 2. + ph).sin().max(0.);
                let base = c(0.5 + dir * 0.22, 0.54);
                let tip = c(0.5 + dir * 0.35, 0.25 - lift);
                let mut pb = PathBuilder::stroke(px((s * 0.06).max(2.)));
                pb.move_to(base);
                pb.line_to(tip);
                if let Ok(path) = pb.build() {
                    w.paint_path(path, shell);
                }
                // Capit dua jari berbentuk V sejati (bukan poligon alpha 0)
                let pinch = 0.02 * (secs * 3.0 + ph).sin().abs();
                poly(w, &[c(0.5 + dir * 0.33, 0.27 - lift), c(0.5 + dir * 0.42, 0.14 - lift - pinch), c(0.5 + dir * 0.37, 0.23 - lift)], shell);
                poly(w, &[c(0.5 + dir * 0.33, 0.27 - lift), c(0.5 + dir * 0.27, 0.14 - lift - pinch), c(0.5 + dir * 0.33, 0.22 - lift)], shell);
                dot(w, tip, s * 0.055, shell);
            }
            ellipse(w, c(0.5, 0.60), bw * 0.24, s * 0.19, shell);
            let open = mctx.eye_open(2.3);
            for fx in [0.43, 0.57] {
                let mut pb = PathBuilder::stroke(px(2.));
                pb.move_to(c(fx, 0.48));
                pb.line_to(c(fx, 0.34));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, shell);
                }
                dot(w, c(fx, 0.32), s * 0.06, hsla(0., 0., 0.98, 1.));
                if open > 0.35 {
                    ellipse(w, c(fx + mctx.look_dx() * 0.6, 0.32 + mctx.look_dy() * 0.6), s * 0.03, s * 0.032 * open, hsla(0., 0., 0.08, 1.));
                } else {
                    mctx.closed_eye(w, c(fx, 0.32), s * 0.04, hsla(0., 0., 0.08, 1.));
                }
            }
            // Senyum kepiting di fy = 0.55 agar 100% terlihat di atas tepi composer
            mctx.smile(w, 0., 0.5 + side, 0.55, 0.06, 0.04);
        }
        Mascot::Turtle => {
            let skin = hsla(0.3, 0.45, if dark { 0.55 } else { 0.45 }, 1.);
            let shell = hsla(0.33, 0.5, if dark { 0.35 } else { 0.3 }, 1.);
            let bob = 0.02 * (secs * 1.3).sin();
            let head = p(0.7, 0.36 + bob);
            ellipse(w, head, s * 0.15, s * 0.13, skin);
            ellipse(w, p(0.45, 0.68), bw * 0.3, s * 0.3, shell);
            for (fx, fy) in [(0.35, 0.6), (0.5, 0.55), (0.62, 0.65), (0.42, 0.75), (0.55, 0.78)] {
                dot(w, p(fx, fy), s * 0.06, hsla(0.3, 0.4, if dark { 0.45 } else { 0.4 }, 1.));
            }
            // Koordinat mata & senyum pakai `p(...)` agar aman saat flip horizontal!
            let open = mctx.eye_open(3.1);
            if open > 0.35 {
                ellipse(w, p(0.745 + mctx.look_dx(), 0.33 + bob + mctx.look_dy()), s * 0.03, s * 0.035 * open, hsla(0., 0., 0.08, 1.));
            } else {
                mctx.closed_eye(w, p(0.745, 0.33 + bob), s * 0.036, hsla(0., 0., 0.08, 1.));
            }
            mctx.smile(w, 0., 0.76, 0.41 + bob, 0.045, 0.032);
        }
        Mascot::Frog => {
            let green = hsla(0.3, 0.55, if dark { 0.5 } else { 0.42 }, 1.);
            let belly = hsla(0.18, 0.5, 0.78, 1.);
            let breathe = 1. + 0.03 * (secs * 2.5).sin();
            ellipse(w, p(0.5, 0.66), bw * 0.27 * breathe, s * 0.3, green);
            ellipse(w, p(0.5, 0.74), bw * 0.16, s * 0.18, belly);
            let open = mctx.eye_open(0.4);
            for fx in [0.36, 0.64] {
                dot(w, p(fx, 0.36), s * 0.11, green);
                dot(w, p(fx, 0.35), s * 0.075, hsla(0., 0., 0.98, 1.));
                if open > 0.35 {
                    ellipse(w, p(fx + mctx.look_dx(), 0.35 + mctx.look_dy()), s * 0.04, s * 0.045 * open, hsla(0., 0., 0.08, 1.));
                } else {
                    mctx.closed_eye(w, p(fx, 0.35), s * 0.05, hsla(0., 0., 0.08, 1.));
                }
            }
            mctx.smile(w, 0., 0.5, 0.52, 0.12, 0.08);
            for fx in [0.34, 0.66] {
                dot(w, p(fx, 0.5), s * 0.03, hsla(0.97, 0.7, 0.7, 0.6));
            }
        }
        Mascot::Cat => {
            let fur = if dark { hsla(0.07, 0.15, 0.62, 1.) } else { hsla(0.0, 0.0, 0.22, 1.) };
            let inner = hsla(0.97, 0.55, 0.72, 1.);
            let wag = (secs * 1.6).sin();
            let mut pb = PathBuilder::stroke(px((s * 0.07).max(3.)));
            pb.move_to(p(0.66, 0.95));
            pb.curve_to(p(0.88 + 0.06 * wag, 0.45), p(0.95, 0.95));
            if let Ok(path) = pb.build() {
                w.paint_path(path, fur);
            }
            ellipse(w, p(0.47, 0.76), bw * 0.22, s * 0.25, fur);
            let tilt = 0.01 * (secs * 0.7).sin();
            let h = |fx: f32, fy: f32| p(fx + tilt, fy);
            ellipse(w, h(0.47, 0.42), bw * 0.19, s * 0.2, fur);
            poly(w, &[h(0.31, 0.36), h(0.33, 0.12), h(0.44, 0.27)], fur);
            poly(w, &[h(0.63, 0.36), h(0.61, 0.12), h(0.5, 0.27)], fur);
            poly(w, &[h(0.34, 0.31), h(0.35, 0.18), h(0.41, 0.27)], inner);
            poly(w, &[h(0.6, 0.31), h(0.59, 0.18), h(0.53, 0.27)], inner);
            let open = mctx.eye_open(1.7);
            let eye = hsla(0.3, 0.75, 0.55, 1.);
            for fx in [0.4, 0.54] {
                if open > 0.35 {
                    ellipse(w, h(fx, 0.41), s * 0.05, s * 0.06 * open, eye);
                    ellipse(w, h(fx + mctx.look_dx(), 0.41 + mctx.look_dy()), s * 0.015, s * 0.05 * open, hsla(0., 0., 0.05, 1.));
                } else {
                    mctx.closed_eye(w, h(fx, 0.41), s * 0.048, hsla(0., 0., if dark { 0.15 } else { 0.85 }, 1.));
                }
            }
            poly(w, &[h(0.45, 0.48), h(0.49, 0.48), h(0.47, 0.51)], inner);
            let whisk = Hsla { a: 0.7, ..hsla(0., 0., if dark { 0.9 } else { 0.75 }, 1.) };
            for (dx, dy) in [(-1.0f32, -0.02f32), (-1.0, 0.02), (1.0, -0.02), (1.0, 0.02)] {
                let mut pb = PathBuilder::stroke(px(0.8));
                pb.move_to(h(0.47 + dx * 0.05, 0.5));
                pb.line_to(h(0.47 + dx * 0.2, 0.5 + dy * 2.));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, whisk);
                }
            }
            for fx in [0.41, 0.53] {
                ellipse(w, p(fx, 0.97), bw * 0.05, s * 0.04, fur);
            }
        }
        other => {
            let _ = festivals::paint(other, &mctx, w)
                || nature::paint(other, &mctx, w)
                || space_places::paint(other, &mctx, w)
                || weather::paint(other, &mctx, w)
                || worlds::paint(other, &mctx, w)
                || more::paint(other, &mctx, w);
        }
    }
    activities::paint_activity_overlay(kind, &mctx, w);
    activities::paint_mood_overlay(&mctx, w);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maskot_otomatis() {
        assert_eq!(Mascot::resolve("auto", Some(Scene::Stars)), Some(Mascot::Owl));
        assert_eq!(Mascot::resolve("auto", Some(Scene::Beach)), Some(Mascot::Crab));
        assert_eq!(Mascot::resolve("auto", Some(Scene::Reef)), Some(Mascot::Turtle));
        assert_eq!(Mascot::resolve("auto", Some(Scene::Rain)), Some(Mascot::Frog));
        assert_eq!(Mascot::resolve("auto", Some(Scene::Snow)), Some(Mascot::Penguin));
        assert_eq!(Mascot::resolve("auto", Some(Scene::Eid)), Some(Mascot::Lamb));
        assert_eq!(Mascot::resolve("auto", Some(Scene::MistyForest)), Some(Mascot::Fox));
        assert_eq!(Mascot::resolve("auto", Some(Scene::DeepSpace)), Some(Mascot::Astronaut));
        assert_eq!(Mascot::resolve("auto", Some(Scene::MidnightAurora)), Some(Mascot::ArcticFox));
        assert_eq!(Mascot::resolve("auto", Some(Scene::SwissAlps)), Some(Mascot::AlpineCow));
        assert_eq!(Mascot::resolve("auto", Some(Scene::SpongeBikini)), Some(Mascot::SpongeBuddy));
        assert_eq!(Mascot::resolve("auto", Some(Scene::MinionLab)), Some(Mascot::YellowMinion));
        assert_eq!(Mascot::resolve("auto", Some(Scene::SpiderCity)), Some(Mascot::SpiderHero));
        assert!(Mascot::ALL.len() >= 161);
        assert_eq!(Mascot::Cat.diet(), Diet::Snack);
        assert_eq!(MascotActivity::ALL.len(), 59);
        let mut ids = std::collections::HashSet::new();
        for m in Mascot::ALL {
            assert!(ids.insert(m.id()), "id maskot duplikat: {}", m.id());
            assert_eq!(Mascot::resolve(m.id(), None), Some(m));
            let _ = m.diet();
        }
        for sc in Scene::ALL {
            let _ = Mascot::for_scene(sc);
        }
        assert_eq!(Mascot::resolve("auto", None), None);
        assert_eq!(Mascot::resolve("off", Some(Scene::Stars)), None);
        assert_eq!(Mascot::resolve("cat", None), Some(Mascot::Cat));
        assert_eq!(Mascot::resolve("boba_cat", None), Some(Mascot::BobaCat));
    }
    #[test]
    fn kedip_singkat() {
        assert!(eye_open(1.0, 0.) == 1.);
        assert!(eye_open(4.2 + 0.075, 0.) < 0.2);
    }
    #[test]
    fn undian_maskot_selalu_berganti() {
        for seed in 0..200 {
            let prev = Mascot::ALL[(seed as usize) % Mascot::ALL.len()];
            assert_ne!(pick_other(seed, Some(prev)), prev);
        }
    }
    #[test]
    fn kehidupan_maskot_beragam_dan_terbatas() {
        let mut life = MascotLife::new(17);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..12000 {
            let (px_n, pose) = life.advance(0.15, Mascot::Cat, true);
            assert!((0.0..=1.0).contains(&px_n), "posisi jalan keluar composer: {px_n}");
            seen.insert(pose.activity);
        }
        assert!(seen.iter().any(|a| a.is_travel()), "harus pernah berpindah di composer");
        assert!(seen.len() >= 45, "aktivitas maskot kurang beragam: {}", seen.len());
    }
    #[test]
    fn rombongan_maskot_dinamis_dan_sosial() {
        assert_eq!(MascotMood::ALL.len(), 14);
        assert_eq!(GroupEventKind::ALL.len(), 28);

        // 1) Saat ganti suasana/sesi, jumlah awal & posisi awal acak (bukan titik tetap!)
        let mut init_counts = std::collections::HashSet::new();
        let mut init_positions = Vec::new();
        for epoch in 1..=30u64 {
            let mut tr = MascotTroupe::new(101);
            let frame = tr.advance(0.05, Mascot::Cat, epoch, Some(Scene::Beach), CrowdPreset::Lively, ChatSignal::default(), true);
            assert!((MIN_MASCOTS..=MAX_MASCOTS).contains(&tr.len()));
            init_counts.insert(tr.len());
            if let Some(first) = frame.members.first() {
                init_positions.push(first.pos_x);
            }
        }
        assert!(init_counts.len() >= 3, "jumlah awal sesi harus bervariasi: {init_counts:?}");
        let min_p = init_positions.iter().copied().fold(1.0f32, f32::min);
        let max_p = init_positions.iter().copied().fold(0.0f32, f32::max);
        assert!(max_p - min_p > 0.45, "posisi awal harus bebas acak, bukan tetap ({min_p}..{max_p})");

        // 2) Simulasi panjang: jumlah berubah naik-turun dalam 1..=8, SELALU di atas composer (tak keluar samping),
        //    muncul efek tanah/poof, teman mungil, balon obrolan, 14 mood bervariasi, dan 28 event sosial muncul!
        let mut troupe = MascotTroupe::new(77);
        let mut min_seen = usize::MAX;
        let mut max_seen = 0usize;
        let mut grew = false;
        let mut shrank = false;
        let mut prev_len = 0usize;
        let mut seen_events = std::collections::HashSet::new();
        let mut seen_moods = std::collections::HashSet::new();
        let mut saw_transition_fx = false;
        let mut saw_mixed_group_and_solo = false;
        let mut saw_mini_buddy = false;
        let mut saw_bubble = false;

        for step in 0..24000 {
            let frame = troupe.advance(0.10, Mascot::Fox, 1, Some(Scene::MistyForest), CrowdPreset::Lively, ChatSignal::default(), true);
            let len = troupe.len();
            assert!((MIN_MASCOTS..=MAX_MASCOTS).contains(&len), "jumlah maskot keluar 1..=8: {len}");
            assert!(
                frame.members.iter().any(|m| m.mascot == Mascot::Fox),
                "maskot utama harus selalu hadir"
            );
            for m in &frame.members {
                assert!(
                    (0.03..=0.97).contains(&m.pos_x),
                    "maskot tidak boleh berjalan/pergi ke luar tepi composer: pos_x={}",
                    m.pos_x
                );
                if m.scale < 0.90 {
                    saw_mini_buddy = true;
                }
                seen_moods.insert(m.pose.mood);
            }
            if !frame.fx.is_empty() {
                saw_transition_fx = true;
            }
            if !frame.bubbles.is_empty() {
                saw_bubble = true;
            }
            let unique_kinds: std::collections::HashSet<&str> = frame.members.iter().map(|m| m.mascot.id()).collect();
            assert_eq!(unique_kinds.len(), frame.members.len(), "tidak boleh ada maskot kembar dalam satu rombongan");
            if step > 0 {
                if len > prev_len {
                    grew = true;
                }
                if len < prev_len {
                    shrank = true;
                }
            }
            prev_len = len;
            min_seen = min_seen.min(len);
            max_seen = max_seen.max(len);
            for ev in &frame.events {
                seen_events.insert(ev.kind);
            }
            let in_ev: usize = frame.events.iter().map(|e| e.member_xs.len()).sum();
            if in_ev >= 2 && frame.members.len() > in_ev {
                saw_mixed_group_and_solo = true;
            }
        }
        assert!(grew && shrank, "jumlah maskot harus bisa bertambah & berkurang (min={min_seen}, max={max_seen})");
        assert!(max_seen >= 5, "rombongan harus bisa berkembang ramai (max={max_seen})");
        assert!(saw_transition_fx, "efek muncul/menyelam ke tanah atau poof harus pernah tampil");
        assert!(saw_mini_buddy, "teman mungil (mini buddy) harus pernah muncul");
        assert!(saw_bubble, "balon obrolan kartun harus pernah muncul");
        assert!(saw_mixed_group_and_solo, "harus bisa ada yang berkelompok sambil yang lain solo");
        assert!(seen_moods.len() >= 12, "ragam mood kurang banyak: {}", seen_moods.len());
        assert!(seen_events.len() >= 20, "ragam event sosial kurang banyak: {}", seen_events.len());
    }

    #[test]
    fn interaksi_chat_mouse_preset_dan_sifat() {
        // Preset Solo = selalu 1; Preset Party = 5..=8
        let mut solo = MascotTroupe::new(11);
        let _ = solo.advance(0.1, Mascot::Owl, 1, Some(Scene::Stars), CrowdPreset::Solo, ChatSignal::default(), true);
        assert_eq!(solo.len(), 1);

        let mut party = MascotTroupe::new(22);
        let _ = party.advance(0.1, Mascot::Penguin, 1, Some(Scene::Snow), CrowdPreset::Party, ChatSignal::default(), true);
        assert!((5..=8).contains(&party.len()), "mode pesta harus 5..=8: {}", party.len());

        // Sinyal butuh perhatian & selebrasi selesai
        let attn = ChatSignal { needs_attention: true, ..ChatSignal::default() };
        let f_attn = solo.advance(0.1, Mascot::Owl, 1, Some(Scene::Stars), CrowdPreset::Solo, attn, true);
        assert_eq!(f_attn.members[0].pose.activity, MascotActivity::WaveHello);
        assert_eq!(f_attn.members[0].pose.eye_mode, EyeMode::Surprised);

        let celeb = ChatSignal { celebrate_secs: 2.0, ..ChatSignal::default() };
        let f_celeb = solo.advance(0.1, Mascot::Owl, 1, Some(Scene::Stars), CrowdPreset::Solo, celeb, true);
        assert_eq!(f_celeb.members[0].pose.activity, MascotActivity::Cheer);

        // Interaksi klik: elus maskot (3× -> pusing!) + lempar prop di area kosong
        let lead_x = f_celeb.members[0].pos_x;
        let _ = solo.on_click(lead_x, false, Some(Scene::Stars), CrowdPreset::Solo);
        let _ = solo.on_click(lead_x, false, Some(Scene::Stars), CrowdPreset::Solo);
        let _ = solo.on_click(lead_x, false, Some(Scene::Stars), CrowdPreset::Solo);
        let f_dizzy = solo.advance(0.05, Mascot::Owl, 1, Some(Scene::Stars), CrowdPreset::Solo, ChatSignal::default(), true);
        assert_eq!(f_dizzy.members[0].pose.mood, MascotMood::Dizzy);
        assert!(!f_dizzy.bubbles.is_empty());

        let empty_x = if lead_x > 0.5 { 0.12 } else { 0.88 };
        let _ = solo.on_click(empty_x, false, Some(Scene::Stars), CrowdPreset::Solo);
        let f_prop = solo.advance(0.05, Mascot::Owl, 1, Some(Scene::Stars), CrowdPreset::Solo, ChatSignal::default(), true);
        assert!(!f_prop.props.is_empty(), "klik ruang kosong harus melempar camilan/bola");

        // Panggil teman & mulai pesta segera
        assert!(solo.invite_now(Some(Scene::Beach), CrowdPreset::Lively).is_some());
        assert!(solo.start_party_now(Some(Scene::Beach), CrowdPreset::Lively));
        assert!(!solo.active_event_kinds().is_empty());

        // Semua 5 sifat terwakili pada Mascot::ALL
        let traits: std::collections::HashSet<u8> = Mascot::ALL
            .into_iter()
            .map(|m| match MascotTrait::of(m) {
                MascotTrait::Playful => 0,
                MascotTrait::Mischievous => 1,
                MascotTrait::Chill => 2,
                MascotTrait::Brainy => 3,
                MascotTrait::Showoff => 4,
            })
            .collect();
        assert_eq!(traits.len(), 5);
    }
}
