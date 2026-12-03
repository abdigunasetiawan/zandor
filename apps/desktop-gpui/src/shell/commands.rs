//! Registry perintah — id, kunci judul, grup, pintasan sama persis dengan CommandCenter.tsx & ShellLayout.tsx.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    App,
    View,
    Help,
    Dev,
}

#[derive(Clone, Copy, Debug)]
pub struct CommandDef {
    pub id: &'static str,
    pub title_key: &'static str,
    pub group: Group,
    pub shortcut: Option<&'static str>,
    pub keywords: &'static [&'static str],
}

const fn c(id: &'static str, title_key: &'static str, group: Group, shortcut: Option<&'static str>) -> CommandDef {
    CommandDef { id, title_key, group, shortcut, keywords: &[] }
}

pub const COMMANDS: &[CommandDef] = &[
    c("app.openSettings", "cmd.openSettings", Group::App, Some("Ctrl+,")),
    c("chat.new", "cmd.newChat", Group::App, Some("Ctrl+N")),
    c("app.providers", "cmd.providers", Group::App, None),
    c("app.memory", "cmd.memory", Group::App, None),
    c("app.automation", "cmd.automation", Group::App, None),
    CommandDef { id: "app.usage", title_key: "cmd.usage", group: Group::App, shortcut: None, keywords: &["usage", "pemakaian", "biaya", "cost", "token", "kuota", "limit"] },
    c("app.appearance", "cmd.appearance", Group::App, None),
    CommandDef { id: "app.restart", title_key: "cmd.restart", group: Group::App, shortcut: None, keywords: &["restart", "reload", "mulai ulang", "muat ulang", "relaunch"] },
    c("app.goHome", "cmd.goHome", Group::App, None),
    c("nav.back", "cmd.back", Group::App, Some("Alt+ArrowLeft")),
    c("nav.forward", "cmd.forward", Group::App, Some("Alt+ArrowRight")),
    c("app.palette", "cmd.palette", Group::App, Some("Ctrl+K")),
    c("app.searchSessions", "cmd.searchSessions", Group::App, Some("Ctrl+Shift+F")),
    c("view.zoomIn", "cmd.zoomIn", Group::View, Some("Ctrl+=")),
    c("view.zoomOut", "cmd.zoomOut", Group::View, Some("Ctrl+-")),
    c("view.zoomReset", "cmd.zoomReset", Group::View, Some("Ctrl+0")),
    c("view.toggleTheme", "cmd.toggleTheme", Group::View, Some("Ctrl+Alt+T")),
    c("view.langId", "cmd.langId", Group::View, None),
    c("view.langEn", "cmd.langEn", Group::View, None),
    CommandDef { id: "backdrop.auto", title_key: "cmd.backdrop.auto", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.off", title_key: "cmd.backdrop.off", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.fuji", title_key: "cmd.backdrop.fuji", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.aurora", title_key: "cmd.backdrop.aurora", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.stars", title_key: "cmd.backdrop.stars", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.sunset", title_key: "cmd.backdrop.sunset", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.rain", title_key: "cmd.backdrop.rain", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.snow", title_key: "cmd.backdrop.snow", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.fireworks", title_key: "cmd.backdrop.fireworks", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.reef", title_key: "cmd.backdrop.reef", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.room", title_key: "cmd.backdrop.room", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.beach", title_key: "cmd.backdrop.beach", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.sakura", title_key: "cmd.backdrop.sakura", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.city", title_key: "cmd.backdrop.city", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop"] },
    CommandDef { id: "backdrop.new_year", title_key: "cmd.backdrop.new_year", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "tahun baru", "new year"] },
    CommandDef { id: "backdrop.eid", title_key: "cmd.backdrop.eid", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "lebaran", "eid mubarak"] },
    CommandDef { id: "backdrop.ramadan", title_key: "cmd.backdrop.ramadan", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "malam ramadan", "ramadan night"] },
    CommandDef { id: "backdrop.lunar_new_year", title_key: "cmd.backdrop.lunar_new_year", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "imlek", "lunar new year"] },
    CommandDef { id: "backdrop.christmas", title_key: "cmd.backdrop.christmas", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "malam natal", "christmas eve"] },
    CommandDef { id: "backdrop.independence", title_key: "cmd.backdrop.independence", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kemerdekaan", "independence day"] },
    CommandDef { id: "backdrop.vesak", title_key: "cmd.backdrop.vesak", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "waisak", "vesak"] },
    CommandDef { id: "backdrop.nyepi", title_key: "cmd.backdrop.nyepi", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "malam nyepi", "nyepi night"] },
    CommandDef { id: "backdrop.diwali", title_key: "cmd.backdrop.diwali", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "diwali", "diwali"] },
    CommandDef { id: "backdrop.halloween", title_key: "cmd.backdrop.halloween", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "halloween", "halloween"] },
    CommandDef { id: "backdrop.valentine", title_key: "cmd.backdrop.valentine", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hari kasih sayang", "valentine's day"] },
    CommandDef { id: "backdrop.easter", title_key: "cmd.backdrop.easter", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "paskah", "easter"] },
    CommandDef { id: "backdrop.tanabata", title_key: "cmd.backdrop.tanabata", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "tanabata", "tanabata"] },
    CommandDef { id: "backdrop.mid_autumn", title_key: "cmd.backdrop.mid_autumn", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "festival bulan", "mid-autumn"] },
    CommandDef { id: "backdrop.thanksgiving", title_key: "cmd.backdrop.thanksgiving", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "musim panen", "harvest festival"] },
    CommandDef { id: "backdrop.earth_day", title_key: "cmd.backdrop.earth_day", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hari bumi", "earth day"] },
    CommandDef { id: "backdrop.birthday", title_key: "cmd.backdrop.birthday", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "ulang tahun", "birthday"] },
    CommandDef { id: "backdrop.carnival", title_key: "cmd.backdrop.carnival", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "karnaval", "carnival"] },
    CommandDef { id: "backdrop.lantern_fest", title_key: "cmd.backdrop.lantern_fest", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "festival lampion", "lantern festival"] },
    CommandDef { id: "backdrop.graduation", title_key: "cmd.backdrop.graduation", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kelulusan", "graduation"] },
    CommandDef { id: "backdrop.misty_forest", title_key: "cmd.backdrop.misty_forest", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hutan berkabut", "misty forest"] },
    CommandDef { id: "backdrop.rainforest", title_key: "cmd.backdrop.rainforest", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hutan hujan tropis", "tropical rainforest"] },
    CommandDef { id: "backdrop.bamboo_grove", title_key: "cmd.backdrop.bamboo_grove", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hutan bambu", "bamboo grove"] },
    CommandDef { id: "backdrop.autumn_woods", title_key: "cmd.backdrop.autumn_woods", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hutan musim gugur", "autumn woods"] },
    CommandDef { id: "backdrop.crystal_cave", title_key: "cmd.backdrop.crystal_cave", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gua kristal", "crystal cave"] },
    CommandDef { id: "backdrop.glowworm_cave", title_key: "cmd.backdrop.glowworm_cave", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gua kunang-kunang", "glowworm cave"] },
    CommandDef { id: "backdrop.lava_cave", title_key: "cmd.backdrop.lava_cave", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gua vulkanik", "volcanic cave"] },
    CommandDef { id: "backdrop.deep_ocean", title_key: "cmd.backdrop.deep_ocean", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "lautan dalam", "deep ocean"] },
    CommandDef { id: "backdrop.open_sea", title_key: "cmd.backdrop.open_sea", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "tengah samudra", "open ocean"] },
    CommandDef { id: "backdrop.kelp_forest", title_key: "cmd.backdrop.kelp_forest", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hutan rumput laut", "kelp forest"] },
    CommandDef { id: "backdrop.arctic_ice", title_key: "cmd.backdrop.arctic_ice", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kutub es", "arctic ice"] },
    CommandDef { id: "backdrop.glacier", title_key: "cmd.backdrop.glacier", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gletser", "glacier"] },
    CommandDef { id: "backdrop.desert_dunes", title_key: "cmd.backdrop.desert_dunes", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gurun pasir", "desert dunes"] },
    CommandDef { id: "backdrop.oasis", title_key: "cmd.backdrop.oasis", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "oase gurun", "desert oasis"] },
    CommandDef { id: "backdrop.savanna", title_key: "cmd.backdrop.savanna", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "sabana", "savanna"] },
    CommandDef { id: "backdrop.meadow", title_key: "cmd.backdrop.meadow", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "padang rumput", "green meadow"] },
    CommandDef { id: "backdrop.lavender", title_key: "cmd.backdrop.lavender", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "ladang lavender", "lavender field"] },
    CommandDef { id: "backdrop.sunflower", title_key: "cmd.backdrop.sunflower", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "ladang bunga matahari", "sunflower field"] },
    CommandDef { id: "backdrop.waterfall", title_key: "cmd.backdrop.waterfall", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "air terjun", "waterfall"] },
    CommandDef { id: "backdrop.mountain_lake", title_key: "cmd.backdrop.mountain_lake", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "danau pegunungan", "mountain lake"] },
    CommandDef { id: "backdrop.volcano", title_key: "cmd.backdrop.volcano", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gunung berapi", "volcano"] },
    CommandDef { id: "backdrop.canyon", title_key: "cmd.backdrop.canyon", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "ngarai merah", "red canyon"] },
    CommandDef { id: "backdrop.mangrove", title_key: "cmd.backdrop.mangrove", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hutan bakau", "mangrove"] },
    CommandDef { id: "backdrop.rice_terrace", title_key: "cmd.backdrop.rice_terrace", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "terasering sawah", "rice terraces"] },
    CommandDef { id: "backdrop.tropical_island", title_key: "cmd.backdrop.tropical_island", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pulau tropis", "tropical island"] },
    CommandDef { id: "backdrop.deep_space", title_key: "cmd.backdrop.deep_space", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "luar angkasa", "deep space"] },
    CommandDef { id: "backdrop.nebula", title_key: "cmd.backdrop.nebula", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "nebula", "nebula"] },
    CommandDef { id: "backdrop.moon_surface", title_key: "cmd.backdrop.moon_surface", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "permukaan bulan", "moon surface"] },
    CommandDef { id: "backdrop.mars", title_key: "cmd.backdrop.mars", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "planet mars", "mars"] },
    CommandDef { id: "backdrop.saturn", title_key: "cmd.backdrop.saturn", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "cincin saturnus", "saturn rings"] },
    CommandDef { id: "backdrop.black_hole", title_key: "cmd.backdrop.black_hole", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "lubang hitam", "black hole"] },
    CommandDef { id: "backdrop.space_station", title_key: "cmd.backdrop.space_station", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "stasiun antariksa", "space station"] },
    CommandDef { id: "backdrop.comet", title_key: "cmd.backdrop.comet", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "lintasan komet", "comet trail"] },
    CommandDef { id: "backdrop.galaxy", title_key: "cmd.backdrop.galaxy", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "galaksi spiral", "spiral galaxy"] },
    CommandDef { id: "backdrop.meteor_shower", title_key: "cmd.backdrop.meteor_shower", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hujan meteor", "meteor shower"] },
    CommandDef { id: "backdrop.village", title_key: "cmd.backdrop.village", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kampung pagi", "morning village"] },
    CommandDef { id: "backdrop.kampung_night", title_key: "cmd.backdrop.kampung_night", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kampung malam", "village night"] },
    CommandDef { id: "backdrop.classroom", title_key: "cmd.backdrop.classroom", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "ruang kelas", "classroom"] },
    CommandDef { id: "backdrop.school_yard", title_key: "cmd.backdrop.school_yard", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "halaman sekolah", "schoolyard"] },
    CommandDef { id: "backdrop.library", title_key: "cmd.backdrop.library", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "perpustakaan", "library"] },
    CommandDef { id: "backdrop.cafe", title_key: "cmd.backdrop.cafe", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kafe hangat", "cozy cafe"] },
    CommandDef { id: "backdrop.bedroom_day", title_key: "cmd.backdrop.bedroom_day", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kamar pagi", "sunny bedroom"] },
    CommandDef { id: "backdrop.study_desk", title_key: "cmd.backdrop.study_desk", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "meja belajar", "study desk"] },
    CommandDef { id: "backdrop.rooftop", title_key: "cmd.backdrop.rooftop", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "atap gedung", "city rooftop"] },
    CommandDef { id: "backdrop.cyber_city", title_key: "cmd.backdrop.cyber_city", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kota neon", "neon city"] },
    CommandDef { id: "backdrop.old_town", title_key: "cmd.backdrop.old_town", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kota tua", "old town"] },
    CommandDef { id: "backdrop.train_station", title_key: "cmd.backdrop.train_station", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "stasiun kereta", "train station"] },
    CommandDef { id: "backdrop.harbor", title_key: "cmd.backdrop.harbor", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pelabuhan", "harbor"] },
    CommandDef { id: "backdrop.lighthouse", title_key: "cmd.backdrop.lighthouse", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "mercusuar", "lighthouse"] },
    CommandDef { id: "backdrop.temple", title_key: "cmd.backdrop.temple", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "candi", "ancient temple"] },
    CommandDef { id: "backdrop.castle", title_key: "cmd.backdrop.castle", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kastil", "castle"] },
    CommandDef { id: "backdrop.pagoda", title_key: "cmd.backdrop.pagoda", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pagoda", "pagoda"] },
    CommandDef { id: "backdrop.night_market", title_key: "cmd.backdrop.night_market", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pasar malam", "night market"] },
    CommandDef { id: "backdrop.greenhouse", title_key: "cmd.backdrop.greenhouse", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "rumah kaca", "greenhouse"] },
    CommandDef { id: "backdrop.workshop", title_key: "cmd.backdrop.workshop", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "bengkel kerja", "workshop"] },
    CommandDef { id: "backdrop.laboratory", title_key: "cmd.backdrop.laboratory", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "laboratorium", "laboratory"] },
    CommandDef { id: "backdrop.bakery", title_key: "cmd.backdrop.bakery", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "toko roti", "bakery"] },
    CommandDef { id: "backdrop.music_studio", title_key: "cmd.backdrop.music_studio", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "studio musik", "music studio"] },
    CommandDef { id: "backdrop.campfire", title_key: "cmd.backdrop.campfire", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "api unggun", "campfire"] },
    CommandDef { id: "backdrop.treehouse", title_key: "cmd.backdrop.treehouse", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "rumah pohon", "treehouse"] },
    CommandDef { id: "backdrop.sunrise", title_key: "cmd.backdrop.sunrise", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "matahari terbit", "sunrise"] },
    CommandDef { id: "backdrop.morning", title_key: "cmd.backdrop.morning", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pagi cerah", "bright morning"] },
    CommandDef { id: "backdrop.sunny", title_key: "cmd.backdrop.sunny", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "siang cerah", "sunny day"] },
    CommandDef { id: "backdrop.afternoon", title_key: "cmd.backdrop.afternoon", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "sore teduh", "golden afternoon"] },
    CommandDef { id: "backdrop.twilight", title_key: "cmd.backdrop.twilight", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "senja ungu", "purple twilight"] },
    CommandDef { id: "backdrop.midnight_aurora", title_key: "cmd.backdrop.midnight_aurora", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "aurora tengah malam", "midnight aurora"] },
    CommandDef { id: "backdrop.cloudy", title_key: "cmd.backdrop.cloudy", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "mendung", "overcast"] },
    CommandDef { id: "backdrop.thunderstorm", title_key: "cmd.backdrop.thunderstorm", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "badai petir", "thunderstorm"] },
    CommandDef { id: "backdrop.drizzle", title_key: "cmd.backdrop.drizzle", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gerimis", "light drizzle"] },
    CommandDef { id: "backdrop.rainbow", title_key: "cmd.backdrop.rainbow", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pelangi", "rainbow"] },
    CommandDef { id: "backdrop.foggy", title_key: "cmd.backdrop.foggy", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "berkabut", "foggy"] },
    CommandDef { id: "backdrop.windy", title_key: "cmd.backdrop.windy", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "berangin", "windy"] },
    CommandDef { id: "backdrop.snowstorm", title_key: "cmd.backdrop.snowstorm", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "badai salju", "blizzard"] },
    CommandDef { id: "backdrop.solar_eclipse", title_key: "cmd.backdrop.solar_eclipse", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gerhana matahari", "solar eclipse"] },
    CommandDef { id: "backdrop.lunar_eclipse", title_key: "cmd.backdrop.lunar_eclipse", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "bulan darah", "blood moon"] },
    CommandDef { id: "backdrop.heatwave", title_key: "cmd.backdrop.heatwave", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "terik kemarau", "summer heat"] },
    CommandDef { id: "backdrop.spring_dew", title_key: "cmd.backdrop.spring_dew", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "embun pagi", "morning dew"] },
    CommandDef { id: "backdrop.full_moon", title_key: "cmd.backdrop.full_moon", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "bulan purnama", "full moon"] },
    CommandDef { id: "backdrop.starry_rain", title_key: "cmd.backdrop.starry_rain", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hujan bintang", "starfall"] },
    CommandDef { id: "backdrop.zen_garden", title_key: "cmd.backdrop.zen_garden", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "taman zen", "zen garden"] },
    CommandDef { id: "mascot.owl", title_key: "cmd.mascot.owl", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu", "owl", "kucing", "cat"] },
    CommandDef { id: "mascot.cat", title_key: "cmd.mascot.cat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu", "owl", "kucing", "cat"] },
    CommandDef { id: "mascot.auto", title_key: "cmd.mascot.auto", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu", "owl", "kucing", "cat"] },
    CommandDef { id: "mascot.off", title_key: "cmd.mascot.off", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu", "owl", "kucing", "cat"] },
    CommandDef { id: "mascot.penguin", title_key: "cmd.mascot.penguin", group: Group::View, shortcut: None, keywords: &["maskot", "mascot"] },
    CommandDef { id: "mascot.crab", title_key: "cmd.mascot.crab", group: Group::View, shortcut: None, keywords: &["maskot", "mascot"] },
    CommandDef { id: "mascot.turtle", title_key: "cmd.mascot.turtle", group: Group::View, shortcut: None, keywords: &["maskot", "mascot"] },
    CommandDef { id: "mascot.frog", title_key: "cmd.mascot.frog", group: Group::View, shortcut: None, keywords: &["maskot", "mascot"] },
    CommandDef { id: "mascot.party_bear", title_key: "cmd.mascot.party_bear", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "beruang pesta", "party bear"] },
    CommandDef { id: "mascot.lamb", title_key: "cmd.mascot.lamb", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "domba", "lamb"] },
    CommandDef { id: "mascot.camel", title_key: "cmd.mascot.camel", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "unta", "camel"] },
    CommandDef { id: "mascot.dragon", title_key: "cmd.mascot.dragon", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "naga", "dragon"] },
    CommandDef { id: "mascot.reindeer", title_key: "cmd.mascot.reindeer", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "rusa kutub", "reindeer"] },
    CommandDef { id: "mascot.garuda", title_key: "cmd.mascot.garuda", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "garuda", "garuda"] },
    CommandDef { id: "mascot.white_elephant", title_key: "cmd.mascot.white_elephant", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "gajah putih", "white elephant"] },
    CommandDef { id: "mascot.bali_starling", title_key: "cmd.mascot.bali_starling", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "jalak bali", "bali starling"] },
    CommandDef { id: "mascot.peacock", title_key: "cmd.mascot.peacock", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "merak", "peacock"] },
    CommandDef { id: "mascot.bat", title_key: "cmd.mascot.bat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kelelawar", "bat"] },
    CommandDef { id: "mascot.lovebird", title_key: "cmd.mascot.lovebird", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung cinta", "lovebird"] },
    CommandDef { id: "mascot.bunny", title_key: "cmd.mascot.bunny", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kelinci", "bunny"] },
    CommandDef { id: "mascot.crane", title_key: "cmd.mascot.crane", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "bangau", "crane"] },
    CommandDef { id: "mascot.moon_rabbit", title_key: "cmd.mascot.moon_rabbit", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kelinci bulan", "moon rabbit"] },
    CommandDef { id: "mascot.turkey", title_key: "cmd.mascot.turkey", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kalkun", "turkey"] },
    CommandDef { id: "mascot.sprout_spirit", title_key: "cmd.mascot.sprout_spirit", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "tunas hijau", "sprout buddy"] },
    CommandDef { id: "mascot.puppy", title_key: "cmd.mascot.puppy", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anak anjing", "puppy"] },
    CommandDef { id: "mascot.monkey", title_key: "cmd.mascot.monkey", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "monyet", "monkey"] },
    CommandDef { id: "mascot.koi", title_key: "cmd.mascot.koi", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "ikan koi", "koi fish"] },
    CommandDef { id: "mascot.scholar_owl", title_key: "cmd.mascot.scholar_owl", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu wisuda", "scholar owl"] },
    CommandDef { id: "mascot.fox", title_key: "cmd.mascot.fox", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "rubah", "fox"] },
    CommandDef { id: "mascot.orangutan", title_key: "cmd.mascot.orangutan", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "orangutan", "orangutan"] },
    CommandDef { id: "mascot.panda", title_key: "cmd.mascot.panda", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "panda", "panda"] },
    CommandDef { id: "mascot.squirrel", title_key: "cmd.mascot.squirrel", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "tupai", "squirrel"] },
    CommandDef { id: "mascot.mole", title_key: "cmd.mascot.mole", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "tikus tanah", "mole"] },
    CommandDef { id: "mascot.axolotl", title_key: "cmd.mascot.axolotl", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "axolotl", "axolotl"] },
    CommandDef { id: "mascot.salamander", title_key: "cmd.mascot.salamander", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "salamander", "salamander"] },
    CommandDef { id: "mascot.jellyfish", title_key: "cmd.mascot.jellyfish", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "ubur-ubur", "jellyfish"] },
    CommandDef { id: "mascot.whale", title_key: "cmd.mascot.whale", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "paus", "whale"] },
    CommandDef { id: "mascot.otter", title_key: "cmd.mascot.otter", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "berang-berang", "otter"] },
    CommandDef { id: "mascot.polar_bear", title_key: "cmd.mascot.polar_bear", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "beruang kutub", "polar bear"] },
    CommandDef { id: "mascot.seal", title_key: "cmd.mascot.seal", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anjing laut", "seal"] },
    CommandDef { id: "mascot.fennec", title_key: "cmd.mascot.fennec", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "rubah fennec", "fennec fox"] },
    CommandDef { id: "mascot.gecko", title_key: "cmd.mascot.gecko", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "tokek", "gecko"] },
    CommandDef { id: "mascot.lion", title_key: "cmd.mascot.lion", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "singa", "lion"] },
    CommandDef { id: "mascot.deer", title_key: "cmd.mascot.deer", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "rusa", "deer"] },
    CommandDef { id: "mascot.bee", title_key: "cmd.mascot.bee", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "lebah", "bee"] },
    CommandDef { id: "mascot.ladybug", title_key: "cmd.mascot.ladybug", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kumbang kepik", "ladybug"] },
    CommandDef { id: "mascot.kingfisher", title_key: "cmd.mascot.kingfisher", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "raja udang", "kingfisher"] },
    CommandDef { id: "mascot.swan", title_key: "cmd.mascot.swan", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "angsa", "swan"] },
    CommandDef { id: "mascot.komodo", title_key: "cmd.mascot.komodo", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "komodo", "komodo dragon"] },
    CommandDef { id: "mascot.eagle", title_key: "cmd.mascot.eagle", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "elang", "eagle"] },
    CommandDef { id: "mascot.proboscis", title_key: "cmd.mascot.proboscis", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "bekantan", "proboscis monkey"] },
    CommandDef { id: "mascot.buffalo", title_key: "cmd.mascot.buffalo", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kerbau", "water buffalo"] },
    CommandDef { id: "mascot.parrot", title_key: "cmd.mascot.parrot", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung beo", "parrot"] },
    CommandDef { id: "mascot.astronaut", title_key: "cmd.mascot.astronaut", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "astronot", "astronaut"] },
    CommandDef { id: "mascot.alien", title_key: "cmd.mascot.alien", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "alien ramah", "friendly alien"] },
    CommandDef { id: "mascot.moon_cat", title_key: "cmd.mascot.moon_cat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kucing antariksa", "space cat"] },
    CommandDef { id: "mascot.rover", title_key: "cmd.mascot.rover", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "robot penjelajah", "mars rover"] },
    CommandDef { id: "mascot.star_spirit", title_key: "cmd.mascot.star_spirit", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "roh bintang", "star sprite"] },
    CommandDef { id: "mascot.void_cat", title_key: "cmd.mascot.void_cat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kucing kosmik", "cosmic cat"] },
    CommandDef { id: "mascot.robot", title_key: "cmd.mascot.robot", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "robot kecil", "little robot"] },
    CommandDef { id: "mascot.phoenix", title_key: "cmd.mascot.phoenix", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung feniks", "phoenix"] },
    CommandDef { id: "mascot.ufo", title_key: "cmd.mascot.ufo", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "piring terbang", "little ufo"] },
    CommandDef { id: "mascot.husky", title_key: "cmd.mascot.husky", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anjing husky", "husky"] },
    CommandDef { id: "mascot.rooster", title_key: "cmd.mascot.rooster", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "ayam jago", "rooster"] },
    CommandDef { id: "mascot.firefly", title_key: "cmd.mascot.firefly", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kunang-kunang", "firefly"] },
    CommandDef { id: "mascot.hamster", title_key: "cmd.mascot.hamster", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "hamster", "hamster"] },
    CommandDef { id: "mascot.sparrow", title_key: "cmd.mascot.sparrow", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung pipit", "sparrow"] },
    CommandDef { id: "mascot.hedgehog", title_key: "cmd.mascot.hedgehog", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "landak", "hedgehog"] },
    CommandDef { id: "mascot.shiba", title_key: "cmd.mascot.shiba", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anjing shiba", "shiba inu"] },
    CommandDef { id: "mascot.corgi", title_key: "cmd.mascot.corgi", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anjing corgi", "corgi"] },
    CommandDef { id: "mascot.red_panda", title_key: "cmd.mascot.red_panda", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "panda merah", "red panda"] },
    CommandDef { id: "mascot.pigeon", title_key: "cmd.mascot.pigeon", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "merpati", "pigeon"] },
    CommandDef { id: "mascot.cyber_cat", title_key: "cmd.mascot.cyber_cat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kucing siber", "cyber cat"] },
    CommandDef { id: "mascot.dachshund", title_key: "cmd.mascot.dachshund", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anjing sosis", "dachshund"] },
    CommandDef { id: "mascot.raccoon", title_key: "cmd.mascot.raccoon", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "rakun", "raccoon"] },
    CommandDef { id: "mascot.seagull", title_key: "cmd.mascot.seagull", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung camar", "seagull"] },
    CommandDef { id: "mascot.puffin", title_key: "cmd.mascot.puffin", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung puffin", "puffin"] },
    CommandDef { id: "mascot.javan_eagle", title_key: "cmd.mascot.javan_eagle", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "elang jawa", "javan hawk-eagle"] },
    CommandDef { id: "mascot.griffin", title_key: "cmd.mascot.griffin", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "griffin", "griffin"] },
    CommandDef { id: "mascot.tanuki", title_key: "cmd.mascot.tanuki", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "tanuki", "tanuki"] },
    CommandDef { id: "mascot.calico_cat", title_key: "cmd.mascot.calico_cat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kucing belang", "calico cat"] },
    CommandDef { id: "mascot.chameleon", title_key: "cmd.mascot.chameleon", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "bunglon", "chameleon"] },
    CommandDef { id: "mascot.beaver", title_key: "cmd.mascot.beaver", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "berang-berang kayu", "beaver"] },
    CommandDef { id: "mascot.mouse", title_key: "cmd.mascot.mouse", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "tikus lab", "lab mouse"] },
    CommandDef { id: "mascot.bear", title_key: "cmd.mascot.bear", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "beruang", "bear"] },
    CommandDef { id: "mascot.canary", title_key: "cmd.mascot.canary", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung kenari", "canary"] },
    CommandDef { id: "mascot.wolf", title_key: "cmd.mascot.wolf", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "serigala", "wolf"] },
    CommandDef { id: "mascot.koala", title_key: "cmd.mascot.koala", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "koala", "koala"] },
    CommandDef { id: "mascot.robin", title_key: "cmd.mascot.robin", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung robin", "robin"] },
    CommandDef { id: "mascot.chick", title_key: "cmd.mascot.chick", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anak ayam", "chick"] },
    CommandDef { id: "mascot.duck", title_key: "cmd.mascot.duck", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "bebek", "duck"] },
    CommandDef { id: "mascot.capybara", title_key: "cmd.mascot.capybara", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kapibara", "capybara"] },
    CommandDef { id: "mascot.moth", title_key: "cmd.mascot.moth", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "ngengat bulan", "luna moth"] },
    CommandDef { id: "mascot.arctic_fox", title_key: "cmd.mascot.arctic_fox", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "rubah arktik", "arctic fox"] },
    CommandDef { id: "mascot.sheep", title_key: "cmd.mascot.sheep", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "domba awan", "cloud sheep"] },
    CommandDef { id: "mascot.raven", title_key: "cmd.mascot.raven", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung gagak", "raven"] },
    CommandDef { id: "mascot.snail", title_key: "cmd.mascot.snail", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "siput", "snail"] },
    CommandDef { id: "mascot.unicorn", title_key: "cmd.mascot.unicorn", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "unicorn", "unicorn"] },
    CommandDef { id: "mascot.badger", title_key: "cmd.mascot.badger", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "luwak", "badger"] },
    CommandDef { id: "mascot.swallow", title_key: "cmd.mascot.swallow", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung walet", "swallow"] },
    CommandDef { id: "mascot.snow_leopard", title_key: "cmd.mascot.snow_leopard", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "macan tutul salju", "snow leopard"] },
    CommandDef { id: "mascot.crow", title_key: "cmd.mascot.crow", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "gagak gerhana", "eclipse crow"] },
    CommandDef { id: "mascot.lynx", title_key: "cmd.mascot.lynx", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "lynx", "lynx"] },
    CommandDef { id: "mascot.iguana", title_key: "cmd.mascot.iguana", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "iguana", "iguana"] },
    CommandDef { id: "mascot.butterfly", title_key: "cmd.mascot.butterfly", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kupu-kupu", "butterfly"] },
    CommandDef { id: "mascot.white_owl", title_key: "cmd.mascot.white_owl", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu salju", "snowy owl"] },
    CommandDef { id: "mascot.sloth", title_key: "cmd.mascot.sloth", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kungkang", "sloth"] },
    CommandDef { id: "mascot.heron", title_key: "cmd.mascot.heron", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung kuntul", "heron"] },
    c("view.toggleSidebar", "cmd.toggleSidebar", Group::View, Some("Ctrl+1")),
    c("view.toggleChat", "cmd.toggleChat", Group::View, Some("Ctrl+2")),
    c("view.toggleDocs", "cmd.toggleDocs", Group::View, Some("Ctrl+3")),
    c("view.toggleTools", "cmd.toggleTools", Group::View, Some("Ctrl+4")),
    c("view.toggleRail", "cmd.toggleRail", Group::View, Some("Ctrl+5")),
    c("view.smartResize", "cmd.smartResize", Group::View, Some("Ctrl+Alt+0")),
    c("view.resetLayout", "cmd.resetLayout", Group::View, None),
    CommandDef { id: "view.fullscreen", title_key: "cmd.fullscreen", group: Group::View, shortcut: Some("F11"), keywords: &["fullscreen", "layar penuh", "full", "taskbar"] },
    c("dev.designSystem", "cmd.designSystem", Group::Dev, None),
    c("dev.screens", "cmd.screens", Group::Dev, None),
    c("dev.labs", "cmd.labs", Group::Dev, None),
    CommandDef { id: "dev.tools", title_key: "cmd.devTools", group: Group::Dev, shortcut: Some("Ctrl+Shift+D"), keywords: &["dev", "log", "logs", "galat", "error", "diagnostik", "debug"] },
    c("dev.deleteChats", "cmd.deleteChats", Group::Dev, None),
    c("help.about", "cmd.about", Group::Help, None),
    c("help.tour", "cmd.tour", Group::Help, None),
    CommandDef {
        id: "image.generate",
        title_key: "cmd.generateImage",
        group: Group::App,
        shortcut: None,
        keywords: &["image", "gambar", "generate", "dall-e", "gemini"],
    },
    c("window.close", "cmd.closeWindow", Group::App, None),
];

pub fn find(id: &str) -> Option<&'static CommandDef> {
    COMMANDS.iter().find(|c| c.id == id)
}

/// Perintah yang paling berguna saat `panel` sedang dipakai (urutan = urutan tampil di palet).
/// Perintah yang tidak ada di registry diabaikan oleh pemanggil; tes menjaga semuanya valid.
pub fn relevant_for(panel: super::state::PanelId) -> &'static [&'static str] {
    use super::state::PanelId::*;
    match panel {
        Sidebar => &["chat.new", "app.searchSessions", "app.automation", "app.memory", "view.toggleSidebar"],
        Chat => &["chat.new", "app.searchSessions", "image.generate", "app.providers", "app.memory", "view.toggleChat"],
        Docs => &["view.toggleDocs", "image.generate", "view.smartResize", "view.zoomIn", "view.zoomOut", "view.zoomReset"],
        Tools | Rail => &["view.toggleTools", "view.toggleRail", "view.smartResize", "view.resetLayout"],
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn semua_judul_ada_di_i18n() {
        let id = crate::i18n::I18n::new(crate::i18n::Locale::Id);
        for c in super::COMMANDS {
            assert_ne!(id.t(c.title_key), c.title_key, "kunci i18n hilang: {}", c.title_key);
        }
    }

    #[test]
    fn perintah_relevan_semuanya_terdaftar() {
        use crate::shell::state::PANEL_IDS;
        for p in PANEL_IDS {
            assert!(!super::relevant_for(p).is_empty());
            for id in super::relevant_for(p) {
                assert!(super::find(id).is_some(), "perintah relevan tak terdaftar: {id}");
                assert_ne!(*id, "app.palette");
            }
        }
    }
}


/// Pintasan efektif satu perintah (override Tampilan → Shortcut, atau bawaan).
pub fn shortcut_of(id: &str, cx: &gpui::App) -> Option<String> {
    let ov = crate::core::appearance::AppearanceStore::global(cx).read(cx).shortcuts.get(id).cloned();
    ov.or_else(|| find(id).and_then(|c| c.shortcut).map(String::from))
}

/// Perintah yang memakai combo ini (memperhitungkan override).
pub fn command_for_combo(combo: &str, cx: &gpui::App) -> Option<&'static CommandDef> {
    COMMANDS.iter().find(|c| shortcut_of(c.id, cx).as_deref() == Some(combo))
}

/// Ubah pintasan; galat bila bentrok dengan perintah lain.
pub fn set_shortcut(id: &str, combo: Option<&str>, cx: &mut gpui::App) -> Result<(), String> {
    if let Some(c) = combo {
        if let Some(other) = COMMANDS.iter().find(|o| o.id != id && shortcut_of(o.id, cx).as_deref() == Some(c)) {
            return Err(format!("bentrok: {c} sudah dipakai {}", other.id));
        }
    }
    let def = find(id).and_then(|c| c.shortcut);
    let value = combo.filter(|c| Some(*c) != def);
    crate::core::appearance::AppearanceStore::global(cx).update(cx, |s, cx| s.set_shortcut(id, value, cx));
    Ok(())
}
