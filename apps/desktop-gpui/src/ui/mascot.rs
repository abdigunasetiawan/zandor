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
            | Mascot::Heron => Diet::Fish,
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

/// Variasi aktivitas hidup maskot di tepi atas composer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MascotActivity {
    Idle,
    Walk,
    Eat,
    Drink,
    Sleep,
    PlayBall,
    PlayButterfly,
    Vibe,
    Read,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EyeMode {
    Normal,
    Sleep,
    Happy,
    Look(f32, f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diet {
    Fish,
    Bamboo,
    Carrot,
    Banana,
    Burger,
    Acorn,
    Berry,
    Cheese,
    Honey,
    Leaf,
    Seed,
    Battery,
    StarCandy,
    Cookie,
    Onigiri,
}

/// Pose dan ekspresi frame aktif yang diterapkan otomatis ke seluruh 161 maskot.
#[derive(Clone, Copy, Debug)]
pub struct MascotPose {
    pub activity: MascotActivity,
    pub progress: f32,
    pub act_secs: f32,
    pub flip_x: bool,
    pub dy: f32,
    pub sx: f32,
    pub sy: f32,
    pub tilt: f32,
    pub eye_mode: EyeMode,
    pub munch: f32,
}

impl MascotPose {
    pub fn idle() -> Self {
        Self {
            activity: MascotActivity::Idle,
            progress: 0.,
            act_secs: 0.,
            flip_x: false,
            dy: 0.,
            sx: 1.,
            sy: 1.,
            tilt: 0.,
            eye_mode: EyeMode::Normal,
            munch: 0.,
        }
    }
}

/// Mesin kehidupan maskot: mengatur perpindahan jalan-jalan sepanjang composer dan siklus aktivitas
/// (makan, minum, tidur, bermain bola/kupu-kupu, bersenandung, membaca, santai) secara organik & variatif.
#[derive(Clone, Debug)]
pub struct MascotLife {
    pub pos_x: f32,
    start_x: f32,
    target_x: f32,
    facing_left: bool,
    pub activity: MascotActivity,
    act_secs: f32,
    duration: f32,
    step: u32,
    seed: u32,
    last_mascot: Option<Mascot>,
}

impl Default for MascotLife {
    fn default() -> Self {
        Self::new(42)
    }
}

impl MascotLife {
    pub fn new(seed: u32) -> Self {
        Self {
            pos_x: 0.90,
            start_x: 0.90,
            target_x: 0.90,
            facing_left: true,
            activity: MascotActivity::Idle,
            act_secs: 0.,
            duration: 2.6,
            step: 0,
            seed,
            last_mascot: None,
        }
    }

    fn pick_next(&mut self, mascot: Mascot) {
        self.step = self.step.wrapping_add(1);
        let id_hash = mascot.id().bytes().fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
        let h = self.seed.wrapping_add(self.step.wrapping_mul(97)).wrapping_add(id_hash);
        let r = super::backdrop::rnd(h, 409);

        // Variasi seimbang: ~30% jalan-jalan di composer, sisanya makan, minum, tidur, bermain, musik, membaca, santai.
        let candidates = [
            MascotActivity::Walk,
            MascotActivity::Eat,
            MascotActivity::Walk,
            MascotActivity::Drink,
            MascotActivity::PlayBall,
            MascotActivity::Walk,
            MascotActivity::Sleep,
            MascotActivity::Vibe,
            MascotActivity::PlayButterfly,
            MascotActivity::Read,
            MascotActivity::Idle,
        ];
        let mut idx = ((r * candidates.len() as f32) as usize) % candidates.len();
        let mut next = candidates[idx];
        // Jangan mengulang aktivitas non-Walk yang sama berturut-turut, dan pada langkah pertama langsung beraksi!
        if self.step == 1 {
            next = MascotActivity::Walk;
        } else if next == self.activity {
            idx = (idx + 1) % candidates.len();
            next = candidates[idx];
        }
        self.activity = next;
        self.act_secs = 0.;
        let r2 = super::backdrop::rnd(h, 733);
        match next {
            MascotActivity::Walk => {
                self.start_x = self.pos_x;
                // Pilih tujuan di sepanjang tepi composer minimal berjarak 0.24 agar langkahnya terasa hidup
                let mut tx = 0.08 + r2 * 0.84;
                if (tx - self.pos_x).abs() < 0.24 {
                    tx = if self.pos_x > 0.5 { 0.10 + r2 * 0.28 } else { 0.62 + r2 * 0.28 };
                }
                self.target_x = tx.clamp(0.06, 0.94);
                self.facing_left = self.target_x < self.start_x;
                let dist = (self.target_x - self.start_x).abs();
                self.duration = (dist / 0.14).clamp(2.2, 5.8);
            }
            MascotActivity::Eat => {
                self.facing_left = self.pos_x > 0.55;
                self.duration = 6.5 + r2 * 3.5;
            }
            MascotActivity::Drink => {
                self.facing_left = self.pos_x > 0.55;
                self.duration = 5.5 + r2 * 3.0;
            }
            MascotActivity::Sleep => {
                self.duration = 8.0 + r2 * 4.5;
            }
            MascotActivity::PlayBall => {
                self.facing_left = self.pos_x > 0.55;
                self.duration = 6.5 + r2 * 3.5;
            }
            MascotActivity::PlayButterfly => {
                self.duration = 6.5 + r2 * 3.5;
            }
            MascotActivity::Vibe => {
                self.duration = 6.0 + r2 * 3.5;
            }
            MascotActivity::Read => {
                self.facing_left = self.pos_x > 0.55;
                self.duration = 6.5 + r2 * 3.5;
            }
            MascotActivity::Idle => {
                self.duration = 3.2 + r2 * 2.2;
            }
        }
    }

    /// Majukan jam kehidupan sebanyak `dt` detik; kembalikan `(pos_x ∈ 0..=1, MascotPose)`.
    pub fn advance(&mut self, dt: f32, mascot: Mascot, animate: bool) -> (f32, MascotPose) {
        if !animate {
            return (0.90, MascotPose::idle());
        }
        if self.last_mascot != Some(mascot) {
            self.last_mascot = Some(mascot);
            self.act_secs = 0.;
            self.activity = MascotActivity::Idle;
            self.duration = 2.0;
            self.step = 0;
        }
        self.act_secs += dt.clamp(0., 0.25);
        if self.act_secs >= self.duration {
            self.pick_next(mascot);
        }
        let t = self.act_secs;
        let p = (t / self.duration.max(0.1)).clamp(0., 1.);
        let mut pose = MascotPose {
            activity: self.activity,
            progress: p,
            act_secs: t,
            flip_x: self.facing_left,
            dy: 0.,
            sx: 1.,
            sy: 1.,
            tilt: 0.,
            eye_mode: EyeMode::Normal,
            munch: 0.,
        };
        match self.activity {
            MascotActivity::Walk => {
                // Smoothstep horizontal melintasi composer + langkah loncat kecil berirama
                let ease = p * p * (3.0 - 2.0 * p);
                self.pos_x = self.start_x + (self.target_x - self.start_x) * ease;
                let stride = (t * 7.8).sin();
                let hop = stride.abs();
                pose.dy = -0.055 * hop;
                pose.sx = 1.0 + 0.045 * (1.0 - hop) - 0.03 * hop;
                pose.sy = 1.0 - 0.045 * (1.0 - hop) + 0.04 * hop;
                pose.tilt = 0.045 * (0.6 + 0.4 * stride);
                pose.eye_mode = EyeMode::Look(0.8, 0.0);
            }
            MascotActivity::Eat => {
                let chew = (t * 6.5).sin() * 0.5 + 0.5;
                let happy_phase = (t * 0.85).sin() > 0.35;
                pose.munch = chew;
                pose.tilt = 0.055 + 0.025 * chew;
                pose.sx = 1.0 + 0.04 * chew;
                pose.sy = 1.0 - 0.04 * chew;
                pose.dy = 0.012 * chew;
                pose.eye_mode = if happy_phase { EyeMode::Happy } else { EyeMode::Look(0.75, 0.55) };
            }
            MascotActivity::Drink => {
                let sip = ((t * 1.4).sin()).max(0.0);
                pose.munch = sip * 0.6;
                pose.tilt = 0.035 + 0.045 * sip;
                pose.sy = 1.0 - 0.025 * sip;
                pose.eye_mode = if sip > 0.45 { EyeMode::Happy } else { EyeMode::Look(0.7, 0.35) };
            }
            MascotActivity::Sleep => {
                let settle = (t / 0.7).min(1.0) * ((self.duration - t) / 0.6).clamp(0.0, 1.0);
                let breath = (t * 1.45).sin();
                pose.dy = 0.055 * settle + 0.01 * breath;
                pose.sx = 1.0 + 0.04 * settle + 0.022 * breath;
                pose.sy = 1.0 - 0.06 * settle - 0.025 * breath;
                pose.tilt = 0.05 * settle + 0.015 * breath;
                pose.eye_mode = if settle > 0.35 { EyeMode::Sleep } else { EyeMode::Normal };
            }
            MascotActivity::PlayBall => {
                let bounce = (t * 4.4).sin().abs();
                pose.dy = -0.065 * bounce.powf(1.3);
                pose.sx = 1.0 + 0.04 * (1.0 - bounce);
                pose.sy = 1.0 - 0.04 * (1.0 - bounce) + 0.045 * bounce;
                pose.tilt = 0.035 * (t * 4.4).cos();
                pose.eye_mode = EyeMode::Look(0.85, 0.4 - bounce * 0.9);
            }
            MascotActivity::PlayButterfly => {
                let orbit = t * 2.1;
                let hop = (t * 3.8).sin().abs();
                pose.dy = -0.045 * hop * ((t * 1.2).sin().max(0.0));
                pose.tilt = 0.05 * orbit.cos();
                pose.eye_mode = EyeMode::Look(orbit.cos() * 0.85, -0.75);
            }
            MascotActivity::Vibe => {
                let beat = (t * 4.6).sin();
                let bounce = (t * 9.2).sin().abs();
                pose.tilt = 0.075 * beat;
                pose.dy = -0.035 * bounce;
                pose.sx = 1.0 + 0.03 * (1.0 - bounce);
                pose.sy = 1.0 - 0.03 * (1.0 - bounce) + 0.03 * bounce;
                pose.eye_mode = if (t * 0.9).sin() > -0.2 { EyeMode::Happy } else { EyeMode::Normal };
            }
            MascotActivity::Read => {
                let nod = (t * 1.3).sin();
                pose.tilt = 0.05 + 0.012 * nod;
                pose.dy = 0.015;
                pose.eye_mode = EyeMode::Look(0.65, 0.7);
            }
            MascotActivity::Idle => {
                let glance = (t * 0.9).sin();
                pose.sy = 1.0 + 0.018 * (t * 1.8).sin();
                pose.eye_mode = if glance > 0.65 {
                    EyeMode::Look(0.75, -0.1)
                } else if glance < -0.65 {
                    EyeMode::Look(-0.75, -0.1)
                } else {
                    EyeMode::Normal
                };
            }
        }
        (self.pos_x, pose)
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

    /// Keterbukaan mata efektif — otomatis tertutup penuh saat `EyeMode::Sleep` atau melengkung saat `EyeMode::Happy`.
    pub fn eye_open(&self, phase: f32) -> f32 {
        match self.pose.eye_mode {
            EyeMode::Sleep | EyeMode::Happy => 0.08,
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

    /// Garis mata tertutup ekspresif: tidur (`◡` tenang), senang (`◠` ceria), atau kedip biasa (`—`).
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
        for fx in [lx, rx] {
            let pt = self.c(sway, fx, fy);
            if open > 0.35 {
                let look_pt = self.c(sway, fx + ldx, fy + ldy);
                if let Some(ir) = iris {
                    ellipse(w, pt, r * 1.15, r * 1.15 * open, ir);
                    ellipse(w, look_pt, r * 0.62, r * 0.65 * open, pupil);
                } else {
                    ellipse(w, look_pt, r, r * 1.08 * open, pupil);
                }
                dot(w, point(look_pt.x - px(r * 0.3), look_pt.y - px(r * 0.3)), (r * 0.32).max(1.), hsla(0., 0., 1., 0.9));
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
    paint_activity_overlay(kind, &mctx, w);
}

/// Gambar properti & partikel aktivitas hidup (makanan, minuman+uap, Zzz tidur, bola, kupu-kupu, not musik, buku, debu langkah).
fn paint_activity_overlay(kind: Mascot, m: &MCtx, w: &mut Window) {
    let t = m.pose.act_secs;
    let d = m.facing_sign(); // +1 kanan, -1 kiri
    let s = m.s;
    let front_x = 0.5 + d * 0.36;
    let ledge_y = 0.61; // tepat di tepi atas composer

    match m.pose.activity {
        MascotActivity::Walk => {
            // Kepulan debu langkah kecil memudar di belakang maskot saat berjalan di atas composer
            let dust_c = hsla(0.1, 0.15, if m.dark { 0.85 } else { 0.45 }, 1.);
            for i in 0..3u32 {
                let ph = (t * 2.2 + i as f32 * 0.33).rem_euclid(1.0);
                let px_f = 0.5 - d * (0.24 + ph * 0.24);
                let py_f = 0.64 - ph * 0.10;
                let a = (1.0 - ph) * 0.42;
                dot(w, m.raw(px_f, py_f), s * (0.028 + ph * 0.025), Hsla { a, ..dust_c });
            }
        }
        MascotActivity::Eat => {
            let chew_bob = 0.015 * (t * 6.5).sin().abs();
            let fc = m.raw(front_x, ledge_y - chew_bob);
            paint_food(kind.diet(), fc, s, m.dark, w);
            // Remah makanan kecil berjatuhan saat mengunyah
            let crumb = hsla(0.10, 0.72, 0.62, 1.);
            for i in 0..3u32 {
                let ph = (t * 2.4 + i as f32 * 0.35).rem_euclid(1.0);
                let cx = 0.5 + d * (0.14 + ph * 0.14) + (i as f32 - 1.) * 0.03;
                let cy = 0.52 + ph * 0.14;
                dot(w, m.raw(cx, cy), s * 0.016, Hsla { a: (1.0 - ph) * 0.75, ..crumb });
            }
        }
        MascotActivity::Drink => {
            let sip_lift = ((t * 1.4).sin()).max(0.0) * 0.055;
            let cup_x = front_x - d * sip_lift * 0.6;
            let cup_y = ledge_y - 0.03 - sip_lift;
            let cc = m.raw(cup_x, cup_y);
            let cup_c = if m.dark { hsla(0.56, 0.55, 0.72, 0.96) } else { hsla(0.05, 0.68, 0.58, 0.96) };
            let lid_c = hsla(0., 0., 0.96, 0.96);
            // Gelas/cangkir minuman + sedotan + uap hangat melayang ke atas
            let b = Bounds::new(point(cc.x - px(s * 0.085), cc.y - px(s * 0.10)), size(px(s * 0.17), px(s * 0.18)));
            w.paint_quad(fill(b, cup_c).corner_radii(px(3.5)));
            let rim = Bounds::new(point(cc.x - px(s * 0.095), cc.y - px(s * 0.115)), size(px(s * 0.19), px(s * 0.035)));
            w.paint_quad(fill(rim, lid_c).corner_radii(px(2.)));
            let mut straw = PathBuilder::stroke(px(1.8));
            straw.move_to(point(cc.x, cc.y - px(s * 0.11)));
            straw.line_to(point(cc.x - px(d * s * 0.06), cc.y - px(s * 0.21)));
            if let Ok(path) = straw.build() {
                w.paint_path(path, hsla(0.95, 0.78, 0.68, 0.95));
            }
            for i in 0..2u32 {
                let ph = (t * 0.85 + i as f32 * 0.5).rem_euclid(1.0);
                let sx_f = cup_x + 0.025 * (t * 3.0 + i as f32 * 2.).sin();
                let sy_f = cup_y - 0.14 - ph * 0.24;
                dot(w, m.raw(sx_f, sy_f), s * (0.022 + ph * 0.022), hsla(0., 0., if m.dark { 0.95 } else { 0.55 }, (1. - ph) * 0.45));
            }
        }
        MascotActivity::Sleep => {
            // 3 huruf "Z z z" mengapung naik lembut & memudar di atas kepala maskot
            let z_col = if m.dark { hsla(0.58, 0.65, 0.86, 1.) } else { hsla(0.62, 0.55, 0.36, 1.) };
            for i in 0..3u32 {
                let ph = (t * 0.42 + i as f32 * 0.33).rem_euclid(1.0);
                let zx = 0.5 + d * (0.14 + ph * 0.22) + 0.03 * (ph * 6.28).sin();
                let zy = 0.16 - ph * 0.42;
                let fade = (ph * 4.0).min(1.0) * (1.0 - ph).powf(0.8);
                let sz = s * (0.055 + ph * 0.045);
                let pt = m.raw(zx, zy);
                let mut pb = PathBuilder::stroke(px(1.6));
                pb.move_to(point(pt.x - px(sz), pt.y - px(sz)));
                pb.line_to(point(pt.x + px(sz), pt.y - px(sz)));
                pb.line_to(point(pt.x - px(sz), pt.y + px(sz)));
                pb.line_to(point(pt.x + px(sz), pt.y + px(sz)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, Hsla { a: 0.85 * fade, ..z_col });
                }
            }
        }
        MascotActivity::PlayBall => {
            // Bola warna-warni memantul ceria di depan maskot
            let bounce = (t * 4.4).sin().abs();
            let bx = front_x + d * 0.06 * (t * 2.2).sin();
            let by = 0.58 - bounce * 0.34;
            let bc = m.raw(bx, by);
            let br = s * 0.085;
            dot(w, bc, br, hsla(0.03, 0.90, 0.58, 0.96));
            dot(w, point(bc.x - px(br * 0.25), bc.y - px(br * 0.25)), br * 0.45, hsla(0.14, 0.96, 0.72, 0.95));
            dot(w, point(bc.x + px(br * 0.28), bc.y + px(br * 0.18)), br * 0.35, hsla(0.56, 0.85, 0.62, 0.92));
        }
        MascotActivity::PlayButterfly => {
            // Kupu-kupu mungil beterbangan mengitari atas kepala maskot
            let ang = t * 2.1;
            let bx = 0.5 + 0.36 * ang.cos();
            let by = 0.06 + 0.12 * (ang * 2.0).sin();
            let pt = m.raw(bx, by);
            let fl = 0.45 + 0.55 * (t * 11.0).sin().abs();
            let wc = hsla(0.88, 0.86, if m.dark { 0.74 } else { 0.58 }, 0.95);
            ellipse(w, point(pt.x - px(s * 0.055 * fl), pt.y), s * 0.065 * fl, s * 0.05, wc);
            ellipse(w, point(pt.x + px(s * 0.055 * fl), pt.y), s * 0.065 * fl, s * 0.05, wc);
            dot(w, pt, s * 0.02, hsla(0.13, 0.95, 0.65, 0.95));
        }
        MascotActivity::Vibe => {
            // Not musik (♪) dan hati kecil (♥) melayang naik berirama
            for i in 0..3u32 {
                let ph = (t * 0.55 + i as f32 * 0.33).rem_euclid(1.0);
                let nx = 0.5 + (if i % 2 == 0 { 1.0 } else { -1.0 }) * (0.20 + ph * 0.18) + 0.03 * (ph * 6.28).sin();
                let ny = 0.18 - ph * 0.44;
                let fade = (ph * 4.0).min(1.0) * (1.0 - ph);
                let pt = m.raw(nx, ny);
                let col = hsla(if i == 1 { 0.95 } else { 0.54 + i as f32 * 0.14 }, 0.88, if m.dark { 0.74 } else { 0.52 }, 0.9 * fade);
                if i == 1 {
                    // Hati kecil
                    let hr = s * 0.042;
                    dot(w, point(pt.x - px(hr * 0.55), pt.y), hr * 0.65, col);
                    dot(w, point(pt.x + px(hr * 0.55), pt.y), hr * 0.65, col);
                    poly(w, &[point(pt.x - px(hr * 1.15), pt.y + px(hr * 0.2)), point(pt.x + px(hr * 1.15), pt.y + px(hr * 0.2)), point(pt.x, pt.y + px(hr * 1.4))], col);
                } else {
                    // Not musik ♪
                    ellipse(w, pt, s * 0.042, s * 0.032, col);
                    let mut pb = PathBuilder::stroke(px(1.6));
                    pb.move_to(point(pt.x + px(s * 0.034), pt.y));
                    pb.line_to(point(pt.x + px(s * 0.034), pt.y - px(s * 0.14)));
                    pb.line_to(point(pt.x + px(s * 0.10), pt.y - px(s * 0.10)));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, col);
                    }
                }
            }
        }
        MascotActivity::Read => {
            // Buku terbuka kecil di tepi composer + percik ide (💡) berkala di atas kepala
            let bc = m.raw(front_x, ledge_y - 0.01);
            let cover = hsla(0.60, 0.58, if m.dark { 0.52 } else { 0.42 }, 0.96);
            let page = hsla(0.12, 0.25, 0.96, 0.96);
            poly(w, &[point(bc.x, bc.y + px(s * 0.04)), point(bc.x - px(s * 0.14), bc.y), point(bc.x - px(s * 0.12), bc.y - px(s * 0.09)), point(bc.x, bc.y - px(s * 0.05))], cover);
            poly(w, &[point(bc.x, bc.y + px(s * 0.04)), point(bc.x + px(s * 0.14), bc.y), point(bc.x + px(s * 0.12), bc.y - px(s * 0.09)), point(bc.x, bc.y - px(s * 0.05))], cover);
            poly(w, &[point(bc.x, bc.y + px(s * 0.02)), point(bc.x - px(s * 0.115), bc.y - px(s * 0.01)), point(bc.x - px(s * 0.10), bc.y - px(s * 0.08)), point(bc.x, bc.y - px(s * 0.05))], page);
            poly(w, &[point(bc.x, bc.y + px(s * 0.02)), point(bc.x + px(s * 0.115), bc.y - px(s * 0.01)), point(bc.x + px(s * 0.10), bc.y - px(s * 0.08)), point(bc.x, bc.y - px(s * 0.05))], page);
            // Bohlam ide berkilau halus saat membaca
            let idea = ((t * 0.9).sin()).max(0.0);
            if idea > 0.25 {
                let ic = m.raw(0.5, 0.04 - idea * 0.06);
                let gold = hsla(0.13, 0.96, 0.66, idea * 0.92);
                dot(w, ic, s * 0.065, Hsla { a: gold.a * 0.35, ..gold });
                dot(w, ic, s * 0.042, gold);
                dot(w, point(ic.x, ic.y + px(s * 0.045)), s * 0.02, hsla(0.6, 0.15, 0.6, idea * 0.8));
            }
        }
        MascotActivity::Idle => {}
    }
}

/// Gambar camilan tematik sesuai jenis maskot saat aktivitas makan.
fn paint_food(diet: Diet, c: Point<Pixels>, s: f32, dark: bool, w: &mut Window) {
    let r = s * 0.085;
    match diet {
        Diet::Fish => {
            let fish = hsla(0.56, 0.72, if dark { 0.68 } else { 0.52 }, 0.96);
            ellipse(w, c, r * 1.25, r * 0.7, fish);
            poly(w, &[point(c.x + px(r * 1.0), c.y), point(c.x + px(r * 1.75), c.y - px(r * 0.6)), point(c.x + px(r * 1.75), c.y + px(r * 0.6))], fish);
            dot(w, point(c.x - px(r * 0.65), c.y - px(r * 0.1)), r * 0.18, hsla(0., 0., 0.1, 1.));
        }
        Diet::Bamboo => {
            let green = hsla(0.34, 0.65, if dark { 0.52 } else { 0.42 }, 0.96);
            let mut pb = PathBuilder::stroke(px(4.2));
            pb.move_to(point(c.x - px(r), c.y + px(r * 0.6)));
            pb.line_to(point(c.x + px(r), c.y - px(r * 1.1)));
            if let Ok(path) = pb.build() {
                w.paint_path(path, green);
            }
            ellipse(w, point(c.x + px(r * 0.6), c.y - px(r * 0.9)), r * 0.75, r * 0.35, hsla(0.36, 0.72, 0.54, 0.96));
        }
        Diet::Carrot => {
            poly(w, &[point(c.x - px(r * 1.2), c.y - px(r * 0.3)), point(c.x + px(r * 0.9), c.y - px(r * 0.65)), point(c.x + px(r * 0.9), c.y + px(r * 0.55))], hsla(0.07, 0.94, 0.55, 0.96));
            ellipse(w, point(c.x + px(r * 1.15), c.y - px(r * 0.2)), r * 0.55, r * 0.32, hsla(0.35, 0.72, 0.46, 0.96));
        }
        Diet::Banana => {
            let mut pb = PathBuilder::stroke(px(5.2));
            pb.move_to(point(c.x - px(r), c.y - px(r * 0.5)));
            pb.curve_to(point(c.x + px(r), c.y - px(r * 0.4)), point(c.x, c.y + px(r * 0.85)));
            if let Ok(path) = pb.build() {
                w.paint_path(path, hsla(0.14, 0.95, 0.60, 0.98));
            }
        }
        Diet::Burger => {
            let bun = hsla(0.09, 0.78, 0.60, 0.98);
            ellipse(w, point(c.x, c.y + px(r * 0.35)), r * 1.1, r * 0.42, bun);
            ellipse(w, c, r * 1.15, r * 0.35, hsla(0.04, 0.62, 0.32, 0.98));
            ellipse(w, point(c.x, c.y - px(r * 0.25)), r * 1.15, r * 0.24, hsla(0.34, 0.75, 0.48, 0.98));
            ellipse(w, point(c.x, c.y - px(r * 0.52)), r * 1.1, r * 0.52, bun);
        }
        Diet::Acorn => {
            dot(w, point(c.x, c.y + px(r * 0.15)), r * 0.78, hsla(0.08, 0.62, 0.48, 0.98));
            ellipse(w, point(c.x, c.y - px(r * 0.45)), r * 0.92, r * 0.42, hsla(0.06, 0.52, 0.28, 0.98));
        }
        Diet::Berry => {
            for (ox, oy) in [(-0.45f32, 0.15f32), (0.45, 0.15), (0.0, -0.35)] {
                dot(w, point(c.x + px(r * ox), c.y + px(r * oy)), r * 0.52, hsla(0.95, 0.85, 0.54, 0.98));
            }
            ellipse(w, point(c.x, c.y - px(r * 0.85)), r * 0.55, r * 0.25, hsla(0.35, 0.7, 0.45, 0.96));
        }
        Diet::Cheese => {
            poly(w, &[point(c.x - px(r * 1.1), c.y + px(r * 0.5)), point(c.x + px(r * 1.1), c.y + px(r * 0.5)), point(c.x + px(r * 0.9), c.y - px(r * 0.8))], hsla(0.13, 0.94, 0.60, 0.98));
            dot(w, point(c.x + px(r * 0.3), c.y + px(r * 0.15)), r * 0.22, hsla(0.09, 0.75, 0.42, 0.9));
        }
        Diet::Honey => {
            ellipse(w, c, r * 0.95, r * 0.85, hsla(0.11, 0.94, 0.56, 0.98));
            ellipse(w, point(c.x, c.y - px(r * 0.65)), r * 0.78, r * 0.3, hsla(0.07, 0.65, 0.40, 0.98));
        }
        Diet::Leaf => {
            let leaf = hsla(0.34, 0.70, if dark { 0.52 } else { 0.42 }, 0.98);
            ellipse(w, c, r * 1.1, r * 0.62, leaf);
            let mut pb = PathBuilder::stroke(px(1.2));
            pb.move_to(point(c.x - px(r * 0.9), c.y));
            pb.line_to(point(c.x + px(r * 1.1), c.y));
            if let Ok(path) = pb.build() {
                w.paint_path(path, hsla(0.30, 0.6, 0.75, 0.8));
            }
        }
        Diet::Seed => {
            for (ox, oy) in [(-0.5f32, 0.2f32), (0.45, 0.25), (0.0, -0.25)] {
                ellipse(w, point(c.x + px(r * ox), c.y + px(r * oy)), r * 0.42, r * 0.28, hsla(0.11, 0.65, 0.66, 0.98));
            }
        }
        Diet::Battery => {
            let b = Bounds::new(point(c.x - px(r * 0.65), c.y - px(r * 0.95)), size(px(r * 1.3), px(r * 1.75)));
            w.paint_quad(fill(b, hsla(0.42, 0.88, 0.54, 0.96)).corner_radii(px(2.5)));
            let cap = Bounds::new(point(c.x - px(r * 0.3), c.y - px(r * 1.2)), size(px(r * 0.6), px(r * 0.3)));
            w.paint_quad(fill(cap, hsla(0., 0., 0.85, 0.96)).corner_radii(px(1.)));
        }
        Diet::StarCandy => {
            let col = hsla(0.14, 0.96, 0.68, 0.98);
            dot(w, c, r * 0.68, col);
            for (ox, oy) in [(-0.75f32, 0.0f32), (0.75, 0.0), (0.0, -0.75), (0.0, 0.75)] {
                dot(w, point(c.x + px(r * ox), c.y + px(r * oy)), r * 0.32, col);
            }
        }
        Diet::Onigiri => {
            let rice = hsla(0.12, 0.15, 0.96, 0.98);
            poly(w, &[point(c.x, c.y - px(r)), point(c.x + px(r * 1.05), c.y + px(r * 0.75)), point(c.x - px(r * 1.05), c.y + px(r * 0.75))], rice);
            let nori = Bounds::new(point(c.x - px(r * 0.45), c.y + px(r * 0.1)), size(px(r * 0.9), px(r * 0.65)));
            w.paint_quad(fill(nori, hsla(0.4, 0.3, 0.14, 0.98)).corner_radii(px(1.5)));
        }
        Diet::Cookie => {
            dot(w, c, r * 0.92, hsla(0.09, 0.68, 0.58, 0.98));
            for (ox, oy) in [(-0.35f32, -0.25f32), (0.35, -0.15), (-0.1, 0.35)] {
                dot(w, point(c.x + px(r * ox), c.y + px(r * oy)), r * 0.2, hsla(0.06, 0.5, 0.22, 0.98));
            }
        }
    }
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
        for _ in 0..1600 {
            let (px_n, pose) = life.advance(0.15, Mascot::Cat, true);
            assert!((0.0..=1.0).contains(&px_n), "posisi jalan keluar composer: {px_n}");
            seen.insert(format!("{:?}", pose.activity));
        }
        assert!(seen.contains("Walk"), "harus pernah jalan-jalan di composer");
        assert!(seen.contains("Eat"), "harus pernah makan");
        assert!(seen.contains("Drink"), "harus pernah minum");
        assert!(seen.contains("Sleep"), "harus pernah tidur");
        assert!(seen.len() >= 6, "aktivitas maskot kurang beragam: {seen:?}");
    }
}
