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
    CommandDef { id: "arena.new", title_key: "cmd.arenaNew", group: Group::App, shortcut: None, keywords: &["arena", "bandingkan", "compare", "banyak model", "multi model", "lomba"] },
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
    c("view.toggleTheme", "cmd.toggleTheme", Group::View, Some("Ctrl+Shift+L")),
    c("view.langId", "cmd.langId", Group::View, None),
    c("view.langEn", "cmd.langEn", Group::View, None),
    CommandDef { id: "greet.shuffle", title_key: "cmd.greetShuffle", group: Group::View, shortcut: None, keywords: &["sapaan", "greeting", "acak", "ganti", "shuffle", "random", "salam", "halo"] },
    CommandDef { id: "mood.random", title_key: "cmd.mood.random", group: Group::View, shortcut: None, keywords: &["acak", "suasana", "random", "shuffle", "mood", "latar", "background", "backdrop", "maskot", "mascot", "ganti", "undi"] },
    CommandDef { id: "mood.off", title_key: "cmd.mood.off", group: Group::View, shortcut: None, keywords: &["matikan", "sembunyikan", "off", "hide", "suasana", "latar", "maskot", "sekaligus", "background", "backdrop", "mascot", "polos"] },
    CommandDef { id: "mood.auto", title_key: "cmd.mood.auto", group: Group::View, shortcut: None, keywords: &["nyalakan", "aktifkan", "otomatis", "auto", "suasana", "latar", "maskot", "sekaligus", "background", "backdrop", "mascot"] },
    CommandDef { id: "backdrop.random", title_key: "cmd.backdrop.random", group: Group::View, shortcut: None, keywords: &["acak", "random", "shuffle", "latar", "background", "dekorasi", "backdrop", "suasana", "ganti", "undi"] },
    CommandDef { id: "mascot.random", title_key: "cmd.mascot.random", group: Group::View, shortcut: None, keywords: &["acak", "random", "shuffle", "maskot", "mascot", "suasana", "ganti", "undi"] },
    CommandDef { id: "mascot.invite", title_key: "cmd.mascot.invite", group: Group::View, shortcut: None, keywords: &["panggil", "tambah", "teman", "maskot", "mascot", "invite", "spawn", "muncul"] },
    CommandDef { id: "mascot.party", title_key: "cmd.mascot.party", group: Group::View, shortcut: None, keywords: &["pesta", "acara", "event", "bareng", "main", "maskot", "mascot", "party", "seru"] },
    CommandDef { id: "mascot.toss", title_key: "cmd.mascot.toss", group: Group::View, shortcut: None, keywords: &["lempar", "camilan", "snack", "bola", "mainan", "maskot", "mascot", "toss", "treat", "ball"] },
    CommandDef { id: "mascot.crowd.solo", title_key: "cmd.mascot.crowd.solo", group: Group::View, shortcut: None, keywords: &["keramaian", "jumlah", "solo", "sendiri", "satu", "maskot", "mascot", "crowd"] },
    CommandDef { id: "mascot.crowd.calm", title_key: "cmd.mascot.crowd.calm", group: Group::View, shortcut: None, keywords: &["keramaian", "jumlah", "santai", "tenang", "sedikit", "maskot", "mascot", "crowd", "calm"] },
    CommandDef { id: "mascot.crowd.lively", title_key: "cmd.mascot.crowd.lively", group: Group::View, shortcut: None, keywords: &["keramaian", "jumlah", "ramai", "bawaan", "default", "maskot", "mascot", "crowd", "lively"] },
    CommandDef { id: "mascot.crowd.party", title_key: "cmd.mascot.crowd.party", group: Group::View, shortcut: None, keywords: &["keramaian", "jumlah", "pesta", "banyak", "penuh", "maskot", "mascot", "crowd", "party"] },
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
    CommandDef { id: "backdrop.paris_eiffel", title_key: "cmd.backdrop.paris_eiffel", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "paris & menara eiffel", "paris & eiffel tower", "prancis", "france", "eiffel", "paris"] },
    CommandDef { id: "backdrop.tokyo_shibuya", title_key: "cmd.backdrop.tokyo_shibuya", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "malam tokyo", "tokyo night", "jepang", "japan", "shibuya", "tokyo"] },
    CommandDef { id: "backdrop.kyoto_torii", title_key: "cmd.backdrop.kyoto_torii", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gerbang torii kyoto", "kyoto torii gates", "jepang", "japan", "kyoto", "fushimi inari"] },
    CommandDef { id: "backdrop.seoul_namsan", title_key: "cmd.backdrop.seoul_namsan", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "malam seoul", "seoul night", "korea", "seoul", "namsan", "hanok"] },
    CommandDef { id: "backdrop.london_big_ben", title_key: "cmd.backdrop.london_big_ben", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "london & big ben", "inggris", "uk", "london", "big ben"] },
    CommandDef { id: "backdrop.new_york_skyline", title_key: "cmd.backdrop.new_york_skyline", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "new york & liberty", "amerika", "usa", "manhattan", "liberty"] },
    CommandDef { id: "backdrop.venice_canal", title_key: "cmd.backdrop.venice_canal", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kanal venesia", "venice canal", "italia", "italy", "venice", "gondola"] },
    CommandDef { id: "backdrop.santorini", title_key: "cmd.backdrop.santorini", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "santorini yunani", "santorini greece", "yunani", "greece", "santorini", "aegea"] },
    CommandDef { id: "backdrop.amsterdam_canal", title_key: "cmd.backdrop.amsterdam_canal", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kanal amsterdam", "amsterdam canal", "belanda", "netherlands", "kincir angin", "tulip"] },
    CommandDef { id: "backdrop.sydney_harbor", title_key: "cmd.backdrop.sydney_harbor", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pelabuhan sydney", "sydney harbor", "australia", "sydney", "opera house"] },
    CommandDef { id: "backdrop.rio_christ", title_key: "cmd.backdrop.rio_christ", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "rio de janeiro", "brasil", "brazil", "rio", "copacabana"] },
    CommandDef { id: "backdrop.bali_ulun_danu", title_key: "cmd.backdrop.bali_ulun_danu", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pura ulun danu bali", "bali ulun danu", "indonesia", "bali", "bedugul", "beratan"] },
    CommandDef { id: "backdrop.raja_ampat", title_key: "cmd.backdrop.raja_ampat", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "raja ampat papua", "raja ampat", "indonesia", "papua", "wayag"] },
    CommandDef { id: "backdrop.bromo_sunrise", title_key: "cmd.backdrop.bromo_sunrise", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "fajar gunung bromo", "mount bromo sunrise", "indonesia", "jawa timur", "bromo", "tengger"] },
    CommandDef { id: "backdrop.cappadocia", title_key: "cmd.backdrop.cappadocia", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "cappadocia turki", "cappadocia", "turki", "turkey", "balon udara", "hot air balloon"] },
    CommandDef { id: "backdrop.dubai_skyline", title_key: "cmd.backdrop.dubai_skyline", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "malam dubai", "dubai night", "uae", "dubai", "burj khalifa"] },
    CommandDef { id: "backdrop.singapore_marina", title_key: "cmd.backdrop.singapore_marina", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "singapura marina bay", "singapore marina bay", "singapura", "singapore", "marina bay", "supertree"] },
    CommandDef { id: "backdrop.istanbul_bosphorus", title_key: "cmd.backdrop.istanbul_bosphorus", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "senja istanbul", "istanbul twilight", "turki", "turkey", "istanbul", "bosphorus"] },
    CommandDef { id: "backdrop.reykjavik_iceland", title_key: "cmd.backdrop.reykjavik_iceland", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "islandia & geyser", "iceland & geyser", "islandia", "iceland", "reykjavik", "nordik"] },
    CommandDef { id: "backdrop.new_zealand_milford", title_key: "cmd.backdrop.new_zealand_milford", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "fjord selandia baru", "milford sound", "selandia baru", "new zealand", "fjord", "milford"] },
    CommandDef { id: "backdrop.borobudur", title_key: "cmd.backdrop.borobudur", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "candi borobudur", "borobudur temple", "indonesia", "candi", "borobudur", "sejarah"] },
    CommandDef { id: "backdrop.prambanan", title_key: "cmd.backdrop.prambanan", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "candi prambanan", "prambanan temple", "indonesia", "candi", "prambanan", "jogja"] },
    CommandDef { id: "backdrop.giza_pyramids", title_key: "cmd.backdrop.giza_pyramids", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "piramida giza", "pyramids of giza", "mesir", "egypt", "piramida", "sphinx"] },
    CommandDef { id: "backdrop.taj_mahal", title_key: "cmd.backdrop.taj_mahal", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "taj mahal", "india", "agra", "monumen"] },
    CommandDef { id: "backdrop.great_wall", title_key: "cmd.backdrop.great_wall", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "tembok besar tiongkok", "great wall of china", "china", "tiongkok", "tembok besar", "great wall"] },
    CommandDef { id: "backdrop.colosseum", title_key: "cmd.backdrop.colosseum", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "colosseum roma", "roman colosseum", "italia", "roma", "rome", "colosseum"] },
    CommandDef { id: "backdrop.machu_picchu", title_key: "cmd.backdrop.machu_picchu", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "machu picchu", "peru", "inca", "andes"] },
    CommandDef { id: "backdrop.petra", title_key: "cmd.backdrop.petra", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "petra yordania", "petra jordan", "yordania", "jordan", "petra", "khazneh"] },
    CommandDef { id: "backdrop.angkor_wat", title_key: "cmd.backdrop.angkor_wat", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "angkor wat", "kamboja", "cambodia", "angkor", "khmer"] },
    CommandDef { id: "backdrop.acropolis", title_key: "cmd.backdrop.acropolis", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "akropolis athena", "athens acropolis", "yunani", "athena", "parthenon", "acropolis"] },
    CommandDef { id: "backdrop.stonehenge", title_key: "cmd.backdrop.stonehenge", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "stonehenge", "inggris", "megalit", "solstice"] },
    CommandDef { id: "backdrop.himeji_castle", title_key: "cmd.backdrop.himeji_castle", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kastil himeji", "himeji castle", "jepang", "kastil", "himeji", "sakura"] },
    CommandDef { id: "backdrop.neuschwanstein", title_key: "cmd.backdrop.neuschwanstein", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kastil neuschwanstein", "neuschwanstein castle", "jerman", "germany", "bavaria", "kastil"] },
    CommandDef { id: "backdrop.chichen_itza", title_key: "cmd.backdrop.chichen_itza", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "chichén itzá", "meksiko", "mexico", "maya", "piramida"] },
    CommandDef { id: "backdrop.alhambra", title_key: "cmd.backdrop.alhambra", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "istana alhambra", "alhambra palace", "spanyol", "spain", "granada", "alhambra"] },
    CommandDef { id: "backdrop.moai_easter", title_key: "cmd.backdrop.moai_easter", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "patung moai", "easter island moai", "rapa nui", "moai", "pulau paskah", "easter island"] },
    CommandDef { id: "backdrop.potala_palace", title_key: "cmd.backdrop.potala_palace", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "istana potala", "potala palace", "tibet", "himalaya", "potala", "lhasa"] },
    CommandDef { id: "backdrop.golden_gate", title_key: "cmd.backdrop.golden_gate", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "jembatan golden gate", "golden gate bridge", "san francisco", "golden gate", "jembatan", "kabut"] },
    CommandDef { id: "backdrop.sagrada_familia", title_key: "cmd.backdrop.sagrada_familia", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "sagrada família", "barcelona", "spanyol", "gaudi", "katedral"] },
    CommandDef { id: "backdrop.forbidden_city", title_key: "cmd.backdrop.forbidden_city", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kota terlarang", "forbidden city", "beijing", "china", "istana"] },
    CommandDef { id: "backdrop.sponge_bikini", title_key: "cmd.backdrop.sponge_bikini", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "dasar laut nanas (spongebob)", "pineapple under the sea", "spongebob", "bikini bottom", "kartun", "nanas", "cartoon"] },
    CommandDef { id: "backdrop.minion_lab", title_key: "cmd.backdrop.minion_lab", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "lab pisang (minions)", "banana minion lab", "minions", "minion", "pisang", "banana", "kartun"] },
    CommandDef { id: "backdrop.spider_city", title_key: "cmd.backdrop.spider_city", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kota jaring (spider-man)", "web-slinger city", "spiderman", "spider-man", "jaring", "superhero", "komik"] },
    CommandDef { id: "backdrop.gotham_night", title_key: "cmd.backdrop.gotham_night", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "malam kota gotik", "gothic knight city", "batman", "gotham", "komik", "film", "superhero"] },
    CommandDef { id: "backdrop.hogwarts_hall", title_key: "cmd.backdrop.hogwarts_hall", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kastil sihir", "wizard castle", "hogwarts", "harry potter", "sihir", "film", "magic"] },
    CommandDef { id: "backdrop.star_wars_tatooine", title_key: "cmd.backdrop.star_wars_tatooine", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gurun dua matahari", "twin suns desert", "star wars", "tatooine", "scifi", "film", "gurun"] },
    CommandDef { id: "backdrop.jurassic_valley", title_key: "cmd.backdrop.jurassic_valley", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "lembah dinosaurus", "dinosaur valley", "jurassic", "dinosaurus", "dino", "film", "purba"] },
    CommandDef { id: "backdrop.toy_bedroom", title_key: "cmd.backdrop.toy_bedroom", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kamar awan mainan", "toy cloud room", "toy story", "mainan", "kartun", "awan", "kamar"] },
    CommandDef { id: "backdrop.up_balloons", title_key: "cmd.backdrop.up_balloons", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "rumah balon terbang", "floating balloon house", "up", "balon", "pixar", "kartun", "film"] },
    CommandDef { id: "backdrop.pirate_cove", title_key: "cmd.backdrop.pirate_cove", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "teluk bajak laut", "pirate cove", "bajak laut", "pirate", "kapal", "film", "harta"] },
    CommandDef { id: "backdrop.candy_kingdom", title_key: "cmd.backdrop.candy_kingdom", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kerajaan permen", "candy kingdom", "permen", "candy", "kartun", "lolipop", "manis"] },
    CommandDef { id: "backdrop.retro_arcade", title_key: "cmd.backdrop.retro_arcade", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "dunia piksel retro", "retro pixel world", "8bit", "pixel", "retro", "arcade", "game"] },
    CommandDef { id: "backdrop.synthwave_grid", title_key: "cmd.backdrop.synthwave_grid", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "horizon synthwave", "synthwave horizon", "synthwave", "retrowave", "80s", "neon", "vaporwave"] },
    CommandDef { id: "backdrop.ghibli_meadow", title_key: "cmd.backdrop.ghibli_meadow", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "bukit angin anime", "storybook wind hill", "ghibli", "anime", "totoro", "bukit", "awan"] },
    CommandDef { id: "backdrop.anime_shrine", title_key: "cmd.backdrop.anime_shrine", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "senja kuil anime", "anime sunset shrine", "anime", "your name", "kimi no na wa", "komet", "senja"] },
    CommandDef { id: "backdrop.mecha_hangar", title_key: "cmd.backdrop.mecha_hangar", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hanggar robot mecha", "mecha hangar", "mecha", "gundam", "anime", "robot", "scifi"] },
    CommandDef { id: "backdrop.cyberpunk_alley", title_key: "cmd.backdrop.cyberpunk_alley", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gang cyberpunk", "cyberpunk alley", "cyberpunk", "neon", "futuristik", "hujan", "anime"] },
    CommandDef { id: "backdrop.steampunk_clock", title_key: "cmd.backdrop.steampunk_clock", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "menara jam steampunk", "steampunk clockwork", "steampunk", "gear", "roda gigi", "zeppelin", "fiksi"] },
    CommandDef { id: "backdrop.noir_detective", title_key: "cmd.backdrop.noir_detective", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "malam film noir", "film noir night", "noir", "detektif", "film", "monokrom", "klasik"] },
    CommandDef { id: "backdrop.cinema_drive_in", title_key: "cmd.backdrop.cinema_drive_in", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "bioskop malam terbuka", "starlight cinema", "bioskop", "cinema", "film", "proyektor", "malam"] },
    CommandDef { id: "backdrop.floating_islands", title_key: "cmd.backdrop.floating_islands", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pulau melayang", "floating islands", "fantasi", "fiksi", "langit", "pulau", "laputa"] },
    CommandDef { id: "backdrop.atlantis_ruins", title_key: "cmd.backdrop.atlantis_ruins", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "reruntuhan atlantis", "atlantis ruins", "atlantis", "bawah laut", "fantasi", "fiksi", "kristal"] },
    CommandDef { id: "backdrop.elven_forest", title_key: "cmd.backdrop.elven_forest", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "hutan peri cahaya", "elven forest", "elf", "peri", "fantasi", "hutan", "sihir"] },
    CommandDef { id: "backdrop.dragon_peak", title_key: "cmd.backdrop.dragon_peak", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "puncak gunung naga", "dragon peak", "naga", "dragon", "fantasi", "gunung", "api"] },
    CommandDef { id: "backdrop.crystal_palace", title_key: "cmd.backdrop.crystal_palace", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "istana kristal es", "ice crystal palace", "kristal", "es", "istana", "fantasi", "frozen"] },
    CommandDef { id: "backdrop.cloud_kingdom", title_key: "cmd.backdrop.cloud_kingdom", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kerajaan atas awan", "cloud kingdom", "awan", "kerajaan", "langit", "fantasi", "pegasus"] },
    CommandDef { id: "backdrop.mushroom_village", title_key: "cmd.backdrop.mushroom_village", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "desa jamur ajaib", "magic mushroom village", "jamur", "mushroom", "dongeng", "fantasi", "peri"] },
    CommandDef { id: "backdrop.enchanted_library", title_key: "cmd.backdrop.enchanted_library", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "perpustakaan sihir", "enchanted library", "perpustakaan", "sihir", "buku terbang", "fantasi"] },
    CommandDef { id: "backdrop.alchemist_tower", title_key: "cmd.backdrop.alchemist_tower", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "menara alkemis", "alchemist tower", "alkemis", "ramuan", "potion", "sihir", "fantasi"] },
    CommandDef { id: "backdrop.sky_ship", title_key: "cmd.backdrop.sky_ship", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kapal udara awan", "sky airship", "kapal udara", "airship", "fantasi", "awan", "petualangan"] },
    CommandDef { id: "backdrop.fairy_glade", title_key: "cmd.backdrop.fairy_glade", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "lembah cahaya peri", "fairy glade", "peri", "fairy", "kunang-kunang", "fantasi", "taman"] },
    CommandDef { id: "backdrop.samurai_moon", title_key: "cmd.backdrop.samurai_moon", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "malam bulan samurai", "samurai moon", "samurai", "jepang", "anime", "bulan", "bambu"] },
    CommandDef { id: "backdrop.neon_tokyo_drift", title_key: "cmd.backdrop.neon_tokyo_drift", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "tol neon malam", "midnight neon highway", "neon", "tol", "highway", "malam", "tokyo"] },
    CommandDef { id: "backdrop.portal_dimension", title_key: "cmd.backdrop.portal_dimension", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gerbang dimensi", "dimension portal", "portal", "dimensi", "scifi", "fantasi", "multiverse"] },
    CommandDef { id: "backdrop.dystopian_ruins", title_key: "cmd.backdrop.dystopian_ruins", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kota alam tumbuh", "overgrown city", "overgrown", "reruntuhan", "alam", "fiksi", "damai"] },
    CommandDef { id: "backdrop.solarpunk_city", title_key: "cmd.backdrop.solarpunk_city", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kota solarpunk", "solarpunk city", "solarpunk", "futuristik", "hijau", "scifi", "taman"] },
    CommandDef { id: "backdrop.underwater_city", title_key: "cmd.backdrop.underwater_city", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kota kubah bawah laut", "underwater dome city", "bawah laut", "kubah", "scifi", "fiksi", "paus"] },
    CommandDef { id: "backdrop.crystal_desert", title_key: "cmd.backdrop.crystal_desert", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "gurun kristal", "crystal desert", "gurun", "kristal", "fantasi", "fiksi", "malam"] },
    CommandDef { id: "backdrop.biolum_beach", title_key: "cmd.backdrop.biolum_beach", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pantai bioluminesensi", "bioluminescent beach", "pantai", "bioluminesensi", "cahaya", "malam", "ombak"] },
    CommandDef { id: "backdrop.astral_observatory", title_key: "cmd.backdrop.astral_observatory", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "observatorium astral", "astral observatory", "observatorium", "astrolabe", "bintang", "teleskop", "fantasi"] },
    CommandDef { id: "backdrop.swiss_alps", title_key: "cmd.backdrop.swiss_alps", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "tanah hijau swiss", "swiss green alps", "swiss", "switzerland", "alpen", "hijau", "relaksasi", "gunung"] },
    CommandDef { id: "backdrop.swiss_lake", title_key: "cmd.backdrop.swiss_lake", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "danau biru swiss", "swiss alpine lake", "swiss", "danau", "brienz", "alpen", "relaksasi"] },
    CommandDef { id: "backdrop.swiss_train", title_key: "cmd.backdrop.swiss_train", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kereta lembah swiss", "swiss valley express", "swiss", "kereta", "viaduk", "alpen", "relaksasi"] },
    CommandDef { id: "backdrop.tuscany_hills", title_key: "cmd.backdrop.tuscany_hills", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "bukit hijau tuscany", "tuscany hills", "tuscany", "italia", "bukit", "hijau", "relaksasi"] },
    CommandDef { id: "backdrop.scottish_highlands", title_key: "cmd.backdrop.scottish_highlands", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "dataran tinggi skotlandia", "scottish highlands", "skotlandia", "scotland", "highlands", "gunung", "relaksasi"] },
    CommandDef { id: "backdrop.norway_fjord", title_key: "cmd.backdrop.norway_fjord", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "fjord norwegia", "norwegian fjord", "norwegia", "norway", "fjord", "laut", "relaksasi"] },
    CommandDef { id: "backdrop.maldives_lagoon", title_key: "cmd.backdrop.maldives_lagoon", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "laguna maladewa", "maldives lagoon", "maladewa", "maldives", "pantai", "laut", "relaksasi"] },
    CommandDef { id: "backdrop.amalfi_coast", title_key: "cmd.backdrop.amalfi_coast", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pesisir amalfi", "amalfi coast", "amalfi", "italia", "pantai", "tebing", "relaksasi"] },
    CommandDef { id: "backdrop.dolomites", title_key: "cmd.backdrop.dolomites", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "puncak dolomites", "dolomites peaks", "dolomites", "gunung", "alpen", "italia", "relaksasi"] },
    CommandDef { id: "backdrop.tea_plantation", title_key: "cmd.backdrop.tea_plantation", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "kebun teh pagi", "morning tea hills", "kebun teh", "puncak", "hijau", "pagi", "relaksasi"] },
    CommandDef { id: "backdrop.pine_valley", title_key: "cmd.backdrop.pine_valley", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "lembah pinus tenang", "quiet pine valley", "pinus", "lembah", "gunung", "hijau", "relaksasi"] },
    CommandDef { id: "backdrop.hidden_cove", title_key: "cmd.backdrop.hidden_cove", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "teluk pantai tersembunyi", "hidden beach cove", "pantai", "teluk", "laut", "pasir", "relaksasi"] },
    CommandDef { id: "backdrop.coral_atoll", title_key: "cmd.backdrop.coral_atoll", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "atol karang tropis", "coral atoll", "atol", "karang", "lautan", "tropis", "relaksasi"] },
    CommandDef { id: "backdrop.sunset_pier", title_key: "cmd.backdrop.sunset_pier", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "dermaga senja tenang", "sunset pier", "dermaga", "senja", "pantai", "laut", "relaksasi"] },
    CommandDef { id: "backdrop.cliff_ocean", title_key: "cmd.backdrop.cliff_ocean", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "tebing samudra", "ocean cliffs", "tebing", "samudra", "lautan", "pantai", "relaksasi"] },
    CommandDef { id: "backdrop.bamboo_spa", title_key: "cmd.backdrop.bamboo_spa", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "pemandian air panas onsen", "hot spring onsen", "onsen", "spa", "bambu", "tenang", "relaksasi"] },
    CommandDef { id: "backdrop.cherry_river", title_key: "cmd.backdrop.cherry_river", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "sungai bunga sakura", "cherry blossom river", "sakura", "sungai", "jepang", "tenang", "relaksasi"] },
    CommandDef { id: "backdrop.golden_wheat", title_key: "cmd.backdrop.golden_wheat", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "ladang gandum emas", "golden wheat field", "gandum", "ladang", "sore", "angin", "relaksasi"] },
    CommandDef { id: "backdrop.misty_fjord_dawn", title_key: "cmd.backdrop.misty_fjord_dawn", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "fajar danau kabut", "misty lake dawn", "danau", "kabut", "fajar", "tenang", "relaksasi"] },
    CommandDef { id: "backdrop.starry_ocean", title_key: "cmd.backdrop.starry_ocean", group: Group::View, shortcut: None, keywords: &["latar", "background", "dekorasi", "backdrop", "samudra cermin bintang", "starry mirror ocean", "samudra", "lautan", "bintang", "cermin", "relaksasi"] },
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
    CommandDef { id: "mascot.poodle", title_key: "cmd.mascot.poodle", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "pudel paris", "paris poodle", "paris", "anjing", "poodle"] },
    CommandDef { id: "mascot.kitsune", title_key: "cmd.mascot.kitsune", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "rubah kitsune", "kitsune fox", "jepang", "kyoto", "rubah"] },
    CommandDef { id: "mascot.kangaroo", title_key: "cmd.mascot.kangaroo", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kanguru", "kangaroo", "australia", "sydney"] },
    CommandDef { id: "mascot.toucan", title_key: "cmd.mascot.toucan", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung toucan", "toucan", "brasil", "tropis", "burung"] },
    CommandDef { id: "mascot.cendrawasih", title_key: "cmd.mascot.cendrawasih", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung cendrawasih", "bird of paradise", "papua", "raja ampat", "nusantara"] },
    CommandDef { id: "mascot.kiwi", title_key: "cmd.mascot.kiwi", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung kiwi", "kiwi bird", "selandia baru", "new zealand"] },
    CommandDef { id: "mascot.sphynx_cat", title_key: "cmd.mascot.sphynx_cat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kucing mesir", "egyptian cat", "mesir", "giza", "bastet", "kucing"] },
    CommandDef { id: "mascot.llama", title_key: "cmd.mascot.llama", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "llama andes", "andes llama", "peru", "machu picchu", "alpaka"] },
    CommandDef { id: "mascot.sponge_buddy", title_key: "cmd.mascot.sponge_buddy", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "spons kuning", "yellow sponge", "spongebob", "kartun", "nanas"] },
    CommandDef { id: "mascot.yellow_minion", title_key: "cmd.mascot.yellow_minion", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "minion kacamata", "goggled minion", "minion", "minions", "pisang", "kartun"] },
    CommandDef { id: "mascot.spider_hero", title_key: "cmd.mascot.spider_hero", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "pahlawan jaring", "web hero", "spiderman", "spider-man", "laba-laba", "superhero"] },
    CommandDef { id: "mascot.dino_rex", title_key: "cmd.mascot.dino_rex", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "dino hijau", "little dino", "dinosaurus", "jurassic", "t-rex"] },
    CommandDef { id: "mascot.pirate_parrot", title_key: "cmd.mascot.pirate_parrot", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "beo bajak laut", "pirate parrot", "bajak laut", "pirate", "beo"] },
    CommandDef { id: "mascot.pixel_bot", title_key: "cmd.mascot.pixel_bot", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "robot piksel", "pixel bot", "8bit", "retro", "piksel", "arcade"] },
    CommandDef { id: "mascot.forest_spirit", title_key: "cmd.mascot.forest_spirit", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "roh hutan", "forest spirit", "ghibli", "totoro", "anime", "hutan"] },
    CommandDef { id: "mascot.anime_cat", title_key: "cmd.mascot.anime_cat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kucing anime", "anime cat", "anime", "kucing", "neko"] },
    CommandDef { id: "mascot.mini_mecha", title_key: "cmd.mascot.mini_mecha", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "robot mecha mini", "mini mecha", "mecha", "gundam", "robot", "anime"] },
    CommandDef { id: "mascot.cyber_fox", title_key: "cmd.mascot.cyber_fox", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "rubah cyberpunk", "cyberpunk fox", "cyberpunk", "neon", "rubah"] },
    CommandDef { id: "mascot.clockwork_owl", title_key: "cmd.mascot.clockwork_owl", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "burung hantu steampunk", "clockwork owl", "steampunk", "jam", "kuningan"] },
    CommandDef { id: "mascot.pegasus", title_key: "cmd.mascot.pegasus", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kuda pegasus", "pegasus", "fantasi", "awan", "kuda bersayap"] },
    CommandDef { id: "mascot.samurai_shiba", title_key: "cmd.mascot.samurai_shiba", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "shiba samurai", "samurai shiba", "samurai", "shiba", "jepang"] },
    CommandDef { id: "mascot.alpine_cow", title_key: "cmd.mascot.alpine_cow", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "sapi alpen swiss", "swiss alpine cow", "swiss", "alpen", "sapi"] },
    CommandDef { id: "mascot.st_bernard", title_key: "cmd.mascot.st_bernard", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anjing st. bernard", "st. bernard", "swiss", "anjing", "alpen"] },
    CommandDef { id: "mascot.highland_cow", title_key: "cmd.mascot.highland_cow", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "sapi highland", "highland cow", "skotlandia", "scotland", "sapi"] },
    CommandDef { id: "mascot.starfish", title_key: "cmd.mascot.starfish", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "bintang laut", "starfish", "pantai", "laut", "patrick"] },
    CommandDef { id: "mascot.boba_cat", title_key: "cmd.mascot.boba_cat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kucing boba", "boba cat", "boba", "kucing", "teh"] },
    CommandDef { id: "mascot.mochi_bunny", title_key: "cmd.mascot.mochi_bunny", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kelinci mochi", "mochi bunny", "mochi", "kelinci", "sakura"] },
    CommandDef { id: "mascot.baby_elephant", title_key: "cmd.mascot.baby_elephant", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anak gajah", "baby elephant", "gajah", "elephant"] },
    CommandDef { id: "mascot.baby_giraffe", title_key: "cmd.mascot.baby_giraffe", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "jerapah mini", "little giraffe", "jerapah", "giraffe"] },
    CommandDef { id: "mascot.baby_hippo", title_key: "cmd.mascot.baby_hippo", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kuda nil mini", "little hippo", "kuda nil", "hippo"] },
    CommandDef { id: "mascot.flamingo", title_key: "cmd.mascot.flamingo", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "flamingo", "burung", "pink"] },
    CommandDef { id: "mascot.narwhal", title_key: "cmd.mascot.narwhal", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "paus narwhal", "narwhal", "paus", "laut"] },
    CommandDef { id: "mascot.octopus", title_key: "cmd.mascot.octopus", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "gurita lucu", "little octopus", "gurita", "octopus", "laut"] },
    CommandDef { id: "mascot.clownfish", title_key: "cmd.mascot.clownfish", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "ikan badut", "clownfish", "nemo", "ikan", "laut"] },
    CommandDef { id: "mascot.dolphin", title_key: "cmd.mascot.dolphin", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "lumba-lumba", "dolphin", "laut", "pantai"] },
    CommandDef { id: "mascot.meerkat", title_key: "cmd.mascot.meerkat", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "meerkat", "gurun", "sabana"] },
    CommandDef { id: "mascot.platypus", title_key: "cmd.mascot.platypus", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "platipus", "platypus", "perry", "australia"] },
    CommandDef { id: "mascot.quokka", title_key: "cmd.mascot.quokka", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "quokka tersenyum", "smiling quokka", "quokka", "australia"] },
    CommandDef { id: "mascot.chinchilla", title_key: "cmd.mascot.chinchilla", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "chinchilla", "fluffy", "bulu"] },
    CommandDef { id: "mascot.ferret", title_key: "cmd.mascot.ferret", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "musang ferret", "ferret", "musang"] },
    CommandDef { id: "mascot.alpaca", title_key: "cmd.mascot.alpaca", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "alpaka berbulu", "fluffy alpaca", "alpaka", "alpaca"] },
    CommandDef { id: "mascot.sugar_glider", title_key: "cmd.mascot.sugar_glider", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "sugar glider", "glider", "tupai terbang"] },
    CommandDef { id: "mascot.tarsier", title_key: "cmd.mascot.tarsier", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "tarsius sulawesi", "sulawesi tarsier", "tarsius", "nusantara", "indonesia"] },
    CommandDef { id: "mascot.rhino_java", title_key: "cmd.mascot.rhino_java", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "badak jawa", "javan rhino", "badak", "rhino", "indonesia"] },
    CommandDef { id: "mascot.sun_bear", title_key: "cmd.mascot.sun_bear", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "beruang madu", "sun bear", "beruang", "kalimantan", "indonesia"] },
    CommandDef { id: "mascot.anoa", title_key: "cmd.mascot.anoa", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anoa mini", "little anoa", "anoa", "sulawesi", "indonesia"] },
    CommandDef { id: "mascot.cloud_spirit", title_key: "cmd.mascot.cloud_spirit", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "roh awan", "cloud sprite", "awan", "cloud"] },
    CommandDef { id: "mascot.mini_wizard", title_key: "cmd.mascot.mini_wizard", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "penyihir mini", "little wizard", "penyihir", "wizard", "sihir"] },
    CommandDef { id: "mascot.baby_dragon", title_key: "cmd.mascot.baby_dragon", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "naga mini", "baby dragon", "naga", "dragon", "fantasi"] },
    CommandDef { id: "mascot.sakura_fox", title_key: "cmd.mascot.sakura_fox", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "rubah sakura", "sakura fox", "rubah", "sakura", "jepang"] },
    CommandDef { id: "mascot.astro_dog", title_key: "cmd.mascot.astro_dog", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "anjing astronot", "astro pup", "astronot", "anjing", "space"] },
    CommandDef { id: "mascot.retro_tv", title_key: "cmd.mascot.retro_tv", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "bot tv retro", "retro tv bot", "tv", "retro", "robot"] },
    CommandDef { id: "mascot.coffee_cup", title_key: "cmd.mascot.coffee_cup", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "cangkir kopi lucu", "cozy coffee buddy", "kopi", "coffee", "kafe"] },
    CommandDef { id: "mascot.onigiri", title_key: "cmd.mascot.onigiri", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "onigiri tersenyum", "happy onigiri", "onigiri", "jepang", "nasi"] },
    CommandDef { id: "mascot.cat_witch", title_key: "cmd.mascot.cat_witch", group: Group::View, shortcut: None, keywords: &["maskot", "mascot", "kucing penyihir", "witch cat", "kucing", "penyihir", "sihir"] },
    c("view.toggleSidebar", "cmd.toggleSidebar", Group::View, Some("Ctrl+B")),
    c("view.toggleChat", "cmd.toggleChat", Group::View, Some("Ctrl+Alt+2")),
    c("view.toggleDocs", "cmd.toggleDocs", Group::View, Some("Ctrl+Alt+3")),
    c("view.toggleTools", "cmd.toggleTools", Group::View, Some("Ctrl+Alt+B")),
    c("view.toggleRail", "cmd.toggleRail", Group::View, Some("Ctrl+Alt+5")),
    CommandDef { id: "view.toggleTerminal", title_key: "cmd.toggleTerminal", group: Group::View, shortcut: Some("Ctrl+J"), keywords: &["terminal", "konsol", "console", "shell", "panel"] },
    CommandDef { id: "tab.close", title_key: "cmd.tabClose", group: Group::View, shortcut: Some("Ctrl+W"), keywords: &["tutup", "tab", "close"] },
    CommandDef { id: "tab.reopen", title_key: "cmd.tabReopen", group: Group::View, shortcut: Some("Ctrl+Shift+T"), keywords: &["buka lagi", "tab", "reopen", "tertutup", "undo"] },
    CommandDef { id: "tab.next", title_key: "cmd.tabNext", group: Group::View, shortcut: Some("Ctrl+Tab"), keywords: &["tab", "berikutnya", "next", "pindah"] },
    CommandDef { id: "tab.prev", title_key: "cmd.tabPrev", group: Group::View, shortcut: Some("Ctrl+Shift+Tab"), keywords: &["tab", "sebelumnya", "previous", "pindah"] },
    c("tab.go1", "cmd.tabGo1", Group::View, Some("Ctrl+1")),
    c("tab.go2", "cmd.tabGo2", Group::View, Some("Ctrl+2")),
    c("tab.go3", "cmd.tabGo3", Group::View, Some("Ctrl+3")),
    c("tab.go4", "cmd.tabGo4", Group::View, Some("Ctrl+4")),
    c("tab.go5", "cmd.tabGo5", Group::View, Some("Ctrl+5")),
    c("tab.go6", "cmd.tabGo6", Group::View, Some("Ctrl+6")),
    c("tab.go7", "cmd.tabGo7", Group::View, Some("Ctrl+7")),
    c("tab.go8", "cmd.tabGo8", Group::View, Some("Ctrl+8")),
    c("tab.goLast", "cmd.tabGoLast", Group::View, Some("Ctrl+9")),
    CommandDef { id: "help.shortcuts", title_key: "cmd.shortcuts", group: Group::Help, shortcut: Some("Ctrl+/"), keywords: &["pintasan", "shortcut", "keyboard", "tombol", "keybinding"] },
    c("view.smartResize", "cmd.smartResize", Group::View, Some("Ctrl+Alt+0")),
    c("view.resetLayout", "cmd.resetLayout", Group::View, None),
    CommandDef { id: "view.fullscreen", title_key: "cmd.fullscreen", group: Group::View, shortcut: Some("F11"), keywords: &["fullscreen", "layar penuh", "full", "taskbar"] },
    c("dev.designSystem", "cmd.designSystem", Group::Dev, None),
    c("dev.screens", "cmd.screens", Group::Dev, None),
    c("dev.labs", "cmd.labs", Group::Dev, None),
    CommandDef { id: "dev.tools", title_key: "cmd.devTools", group: Group::Dev, shortcut: Some("Ctrl+Shift+I"), keywords: &["dev", "log", "logs", "galat", "error", "diagnostik", "debug"] },
    c("dev.deleteChats", "cmd.deleteChats", Group::Dev, None),
    c("help.about", "cmd.about", Group::Help, None),
    c("help.tour", "cmd.tour", Group::Help, None),
    CommandDef { id: "help.showUpdate", title_key: "cmd.showUpdate", group: Group::Help, shortcut: None, keywords: &["update", "pembaruan", "versi", "rilis", "kartu", "apa yang baru"] },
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
        Chat => &["chat.new", "app.searchSessions", "image.generate", "mood.random", "app.providers", "app.memory", "view.toggleChat"],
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

    #[test]
    fn perintah_acak_suasana_dan_label_toast_lengkap() {
        for loc in [crate::i18n::Locale::Id, crate::i18n::Locale::En] {
            let tr = crate::i18n::I18n::new(loc);
            for id in [
                "mood.random",
                "mood.off",
                "mood.auto",
                "backdrop.random",
                "mascot.random",
                "mascot.invite",
                "mascot.party",
                "mascot.toss",
                "mascot.crowd.solo",
                "mascot.crowd.calm",
                "mascot.crowd.lively",
                "mascot.crowd.party",
            ] {
                let def = super::find(id).unwrap_or_else(|| panic!("perintah hilang: {id}"));
                assert_ne!(tr.t(def.title_key), def.title_key);
            }
            for k in [
                "toast.mood.randomized",
                "toast.mood.off",
                "toast.mood.auto",
                "toast.backdrop.randomized",
                "toast.mascot.randomized",
                "toast.mascot.invited",
                "toast.mascot.full",
                "toast.mascot.party",
                "toast.mascot.tossed",
                "toast.mascot.crowd",
            ] {
                assert_ne!(tr.t(k), k, "kunci toast hilang: {k}");
            }
            for sc in crate::ui::backdrop::Scene::ALL {
                let k = format!("backdrop.{}", sc.id());
                assert_ne!(tr.t(&k), k, "label latar hilang: {k}");
            }
            for m in crate::ui::mascot::Mascot::ALL {
                let k = format!("mascot.{}", m.id());
                assert_ne!(tr.t(&k), k, "label maskot hilang: {k}");
            }
        }
    }
}


/// Pintasan efektif satu perintah (override Tampilan → Shortcut, atau bawaan).
pub fn shortcut_of(id: &str, cx: &gpui::App) -> Option<String> {
    let ov = crate::core::appearance::AppearanceStore::global(cx).read(cx).shortcuts.get(id).cloned();
    ov.or_else(|| find(id).and_then(|c| c.shortcut).map(String::from))
}

/// Pintasan tambahan (alias) di luar pintasan utama: padanan populer (VS Code) dan pintasan lama Zandor agar kebiasaan
/// pengguna lama tidak rusak. Hanya berlaku bila combo itu tidak dipakai pintasan utama/override perintah lain.
pub const ALIASES: &[(&str, &str)] = &[
    ("Ctrl+Shift+P", "app.palette"),
    ("Ctrl+`", "view.toggleTerminal"),
    ("Ctrl+Alt+1", "view.toggleSidebar"),
    ("Ctrl+Alt+4", "view.toggleTools"),
    ("Ctrl+Alt+T", "view.toggleTheme"),
    ("Ctrl+Shift+D", "dev.tools"),
];

/// Perintah yang memakai combo ini (memperhitungkan override, lalu alias).
pub fn command_for_combo(combo: &str, cx: &gpui::App) -> Option<&'static CommandDef> {
    COMMANDS.iter().find(|c| shortcut_of(c.id, cx).as_deref() == Some(combo)).or_else(|| ALIASES.iter().find(|(k, _)| *k == combo).and_then(|(_, id)| find(id)))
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

#[cfg(test)]
mod shortcut_tests {
    use super::*;
    #[test]
    fn pintasan_unik_dan_alias_tidak_bentrok() {
        let prim: Vec<&str> = COMMANDS.iter().filter_map(|c| c.shortcut).collect();
        for (n, a) in prim.iter().enumerate() {
            assert!(!prim[n + 1..].contains(a), "pintasan ganda: {a}");
        }
        for (k, id) in ALIASES {
            assert!(!prim.contains(k), "alias {k} menimpa pintasan utama");
            assert!(find(id).is_some(), "alias ke perintah tak dikenal: {id}");
        }
    }
    #[test]
    fn target_tab() {
        use crate::core::projects::ProjectStore as P;
        assert_eq!(P::tab_target(0, None, Some(1), None), None);
        assert_eq!(P::tab_target(3, Some(2), Some(1), None), Some(0));
        assert_eq!(P::tab_target(3, Some(0), Some(-1), None), Some(2));
        assert_eq!(P::tab_target(3, None, None, Some(usize::MAX)), Some(2));
        assert_eq!(P::tab_target(3, None, None, Some(5)), None);
    }
}
