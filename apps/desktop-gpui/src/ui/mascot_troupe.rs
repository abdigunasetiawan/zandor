//! Ekosistem multi-maskot (`MascotTroupe`): 1–8 maskot yang hidup bebas di sepanjang tepi atas composer.
//! Mendukung:
//! - Kemunculan acak langsung saat sesi baru / ganti suasana, plus kedatangan & kepergian bertahap
//!   yang SELALU berada di atas/di balik tepi composer (tidak pernah berjalan keluar pinggir composer),
//!   termasuk efek muncul/menyelam ke dalam tanah dengan semburan debu tanah dan efek poof.
//! - 14 mood ekspresif (ceria, antusias, malu, sayang, ngantuk, sedih, nangis, marah, geram, kaget,
//!   bingung, usil, pusing, netral) yang berubah dinamis baik saat solo maupun selama event sosial.
//! - Gerak bebas kontinyu di seluruh lebar composer (bukan titik tetap).
//! - 28 adegan sosial bersama (berkelompok kecil maupun ramai-ramai) + 59 aktivitas solo.
use super::super::backdrop::{arc_stroke, dot, ellipse, poly, rnd, Scene};
use super::activities::{Diet, EyeMode, MascotActivity, MascotLife, MascotMood, MascotPose};
use super::{paint_animated, Mascot};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};

#[path = "mascot_troupe_extra.rs"]
mod extra;

pub const MIN_MASCOTS: usize = 1;
pub const MAX_MASCOTS: usize = 8;

/// Preset keramaian rombongan maskot (`chatMascotCrowd`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CrowdPreset {
    /// Hanya 1 maskot utama.
    Solo,
    /// Santai: 1–3 maskot.
    Calm,
    /// Ramai (bawaan): 1–8 maskot.
    #[default]
    Lively,
    /// Pesta meriah: 5–8 maskot.
    Party,
}

impl CrowdPreset {
    pub fn from_setting(s: &str) -> Self {
        match s {
            "solo" => Self::Solo,
            "calm" => Self::Calm,
            "party" => Self::Party,
            _ => Self::Lively,
        }
    }

    pub fn bounds(self) -> (usize, usize) {
        match self {
            Self::Solo => (1, 1),
            Self::Calm => (1, 3),
            Self::Lively => (1, MAX_MASCOTS),
            Self::Party => (5, MAX_MASCOTS),
        }
    }
}

/// Sinyal aktivitas chat & AI agar maskot bisa bereaksi alami (mengetik, AI bekerja, selesai, butuh izin/error, lama diam).
#[derive(Clone, Copy, Debug, Default)]
pub struct ChatSignal {
    pub busy: bool,
    pub typing: bool,
    pub needs_attention: bool,
    pub has_error: bool,
    pub idle_secs: f32,
    pub celebrate_secs: f32,
}

/// Arketipe sifat khas setiap maskot untuk memengaruhi mood & kecenderungan event sosial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MascotTrait {
    Playful,
    Mischievous,
    Chill,
    Brainy,
    Showoff,
}

impl MascotTrait {
    pub fn of(m: Mascot) -> Self {
        let id = m.id();
        if id.contains("cat")
            || id.contains("fox")
            || id.contains("raccoon")
            || id.contains("tanuki")
            || id.contains("monkey")
            || id.contains("pirate")
            || id.contains("witch")
            || id.contains("crow")
            || id.contains("raven")
            || id.contains("ferret")
            || id.contains("bat")
        {
            Self::Mischievous
        } else if id.contains("capybara")
            || id.contains("koala")
            || id.contains("sloth")
            || id.contains("panda")
            || id.contains("turtle")
            || id.contains("snail")
            || id.contains("sheep")
            || id.contains("lamb")
            || id.contains("bear")
            || id.contains("whale")
            || id.contains("cow")
            || id.contains("hippo")
            || id.contains("manatee")
            || id.contains("cloud")
        {
            Self::Chill
        } else if id.contains("owl")
            || id.contains("robot")
            || id.contains("rover")
            || id.contains("pixel")
            || id.contains("mecha")
            || id.contains("tv")
            || id.contains("astro")
            || id.contains("alien")
            || id.contains("ufo")
            || id.contains("wizard")
            || id.contains("octopus")
            || id.contains("beaver")
            || id.contains("coffee")
        {
            Self::Brainy
        } else if id.contains("peacock")
            || id.contains("dragon")
            || id.contains("phoenix")
            || id.contains("unicorn")
            || id.contains("pegasus")
            || id.contains("flamingo")
            || id.contains("garuda")
            || id.contains("cendrawasih")
            || id.contains("lion")
            || id.contains("star")
            || id.contains("hero")
            || id.contains("samurai")
            || id.contains("party")
        {
            Self::Showoff
        } else {
            Self::Playful
        }
    }

    fn prefers_event(self, kind: GroupEventKind) -> bool {
        match self {
            Self::Playful => matches!(
                kind,
                GroupEventKind::FootRace
                    | GroupEventKind::CarRace
                    | GroupEventKind::SoccerMatch
                    | GroupEventKind::BallRollEdge
                    | GroupEventKind::TagChase
                    | GroupEventKind::ChaseButterfly
                    | GroupEventKind::JumpRopeTogether
                    | GroupEventKind::SnowballFight
                    | GroupEventKind::Volleyball
                    | GroupEventKind::BallLostCry
                    | GroupEventKind::HulaHoopContest
            ),
            Self::Mischievous => matches!(
                kind,
                GroupEventKind::PrankTickle
                    | GroupEventKind::FoodTugOfWar
                    | GroupEventKind::CartoonFight
                    | GroupEventKind::HideAndSeek
                    | GroupEventKind::SnowballFight
                    | GroupEventKind::TagChase
                    | GroupEventKind::ThrowFriend
                    | GroupEventKind::PortalDrop
                    | GroupEventKind::PortalLoop
            ),
            Self::Chill => matches!(
                kind,
                GroupEventKind::GroupNapPile
                    | GroupEventKind::SharePicnic
                    | GroupEventKind::SwimmingPool
                    | GroupEventKind::FishingTogether
                    | GroupEventKind::CampfireStory
                    | GroupEventKind::ComfortHug
                    | GroupEventKind::TrainRide
                    | GroupEventKind::KiteFly
                    | GroupEventKind::Seesaw
            ),
            Self::Brainy => matches!(
                kind,
                GroupEventKind::PlayVideoGame
                    | GroupEventKind::StarWatchTogether
                    | GroupEventKind::PaperPlaneFleet
                    | GroupEventKind::BubblePopParty
                    | GroupEventKind::CampfireStory
                    | GroupEventKind::PortalLoop
                    | GroupEventKind::GroupPhoto
            ),
            Self::Showoff => matches!(
                kind,
                GroupEventKind::DanceParty
                    | GroupEventKind::MusicBand
                    | GroupEventKind::CongaParade
                    | GroupEventKind::BalloonFlight
                    | GroupEventKind::TowerBounce
                    | GroupEventKind::CarRace
                    | GroupEventKind::MagicShow
                    | GroupEventKind::GroupAerobics
                    | GroupEventKind::RopeTug
                    | GroupEventKind::BirthdayCake
            ),
        }
    }
}

/// Bioma/suasana latar untuk menyelaraskan teman & event sosial (`Scene`-Aware).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SceneBiome {
    Rainy,
    Snowy,
    Coastal,
    Cosmic,
    Forest,
    General,
}

impl SceneBiome {
    fn of(scene: Option<Scene>) -> Self {
        let Some(sc) = scene else { return Self::General };
        let id = sc.id();
        if id.contains("rain") || id.contains("storm") || id.contains("thunder") || id.contains("drizzle") || id.contains("monsoon") || id.contains("mist") || id.contains("fog") {
            Self::Rainy
        } else if id.contains("snow") || id.contains("arctic") || id.contains("glacier") || id.contains("winter") || id.contains("ice") || id.contains("alps") || id.contains("christmas") || id.contains("aurora") || id.contains("fjord") {
            Self::Snowy
        } else if id.contains("beach") || id.contains("reef") || id.contains("ocean") || id.contains("sea") || id.contains("kelp") || id.contains("lake") || id.contains("river") || id.contains("water") || id.contains("lagoon") || id.contains("island") || id.contains("harbor") || id.contains("coral") || id.contains("bikini") {
            Self::Coastal
        } else if id.contains("star") || id.contains("space") || id.contains("galaxy") || id.contains("nebula") || id.contains("moon") || id.contains("comet") || id.contains("planet") || id.contains("cyber") || id.contains("neon") || id.contains("night") || id.contains("midnight") || id.contains("nyepi") || id.contains("ramadan") || id.contains("fireworks") || id.contains("lantern") || id.contains("city") {
            Self::Cosmic
        } else if id.contains("forest") || id.contains("woods") || id.contains("bamboo") || id.contains("meadow") || id.contains("sakura") || id.contains("cherry") || id.contains("lavender") || id.contains("sunflower") || id.contains("garden") || id.contains("savanna") || id.contains("valley") || id.contains("farm") || id.contains("wheat") || id.contains("earth") {
            Self::Forest
        } else {
            Self::General
        }
    }

    fn themed_friends(self) -> &'static [Mascot] {
        match self {
            Self::Rainy => &[Mascot::Frog, Mascot::Duck, Mascot::Axolotl, Mascot::Snail, Mascot::Otter, Mascot::Swan, Mascot::Kingfisher, Mascot::CloudSpirit],
            Self::Snowy => &[Mascot::Penguin, Mascot::PolarBear, Mascot::ArcticFox, Mascot::Seal, Mascot::Husky, Mascot::Reindeer, Mascot::WhiteOwl, Mascot::Narwhal, Mascot::AlpineCow],
            Self::Coastal => &[Mascot::Crab, Mascot::Turtle, Mascot::Dolphin, Mascot::Whale, Mascot::Otter, Mascot::Seagull, Mascot::Puffin, Mascot::Clownfish, Mascot::Octopus, Mascot::Starfish, Mascot::Koi, Mascot::Flamingo],
            Self::Cosmic => &[Mascot::Owl, Mascot::Astronaut, Mascot::Alien, Mascot::MoonCat, Mascot::MoonRabbit, Mascot::StarSpirit, Mascot::Robot, Mascot::Ufo, Mascot::AstroDog, Mascot::Firefly, Mascot::Moth, Mascot::Bat],
            Self::Forest => &[Mascot::Fox, Mascot::Bunny, Mascot::Deer, Mascot::Squirrel, Mascot::Panda, Mascot::RedPanda, Mascot::Bee, Mascot::Butterfly, Mascot::Ladybug, Mascot::Capybara, Mascot::Hedgehog, Mascot::Koala, Mascot::Quokka, Mascot::MochiBunny],
            Self::General => &[],
        }
    }

    fn favors_event(self, kind: GroupEventKind) -> bool {
        match self {
            Self::Rainy => matches!(kind, GroupEventKind::SwimmingPool | GroupEventKind::ComfortHug | GroupEventKind::PlayVideoGame | GroupEventKind::TrainRide | GroupEventKind::MagicShow),
            Self::Snowy => matches!(kind, GroupEventKind::SnowballFight | GroupEventKind::CampfireStory | GroupEventKind::GroupNapPile | GroupEventKind::ComfortHug),
            Self::Coastal => matches!(kind, GroupEventKind::SwimmingPool | GroupEventKind::FishingTogether | GroupEventKind::BallRollEdge | GroupEventKind::SharePicnic | GroupEventKind::BubblePopParty),
            Self::Cosmic => matches!(kind, GroupEventKind::StarWatchTogether | GroupEventKind::BalloonFlight | GroupEventKind::CampfireStory | GroupEventKind::DanceParty | GroupEventKind::MusicBand),
            Self::Forest => matches!(kind, GroupEventKind::ChaseButterfly | GroupEventKind::SharePicnic | GroupEventKind::HideAndSeek | GroupEventKind::FootRace | GroupEventKind::BubblePopParty | GroupEventKind::PaperPlaneFleet),
            Self::General => false,
        }
    }
}

/// Camilan atau bola mainan yang dilempar pengguna ke tepi atas composer!
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TossedPropKind {
    Snack,
    Ball,
}

#[derive(Clone, Copy, Debug)]
pub struct TossedProp {
    pub pos_x: f32,
    pub y_above: f32,
    vx: f32,
    vy: f32,
    pub kind: TossedPropKind,
    pub ttl: f32,
    pub spin: f32,
}

/// Ikon di dalam balon obrolan kartun mini di atas maskot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleIcon {
    Heart,
    Snack,
    Music,
    Bolt,
    Star,
    Ball,
    Question,
    Exclaim,
    Sleep,
}

#[derive(Clone, Copy, Debug)]
pub struct ChatBubble {
    pub pos_x: f32,
    pub y_offset: f32,
    pub icon: BubbleIcon,
    pub alpha: f32,
}

#[derive(Clone, Copy, Debug)]
struct ActiveBubble {
    member_id: u32,
    icon: BubbleIcon,
    elapsed: f32,
    dur: f32,
}

/// Hasil klik pengguna di pita maskot atas composer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickResult {
    Petted(Mascot),
    InvitedFriend(Mascot),
    Tossed(TossedPropKind),
}

/// Adegan sosial bersama (berkelompok 2–4 maskot atau ramai-ramai seluruh rombongan): 41 variasi lucu & hidup.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupEventKind {
    // 14 event sosial awal
    ChaseButterfly,
    BallRollEdge,
    FoodTugOfWar,
    CartoonFight,
    PrankTickle,
    GroupNapPile,
    SharePicnic,
    DanceParty,
    CongaParade,
    HideAndSeek,
    BubblePopParty,
    TagChase,
    StarWatchTogether,
    TowerBounce,
    // 14 event sosial tambahan
    PlayVideoGame,
    SoccerMatch,
    FootRace,
    CarRace,
    FishingTogether,
    SwimmingPool,
    BalloonFlight,
    CampfireStory,
    SnowballFight,
    JumpRopeTogether,
    ComfortHug,
    MusicBand,
    PaperPlaneFleet,
    // 14 event tambahan (Desember 2026)
    TrainRide,
    PortalDrop,
    PortalLoop,
    KiteFly,
    BallLostCry,
    ThrowFriend,
    GroupAerobics,
    RopeTug,
    Volleyball,
    Seesaw,
    GroupPhoto,
    BirthdayCake,
    MagicShow,
    HulaHoopContest,
}

impl GroupEventKind {
    pub const ALL: [GroupEventKind; 41] = [
        Self::ChaseButterfly,
        Self::BallRollEdge,
        Self::FoodTugOfWar,
        Self::CartoonFight,
        Self::PrankTickle,
        Self::GroupNapPile,
        Self::SharePicnic,
        Self::DanceParty,
        Self::CongaParade,
        Self::HideAndSeek,
        Self::BubblePopParty,
        Self::TagChase,
        Self::StarWatchTogether,
        Self::TowerBounce,
        Self::PlayVideoGame,
        Self::SoccerMatch,
        Self::FootRace,
        Self::CarRace,
        Self::FishingTogether,
        Self::SwimmingPool,
        Self::BalloonFlight,
        Self::CampfireStory,
        Self::SnowballFight,
        Self::JumpRopeTogether,
        Self::ComfortHug,
        Self::MusicBand,
        Self::PaperPlaneFleet,
        Self::TrainRide,
        Self::PortalDrop,
        Self::PortalLoop,
        Self::KiteFly,
        Self::BallLostCry,
        Self::ThrowFriend,
        Self::GroupAerobics,
        Self::RopeTug,
        Self::Volleyball,
        Self::Seesaw,
        Self::GroupPhoto,
        Self::BirthdayCake,
        Self::MagicShow,
        Self::HulaHoopContest,
    ];

    /// Rentang jumlah peserta ideal `(min, max)`.
    pub fn participants_range(self) -> (usize, usize) {
        match self {
            Self::PrankTickle => (2, 2),
            Self::CartoonFight => (2, 3),
            Self::FoodTugOfWar | Self::ComfortHug => (2, 4),
            Self::PlayVideoGame | Self::FishingTogether | Self::CampfireStory => (2, 5),
            Self::Seesaw => (2, 2),
            Self::PortalLoop => (2, 3),
            Self::PortalDrop | Self::ThrowFriend => (2, 4),
            Self::KiteFly | Self::BallLostCry | Self::MagicShow => (2, 5),
            Self::TrainRide | Self::Volleyball | Self::HulaHoopContest => (2, 6),
            Self::RopeTug => (4, 8),
            Self::GroupAerobics | Self::GroupPhoto | Self::BirthdayCake => (3, 8),
            Self::JumpRopeTogether | Self::TowerBounce => (3, 7),
            Self::HideAndSeek
            | Self::BubblePopParty
            | Self::TagChase
            | Self::SoccerMatch
            | Self::FootRace
            | Self::CarRace
            | Self::SnowballFight => (2, 6),
            Self::ChaseButterfly
            | Self::BallRollEdge
            | Self::GroupNapPile
            | Self::SharePicnic
            | Self::DanceParty
            | Self::CongaParade
            | Self::StarWatchTogether
            | Self::SwimmingPool
            | Self::BalloonFlight
            | Self::MusicBand
            | Self::PaperPlaneFleet => (2, 8),
        }
    }

    /// Apakah adegan ini seru jika diikuti ramai-ramai (seluruh rombongan).
    pub fn suits_all(self) -> bool {
        matches!(
            self,
            Self::ChaseButterfly
                | Self::BallRollEdge
                | Self::GroupNapPile
                | Self::SharePicnic
                | Self::DanceParty
                | Self::CongaParade
                | Self::BubblePopParty
                | Self::StarWatchTogether
                | Self::TowerBounce
                | Self::TagChase
                | Self::HideAndSeek
                | Self::SoccerMatch
                | Self::FootRace
                | Self::CarRace
                | Self::SwimmingPool
                | Self::BalloonFlight
                | Self::SnowballFight
                | Self::MusicBand
                | Self::PaperPlaneFleet
                | Self::TrainRide
                | Self::GroupAerobics
                | Self::RopeTug
                | Self::GroupPhoto
                | Self::BirthdayCake
        )
    }

    fn base_duration(self, r: f32) -> f32 {
        match self {
            Self::PrankTickle => 6.4 + r * 1.8,
            Self::CartoonFight => 6.8 + r * 2.0,
            Self::FoodTugOfWar => 7.2 + r * 2.2,
            Self::ComfortHug => 7.0 + r * 2.0,
            Self::BallRollEdge => 8.8 + r * 2.0,
            Self::FootRace | Self::CarRace => 7.8 + r * 2.2,
            Self::SoccerMatch | Self::SnowballFight => 8.6 + r * 2.6,
            Self::PlayVideoGame | Self::FishingTogether | Self::SwimmingPool | Self::BalloonFlight => 8.8 + r * 2.8,
            Self::GroupNapPile => 9.5 + r * 3.5,
            Self::TrainRide | Self::PortalDrop | Self::BirthdayCake | Self::MagicShow => 11.0 + r * 2.0,
            Self::PortalLoop => 12.5 + r * 2.0,
            Self::KiteFly | Self::BallLostCry | Self::ThrowFriend | Self::Volleyball | Self::GroupPhoto => 10.0 + r * 2.0,
            Self::GroupAerobics | Self::HulaHoopContest => 10.0 + r * 3.0,
            Self::RopeTug => 8.5 + r * 2.0,
            Self::Seesaw => 9.0 + r * 2.0,
            _ => 8.0 + r * 2.6,
        }
    }
}

/// Animasi masuk/keluar anggota — SELALU di atas/di balik tepi composer (tidak pernah keluar ke samping).
#[derive(Clone, Debug)]
enum Presence {
    /// Muncul mengintip naik membal dari balik tepi composer.
    EnterPeek { elapsed: f32, dur: f32 },
    /// Muncul menyembul dari dalam tanah dengan gundukan & cipratan tanah di tepi composer.
    EnterBurrow { elapsed: f32, dur: f32 },
    /// Muncul dengan efek asap *POOF!* & kilau bintang di atas composer.
    EnterPoof { elapsed: f32, dur: f32 },
    /// Aktif bebas di sepanjang tepi composer.
    Active,
    /// Pamit melambai lalu merosot turun sembunyi ke balik tepi composer.
    LeaveDip { elapsed: f32, dur: f32 },
    /// Pamit melambai lalu melompat & menyelam masuk ke dalam tanah disertai efek debu tanah.
    LeaveBurrow { elapsed: f32, dur: f32 },
}

impl Presence {
    fn is_active(&self) -> bool {
        matches!(self, Self::Active)
    }

    fn is_leaving(&self) -> bool {
        matches!(self, Self::LeaveDip { .. } | Self::LeaveBurrow { .. })
    }
}

/// Efek visual lokal pada tepi composer saat maskot muncul/menyelam ke tanah atau poof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionFxKind {
    BurrowIn,
    BurrowOut,
    PoofIn,
}

#[derive(Clone, Copy, Debug)]
pub struct TransitionFx {
    pub pos_x: f32,
    pub progress: f32,
    pub kind: TransitionFxKind,
}

#[derive(Clone, Debug)]
struct Member {
    id: u32,
    mascot: Mascot,
    is_lead: bool,
    /// Skala ukuran maskot (`1.0` normal, `0.80` untuk teman mungil / mini buddy!).
    scale: f32,
    pos_x: f32,
    facing_left: bool,
    life: MascotLife,
    presence: Presence,
    phase: f32,
    mood: MascotMood,
    mood_timer: f32,
    /// Sisa durasi reaksi langsung ketika diklik/dielus pengguna.
    pet_react: f32,
    pet_combo: u8,
    pet_combo_window: f32,
    pose: MascotPose,
}

#[derive(Clone, Debug)]
struct GroupEvent {
    kind: GroupEventKind,
    members: Vec<u32>,
    elapsed: f32,
    duration: f32,
    anchor_x: f32,
    dir_right: bool,
    seed: u32,
}

/// Snapshot satu maskot untuk digambar di canvas GPUI.
#[derive(Clone, Debug)]
pub struct RenderMember {
    pub mascot: Mascot,
    pub pos_x: f32,
    pub scale: f32,
    pub pose: MascotPose,
    pub phase: f32,
}

/// Snapshot prop dunia satu event sosial untuk digambar di sepanjang composer.
#[derive(Clone, Debug)]
pub struct EventSnapshot {
    pub kind: GroupEventKind,
    pub progress: f32,
    pub elapsed: f32,
    pub anchor_x: f32,
    pub dir_right: bool,
    pub seed: u32,
    pub diet: Diet,
    /// Posisi X setiap peserta dalam urutan peran event.
    pub member_xs: Vec<f32>,
}

/// Snapshot lengkap satu frame rombongan maskot.
#[derive(Clone, Debug)]
pub struct TroupeFrame {
    pub members: Vec<RenderMember>,
    pub events: Vec<EventSnapshot>,
    pub fx: Vec<TransitionFx>,
    pub props: Vec<TossedProp>,
    pub bubbles: Vec<ChatBubble>,
}

/// Orkestrator kehidupan 1–8 maskot di sepanjang tepi atas composer.
#[derive(Clone, Debug)]
pub struct MascotTroupe {
    members: Vec<Member>,
    events: Vec<GroupEvent>,
    props: Vec<TossedProp>,
    bubbles: Vec<ActiveBubble>,
    cursor_x: Option<f32>,
    cursor_ttl: f32,
    bubble_timer: f32,
    signal_react_timer: f32,
    seed: u32,
    step: u32,
    next_id: u32,
    pop_timer: f32,
    event_timer: f32,
    last_primary: Option<Mascot>,
    last_generation: u64,
}

impl MascotTroupe {
    pub fn new(seed: u32) -> Self {
        Self {
            members: Vec::new(),
            events: Vec::new(),
            props: Vec::new(),
            bubbles: Vec::new(),
            cursor_x: None,
            cursor_ttl: 0.,
            bubble_timer: 3.5,
            signal_react_timer: 0.,
            seed,
            step: 0,
            next_id: 1,
            pop_timer: 10.0,
            event_timer: 3.0,
            last_primary: None,
            last_generation: 0,
        }
    }

    fn next_rand(&mut self, salt: u32) -> f32 {
        self.step = self.step.wrapping_add(1);
        rnd(self.seed.wrapping_add(self.step.wrapping_mul(197)), salt)
    }

    /// Jumlah maskot saat ini (termasuk yang sedang masuk/keluar).
    pub fn len(&self) -> usize {
        self.members.len()
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// Daftar jenis event sosial yang sedang aktif saat ini.
    pub fn active_event_kinds(&self) -> Vec<GroupEventKind> {
        self.events.iter().map(|e| e.kind).collect()
    }

    /// Posisi X setiap maskot aktif saat ini.
    pub fn member_positions(&self) -> Vec<f32> {
        self.members.iter().map(|m| m.pos_x).collect()
    }

    /// Pilih teman baru yang berbeda dari semua maskot yang sedang hadir — ~58% selaras ekosistem latar!
    fn pick_friend(&mut self, scene: Option<Scene>) -> Mascot {
        let taken: Vec<Mascot> = self.members.iter().map(|m| m.mascot).collect();
        let biome = SceneBiome::of(scene);
        let themed: Vec<Mascot> = biome
            .themed_friends()
            .iter()
            .copied()
            .filter(|m| !taken.contains(m))
            .collect();
        if !themed.is_empty() && self.next_rand(499) < 0.58 {
            let r = self.next_rand(503);
            return themed[((r * themed.len() as f32) as usize) % themed.len()];
        }
        let pool: Vec<Mascot> = Mascot::ALL.into_iter().filter(|m| !taken.contains(m)).collect();
        if pool.is_empty() {
            return Mascot::ALL[0];
        }
        let r = self.next_rand(509);
        pool[((r * pool.len() as f32) as usize) % pool.len()]
    }

    /// Pilih mood acak yang ekspresif dengan bias halus dari sifat maskot (`MascotTrait`) dan kondisi diam (`idle`).
    fn pick_mood(&mut self, mascot: Mascot, prev: MascotMood, sleepy_bias: bool) -> MascotMood {
        if sleepy_bias && self.next_rand(541) < 0.52 {
            return MascotMood::Sleepy;
        }
        let tr = MascotTrait::of(mascot);
        let r_trait = self.next_rand(543);
        let mut next = if r_trait < 0.34 {
            match tr {
                MascotTrait::Mischievous => if r_trait < 0.18 { MascotMood::Smug } else { MascotMood::Excited },
                MascotTrait::Chill => if r_trait < 0.18 { MascotMood::Sleepy } else { MascotMood::Love },
                MascotTrait::Brainy => if r_trait < 0.18 { MascotMood::Confused } else { MascotMood::Cheerful },
                MascotTrait::Showoff => if r_trait < 0.18 { MascotMood::Excited } else { MascotMood::Cheerful },
                MascotTrait::Playful => if r_trait < 0.18 { MascotMood::Cheerful } else { MascotMood::Excited },
            }
        } else {
            let r = self.next_rand(547);
            MascotMood::ALL[((r * MascotMood::ALL.len() as f32) as usize) % MascotMood::ALL.len()]
        };
        if next == prev {
            let idx = MascotMood::ALL.iter().position(|m| *m == next).unwrap_or(0);
            next = MascotMood::ALL[(idx + 1) % MascotMood::ALL.len()];
        }
        next
    }

    /// Pilih posisi X bebas acak di `[0.06, 0.94]` yang tidak menumpuk tepat di atas anggota lain.
    fn pick_free_x(&mut self) -> f32 {
        let mut best_x = 0.08 + self.next_rand(617) * 0.84;
        let mut best_dist = -1.0f32;
        for _ in 0..8 {
            let cand = 0.06 + self.next_rand(641) * 0.88;
            let min_d = self
                .members
                .iter()
                .map(|m| (m.pos_x - cand).abs())
                .fold(1.0f32, f32::min);
            if min_d > best_dist {
                best_dist = min_d;
                best_x = cand;
            }
            if min_d >= 0.12 {
                break;
            }
        }
        best_x.clamp(0.05, 0.95)
    }

    /// Inisialisasi ulang rombongan saat sesi baru dibuat atau suasana/maskot diganti.
    /// Langsung memunculkan jumlah acak sesuai `CrowdPreset` di posisi acak bebas DI ATAS composer.
    pub fn reset_for_mood(&mut self, primary: Mascot, seed: u32, scene: Option<Scene>, crowd: CrowdPreset) {
        self.seed = seed;
        self.step = 0;
        self.members.clear();
        self.events.clear();
        self.props.clear();
        self.bubbles.clear();
        self.last_primary = Some(primary);

        let (lo, hi) = crowd.bounds();
        let r_cnt = self.next_rand(313);
        let raw_init = match crowd {
            CrowdPreset::Solo => 1,
            CrowdPreset::Calm => if r_cnt < 0.35 { 1 } else if r_cnt < 0.72 { 2 } else { 3 },
            CrowdPreset::Party => 5 + ((r_cnt * 3.0) as usize).min(2),
            CrowdPreset::Lively => {
                if r_cnt < 0.16 {
                    1
                } else if r_cnt < 0.42 {
                    2
                } else if r_cnt < 0.68 {
                    3
                } else if r_cnt < 0.88 {
                    4
                } else {
                    5
                }
            }
        };
        let initial_count = raw_init.clamp(lo, hi);

        let lead_x = 0.10 + self.next_rand(359) * 0.80;
        self.spawn_member(primary, true, lead_x, Presence::Active);

        for i in 1..initial_count {
            let friend = self.pick_friend(scene);
            let fx = self.pick_free_x();
            let r_ent = self.next_rand(389 + i as u32 * 17);
            let presence = if i >= 2 && r_ent < 0.25 {
                Presence::EnterPeek { elapsed: -(i as f32 * 0.30), dur: 0.95 }
            } else if i >= 2 && r_ent < 0.48 {
                Presence::EnterBurrow { elapsed: -(i as f32 * 0.30), dur: 1.10 }
            } else {
                Presence::Active
            };
            self.spawn_member(friend, false, fx, presence);
        }

        self.pop_timer = 7.5 + self.next_rand(419) * 9.5;
        self.event_timer = if initial_count >= 2 { 1.6 + self.next_rand(443) * 2.2 } else { 4.8 };
    }

    fn spawn_member(&mut self, mascot: Mascot, is_lead: bool, target_x: f32, presence: Presence) {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let m_seed = self.seed.wrapping_add(id.wrapping_mul(7919));
        let x = target_x.clamp(0.05, 0.95);
        let facing_left = x > 0.5;
        let mut life = MascotLife::new_at(m_seed, x);
        life.sync_pos(x, facing_left);
        let phase = rnd(m_seed, 173) * 5.0;
        let mood = self.pick_mood(mascot, MascotMood::Neutral, false);
        let mood_timer = 5.5 + self.next_rand(563) * 7.5;
        // ~28% teman baru adalah "mini buddy" mungil (skala 0.80) seperti adik kecil imut!
        let scale = if is_lead {
            1.0
        } else if self.next_rand(593) < 0.28 {
            0.80
        } else {
            1.0
        };
        self.members.push(Member {
            id,
            mascot,
            is_lead,
            scale,
            pos_x: x,
            facing_left,
            life,
            presence,
            phase,
            mood,
            mood_timer,
            pet_react: 0.,
            pet_combo: 0,
            pet_combo_window: 0.,
            pose: MascotPose::idle(),
        });
    }

    fn is_in_event(&self, member_id: u32) -> bool {
        self.events.iter().any(|e| e.members.contains(&member_id))
    }

    fn push_bubble(&mut self, member_id: u32, icon: BubbleIcon, dur: f32) {
        self.bubbles.retain(|b| b.member_id != member_id);
        if self.bubbles.len() >= 4 {
            self.bubbles.remove(0);
        }
        self.bubbles.push(ActiveBubble { member_id, icon, elapsed: 0., dur: dur.max(1.0) });
    }

    /// Catat posisi kursor saat mendekati pita maskot di atas composer.
    pub fn on_hover(&mut self, x_norm: f32) {
        self.cursor_x = Some(x_norm.clamp(0.02, 0.98));
        self.cursor_ttl = 1.6;
    }

    /// Lempar camilan atau bola mainan ke posisi `x_norm` di tepi atas composer!
    pub fn toss_prop_at(&mut self, x_norm: f32, kind: Option<TossedPropKind>) -> TossedPropKind {
        let chosen = kind.unwrap_or_else(|| {
            if self.next_rand(1301) < 0.55 { TossedPropKind::Snack } else { TossedPropKind::Ball }
        });
        let x = x_norm.clamp(0.07, 0.93);
        let vx = (self.next_rand(1319) - 0.5) * 0.14;
        if self.props.len() >= 3 {
            self.props.remove(0);
        }
        self.props.push(TossedProp {
            pos_x: x,
            y_above: 0.95,
            vx,
            vy: 0.25,
            kind: chosen,
            ttl: 7.5,
            spin: 0.,
        });
        chosen
    }

    /// Tangani klik kiri/kanan pada pita maskot di atas composer:
    /// - Klik kanan: selalu lempar camilan/bola di titik klik.
    /// - Klik kiri mengenai maskot: elus/loncat senang (hati!), klik 2× bisa panggil teman, klik 3× bikin kaget/pusing!
    /// - Klik kiri di ruang kosong: lempar camilan/bola agar maskot terdekat berlari rebutan!
    pub fn on_click(&mut self, x_norm: f32, right_click: bool, scene: Option<Scene>, crowd: CrowdPreset) -> ClickResult {
        let x = x_norm.clamp(0.04, 0.96);
        if right_click {
            return ClickResult::Tossed(self.toss_prop_at(x, None));
        }
        // Cari maskot aktif terdekat dari titik klik
        let hit = self
            .members
            .iter()
            .enumerate()
            .filter(|(_, m)| m.presence.is_active())
            .min_by(|(_, a), (_, b)| (a.pos_x - x).abs().total_cmp(&(b.pos_x - x).abs()))
            .filter(|(_, m)| (m.pos_x - x).abs() < 0.072)
            .map(|(idx, _)| idx);

        if let Some(idx) = hit {
            let (mid, mascot) = (self.members[idx].id, self.members[idx].mascot);
            let m = &mut self.members[idx];
            if m.pet_combo_window > 0. {
                m.pet_combo = m.pet_combo.saturating_add(1);
            } else {
                m.pet_combo = 1;
            }
            m.pet_combo_window = 1.65;
            m.pet_react = 1.35;
            let combo = m.pet_combo;
            if combo >= 3 {
                m.mood = MascotMood::Dizzy;
                m.mood_timer = 4.5;
                self.push_bubble(mid, BubbleIcon::Exclaim, 1.8);
            } else if combo == 2 {
                m.mood = MascotMood::Excited;
                m.mood_timer = 5.0;
                self.push_bubble(mid, BubbleIcon::Star, 1.8);
                let (_, hi) = crowd.bounds();
                if self.members.len() < hi {
                    if let Some(f) = self.invite_friend_near(scene, (x + 0.12).clamp(0.08, 0.92), hi) {
                        return ClickResult::InvitedFriend(f);
                    }
                }
            } else {
                m.mood = MascotMood::Love;
                m.mood_timer = 5.0;
                self.push_bubble(mid, BubbleIcon::Heart, 1.9);
            }
            return ClickResult::Petted(mascot);
        }

        ClickResult::Tossed(self.toss_prop_at(x, None))
    }

    /// Panggil 1 teman baru segera (dari Command Palette atau klik ganda).
    pub fn invite_now(&mut self, scene: Option<Scene>, crowd: CrowdPreset) -> Option<Mascot> {
        let (_, hi) = crowd.bounds();
        let cap = hi.max(MIN_MASCOTS);
        let x = self.pick_free_x();
        self.invite_friend_near(scene, x, cap)
    }

    /// Mulai acara sosial bareng sekarang (dari Command Palette). Jika baru 1 maskot, otomatis panggil teman dulu!
    pub fn start_party_now(&mut self, scene: Option<Scene>, crowd: CrowdPreset) -> bool {
        let (_, hi) = crowd.bounds();
        if hi < 2 {
            return false;
        }
        // Bila kurang dari 2 maskot aktif, panggil teman langsung muncul aktif agar bisa langsung mulai acara!
        while self.members.iter().filter(|m| m.presence.is_active()).count() < 2 && self.members.len() < hi {
            let friend = self.pick_friend(scene);
            let fx = self.pick_free_x();
            self.spawn_member(friend, false, fx, Presence::Active);
        }
        // Akhiri event lama bila semua sibuk supaya event baru langsung meriah
        self.events.clear();
        self.event_timer = 0.;
        self.spawn_group_event(scene, true, false)
    }

    fn invite_friend_near(&mut self, scene: Option<Scene>, target_x: f32, max_cap: usize) -> Option<Mascot> {
        if self.members.len() >= max_cap.min(MAX_MASCOTS) {
            return None;
        }
        let friend = self.pick_friend(scene);
        let r_mode = self.next_rand(701);
        let presence = if r_mode < 0.44 {
            Presence::EnterBurrow { elapsed: 0., dur: 1.15 }
        } else if r_mode < 0.78 {
            Presence::EnterPeek { elapsed: 0., dur: 1.00 }
        } else {
            Presence::EnterPoof { elapsed: 0., dur: 0.95 }
        };
        self.spawn_member(friend, false, target_x, presence);
        Some(friend)
    }

    /// Tambah 1 teman baru DI ATAS / DI BALIK composer (intip naik, muncul dari tanah, atau poof — tak pernah dari luar samping).
    fn invite_friend(&mut self, scene: Option<Scene>, max_cap: usize) {
        let target_x = self.pick_free_x();
        let _ = self.invite_friend_near(scene, target_x, max_cap);
    }

    /// Minta 1 teman non-lead untuk pamit melambai lalu turun ke balik composer atau menyelam masuk ke dalam tanah.
    fn dismiss_friend(&mut self, min_cap: usize, allow_in_event: bool) {
        let non_leaving = self.members.iter().filter(|m| !m.presence.is_leaving()).count();
        if non_leaving <= min_cap.max(MIN_MASCOTS) {
            return;
        }
        let candidates: Vec<usize> = self
            .members
            .iter()
            .enumerate()
            .filter(|(_, m)| !m.is_lead && m.presence.is_active() && (allow_in_event || !self.is_in_event(m.id)))
            .map(|(idx, _)| idx)
            .collect();
        if candidates.is_empty() {
            return;
        }
        let r = self.next_rand(751);
        let idx = candidates[((r * candidates.len() as f32) as usize) % candidates.len()];
        let mid = self.members[idx].id;
        for ev in &mut self.events {
            ev.members.retain(|id| *id != mid);
        }
        let use_burrow = self.next_rand(769) < 0.58;
        let m = &mut self.members[idx];
        m.pos_x = m.pos_x.clamp(0.05, 0.95);
        m.presence = if use_burrow {
            Presence::LeaveBurrow { elapsed: 0., dur: 2.05 }
        } else {
            Presence::LeaveDip { elapsed: 0., dur: 2.00 }
        };
    }

    /// Atur dinamika bertambah/berkurangnya jumlah maskot sesuai `CrowdPreset` secara bertahap dan alami.
    fn step_population(&mut self, dt: f32, scene: Option<Scene>, crowd: CrowdPreset) {
        let (min_cap, max_cap) = crowd.bounds();
        let non_leaving = self.members.iter().filter(|m| !m.presence.is_leaving()).count();

        // Penyesuaian cepat ketika pengguna mengganti preset keramaian (mis. pindah ke Solo atau Party)
        if non_leaving > max_cap {
            self.dismiss_friend(min_cap, true);
            return;
        }
        if non_leaving < min_cap && self.members.len() < max_cap {
            self.invite_friend(scene, max_cap);
            return;
        }

        self.pop_timer -= dt;
        if self.pop_timer > 0. {
            return;
        }
        let r_next = self.next_rand(811);
        self.pop_timer = 10.5 + r_next * 13.5;

        if min_cap == max_cap {
            return;
        }
        let r = self.next_rand(827);
        if non_leaving <= min_cap {
            if r < 0.84 {
                self.invite_friend(scene, max_cap);
            }
        } else if non_leaving >= max_cap {
            if r < 0.72 {
                self.dismiss_friend(min_cap, false);
            }
        } else {
            let grow_chance = if non_leaving <= 3 { 0.65 } else if non_leaving <= 5 { 0.50 } else { 0.35 };
            if r < grow_chance {
                self.invite_friend(scene, max_cap);
                if non_leaving + 1 < max_cap && non_leaving <= 5 && self.next_rand(853) < 0.28 {
                    self.invite_friend(scene, max_cap);
                }
            } else if r < grow_chance + 0.36 {
                self.dismiss_friend(min_cap, false);
            }
        }
    }

    /// Bentuk event sosial baru dengan bobot Scene-Aware + Trait + kondisi diam (`sleepy_bias`).
    fn spawn_group_event(&mut self, scene: Option<Scene>, force_all: bool, sleepy_bias: bool) -> bool {
        let free_ids: Vec<u32> = self
            .members
            .iter()
            .filter(|m| m.presence.is_active() && !self.is_in_event(m.id))
            .map(|m| m.id)
            .collect();
        if free_ids.len() < 2 || self.events.len() >= 3 {
            return false;
        }

        let r_mode = self.next_rand(941);
        if !force_all && r_mode < 0.16 {
            return false;
        }

        let total_active = self.members.iter().filter(|m| m.presence.is_active()).count();
        let want_all = force_all || (free_ids.len() == total_active && total_active >= 2 && r_mode >= 0.66);
        let biome = SceneBiome::of(scene);

        // Hitung daftar kandidat berbobot (SceneBiome 3×, Trait peserta 2×, Sleepy idle 4× untuk tidur bareng!)
        let free_traits: Vec<MascotTrait> = free_ids
            .iter()
            .filter_map(|id| self.members.iter().find(|m| m.id == *id).map(|m| MascotTrait::of(m.mascot)))
            .collect();
        let mut weighted: Vec<(GroupEventKind, u32)> = Vec::new();
        let mut total_w = 0u32;
        for k in GroupEventKind::ALL {
            let (lo, _) = k.participants_range();
            if lo > free_ids.len() || (want_all && !k.suits_all()) || self.events.iter().any(|e| e.kind == k) {
                continue;
            }
            let mut w = 2u32;
            if biome.favors_event(k) {
                w += 4;
            }
            if free_traits.iter().any(|tr| tr.prefers_event(k)) {
                w += 2;
            }
            if sleepy_bias && matches!(k, GroupEventKind::GroupNapPile | GroupEventKind::StarWatchTogether | GroupEventKind::CampfireStory) {
                w += 6;
            }
            total_w += w;
            weighted.push((k, w));
        }
        if weighted.is_empty() || total_w == 0 {
            return false;
        }
        let mut pick = ((self.next_rand(971) * total_w as f32) as u32).min(total_w - 1);
        let mut kind = weighted[0].0;
        for (k, w) in weighted {
            if pick < w {
                kind = k;
                break;
            }
            pick -= w;
        }

        let (lo, hi) = kind.participants_range();
        let max_take = hi.min(free_ids.len());
        let count = if want_all {
            max_take
        } else if lo == max_take {
            lo
        } else {
            let cap = max_take.min(4).max(lo);
            lo + ((self.next_rand(997) * (cap - lo + 1) as f32) as usize).min(cap - lo)
        };

        let mut shuffled = free_ids;
        for i in (1..shuffled.len()).rev() {
            let j = ((self.next_rand(1013 + i as u32) * (i + 1) as f32) as usize) % (i + 1);
            shuffled.swap(i, j);
        }
        let chosen: Vec<u32> = shuffled.into_iter().take(count).collect();

        let avg_x = chosen
            .iter()
            .filter_map(|id| self.members.iter().find(|m| m.id == *id).map(|m| m.pos_x))
            .sum::<f32>()
            / chosen.len().max(1) as f32;
        let rand_x = 0.16 + self.next_rand(1039) * 0.68;
        let anchor_x = (avg_x * 0.45 + rand_x * 0.55).clamp(0.16, 0.84);
        let dir_right = self.next_rand(1063) < 0.5;
        let duration = kind.base_duration(self.next_rand(1087));
        let ev_seed = self.seed.wrapping_add(self.step.wrapping_mul(2693));

        // Munculkan balon obrolan kartun mini di salah satu peserta saat acara dimulai!
        if let Some(&first_id) = chosen.first() {
            let icon = match kind {
                GroupEventKind::SharePicnic | GroupEventKind::FoodTugOfWar => BubbleIcon::Snack,
                GroupEventKind::DanceParty | GroupEventKind::MusicBand => BubbleIcon::Music,
                GroupEventKind::CartoonFight | GroupEventKind::PrankTickle => BubbleIcon::Bolt,
                GroupEventKind::SoccerMatch | GroupEventKind::BallRollEdge => BubbleIcon::Ball,
                GroupEventKind::GroupNapPile => BubbleIcon::Sleep,
                GroupEventKind::ComfortHug => BubbleIcon::Heart,
                GroupEventKind::HideAndSeek | GroupEventKind::MagicShow => BubbleIcon::Question,
                GroupEventKind::BirthdayCake => BubbleIcon::Heart,
                GroupEventKind::GroupAerobics | GroupEventKind::HulaHoopContest => BubbleIcon::Music,
                GroupEventKind::Volleyball | GroupEventKind::BallLostCry => BubbleIcon::Ball,
                GroupEventKind::PortalDrop | GroupEventKind::PortalLoop | GroupEventKind::ThrowFriend => BubbleIcon::Exclaim,
                GroupEventKind::RopeTug => BubbleIcon::Bolt,
                _ => BubbleIcon::Star,
            };
            self.push_bubble(first_id, icon, 2.3);
        }

        self.events.push(GroupEvent {
            kind,
            members: chosen,
            elapsed: 0.,
            duration,
            anchor_x,
            dir_right,
            seed: ev_seed,
        });
        true
    }

    fn step_event_spawner(&mut self, dt: f32, scene: Option<Scene>, sleepy_bias: bool) {
        self.event_timer -= dt;
        if self.event_timer > 0. {
            return;
        }
        self.event_timer = 3.4 + self.next_rand(907) * 4.2;
        let _ = self.spawn_group_event(scene, false, sleepy_bias);
    }

    /// Majukan seluruh simulasi rombongan sebesar `dt` detik dan kembalikan snapshot frame siap gambar.
    pub fn advance(
        &mut self,
        dt: f32,
        primary: Mascot,
        generation: u64,
        scene: Option<Scene>,
        crowd: CrowdPreset,
        signal: ChatSignal,
        animate: bool,
    ) -> TroupeFrame {
        if self.members.is_empty() || self.last_generation != generation {
            self.last_generation = generation;
            let new_seed = self.seed.wrapping_add((generation as u32).wrapping_mul(0x9E37_79B9)).wrapping_add(13);
            self.reset_for_mood(primary, new_seed, scene, crowd);
        } else if self.last_primary != Some(primary) {
            self.last_primary = Some(primary);
            if let Some(lead) = self.members.iter_mut().find(|m| m.is_lead) {
                lead.mascot = primary;
            }
            for idx in 0..self.members.len() {
                if !self.members[idx].is_lead && self.members[idx].mascot == primary {
                    let replacement = self.pick_friend(scene);
                    self.members[idx].mascot = replacement;
                }
            }
        }

        let dt = if animate { dt.clamp(0., 0.25) } else { 0. };
        let mut fx_list = Vec::new();
        let sleepy_bias = signal.idle_secs > 150.0 && !signal.busy && !signal.typing;

        if animate {
            if self.cursor_ttl > 0. {
                self.cursor_ttl = (self.cursor_ttl - dt).max(0.);
                if self.cursor_ttl <= 0. {
                    self.cursor_x = None;
                }
            }
            self.step_population(dt, scene, crowd);
            self.step_event_spawner(dt, scene, sleepy_bias);

            // 1) Update fase masuk/keluar anggota (seluruhnya DI ATAS / DI BALIK composer, pos_x selalu 0.04..=0.96!)
            let mut finished_leaving = Vec::new();
            for m in &mut self.members {
                m.pos_x = m.pos_x.clamp(0.04, 0.96);
                match &mut m.presence {
                    Presence::EnterPeek { elapsed, dur } => {
                        *elapsed += dt;
                        let p = (*elapsed / (*dur).max(0.1)).clamp(0., 1.);
                        if *elapsed < 0. {
                            m.pose = MascotPose { dy: 1.05, ..MascotPose::idle() };
                        } else {
                            let inv = 1.0 - p;
                            let bounce = (p * std::f32::consts::PI * 2.2).sin() * 0.08 * inv;
                            let dy = inv * inv * 0.95 - bounce;
                            m.pose = MascotPose {
                                activity: if p > 0.60 { MascotActivity::WaveHello } else { MascotActivity::Idle },
                                progress: p,
                                act_secs: *elapsed,
                                flip_x: m.facing_left,
                                dy,
                                sx: 1.0 + 0.08 * inv,
                                sy: 1.0 - 0.06 * inv,
                                tilt: (p * 10.0).sin() * 0.05 * inv,
                                eye_mode: if p > 0.40 { EyeMode::Happy } else { EyeMode::Normal },
                                munch: 0.,
                                mood: MascotMood::Cheerful,
                            };
                            if p >= 1.0 {
                                m.presence = Presence::Active;
                                m.life.sync_pos(m.pos_x, m.facing_left);
                            }
                        }
                    }
                    Presence::EnterBurrow { elapsed, dur } => {
                        *elapsed += dt;
                        let p = (*elapsed / (*dur).max(0.1)).clamp(0., 1.);
                        if *elapsed < 0. {
                            m.pose = MascotPose { dy: 1.08, ..MascotPose::idle() };
                        } else {
                            fx_list.push(TransitionFx { pos_x: m.pos_x, progress: p, kind: TransitionFxKind::BurrowIn });
                            // 0..0.30: gundukan tanah bergetar; 0.30..1.0: menyembul loncat naik dari dalam tanah!
                            let dy = if p < 0.25 {
                                1.02
                            } else {
                                let ep = ((p - 0.25) / 0.75).clamp(0., 1.);
                                let pop = (ep * std::f32::consts::PI).sin() * 0.14;
                                (1.0 - ep).powf(2.0) * 0.98 - pop
                            };
                            let shake = if p < 0.35 { (p * 36.0).sin() * 0.08 } else { (p * 12.0).sin() * 0.04 * (1.0 - p) };
                            m.pose = MascotPose {
                                activity: if p > 0.72 { MascotActivity::WaveHello } else { MascotActivity::Idle },
                                progress: p,
                                act_secs: *elapsed,
                                flip_x: m.facing_left,
                                dy,
                                sx: if p < 0.5 { 0.88 } else { 1.0 + 0.08 * (1.0 - p) },
                                sy: if p < 0.5 { 1.12 } else { 1.0 - 0.04 * (1.0 - p) },
                                tilt: shake,
                                eye_mode: if p > 0.45 { EyeMode::Sparkle } else { EyeMode::Happy },
                                munch: 0.,
                                mood: MascotMood::Excited,
                            };
                            if p >= 1.0 {
                                m.presence = Presence::Active;
                                m.life.sync_pos(m.pos_x, m.facing_left);
                            }
                        }
                    }
                    Presence::EnterPoof { elapsed, dur } => {
                        *elapsed += dt;
                        let p = (*elapsed / (*dur).max(0.1)).clamp(0., 1.);
                        fx_list.push(TransitionFx { pos_x: m.pos_x, progress: p, kind: TransitionFxKind::PoofIn });
                        let inv = 1.0 - p;
                        let scale = (0.35 + 0.65 * p + (p * std::f32::consts::PI).sin() * 0.14).clamp(0.35, 1.14);
                        m.pose = MascotPose {
                            activity: if p > 0.65 { MascotActivity::WaveHello } else { MascotActivity::Idle },
                            progress: p,
                            act_secs: *elapsed,
                            flip_x: m.facing_left,
                            dy: inv * inv * 0.55 - (p * std::f32::consts::PI).sin() * 0.10,
                            sx: scale,
                            sy: scale,
                            tilt: (p * 11.0).sin() * 0.07 * inv,
                            eye_mode: EyeMode::Sparkle,
                            munch: 0.,
                            mood: MascotMood::Cheerful,
                        };
                        if p >= 1.0 {
                            m.presence = Presence::Active;
                            m.life.sync_pos(m.pos_x, m.facing_left);
                        }
                    }
                    Presence::LeaveDip { elapsed, dur } => {
                        *elapsed += dt;
                        let t = *elapsed;
                        if t < 0.95 {
                            m.pose = MascotPose {
                                activity: MascotActivity::WaveHello,
                                progress: (t / 0.95).clamp(0., 1.),
                                act_secs: t,
                                flip_x: m.facing_left,
                                dy: -0.04 * (t * 8.5).sin().abs(),
                                sx: 1.0,
                                sy: 1.0,
                                tilt: (t * 8.5).sin() * 0.09,
                                eye_mode: EyeMode::Happy,
                                munch: 0.,
                                mood: MascotMood::Cheerful,
                            };
                        } else {
                            let p = ((t - 0.95) / (*dur - 0.95).max(0.2)).clamp(0., 1.);
                            m.pose = MascotPose {
                                activity: MascotActivity::Idle,
                                progress: p,
                                act_secs: t,
                                flip_x: m.facing_left,
                                dy: p * p * 1.02,
                                sx: 1.0 - 0.05 * p,
                                sy: 1.0 + 0.05 * p,
                                tilt: 0.,
                                eye_mode: EyeMode::Happy,
                                munch: 0.,
                                mood: MascotMood::Neutral,
                            };
                            if p >= 1.0 {
                                finished_leaving.push(m.id);
                            }
                        }
                    }
                    Presence::LeaveBurrow { elapsed, dur } => {
                        *elapsed += dt;
                        let t = *elapsed;
                        if t < 0.85 {
                            m.pose = MascotPose {
                                activity: MascotActivity::WaveHello,
                                progress: (t / 0.85).clamp(0., 1.),
                                act_secs: t,
                                flip_x: m.facing_left,
                                dy: -0.04 * (t * 9.0).sin().abs(),
                                sx: 1.0,
                                sy: 1.0,
                                tilt: (t * 9.0).sin() * 0.09,
                                eye_mode: EyeMode::Happy,
                                munch: 0.,
                                mood: MascotMood::Cheerful,
                            };
                        } else {
                            let p = ((t - 0.85) / (*dur - 0.85).max(0.2)).clamp(0., 1.);
                            fx_list.push(TransitionFx { pos_x: m.pos_x, progress: p, kind: TransitionFxKind::BurrowOut });
                            // Lompat kecil lalu menukik menyelam masuk ke dalam tanah!
                            let dy = if p < 0.28 {
                                -(p / 0.28 * std::f32::consts::PI).sin() * 0.16
                            } else {
                                let dp = ((p - 0.28) / 0.72).clamp(0., 1.);
                                dp * dp * 1.04
                            };
                            m.pose = MascotPose {
                                activity: MascotActivity::Idle,
                                progress: p,
                                act_secs: t,
                                flip_x: m.facing_left,
                                dy,
                                sx: if p > 0.28 { 0.84 } else { 1.0 },
                                sy: if p > 0.28 { 1.14 } else { 1.0 },
                                tilt: (p * 18.0).sin() * 0.08 * (1.0 - p),
                                eye_mode: if p > 0.28 { EyeMode::Happy } else { EyeMode::Surprised },
                                munch: 0.,
                                mood: MascotMood::Neutral,
                            };
                            if p >= 1.0 {
                                finished_leaving.push(m.id);
                            }
                        }
                    }
                    Presence::Active => {}
                }
            }
            if !finished_leaving.is_empty() {
                self.members.retain(|m| !finished_leaving.contains(&m.id));
                for ev in &mut self.events {
                    ev.members.retain(|id| !finished_leaving.contains(id));
                }
            }

            // 2) Update event sosial aktif
            let mut finished_events = Vec::new();
            for (ei, ev) in self.events.iter_mut().enumerate() {
                ev.elapsed += dt;
                if ev.elapsed >= ev.duration || ev.members.len() < 2 {
                    finished_events.push(ei);
                }
            }
            for &ei in finished_events.iter().rev() {
                let ev = self.events.remove(ei);
                for mid in ev.members {
                    if let Some(m) = self.members.iter_mut().find(|m| m.id == mid) {
                        m.pos_x = m.pos_x.clamp(0.04, 0.96);
                        m.life.sync_pos(m.pos_x, m.facing_left);
                        m.life.finish_now();
                    }
                }
            }

            let in_event_ids: Vec<u32> = self.events.iter().flat_map(|e| e.members.iter().copied()).collect();

            // 3) Majukan anggota solo + evolusi mood dinamis + reaksi terhadap sinyal Chat/AI!
            self.signal_react_timer = (self.signal_react_timer - dt).max(0.);
            let should_nudge_signal = self.signal_react_timer <= 0.;
            if should_nudge_signal {
                self.signal_react_timer = 3.2;
            }
            for idx in 0..self.members.len() {
                if self.members[idx].pet_combo_window > 0. {
                    self.members[idx].pet_combo_window = (self.members[idx].pet_combo_window - dt).max(0.);
                }
                if self.members[idx].pet_react > 0. {
                    self.members[idx].pet_react = (self.members[idx].pet_react - dt).max(0.);
                }
                let is_solo = self.members[idx].presence.is_active() && !in_event_ids.contains(&self.members[idx].id);
                if is_solo {
                    self.members[idx].mood_timer -= dt;
                    if self.members[idx].mood_timer <= 0. {
                        let mascot_k = self.members[idx].mascot;
                        let prev = self.members[idx].mood;
                        let next = self.pick_mood(mascot_k, prev, sleepy_bias);
                        let next_t = 5.5 + self.next_rand(577) * 8.5;
                        self.members[idx].mood = next;
                        self.members[idx].mood_timer = next_t;
                    }
                    // Arahkan aktivitas solo berdasarkan sinyal AI/Chat (bekerja, mengetik, lama diam)
                    if should_nudge_signal {
                        let r_sig = self.next_rand(1409 + idx as u32);
                        let m = &mut self.members[idx];
                        if signal.busy && r_sig < 0.55 {
                            let focus_acts = [
                                MascotActivity::Read,
                                MascotActivity::UseMagnifier,
                                MascotActivity::ScienceLab,
                                MascotActivity::TypeLaptop,
                                MascotActivity::WriteNote,
                                MascotActivity::SolvePuzzle,
                                MascotActivity::Cheer,
                            ];
                            let pick = focus_acts[(idx + (r_sig * 17.0) as usize) % focus_acts.len()];
                            m.life.set_activity(pick, 4.8);
                        } else if signal.typing && idx < 2 && r_sig < 0.55 {
                            m.life.set_activity(MascotActivity::TypeLaptop, 3.2);
                        } else if sleepy_bias && r_sig < 0.45 {
                            m.life.set_activity(MascotActivity::Sleep, 7.5);
                        }
                    }

                    let m = &mut self.members[idx];
                    let (nx, mut pose) = m.life.advance(dt, m.mascot, true);
                    m.pos_x = nx.clamp(0.04, 0.96);
                    m.facing_left = m.life.facing_left();
                    let mood_t = pose.act_secs + m.phase;
                    m.mood.tint_pose(&mut pose, mood_t);
                    m.pose = pose;
                }
            }

            // Pemisahan ruang pribadi halus untuk anggota solo
            let solo_indices: Vec<usize> = self
                .members
                .iter()
                .enumerate()
                .filter(|(_, m)| m.presence.is_active() && !in_event_ids.contains(&m.id))
                .map(|(i, _)| i)
                .collect();
            for a in 0..solo_indices.len() {
                for b in (a + 1)..solo_indices.len() {
                    let ia = solo_indices[a];
                    let ib = solo_indices[b];
                    let diff = self.members[ib].pos_x - self.members[ia].pos_x;
                    let min_gap = 0.085;
                    if diff.abs() < min_gap {
                        let sign = if diff >= 0. { 1.0 } else { -1.0 };
                        let push = (min_gap - diff.abs()) * 1.4 * dt;
                        self.members[ia].life.nudge_pos(-sign * push);
                        self.members[ia].pos_x = self.members[ia].life.pos_x.clamp(0.04, 0.96);
                        self.members[ib].life.nudge_pos(sign * push);
                        self.members[ib].pos_x = self.members[ib].life.pos_x.clamp(0.04, 0.96);
                    }
                }
            }

            // 4) Koreografi setiap event sosial aktif
            let events_clone = self.events.clone();
            for ev in &events_clone {
                apply_event_choreography(ev, &mut self.members, dt);
            }

            // 5) Fisika camilan / bola yang dilempar pengguna + pengejaran oleh maskot terdekat!
            let mut consumed_props = Vec::new();
            for (pi, prop) in self.props.iter_mut().enumerate() {
                prop.ttl -= dt;
                prop.vy -= 3.2 * dt;
                prop.y_above += prop.vy * dt;
                prop.pos_x += prop.vx * dt;
                prop.spin += prop.vx * dt * 24.0;
                if prop.pos_x < 0.05 {
                    prop.pos_x = 0.05;
                    prop.vx = prop.vx.abs() * 0.72;
                } else if prop.pos_x > 0.95 {
                    prop.pos_x = 0.95;
                    prop.vx = -prop.vx.abs() * 0.72;
                }
                if prop.y_above <= 0. {
                    prop.y_above = 0.;
                    if prop.vy.abs() > 0.28 {
                        prop.vy = prop.vy.abs() * if prop.kind == TossedPropKind::Ball { 0.62 } else { 0.35 };
                    } else {
                        prop.vy = 0.;
                    }
                    prop.vx *= (1.0 - 2.2 * dt).max(0.);
                }
                if prop.ttl <= 0. {
                    consumed_props.push(pi);
                }
            }
            // Arahkan 1–3 maskot solo terdekat untuk mengejar camilan/bola yang dilempar!
            let mut eaten_bubbles: Vec<(u32, BubbleIcon)> = Vec::new();
            for (pi, prop) in self.props.iter_mut().enumerate() {
                if consumed_props.contains(&pi) {
                    continue;
                }
                let mut chasers: Vec<(usize, f32)> = self
                    .members
                    .iter()
                    .enumerate()
                    .filter(|(_, m)| m.presence.is_active() && !in_event_ids.contains(&m.id))
                    .map(|(i, m)| (i, (m.pos_x - prop.pos_x).abs()))
                    .collect();
                chasers.sort_by(|a, b| a.1.total_cmp(&b.1));
                for (mi, dist) in chasers.into_iter().take(3) {
                    let m = &mut self.members[mi];
                    let prev = m.pos_x;
                    m.pos_x = steer(m.pos_x, prop.pos_x, 0.36, dt);
                    m.life.sync_pos(m.pos_x, m.facing_left);
                    m.facing_left = prop.pos_x < prev - 0.002;
                    let stride = ((m.pose.act_secs + m.phase) * 12.0).sin().abs();
                    m.pose = mk_pose(
                        MascotActivity::Idle,
                        0.5,
                        m.pose.act_secs + dt,
                        m.facing_left,
                        -0.08 * stride,
                        1.03,
                        0.97,
                        if m.facing_left { -0.14 } else { 0.14 },
                        EyeMode::Sparkle,
                        0.,
                        MascotMood::Excited,
                    );
                    if dist < 0.042 && prop.y_above < 0.18 {
                        match prop.kind {
                            TossedPropKind::Snack => {
                                m.mood = MascotMood::Love;
                                m.mood_timer = 5.0;
                                m.pet_react = 1.1;
                                eaten_bubbles.push((m.id, BubbleIcon::Heart));
                                consumed_props.push(pi);
                                break;
                            }
                            TossedPropKind::Ball => {
                                // Tendang bola memantul seru ke arah lain di sepanjang composer!
                                let kick_dir = if m.pos_x < 0.5 { 1.0 } else { -1.0 };
                                prop.vx = kick_dir * 0.42;
                                prop.vy = 1.15;
                                prop.y_above = 0.08;
                                m.mood = MascotMood::Cheerful;
                                eaten_bubbles.push((m.id, BubbleIcon::Ball));
                                break;
                            }
                        }
                    }
                }
            }
            consumed_props.sort_unstable();
            consumed_props.dedup();
            for &pi in consumed_props.iter().rev() {
                if pi < self.props.len() {
                    self.props.remove(pi);
                }
            }
            for (mid, icon) in eaten_bubbles {
                self.push_bubble(mid, icon, 1.8);
            }

            // 6) Lapisan reaksi cepat (sinyal chat prioritas tinggi, kursor mouse, & elus/klik pengguna!)
            for (idx, m) in self.members.iter_mut().enumerate() {
                if !m.presence.is_active() {
                    continue;
                }
                let in_ev = in_event_ids.contains(&m.id);
                // a) Reaksi langsung saat diklik/dielus pengguna (prioritas tertinggi!)
                if m.pet_react > 0. {
                    let p_r = (1.0 - (m.pet_react / 1.35)).clamp(0., 1.);
                    let hop = (p_r * std::f32::consts::PI * 2.0).sin().abs();
                    let dizzy = m.pet_combo >= 3;
                    m.pose.dy = -0.18 * hop;
                    m.pose.tilt = if dizzy { (p_r * 24.0).sin() * 0.22 } else { (p_r * 12.0).sin() * 0.12 };
                    m.pose.eye_mode = if dizzy { EyeMode::Dizzy } else { EyeMode::Sparkle };
                    m.pose.mood = if dizzy { MascotMood::Dizzy } else { MascotMood::Love };
                    continue;
                }
                // b) Reaksi butuh perhatian (izin/pertanyaan/error AI) untuk lead & 1 teman bebas
                if (signal.needs_attention || signal.has_error) && (m.is_lead || (!in_ev && idx == 1)) {
                    let t_r = m.pose.act_secs + m.phase;
                    m.pose.activity = MascotActivity::WaveHello;
                    m.pose.dy = -0.09 * (t_r * 9.0).sin().abs();
                    m.pose.eye_mode = EyeMode::Surprised;
                    m.pose.mood = if signal.has_error { MascotMood::Surprised } else { MascotMood::Confused };
                    continue;
                }
                // c) Selebrasi singkat begitu AI selesai menjawab!
                if signal.celebrate_secs > 0. && !in_ev {
                    let t_r = m.pose.act_secs + m.phase;
                    m.pose.activity = MascotActivity::Cheer;
                    m.pose.dy = -0.14 * (t_r * 10.5).sin().abs();
                    m.pose.eye_mode = EyeMode::Sparkle;
                    m.pose.mood = MascotMood::Excited;
                    continue;
                }
                // d) Mengintip ke bawah saat pengguna sedang mengetik di composer
                if signal.typing && !in_ev && idx < 2 && !matches!(m.pose.eye_mode, EyeMode::Sleep) {
                    m.pose.eye_mode = EyeMode::Look(0., 1.0);
                    m.pose.tilt = if m.facing_left { -0.08 } else { 0.08 };
                }
                // e) Melirik ke arah kursor mouse saat mendekati pita maskot!
                if let Some(cx) = self.cursor_x {
                    let dist = cx - m.pos_x;
                    if dist.abs() < 0.16 && !in_ev && !matches!(m.pose.eye_mode, EyeMode::Sleep) {
                        m.facing_left = dist < 0.;
                        m.pose.flip_x = m.facing_left;
                        m.pose.eye_mode = EyeMode::Look(dist.signum() * 0.9, -0.35);
                        if dist.abs() < 0.055 {
                            m.pose.mood = MascotMood::Shy;
                            m.pose.dy -= 0.03;
                        }
                    }
                }
            }

            // 7) Balon obrolan kartun mini antar maskot yang berdekatan!
            self.bubble_timer -= dt;
            if self.bubble_timer <= 0. && self.members.len() >= 2 {
                self.bubble_timer = 4.2 + self.next_rand(1511) * 4.5;
                // Cari sepasang maskot aktif yang dekat untuk memunculkan balon obrolan imut
                let mut pair: Option<(u32, Mascot)> = None;
                for a in 0..self.members.len() {
                    for b in (a + 1)..self.members.len() {
                        if self.members[a].presence.is_active()
                            && self.members[b].presence.is_active()
                            && (self.members[a].pos_x - self.members[b].pos_x).abs() < 0.19
                        {
                            pair = Some((self.members[a].id, self.members[a].mascot));
                            break;
                        }
                    }
                    if pair.is_some() {
                        break;
                    }
                }
                if let Some((mid, mc)) = pair {
                    let icons = match MascotTrait::of(mc) {
                        MascotTrait::Mischievous => [BubbleIcon::Bolt, BubbleIcon::Snack, BubbleIcon::Exclaim],
                        MascotTrait::Chill => [BubbleIcon::Heart, BubbleIcon::Sleep, BubbleIcon::Snack],
                        MascotTrait::Brainy => [BubbleIcon::Question, BubbleIcon::Star, BubbleIcon::Music],
                        MascotTrait::Showoff => [BubbleIcon::Music, BubbleIcon::Star, BubbleIcon::Heart],
                        MascotTrait::Playful => [BubbleIcon::Ball, BubbleIcon::Star, BubbleIcon::Heart],
                    };
                    let ic = icons[((self.next_rand(1531) * icons.len() as f32) as usize) % icons.len()];
                    self.push_bubble(mid, ic, 2.4);
                }
            }
            for b in &mut self.bubbles {
                b.elapsed += dt;
            }
            self.bubbles.retain(|b| b.elapsed < b.dur);
        } else {
            for m in &mut self.members {
                m.pose = MascotPose { flip_x: m.facing_left, mood: m.mood, ..MascotPose::idle() };
            }
        }

        let render_members: Vec<RenderMember> = self
            .members
            .iter()
            .filter(|m| {
                !matches!(m.presence, Presence::EnterPeek { elapsed, .. } | Presence::EnterBurrow { elapsed, .. } if elapsed < 0.)
            })
            .map(|m| RenderMember {
                mascot: m.mascot,
                pos_x: m.pos_x.clamp(0.04, 0.96),
                scale: m.scale,
                pose: m.pose,
                phase: m.phase,
            })
            .collect();

        let event_snapshots: Vec<EventSnapshot> = self
            .events
            .iter()
            .map(|ev| {
                let member_xs: Vec<f32> = ev
                    .members
                    .iter()
                    .filter_map(|id| self.members.iter().find(|m| m.id == *id).map(|m| m.pos_x))
                    .collect();
                let diet = ev
                    .members
                    .first()
                    .and_then(|id| self.members.iter().find(|m| m.id == *id).map(|m| m.mascot.diet()))
                    .unwrap_or(Diet::Snack);
                EventSnapshot {
                    kind: ev.kind,
                    progress: (ev.elapsed / ev.duration.max(0.1)).clamp(0., 1.),
                    elapsed: ev.elapsed,
                    anchor_x: ev.anchor_x,
                    dir_right: ev.dir_right,
                    seed: ev.seed,
                    diet,
                    member_xs,
                }
            })
            .collect();

        let chat_bubbles: Vec<ChatBubble> = self
            .bubbles
            .iter()
            .filter_map(|b| {
                let m = self.members.iter().find(|m| m.id == b.member_id)?;
                let p = (b.elapsed / b.dur.max(0.1)).clamp(0., 1.);
                let fade_in = (p / 0.15).clamp(0., 1.);
                let fade_out = ((1.0 - p) / 0.22).clamp(0., 1.);
                Some(ChatBubble {
                    pos_x: m.pos_x.clamp(0.04, 0.96),
                    y_offset: m.pose.dy.min(0.) - (1.0 - m.scale) * 0.25,
                    icon: b.icon,
                    alpha: fade_in.min(fade_out),
                })
            })
            .collect();

        TroupeFrame {
            members: render_members,
            events: event_snapshots,
            fx: fx_list,
            props: self.props.clone(),
            bubbles: chat_bubbles,
        }
    }
}

fn steer(cur: f32, target: f32, speed: f32, dt: f32) -> f32 {
    let diff = target - cur;
    let max_step = speed * dt;
    let next = if diff.abs() <= max_step { target } else { cur + diff.signum() * max_step };
    next.clamp(0.04, 0.96)
}

fn butterfly_pos(t: f32, seed: u32) -> (f32, f32) {
    let ph = rnd(seed, 1103) * 6.28;
    let x = (0.5 + 0.39 * (t * 0.85 + ph).sin() + 0.08 * (t * 2.1 + ph * 1.7).cos()).clamp(0.06, 0.94);
    let y_above = 0.24 + 0.22 * (t * 1.65 + ph).sin().abs() + 0.06 * (t * 3.7).cos();
    (x, y_above)
}

fn mk_pose(
    activity: MascotActivity,
    p: f32,
    t: f32,
    flip_x: bool,
    dy: f32,
    sx: f32,
    sy: f32,
    tilt: f32,
    eye_mode: EyeMode,
    munch: f32,
    mood: MascotMood,
) -> MascotPose {
    MascotPose { activity, progress: p, act_secs: t, flip_x, dy, sx, sy, tilt, eye_mode, munch, mood }
}

/// Terapkan koreografi posisi, ekspresi mata, & mood untuk seluruh peserta dalam 1 `GroupEvent` (28 jenis).
fn apply_event_choreography(ev: &GroupEvent, members: &mut [Member], dt: f32) {
    let n = ev.members.len();
    if n < 2 {
        return;
    }
    let t = ev.elapsed;
    let p = (t / ev.duration.max(0.1)).clamp(0., 1.);

    match ev.kind {
        GroupEventKind::ChaseButterfly => {
            let (bx, by) = butterfly_pos(t, ev.seed);
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let spread = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.068;
                    let target = (bx + spread).clamp(0.04, 0.96);
                    let prev = m.pos_x;
                    m.pos_x = steer(m.pos_x, target, 0.26 + (rank % 3) as f32 * 0.035, dt);
                    m.facing_left = bx < m.pos_x - 0.01 || (m.pos_x - prev) < -0.0005;
                    let near = ((m.pos_x - bx).abs() < 0.14) && by < 0.36;
                    let run = (t * 9.5 + rank as f32 * 1.3).sin().abs();
                    let leap = if near { (t * 6.5 + rank as f32).sin().abs() * 0.19 } else { 0. };
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        -0.055 * run - leap, 1.0 - 0.06 * leap.min(0.14), 1.0 + 0.10 * leap.min(0.14),
                        if m.facing_left { -0.10 } else { 0.10 } * run,
                        if near { EyeMode::Sparkle } else { EyeMode::Look(if m.facing_left { -0.8 } else { 0.8 }, -0.9) },
                        0.,
                        if near { MascotMood::Excited } else { MascotMood::Cheerful },
                    );
                }
            }
        }
        GroupEventKind::BallRollEdge => {
            let edge_x = if ev.dir_right { 0.94 } else { 0.06 };
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    if p < 0.48 {
                        let slot = (0.20 + (rank as f32 / (n - 1).max(1) as f32) * 0.60).clamp(0.08, 0.92);
                        m.pos_x = steer(m.pos_x, slot, 0.24, dt);
                        let pass_phase = (t * 1.55) % 2.0;
                        let ball_t = if pass_phase < 1.0 { pass_phase } else { 2.0 - pass_phase };
                        let ball_x = 0.20 + ball_t * 0.60;
                        m.facing_left = ball_x < m.pos_x;
                        let near = (m.pos_x - ball_x).abs() < 0.12;
                        let kick = if near { (t * 10.0).sin().abs() * 0.14 } else { 0.03 * (t * 4.5 + rank as f32).sin().abs() };
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -kick, 1.0, 1.0 + 0.05 * kick, if near { (t * 10.0).sin() * 0.12 } else { 0. },
                            EyeMode::Happy, 0., MascotMood::Cheerful,
                        );
                    } else if p < 0.72 {
                        let offset = if ev.dir_right { -(rank as f32 * 0.062) } else { rank as f32 * 0.062 };
                        m.pos_x = steer(m.pos_x, (edge_x + offset).clamp(0.04, 0.96), 0.34, dt);
                        m.facing_left = !ev.dir_right;
                        let sprint = (t * 12.0 + rank as f32).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.07 * sprint, 1.03, 0.97, if ev.dir_right { 0.14 } else { -0.14 },
                            EyeMode::Surprised, 0., MascotMood::Surprised,
                        );
                    } else {
                        let offset = if ev.dir_right { -(rank as f32 * 0.062) } else { rank as f32 * 0.062 };
                        m.pos_x = steer(m.pos_x, (edge_x + offset).clamp(0.04, 0.96), 0.25, dt);
                        m.facing_left = !ev.dir_right;
                        let laugh_end = p > 0.89;
                        let lean = if ev.dir_right { 0.18 } else { -0.18 };
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            if laugh_end { -0.05 * (t * 10.0).sin().abs() } else { 0.03 },
                            1.0, 1.0,
                            if laugh_end { (t * 9.0).sin() * 0.08 } else { lean },
                            if laugh_end { EyeMode::Happy } else { EyeMode::Sad },
                            0.,
                            if laugh_end { MascotMood::Cheerful } else if rank == 0 { MascotMood::Sad } else { MascotMood::Confused },
                        );
                    }
                }
            }
        }
        GroupEventKind::FoodTugOfWar => {
            let tug_osc = (t * 5.2).sin() * 0.025;
            let resolved = p >= 0.76;
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let left_side = rank % 2 == 0;
                    let tier = (rank / 2) as f32;
                    let dist = if resolved { 0.095 + tier * 0.065 } else { 0.062 + tier * 0.058 };
                    let target = (ev.anchor_x + if left_side { -dist } else { dist } + if resolved { 0. } else { tug_osc }).clamp(0.04, 0.96);
                    m.pos_x = steer(m.pos_x, target, 0.28, dt);
                    m.facing_left = !left_side;
                    if !resolved {
                        let strain = (t * 14.0 + rank as f32).sin();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.02 * strain.abs(), 1.07, 0.93,
                            if left_side { -0.17 } else { 0.17 } + strain * 0.03,
                            EyeMode::Fierce, 0.,
                            if p > 0.45 { MascotMood::Furious } else { MascotMood::Angry },
                        );
                    } else {
                        let chomp = (t * 9.0 + rank as f32).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.04 * chomp, 1.0 + 0.04 * chomp, 1.0 - 0.04 * chomp,
                            (t * 4.0 + rank as f32).sin() * 0.05,
                            EyeMode::Happy, chomp, MascotMood::Love,
                        );
                    }
                }
            }
        }
        GroupEventKind::CartoonFight => {
            let dizzy_phase = p >= 0.68 && p < 0.82;
            let makeup = p >= 0.82;
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let left_side = rank % 2 == 0;
                    let gap = if dizzy_phase || makeup { 0.09 } else { 0.036 + 0.024 * (t * 11.0 + rank as f32).sin().abs() };
                    let extra = (rank / 2) as f32 * 0.05;
                    let target = (ev.anchor_x + if left_side { -(gap + extra) } else { gap + extra }).clamp(0.05, 0.95);
                    m.pos_x = steer(m.pos_x, target, 0.34, dt);
                    m.facing_left = !left_side;
                    if !dizzy_phase && !makeup {
                        let rumble = (t * 17.0 + rank as f32 * 2.1).sin();
                        let hop = (t * 11.5 + rank as f32 * 1.4).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.095 * hop, 1.0 + 0.07 * rumble, 1.0 - 0.07 * rumble, rumble * 0.19,
                            EyeMode::Fierce, 0.,
                            if rank % 2 == 0 { MascotMood::Furious } else { MascotMood::Angry },
                        );
                    } else if dizzy_phase {
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            0.02, 1.0, 0.97, (t * 5.5 + rank as f32).sin() * 0.14,
                            EyeMode::Dizzy, 0., MascotMood::Dizzy,
                        );
                    } else {
                        let sway = (t * 4.5 + rank as f32).sin();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.025 * sway.abs(), 1.0, 1.0, sway * 0.07,
                            EyeMode::Happy, 0., MascotMood::Love,
                        );
                    }
                }
            }
        }
        GroupEventKind::PrankTickle => {
            let victim_x = ev.anchor_x.clamp(0.22, 0.78);
            let from_left = ev.dir_right;
            let sign = if from_left { -1.0 } else { 1.0 };
            let prankster_id = ev.members[0];
            let victim_id = ev.members[1];

            if let Some(prankster) = members.iter_mut().find(|m| m.id == prankster_id) {
                if p < 0.36 {
                    let sp = (p / 0.36).clamp(0., 1.);
                    let start = (victim_x + sign * 0.24).clamp(0.05, 0.95);
                    let end = (victim_x + sign * 0.068).clamp(0.05, 0.95);
                    prankster.pos_x = steer(prankster.pos_x, start + (end - start) * sp, 0.26, dt);
                    prankster.facing_left = !from_left;
                    prankster.pose = mk_pose(
                        MascotActivity::Idle, p, t, prankster.facing_left,
                        0.04, 1.06, 0.90, -sign * 0.12, EyeMode::Smug, 0., MascotMood::Smug,
                    );
                } else if p < 0.56 {
                    let burst = ((p - 0.36) / 0.20).clamp(0., 1.);
                    prankster.facing_left = !from_left;
                    prankster.pose = mk_pose(
                        MascotActivity::Idle, p, t, prankster.facing_left,
                        -0.14 * (burst * std::f32::consts::PI).sin(), 0.96, 1.08, -sign * 0.16,
                        EyeMode::Happy, 0., MascotMood::Excited,
                    );
                } else {
                    let flee_x = (victim_x + sign * 0.30).clamp(0.05, 0.95);
                    prankster.pos_x = steer(prankster.pos_x, flee_x, 0.26, dt);
                    prankster.facing_left = from_left;
                    let giggle = (t * 14.0).sin().abs();
                    prankster.pose = mk_pose(
                        MascotActivity::Idle, p, t, prankster.facing_left,
                        -0.075 * giggle, 1.0 + 0.05 * giggle, 1.0 - 0.04 * giggle, (t * 14.0).sin() * 0.12,
                        EyeMode::Happy, 0., MascotMood::Smug,
                    );
                }
            }
            if let Some(victim) = members.iter_mut().find(|m| m.id == victim_id) {
                if p < 0.36 {
                    victim.pos_x = steer(victim.pos_x, victim_x, 0.22, dt);
                    victim.facing_left = from_left;
                    victim.pose = mk_pose(
                        MascotActivity::Idle, p, t, victim.facing_left,
                        0.02 * (t * 2.0).sin(), 1.0, 0.98, (t * 1.4).sin() * 0.04,
                        EyeMode::Sleep, 0., MascotMood::Sleepy,
                    );
                } else if p < 0.58 {
                    let sp = ((p - 0.36) / 0.22).clamp(0., 1.);
                    let jump = (sp * std::f32::consts::PI).sin();
                    victim.facing_left = !from_left;
                    victim.pose = mk_pose(
                        MascotActivity::Idle, p, t, victim.facing_left,
                        -0.25 * jump, 0.90 + 0.10 * (1.0 - jump), 1.14 * jump + (1.0 - jump),
                        (t * 22.0).sin() * 0.09, EyeMode::Surprised, 0., MascotMood::Surprised,
                    );
                } else {
                    let chase_x = (victim_x + sign * 0.21).clamp(0.05, 0.95);
                    victim.pos_x = steer(victim.pos_x, chase_x, 0.24, dt);
                    victim.facing_left = from_left;
                    let run = (t * 11.5).sin().abs();
                    victim.pose = mk_pose(
                        MascotActivity::Idle, p, t, victim.facing_left,
                        -0.065 * run, 1.0, 1.0, sign * 0.13, EyeMode::Fierce, 0., MascotMood::Angry,
                    );
                }
            }
        }
        GroupEventKind::GroupNapPile => {
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let offset = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.064;
                    m.pos_x = steer(m.pos_x, (ev.anchor_x + offset).clamp(0.05, 0.95), 0.20, dt);
                    let lean_in = if offset < -0.01 { 0.09 } else if offset > 0.01 { -0.09 } else { 0.02 * (t * 1.3).sin() };
                    let breath = (t * 1.9 + rank as f32 * 0.7).sin();
                    m.facing_left = offset > 0.;
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        0.075 + 0.014 * breath, 1.05 + 0.03 * breath, 0.90 - 0.03 * breath, lean_in,
                        EyeMode::Sleep, 0., MascotMood::Sleepy,
                    );
                }
            }
        }
        GroupEventKind::SharePicnic => {
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let side = if rank % 2 == 0 { -1.0 } else { 1.0 };
                    let tier = (rank / 2) as f32;
                    m.pos_x = steer(m.pos_x, (ev.anchor_x + side * (0.085 + tier * 0.068)).clamp(0.05, 0.95), 0.22, dt);
                    m.facing_left = side > 0.;
                    let chew = (t * 8.2 + rank as f32 * 1.1).sin().abs();
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        -0.028 * chew, 1.0 + 0.035 * chew, 1.0 - 0.035 * chew, -side * 0.045,
                        EyeMode::Happy, chew, if rank == 0 { MascotMood::Love } else { MascotMood::Cheerful },
                    );
                }
            }
        }
        GroupEventKind::DanceParty => {
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let offset = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.095;
                    m.pos_x = steer(m.pos_x, (ev.anchor_x + offset).clamp(0.05, 0.95), 0.24, dt);
                    let beat = (t * 6.8 + rank as f32 * 0.55).sin();
                    let bounce = beat.abs();
                    m.facing_left = beat < 0.;
                    m.pose = mk_pose(
                        if rank == 0 { MascotActivity::PlayGuitar } else { MascotActivity::Idle },
                        p, t, if rank == 0 { offset > 0. } else { m.facing_left },
                        -0.095 * bounce, 1.0 + 0.06 * (1.0 - bounce), 1.0 + 0.07 * bounce, beat * 0.14,
                        EyeMode::Happy, 0., MascotMood::Excited,
                    );
                }
            }
        }
        GroupEventKind::CongaParade => {
            let start_head = if ev.dir_right { 0.12 } else { 0.88 };
            let end_head = if ev.dir_right { 0.88 } else { 0.12 };
            let head_x = start_head + (end_head - start_head) * p;
            let trail_dir = if ev.dir_right { -1.0 } else { 1.0 };
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    m.pos_x = steer(m.pos_x, (head_x + trail_dir * rank as f32 * 0.072).clamp(0.04, 0.96), 0.30, dt);
                    m.facing_left = !ev.dir_right;
                    let march = (t * 8.8 - rank as f32 * 0.65).sin();
                    let hop = march.abs();
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        -0.08 * hop, 1.0 + 0.04 * (1.0 - hop), 1.0 + 0.04 * hop, march * 0.10,
                        EyeMode::Happy, 0., MascotMood::Cheerful,
                    );
                }
            }
        }
        GroupEventKind::HideAndSeek => {
            let found = p >= 0.78;
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    if rank == 0 {
                        let scan = 0.5 + 0.28 * (t * 1.15).sin();
                        m.pos_x = steer(m.pos_x, if found { ev.anchor_x } else { scan }, 0.22, dt);
                        m.facing_left = (t * 2.2).sin() < 0.;
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            if found { -0.10 * (t * 9.0).sin().abs() } else { -0.025 * (t * 5.0).sin().abs() },
                            1.0, 1.0, (t * 2.6).sin() * 0.09,
                            if found { EyeMode::Happy } else { EyeMode::Look((t * 2.2).sin(), 0.25) },
                            0., if found { MascotMood::Excited } else { MascotMood::Confused },
                        );
                    } else {
                        let hide_x = (0.12 + ((rank as f32 * 0.31 + rnd(ev.seed, 1201)) % 0.76)).clamp(0.08, 0.92);
                        m.pos_x = steer(m.pos_x, hide_x, 0.26, dt);
                        if !found {
                            let cycle = (t * 0.75 + rank as f32 * 0.9) % 2.4;
                            let peeking = cycle < 0.75;
                            let dy = if peeking { 0.58 - (cycle / 0.75 * std::f32::consts::PI).sin() * 0.44 } else { 0.60 };
                            m.pose = mk_pose(
                                MascotActivity::Idle, p, t, m.facing_left,
                                dy, 1.0, 1.0, 0.,
                                if peeking { EyeMode::Smug } else { EyeMode::Sleep },
                                0., MascotMood::Neutral,
                            );
                        } else {
                            let hop = (t * 10.0 + rank as f32).sin().abs();
                            m.pose = mk_pose(
                                MascotActivity::Idle, p, t, m.facing_left,
                                -0.14 * hop, 1.0, 1.05, (t * 9.0 + rank as f32).sin() * 0.11,
                                EyeMode::Happy, 0., MascotMood::Cheerful,
                            );
                        }
                    }
                }
            }
        }
        GroupEventKind::BubblePopParty => {
            let blower_x = if ev.dir_right { 0.16 } else { 0.84 };
            let sign = if ev.dir_right { 1.0 } else { -1.0 };
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    if rank == 0 {
                        m.pos_x = steer(m.pos_x, blower_x, 0.24, dt);
                        m.facing_left = !ev.dir_right;
                        let puff = (t * 3.0).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.02 * puff, 1.0 + 0.05 * puff, 1.0 - 0.03 * puff, sign * 0.06,
                            EyeMode::Happy, 0., MascotMood::Cheerful,
                        );
                    } else {
                        let lane = (blower_x + sign * (0.20 + (rank as f32 * 0.14) + 0.12 * (t * 1.6 + rank as f32).sin())).clamp(0.06, 0.94);
                        let prev = m.pos_x;
                        m.pos_x = steer(m.pos_x, lane, 0.26, dt);
                        m.facing_left = (m.pos_x - prev) < -0.0005;
                        let pop_jump = (t * 5.2 + rank as f32 * 1.4).sin().max(0.).powf(2.0);
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.18 * pop_jump, 1.0 - 0.05 * pop_jump, 1.0 + 0.08 * pop_jump,
                            (t * 4.0 + rank as f32).sin() * 0.09,
                            if pop_jump > 0.45 { EyeMode::Sparkle } else { EyeMode::Happy },
                            0., MascotMood::Excited,
                        );
                    }
                }
            }
        }
        GroupEventKind::TagChase => {
            let swapped = p >= 0.5;
            let wave = (t * 1.35).sin();
            let dir = if swapped { -1.0 } else { 1.0 };
            let runner_x = (0.5 + 0.36 * wave * dir).clamp(0.06, 0.94);
            let chaser_x = (runner_x - dir * 0.12 * wave.cos().signum()).clamp(0.05, 0.95);
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let is_chaser = (rank == 0 && !swapped) || (rank == 1 && swapped);
                    let target = if is_chaser { chaser_x } else { (runner_x + (rank as f32 * 0.065) * -dir).clamp(0.05, 0.95) };
                    let prev = m.pos_x;
                    m.pos_x = steer(m.pos_x, target, 0.34, dt);
                    m.facing_left = (m.pos_x - prev) < -0.0005;
                    let stride = (t * 12.5 + rank as f32).sin().abs();
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        -0.085 * stride, 1.03, 0.97, if m.facing_left { -0.14 } else { 0.14 },
                        if is_chaser { EyeMode::Fierce } else { EyeMode::Happy },
                        0., if is_chaser { MascotMood::Angry } else { MascotMood::Excited },
                    );
                }
            }
        }
        GroupEventKind::StarWatchTogether => {
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let offset = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.075;
                    m.pos_x = steer(m.pos_x, (ev.anchor_x + offset).clamp(0.05, 0.95), 0.18, dt);
                    let star_pass = (p > 0.28 && p < 0.48) || (p > 0.66 && p < 0.86);
                    m.facing_left = !ev.dir_right;
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        if star_pass { -0.04 } else { 0.01 * (t * 2.0 + rank as f32).sin() },
                        1.0, if star_pass { 1.04 } else { 1.0 }, if ev.dir_right { -0.06 } else { 0.06 },
                        if star_pass { EyeMode::Sparkle } else { EyeMode::Look(if ev.dir_right { 0.5 } else { -0.5 }, -1.0) },
                        0., if star_pass { MascotMood::Love } else { MascotMood::Neutral },
                    );
                }
            }
        }
        GroupEventKind::TowerBounce => {
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let offset = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.088;
                    m.pos_x = steer(m.pos_x, (ev.anchor_x + offset).clamp(0.05, 0.95), 0.24, dt);
                    let wave = (t * 4.4 - rank as f32 * 0.72).sin().max(0.).powf(2.4);
                    m.facing_left = offset > 0.;
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        -0.22 * wave, 1.0 - 0.08 * wave, 1.0 + 0.12 * wave,
                        (t * 4.4 - rank as f32 * 0.72).cos() * 0.08 * wave,
                        EyeMode::Happy, 0., MascotMood::Cheerful,
                    );
                }
            }
        }
        // ==================== 14 EVENT BARU ====================
        GroupEventKind::PlayVideoGame => {
            // Main game bareng di depan TV konsol mini! Miring heboh saat mabar, akhir ada yang menang & ada yang cemberut!
            let ended = p >= 0.78;
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let side = if rank % 2 == 0 { -1.0 } else { 1.0 };
                    let tier = (rank / 2) as f32;
                    let target = (ev.anchor_x + side * (0.095 + tier * 0.072)).clamp(0.05, 0.95);
                    m.pos_x = steer(m.pos_x, target, 0.24, dt);
                    m.facing_left = side > 0.;
                    if !ended {
                        let mash = (t * 14.0 + rank as f32 * 1.7).sin();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.03 * mash.abs(), 1.02, 0.98, mash * 0.13,
                            if p > 0.5 { EyeMode::Fierce } else { EyeMode::Sparkle },
                            0., if p > 0.55 && rank % 2 == 1 { MascotMood::Furious } else { MascotMood::Excited },
                        );
                    } else if rank == 0 {
                        let hop = (t * 10.0).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.14 * hop, 1.0, 1.06, (t * 10.0).sin() * 0.10,
                            EyeMode::Happy, 0., MascotMood::Cheerful,
                        );
                    } else {
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            0.04, 1.0, 0.94, side * 0.08,
                            if rank == 1 { EyeMode::Crying } else { EyeMode::Sad },
                            0., if rank == 1 { MascotMood::Crying } else { MascotMood::Sad },
                        );
                    }
                }
            }
        }
        GroupEventKind::SoccerMatch => {
            // Pertandingan bola mini dengan 2 gawang + GOL & selebrasi di akhir!
            let goal = p >= 0.78;
            let ball_x = if goal {
                if ev.dir_right { 0.87 } else { 0.13 }
            } else {
                0.5 + 0.30 * (t * 2.1).sin()
            };
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let team_left = rank % 2 == 0;
                    let base = if team_left { 0.24 + (rank / 2) as f32 * 0.11 } else { 0.76 - (rank / 2) as f32 * 0.11 };
                    let target = if goal {
                        (base + if team_left == ev.dir_right { 0.12 } else { -0.04 }).clamp(0.08, 0.92)
                    } else {
                        (base * 0.55 + ball_x * 0.45).clamp(0.10, 0.90)
                    };
                    m.pos_x = steer(m.pos_x, target, 0.32, dt);
                    m.facing_left = ball_x < m.pos_x;
                    if goal {
                        let won = team_left == ev.dir_right;
                        let hop = (t * 11.0 + rank as f32).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            if won { -0.17 * hop } else { 0.04 },
                            1.0, if won { 1.06 } else { 0.95 },
                            if won { (t * 10.0).sin() * 0.12 } else { 0.06 },
                            if won { EyeMode::Happy } else { EyeMode::Sad },
                            0., if won { MascotMood::Excited } else { MascotMood::Sad },
                        );
                    } else {
                        let run = (t * 12.0 + rank as f32).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.075 * run, 1.03, 0.97, if m.facing_left { -0.13 } else { 0.13 },
                            EyeMode::Fierce, 0., MascotMood::Excited,
                        );
                    }
                }
            }
        }
        GroupEventKind::FootRace => {
            // Balapan lari: 0..0.18 siap jongkok, 0.18..0.82 sprint saling salip, 0.82..1.0 selebrasi finish!
            let start_x = if ev.dir_right { 0.12 } else { 0.88 };
            let finish_x = if ev.dir_right { 0.86 } else { 0.14 };
            let dir = if ev.dir_right { 1.0 } else { -1.0 };
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    m.facing_left = !ev.dir_right;
                    if p < 0.18 {
                        let target = (start_x - dir * rank as f32 * 0.042).clamp(0.05, 0.95);
                        m.pos_x = steer(m.pos_x, target, 0.30, dt);
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            0.08, 1.08, 0.86, dir * 0.18, EyeMode::Fierce, 0., MascotMood::Angry,
                        );
                    } else if p < 0.82 {
                        let rp = ((p - 0.18) / 0.64).clamp(0., 1.);
                        let boost = 0.06 * ((rp * 5.0 + rank as f32 * 1.9).sin()) + if rank == 0 { 0.05 * rp } else { -0.02 * rank as f32 * rp };
                        let x = (start_x + (finish_x - start_x) * (rp + boost).clamp(0., 1.02)).clamp(0.05, 0.95);
                        m.pos_x = steer(m.pos_x, x, 0.42, dt);
                        let sprint = (t * 15.0 + rank as f32 * 1.4).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.095 * sprint, 1.05, 0.95, dir * 0.19, EyeMode::Fierce, 0., MascotMood::Excited,
                        );
                    } else {
                        let target = (finish_x - dir * rank as f32 * 0.065).clamp(0.05, 0.95);
                        m.pos_x = steer(m.pos_x, target, 0.25, dt);
                        let won = rank == 0;
                        let hop = (t * 10.0 + rank as f32).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            if won { -0.16 * hop } else { 0.04 },
                            1.0, 1.0, if won { (t * 9.0).sin() * 0.10 } else { -dir * 0.08 },
                            if won { EyeMode::Sparkle } else { EyeMode::Dizzy },
                            0., if won { MascotMood::Cheerful } else { MascotMood::Dizzy },
                        );
                    }
                }
            }
        }
        GroupEventKind::CarRace => {
            // Balapan mobil kartun! Maskot duduk di mobil balap mini yang melaju kencang saling menyalip!
            let start_x = if ev.dir_right { 0.12 } else { 0.88 };
            let finish_x = if ev.dir_right { 0.88 } else { 0.12 };
            let dir = if ev.dir_right { 1.0 } else { -1.0 };
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    m.facing_left = !ev.dir_right;
                    let rp = (p / 0.84).clamp(0., 1.);
                    let overtake = 0.08 * (rp * 6.0 + rank as f32 * 2.1).sin() * (1.0 - rp * 0.4);
                    let lead_bias = if rank == 0 { 0.04 * rp } else { -0.045 * rank as f32 };
                    let target = (start_x + (finish_x - start_x) * (rp + overtake).clamp(0., 1.0) + dir * lead_bias).clamp(0.06, 0.94);
                    m.pos_x = steer(m.pos_x, target, 0.44, dt);
                    let rumble = (t * 22.0 + rank as f32).sin() * 0.015;
                    let finished = p >= 0.84;
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        -0.06 + rumble, 0.96, 0.96, if finished { (t * 8.0).sin() * 0.08 } else { dir * 0.10 },
                        if finished && rank == 0 { EyeMode::Sparkle } else { EyeMode::Fierce },
                        0., if finished && rank == 0 { MascotMood::Cheerful } else { MascotMood::Excited },
                    );
                }
            }
        }
        GroupEventKind::FishingTogether => {
            // Mancing bareng: 0..0.58 tenang menunggu, 0.58..0.80 pelampung tenggelam tarik sekuat tenaga, 0.80..1.0 dapat tangkapan!
            let biting = p >= 0.58 && p < 0.80;
            let caught = p >= 0.80;
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let offset = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.11;
                    m.pos_x = steer(m.pos_x, (ev.anchor_x + offset).clamp(0.08, 0.92), 0.20, dt);
                    m.facing_left = !ev.dir_right;
                    let sign = if ev.dir_right { 1.0 } else { -1.0 };
                    if biting {
                        let yank = (t * 14.0 + rank as f32).sin();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.03 * yank.abs(), 1.05, 0.95, -sign * 0.17 + yank * 0.04,
                            EyeMode::Fierce, 0., MascotMood::Furious,
                        );
                    } else if caught {
                        let hop = (t * 10.0 + rank as f32).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.13 * hop, 1.0, 1.05, (t * 8.0).sin() * 0.09,
                            EyeMode::Sparkle, 0., MascotMood::Excited,
                        );
                    } else {
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            0.02 * (t * 1.8 + rank as f32).sin(), 1.0, 1.0, sign * 0.04,
                            EyeMode::Sleepy, 0., MascotMood::Neutral,
                        );
                    }
                }
            }
        }
        GroupEventKind::SwimmingPool => {
            // Berenang santai timbul-tenggelam di kolam biru sepanjang composer!
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let lane = (ev.anchor_x + (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.105 + 0.09 * (t * 0.9 + rank as f32 * 1.4).sin()).clamp(0.08, 0.92);
                    let prev = m.pos_x;
                    m.pos_x = steer(m.pos_x, lane, 0.22, dt);
                    m.facing_left = (m.pos_x - prev) < -0.0004;
                    let bob = (t * 3.4 + rank as f32 * 1.3).sin();
                    let dive = if (t * 0.8 + rank as f32 * 1.1) % 3.2 < 0.7 { 0.24 } else { 0.06 };
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        dive + 0.05 * bob, 1.04, 0.95, bob * 0.10,
                        EyeMode::Happy, 0., MascotMood::Cheerful,
                    );
                }
            }
        }
        GroupEventKind::BalloonFlight => {
            // Terbang melayang tinggi di udara memakai balon warna-warni melintasi atas composer!
            let lift = if p < 0.20 {
                p / 0.20
            } else if p < 0.80 {
                1.0
            } else {
                (1.0 - p) / 0.20
            };
            let drift = if ev.dir_right { 1.0 } else { -1.0 };
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let base = (0.5 + drift * (-0.30 + p * 0.60) + (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.09).clamp(0.06, 0.94);
                    m.pos_x = steer(m.pos_x, base, 0.24, dt);
                    m.facing_left = !ev.dir_right;
                    let float_wave = (t * 2.5 + rank as f32 * 1.2).sin();
                    let alt = lift * (0.48 + 0.14 * (rank % 3) as f32 + 0.08 * float_wave);
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        -alt, 0.97, 1.04, float_wave * 0.10,
                        EyeMode::Sparkle, 0., if rank % 2 == 0 { MascotMood::Excited } else { MascotMood::Cheerful },
                    );
                }
            }
        }
        GroupEventKind::CampfireStory => {
            // Api unggun & cerita seru: kadang kaget pas cerita horor lalu ketawa bareng!
            let spooky = p >= 0.45 && p < 0.68;
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let side = if rank % 2 == 0 { -1.0 } else { 1.0 };
                    let tier = (rank / 2) as f32;
                    m.pos_x = steer(m.pos_x, (ev.anchor_x + side * (0.09 + tier * 0.072)).clamp(0.05, 0.95), 0.20, dt);
                    m.facing_left = side > 0.;
                    if spooky && rank != 0 {
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.05 * (t * 14.0).sin().abs(), 0.95, 1.04, (t * 20.0 + rank as f32).sin() * 0.08,
                            EyeMode::Surprised, 0., MascotMood::Surprised,
                        );
                    } else if spooky && rank == 0 {
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.04, 1.04, 0.98, -side * 0.12, EyeMode::Smug, 0., MascotMood::Smug,
                        );
                    } else {
                        let sway = (t * 3.2 + rank as f32).sin();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.02 * sway.abs(), 1.0, 1.0, sway * 0.05,
                            EyeMode::Happy, (t * 7.0).sin().abs() * 0.6, MascotMood::Cheerful,
                        );
                    }
                }
            }
        }
        GroupEventKind::SnowballFight => {
            // Perang bola salju dua kubu kiri vs kanan!
            let splat = ((t * 1.4) % 1.0) > 0.82;
            let hit_right = ((t * 1.4) as usize) % 2 == 0;
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let left_side = rank % 2 == 0;
                    let tier = (rank / 2) as f32;
                    let target = if left_side { 0.18 + tier * 0.075 } else { 0.82 - tier * 0.075 };
                    m.pos_x = steer(m.pos_x, target.clamp(0.06, 0.94), 0.24, dt);
                    m.facing_left = !left_side;
                    let got_hit = splat && (left_side != hit_right);
                    let throw_anim = (t * 6.0 + rank as f32).sin();
                    m.pose = mk_pose(
                        MascotActivity::Idle, p, t, m.facing_left,
                        if got_hit { -0.12 } else { -0.04 * throw_anim.abs() },
                        1.0, 1.0, if got_hit { if left_side { -0.18 } else { 0.18 } } else { throw_anim * 0.12 },
                        if got_hit { EyeMode::Surprised } else { EyeMode::Happy },
                        0., if got_hit { MascotMood::Angry } else { MascotMood::Excited },
                    );
                }
            }
        }
        GroupEventKind::JumpRopeTogether => {
            // 2 pemutar tali di kiri-kanan, yang lain melompat kompak di tengah!
            let turner_l = (ev.anchor_x - 0.17).clamp(0.06, 0.80);
            let turner_r = (ev.anchor_x + 0.17).clamp(0.20, 0.94);
            let rope_phase = t * 5.2;
            let jump_h = (-rope_phase.sin()).max(0.).powf(1.6);
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    if rank == 0 {
                        m.pos_x = steer(m.pos_x, turner_l, 0.24, dt);
                        m.facing_left = false;
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, false,
                            0., 1.0, 1.0, rope_phase.cos() * 0.09, EyeMode::Happy, 0., MascotMood::Cheerful,
                        );
                    } else if rank == 1 {
                        m.pos_x = steer(m.pos_x, turner_r, 0.24, dt);
                        m.facing_left = true;
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, true,
                            0., 1.0, 1.0, -rope_phase.cos() * 0.09, EyeMode::Happy, 0., MascotMood::Cheerful,
                        );
                    } else {
                        let jumpers = (n - 2).max(1) as f32;
                        let j_idx = (rank - 2) as f32;
                        let jx = turner_l + 0.07 + ((j_idx + 0.5) / jumpers) * (turner_r - turner_l - 0.14);
                        m.pos_x = steer(m.pos_x, jx.clamp(0.08, 0.92), 0.26, dt);
                        m.facing_left = j_idx as usize % 2 == 1;
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.21 * jump_h, 1.0 - 0.06 * jump_h, 1.0 + 0.10 * jump_h, 0.,
                            EyeMode::Sparkle, 0., MascotMood::Excited,
                        );
                    }
                }
            }
        }
        GroupEventKind::ComfortHug => {
            // Menghibur teman yang sedih/menangis hingga kembali ceria penuh hati!
            let cheered = p >= 0.62;
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    if rank == 0 {
                        m.pos_x = steer(m.pos_x, ev.anchor_x, 0.20, dt);
                        m.facing_left = false;
                        if !cheered {
                            m.pose = mk_pose(
                                MascotActivity::Idle, p, t, false,
                                0.05 + 0.015 * (t * 14.0).sin().abs(), 1.0, 0.93, (t * 16.0).sin() * 0.04,
                                EyeMode::Crying, 0., MascotMood::Crying,
                            );
                        } else {
                            let hop = (t * 7.5).sin().abs();
                            m.pose = mk_pose(
                                MascotActivity::Idle, p, t, false,
                                -0.08 * hop, 1.0, 1.04, (t * 5.0).sin() * 0.07,
                                EyeMode::Happy, 0., MascotMood::Love,
                            );
                        }
                    } else {
                        let side = if rank % 2 == 1 { 1.0 } else { -1.0 };
                        let gap = if p < 0.25 { 0.18 } else { 0.062 + ((rank - 1) / 2) as f32 * 0.055 };
                        m.pos_x = steer(m.pos_x, (ev.anchor_x + side * gap).clamp(0.05, 0.95), 0.24, dt);
                        m.facing_left = side > 0.;
                        let pat = (t * 5.5 + rank as f32).sin();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.025 * pat.abs(), 1.0, 1.0, -side * (0.10 + 0.04 * pat.abs()),
                            EyeMode::Happy, 0., if cheered { MascotMood::Cheerful } else { MascotMood::Love },
                        );
                    }
                }
            }
        }
        GroupEventKind::MusicBand => {
            // Konser band mini bersama: gitar, drum, headphone, dan penari ceria!
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let offset = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.095;
                    m.pos_x = steer(m.pos_x, (ev.anchor_x + offset).clamp(0.05, 0.95), 0.24, dt);
                    m.facing_left = offset > 0.;
                    let beat = (t * 7.4 + rank as f32 * 0.4).sin();
                    let act = match rank % 3 {
                        0 => MascotActivity::PlayGuitar,
                        1 => MascotActivity::PlayDrum,
                        _ => MascotActivity::ListenHeadphones,
                    };
                    m.pose = mk_pose(
                        act, p, t, m.facing_left,
                        -0.07 * beat.abs(), 1.0 + 0.04 * (1.0 - beat.abs()), 1.0 + 0.04 * beat.abs(),
                        beat * 0.11, EyeMode::Happy, 0., MascotMood::Excited,
                    );
                }
            }
        }
        GroupEventKind::PaperPlaneFleet => {
            // Armada pesawat kertas diluncurkan bersama lalu diikuti tatapan takjub!
            let launched = p >= 0.22;
            let dir = if ev.dir_right { 1.0 } else { -1.0 };
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let base = if ev.dir_right { 0.14 + rank as f32 * 0.068 } else { 0.86 - rank as f32 * 0.068 };
                    m.pos_x = steer(m.pos_x, base.clamp(0.06, 0.94), 0.24, dt);
                    m.facing_left = !ev.dir_right;
                    if !launched {
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.02, 1.0, 1.0, -dir * 0.14, EyeMode::Fierce, 0., MascotMood::Excited,
                        );
                    } else {
                        let hop = (t * 6.5 + rank as f32).sin().abs();
                        m.pose = mk_pose(
                            MascotActivity::Idle, p, t, m.facing_left,
                            -0.06 * hop, 1.0, 1.03, dir * 0.08,
                            EyeMode::Sparkle, 0., MascotMood::Cheerful,
                        );
                    }
                }
            }
        }
        _ => extra::choreograph(ev, members, dt),
    }
}

/// Geometri tepi atas composer untuk merender rombongan maskot dan prop lintas-composer.
#[derive(Clone, Copy, Debug)]
pub struct ComposerLedge {
    pub ax0: f32,
    pub ax1: f32,
    pub ay0: f32,
    pub min_x: f32,
    pub max_x: f32,
    pub mw: f32,
    pub mh: f32,
    pub peek: f32,
}

impl ComposerLedge {
    fn cx(&self, pos_x: f32) -> f32 {
        self.min_x + (self.max_x - self.min_x) * pos_x + self.mw * 0.5
    }
}

/// Gambar seluruh rombongan maskot + prop event + efek tanah/poof + camilan/bola lempar + balon obrolan!
pub fn paint_troupe(frame: &TroupeFrame, ledge: ComposerLedge, dark: bool, secs: f32, w: &mut Window) {
    // 1) Prop latar belakang event (tikar piknik, kolam renang belakang, bintang jatuh, gawang, dll.)
    for ev in &frame.events {
        paint_event_underlay(ev, ledge, dark, w);
    }

    // 2) Gambar seluruh maskot (1..=8) dengan animasi, skala (termasuk mini buddy!), ekspresi mata, & mood masing-masing
    for m in &frame.members {
        let sc = m.scale.clamp(0.75, 1.05);
        let mw = ledge.mw * sc;
        let mh = ledge.mh * sc;
        let peek = ledge.peek * sc;
        let center_x = ledge.cx(m.pos_x);
        let mb = Bounds::new(
            point(px(center_x - mw * 0.5), px(ledge.ay0 - peek)),
            size(px(mw), px(mh)),
        );
        paint_animated(m.mascot, mb, m.pose, dark, secs + m.phase, w);
    }

    // 3) Prop latar depan event (kupu-kupu, bola, mobil balap, ombak kolam depan, TV game, balon, payung, dll.)
    for ev in &frame.events {
        paint_event_overlay(ev, ledge, dark, w);
    }

    // 4) Camilan & bola mainan yang dilempar pengguna ke tepi atas composer!
    for prop in &frame.props {
        paint_tossed_prop(*prop, ledge, dark, w);
    }

    // 5) Balon obrolan kartun mini di atas kepala maskot!
    for b in &frame.bubbles {
        paint_chat_bubble(*b, ledge, dark, w);
    }

    // 6) Efek muncul/menyelam ke dalam tanah & asap poof di tepi composer!
    for fx in &frame.fx {
        paint_transition_fx(*fx, ledge, dark, w);
    }
}

fn paint_tossed_prop(prop: TossedProp, ledge: ComposerLedge, dark: bool, w: &mut Window) {
    let s = ledge.mw / 56.0;
    let cx = ledge.cx(prop.pos_x);
    let cy = ledge.ay0 - 6.0 * s - prop.y_above * 44.0 * s;
    let alpha = (prop.ttl / 0.8).clamp(0., 1.);
    match prop.kind {
        TossedPropKind::Ball => paint_toy_ball(w, cx, cy, 5.8 * s, prop.spin, alpha, dark),
        TossedPropKind::Snack => {
            // Bungkus snack keripik kecil berkilau!
            let bag = hsla(0.04, 0.88, 0.56, alpha);
            let band = hsla(0.13, 0.96, 0.65, alpha);
            w.paint_quad(fill(Bounds::new(point(px(cx - 5.5 * s), px(cy - 5.0 * s)), size(px(11.0 * s), px(10.0 * s))), bag).corner_radii(px(2.5 * s)));
            w.paint_quad(fill(Bounds::new(point(px(cx - 5.5 * s), px(cy - 1.5 * s)), size(px(11.0 * s), px(3.0 * s))), band));
            dot(w, point(px(cx), px(cy - 5.8 * s)), 2.2 * s, hsla(0.12, 0.94, 0.68, alpha));
        }
    }
}

fn paint_chat_bubble(b: ChatBubble, ledge: ComposerLedge, dark: bool, w: &mut Window) {
    if b.alpha < 0.05 {
        return;
    }
    let s = ledge.mw / 56.0;
    let cx = ledge.cx(b.pos_x) + 12.0 * s;
    let cy = ledge.ay0 - ledge.peek - 16.0 * s + b.y_offset * ledge.mh * 0.6;
    let bw = 18.0 * s;
    let bh = 13.5 * s;
    let bg = if dark { hsla(0., 0., 0.18, 0.92 * b.alpha) } else { hsla(0., 0., 0.99, 0.95 * b.alpha) };
    let border = if dark { hsla(0., 0., 0.82, 0.35 * b.alpha) } else { hsla(0., 0., 0.20, 0.25 * b.alpha) };

    // Bingkai + isi balon kartun mungil + ekor segitiga kecil ke arah maskot
    w.paint_quad(fill(Bounds::new(point(px(cx - bw * 0.5 - 1.0), px(cy - bh * 0.5 - 1.0)), size(px(bw + 2.0), px(bh + 2.0))), border).corner_radii(px(5.5 * s)));
    w.paint_quad(fill(Bounds::new(point(px(cx - bw * 0.5), px(cy - bh * 0.5)), size(px(bw), px(bh))), bg).corner_radii(px(5.0 * s)));
    poly(
        w,
        &[
            point(px(cx - 4.0 * s), px(cy + bh * 0.45)),
            point(px(cx - 0.5 * s), px(cy + bh * 0.45)),
            point(px(cx - 5.5 * s), px(cy + bh * 0.88)),
        ],
        bg,
    );

    let a = b.alpha;
    match b.icon {
        BubbleIcon::Heart => paint_mini_heart(w, cx, cy, 3.2 * s, hsla(0.96, 0.88, if dark { 0.72 } else { 0.56 }, a)),
        BubbleIcon::Snack => {
            w.paint_quad(fill(Bounds::new(point(px(cx - 3.5 * s), px(cy - 3.0 * s)), size(px(7.0 * s), px(6.2 * s))), hsla(0.04, 0.88, 0.56, a)).corner_radii(px(1.5 * s)));
            w.paint_quad(fill(Bounds::new(point(px(cx - 3.5 * s), px(cy - 0.8 * s)), size(px(7.0 * s), px(1.8 * s))), hsla(0.13, 0.95, 0.65, a)));
        }
        BubbleIcon::Music => {
            let col = hsla(0.76, 0.82, if dark { 0.76 } else { 0.50 }, a);
            dot(w, point(px(cx - 1.8 * s), px(cy + 2.2 * s)), 2.0 * s, col);
            let mut pb = PathBuilder::stroke(px(1.4 * s));
            pb.move_to(point(px(cx - 0.2 * s), px(cy + 2.0 * s)));
            pb.line_to(point(px(cx - 0.2 * s), px(cy - 3.5 * s)));
            pb.line_to(point(px(cx + 3.5 * s), px(cy - 2.4 * s)));
            if let Ok(path) = pb.build() {
                w.paint_path(path, col);
            }
        }
        BubbleIcon::Bolt => {
            poly(
                w,
                &[
                    point(px(cx + 1.0 * s), px(cy - 4.0 * s)),
                    point(px(cx - 2.6 * s), px(cy + 0.5 * s)),
                    point(px(cx + 0.4 * s), px(cy + 0.5 * s)),
                    point(px(cx - 1.0 * s), px(cy + 4.0 * s)),
                    point(px(cx + 2.6 * s), px(cy - 0.5 * s)),
                    point(px(cx - 0.4 * s), px(cy - 0.5 * s)),
                ],
                hsla(0.12, 0.96, if dark { 0.68 } else { 0.50 }, a),
            );
        }
        BubbleIcon::Star => {
            let col = hsla(0.13, 0.96, if dark { 0.72 } else { 0.52 }, a);
            dot(w, point(px(cx), px(cy)), 2.5 * s, col);
            for (ox, oy) in [(-3.0f32, 0.), (3.0, 0.), (0., -3.0), (0., 3.0)] {
                dot(w, point(px(cx + ox * s), px(cy + oy * s)), 1.1 * s, col);
            }
        }
        BubbleIcon::Ball => paint_toy_ball(w, cx, cy, 3.4 * s, 0.6, a, dark),
        BubbleIcon::Question => {
            let col = hsla(0.08, 0.88, if dark { 0.74 } else { 0.46 }, a);
            arc_stroke(w, point(px(cx), px(cy - 1.5 * s)), 2.2 * s, 2.2 * s, -std::f32::consts::PI, 0.35, 0., 1.3 * s, col);
            dot(w, point(px(cx), px(cy + 2.6 * s)), 1.0 * s, col);
        }
        BubbleIcon::Exclaim => {
            let col = hsla(0.02, 0.92, if dark { 0.66 } else { 0.52 }, a);
            w.paint_quad(fill(Bounds::new(point(px(cx - 1.0 * s), px(cy - 3.8 * s)), size(px(2.0 * s), px(4.6 * s))), col).corner_radii(px(1.0)));
            dot(w, point(px(cx), px(cy + 2.5 * s)), 1.1 * s, col);
        }
        BubbleIcon::Sleep => {
            let col = hsla(0.60, 0.70, if dark { 0.80 } else { 0.46 }, a);
            let mut pb = PathBuilder::stroke(px(1.3 * s));
            pb.move_to(point(px(cx - 2.6 * s), px(cy - 2.4 * s)));
            pb.line_to(point(px(cx + 2.6 * s), px(cy - 2.4 * s)));
            pb.line_to(point(px(cx - 2.6 * s), px(cy + 2.4 * s)));
            pb.line_to(point(px(cx + 2.6 * s), px(cy + 2.4 * s)));
            if let Ok(path) = pb.build() {
                w.paint_path(path, col);
            }
        }
    }
}

/// Gambar prop yang sengaja jatuh melewati tepi kiri/kanan composer (di luar potongan `ay0`),
/// seperti bola yang menggelinding lalu jatuh dari sudut composer!
pub fn paint_troupe_overflow(frame: &TroupeFrame, ledge: ComposerLedge, dark: bool, w: &mut Window) {
    for ev in &frame.events {
        extra::paint_overflow(ev, ledge, w);
        if ev.kind == GroupEventKind::BallRollEdge && ev.progress >= 0.62 && ev.progress < 0.88 {
            let fp = ((ev.progress - 0.62) / 0.26).clamp(0., 1.);
            let s = ledge.mw / 56.0;
            let r = 6.2 * s;
            let corner_x = if ev.dir_right { ledge.ax1 + 4.0 * s } else { ledge.ax0 - 4.0 * s };
            let out_dir = if ev.dir_right { 1.0 } else { -1.0 };
            let bx = corner_x + out_dir * fp * 22.0 * s;
            let by = ledge.ay0 - r * 0.6 + fp * fp * 84.0 * s;
            let alpha = (1.0 - ((fp - 0.55).max(0.) / 0.45)).clamp(0., 1.);
            if alpha > 0.04 {
                paint_toy_ball(w, bx, by, r, ev.elapsed * 14.0 * out_dir, alpha, dark);
            }
        }
    }
}

fn paint_transition_fx(fx: TransitionFx, ledge: ComposerLedge, dark: bool, w: &mut Window) {
    let s = ledge.mw / 56.0;
    let cx = ledge.cx(fx.pos_x);
    let y = ledge.ay0;
    let p = fx.progress;

    match fx.kind {
        TransitionFxKind::BurrowIn | TransitionFxKind::BurrowOut => {
            // Gundukan tanah/lubang kecil + kepingan tanah menyembur naik di tepi atas composer!
            let env = (p * std::f32::consts::PI).sin().clamp(0., 1.);
            let soil = if dark { hsla(0.08, 0.36, 0.36, 0.92 * env) } else { hsla(0.08, 0.42, 0.32, 0.90 * env) };
            let soil_hi = if dark { hsla(0.09, 0.38, 0.48, 0.88 * env) } else { hsla(0.09, 0.44, 0.44, 0.86 * env) };
            // Gundukan kiri-tengah-kanan tepat menempel tepi composer
            ellipse(w, point(px(cx - 10.0 * s), px(y - 2.0 * s)), 9.0 * s, 4.5 * s * env.max(0.3), soil);
            ellipse(w, point(px(cx + 10.0 * s), px(y - 2.0 * s)), 9.0 * s, 4.5 * s * env.max(0.3), soil);
            ellipse(w, point(px(cx), px(y - 3.5 * s)), 13.0 * s, 5.5 * s * env.max(0.3), soil_hi);
            // Kepingan tanah & debu kecil melompat ke kiri dan kanan
            for k in 0..5 {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let spread = (0.35 + (k as f32) * 0.22) * side;
                let cp = (p * 1.4 - k as f32 * 0.08).clamp(0., 1.);
                let dx = spread * (10.0 + cp * 18.0) * s;
                let dy = -(cp * std::f32::consts::PI).sin() * (14.0 + (k % 3) as f32 * 5.0) * s;
                let a = (1.0 - cp) * 0.90;
                if a > 0.05 {
                    dot(w, point(px(cx + dx), px(y - 4.0 * s + dy)), (2.2 + (k % 2) as f32 * 0.8) * s, hsla(0.08, 0.40, if dark { 0.52 } else { 0.38 }, a));
                }
            }
        }
        TransitionFxKind::PoofIn => {
            // Awan asap kartun *POOF!* + bintang kilau mengembang lalu memudar
            let a = (1.0 - p).clamp(0., 1.);
            let puff = if dark { hsla(0.12, 0.20, 0.92, 0.78 * a) } else { hsla(0.10, 0.16, 0.96, 0.86 * a) };
            let star = hsla(0.14, 0.96, 0.68, 0.92 * a);
            let py = y - ledge.peek * 0.45;
            for k in 0..6 {
                let ang = k as f32 * 1.047 + p * 1.5;
                let dist = (4.0 + p * 20.0) * s;
                dot(w, point(px(cx + ang.cos() * dist), px(py + ang.sin() * dist * 0.7)), (5.5 - p * 3.0).max(1.5) * s, puff);
            }
            for k in 0..3 {
                let ang = -2.4 + k as f32 * 0.85;
                let dist = (10.0 + p * 18.0) * s;
                dot(w, point(px(cx + ang.cos() * dist), px(py - 8.0 * s + ang.sin() * dist * 0.6)), 2.2 * s, star);
            }
        }
    }
}

fn paint_toy_ball(w: &mut Window, x: f32, y: f32, r: f32, spin: f32, alpha: f32, dark: bool) {
    let base = if dark { hsla(0.03, 0.86, 0.62, alpha) } else { hsla(0.03, 0.84, 0.54, alpha) };
    let stripe = hsla(0.14, 0.94, 0.66, alpha);
    let hi = hsla(0., 0., 1., 0.62 * alpha);
    dot(w, point(px(x), px(y)), r, base);
    let sx = spin.cos() * r * 0.42;
    let sy = spin.sin() * r * 0.42;
    dot(w, point(px(x + sx), px(y + sy)), r * 0.42, stripe);
    dot(w, point(px(x - r * 0.30), px(y - r * 0.32)), r * 0.24, hi);
}

fn paint_soccer_ball(w: &mut Window, x: f32, y: f32, r: f32, spin: f32) {
    dot(w, point(px(x), px(y)), r, hsla(0., 0., 0.97, 0.98));
    dot(w, point(px(x), px(y)), r * 0.36, hsla(0., 0., 0.14, 0.95));
    for k in 0..4 {
        let ang = spin + k as f32 * 1.57;
        dot(w, point(px(x + ang.cos() * r * 0.72), px(y + ang.sin() * r * 0.72)), r * 0.24, hsla(0., 0., 0.16, 0.92));
    }
    arc_stroke(w, point(px(x), px(y)), r, r, 0., std::f32::consts::TAU, 0., 1.0, hsla(0., 0., 0.22, 0.7));
}

fn paint_event_underlay(ev: &EventSnapshot, ledge: ComposerLedge, dark: bool, w: &mut Window) {
    let s = ledge.mw / 56.0;
    let t = ev.elapsed;
    match ev.kind {
        GroupEventKind::SharePicnic => {
            let cx = ledge.cx(ev.anchor_x);
            let mat_w = (ledge.mw * (ev.member_xs.len().max(2) as f32 * 0.65)).clamp(68. * s, 210. * s);
            let mat_h = 8.0 * s;
            let mat_col = if dark { hsla(0.02, 0.72, 0.50, 0.88) } else { hsla(0.02, 0.76, 0.54, 0.90) };
            let check_col = hsla(0.12, 0.85, 0.92, 0.65);
            let b = Bounds::new(point(px(cx - mat_w * 0.5), px(ledge.ay0 - mat_h)), size(px(mat_w), px(mat_h)));
            w.paint_quad(fill(b, mat_col).corner_radii(px(3.0 * s)));
            let cols = (mat_w / (10.0 * s)).max(4.) as usize;
            for i in (0..cols).step_by(2) {
                let bx = cx - mat_w * 0.5 + i as f32 * (mat_w / cols as f32);
                let cb = Bounds::new(point(px(bx), px(ledge.ay0 - mat_h)), size(px(mat_w / cols as f32), px(mat_h * 0.5)));
                w.paint_quad(fill(cb, check_col));
            }
        }
        GroupEventKind::SwimmingPool => {
            // Lapisan air kolam belakang (maskot berada di tengah kolam!)
            let cx = ledge.cx(ev.anchor_x);
            let pool_w = (ledge.mw * (ev.member_xs.len().max(2) as f32 * 0.95)).clamp(120. * s, (ledge.ax1 - ledge.ax0) * 0.86);
            let pool_h = 16.0 * s;
            let water = if dark { hsla(0.55, 0.78, 0.44, 0.48) } else { hsla(0.55, 0.82, 0.56, 0.44) };
            let b = Bounds::new(point(px(cx - pool_w * 0.5), px(ledge.ay0 - pool_h)), size(px(pool_w), px(pool_h)));
            w.paint_quad(fill(b, water).corner_radii(px(6.0 * s)));
        }
        GroupEventKind::SoccerMatch => {
            // Dua gawang mini di kiri (0.09) dan kanan (0.91)
            let post_col = if dark { hsla(0., 0., 0.92, 0.9) } else { hsla(0., 0., 0.28, 0.88) };
            let net_col = if dark { hsla(0., 0., 0.85, 0.35) } else { hsla(0., 0., 0.35, 0.28) };
            for (gx_n, dir) in [(0.08f32, 1.0f32), (0.92, -1.0)] {
                let gx = ledge.cx(gx_n);
                let gw = 16.0 * s;
                let gh = 26.0 * s;
                let left_x = if dir > 0. { gx - gw } else { gx };
                let net = Bounds::new(point(px(left_x), px(ledge.ay0 - gh)), size(px(gw), px(gh)));
                w.paint_quad(fill(net, net_col).corner_radii(px(2.0 * s)));
                let mut pb = PathBuilder::stroke(px(2.0 * s));
                pb.move_to(point(px(left_x), px(ledge.ay0)));
                pb.line_to(point(px(left_x), px(ledge.ay0 - gh)));
                pb.line_to(point(px(left_x + gw), px(ledge.ay0 - gh)));
                pb.line_to(point(px(left_x + gw), px(ledge.ay0)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, post_col);
                }
            }
        }
        GroupEventKind::FootRace | GroupEventKind::CarRace => {
            // Bendera garis finish kotak-kotak hitam-putih di sisi akhir balapan!
            let fx = ledge.cx(if ev.dir_right { 0.90 } else { 0.10 });
            let fy = ledge.ay0;
            let pole_col = if dark { hsla(0., 0., 0.84, 0.9) } else { hsla(0., 0., 0.30, 0.9) };
            let mut pb = PathBuilder::stroke(px(1.8 * s));
            pb.move_to(point(px(fx), px(fy)));
            pb.line_to(point(px(fx), px(fy - 34.0 * s)));
            if let Ok(path) = pb.build() {
                w.paint_path(path, pole_col);
            }
            let dir = if ev.dir_right { -1.0 } else { 1.0 };
            for r in 0..2 {
                for c in 0..3 {
                    let dark_sq = (r + c) % 2 == 0;
                    let col = if dark_sq { hsla(0., 0., 0.12, 0.95) } else { hsla(0., 0., 0.96, 0.95) };
                    let bx = fx + if dir > 0. { c as f32 * 4.5 * s } else { -((c + 1) as f32) * 4.5 * s };
                    let by = fy - 34.0 * s + r as f32 * 4.5 * s + (t * 8.0 + c as f32).sin() * 1.0 * s;
                    w.paint_quad(fill(Bounds::new(point(px(bx), px(by)), size(px(4.5 * s), px(4.5 * s))), col));
                }
            }
        }
        GroupEventKind::MusicBand => {
            // Lampu sorot panggung lembut di belakang band!
            let cx = ledge.cx(ev.anchor_x);
            for k in 0..3 {
                let hue = ((k as f32 * 0.31) + t * 0.15) % 1.0;
                let lx = cx + (k as f32 - 1.0) * 44.0 * s;
                let col = hsla(hue, 0.88, if dark { 0.65 } else { 0.56 }, 0.16);
                poly(
                    w,
                    &[
                        point(px(lx), px(ledge.ay0 - ledge.peek - 28.0 * s)),
                        point(px(lx - 26.0 * s), px(ledge.ay0)),
                        point(px(lx + 26.0 * s), px(ledge.ay0)),
                    ],
                    col,
                );
            }
        }
        GroupEventKind::StarWatchTogether => {
            let cx = ledge.cx(ev.anchor_x);
            let sky_y = ledge.ay0 - ledge.peek - 20.0 * s;
            for i in 0..5 {
                let fx = cx + ((i as f32 - 2.0) * 28.0 + (t * 1.4 + i as f32 * 1.7).sin() * 14.0) * s;
                let fy = sky_y + (t * 2.1 + i as f32 * 1.3).cos() * 9.0 * s;
                let pulse = 0.45 + 0.55 * (t * 4.0 + i as f32 * 1.9).sin().abs();
                let col = if dark { hsla(0.14, 0.96, 0.74, 0.85 * pulse) } else { hsla(0.11, 0.90, 0.52, 0.80 * pulse) };
                dot(w, point(px(fx), px(fy)), 3.2 * s * pulse, hsla(col.h, col.s, col.l, col.a * 0.35));
                dot(w, point(px(fx), px(fy)), 1.5 * s, col);
            }
            let shoot = (ev.progress * 2.0) % 1.0;
            if shoot > 0.52 && shoot < 0.88 {
                let sp = (shoot - 0.52) / 0.36;
                let dir = if ev.dir_right { 1.0 } else { -1.0 };
                let sx = cx + dir * (-58.0 + sp * 116.0) * s;
                let sy = sky_y - 12.0 * s + sp * 18.0 * s;
                let mut pb = PathBuilder::stroke(px(1.6 * s));
                pb.move_to(point(px(sx - dir * 18.0 * s), px(sy - 5.0 * s)));
                pb.line_to(point(px(sx), px(sy)));
                let col = if dark { hsla(0.14, 0.95, 0.85, (1.0 - sp) * 0.9) } else { hsla(0.11, 0.90, 0.50, (1.0 - sp) * 0.9) };
                if let Ok(path) = pb.build() {
                    w.paint_path(path, col);
                }
                dot(w, point(px(sx), px(sy)), 2.2 * s, col);
            }
        }
        _ => extra::paint_underlay(ev, ledge, dark, w),
    }
}

fn paint_event_overlay(ev: &EventSnapshot, ledge: ComposerLedge, dark: bool, w: &mut Window) {
    let s = ledge.mw / 56.0;
    let t = ev.elapsed;
    let p = ev.progress;

    match ev.kind {
        GroupEventKind::ChaseButterfly => {
            let (bx_norm, by_above) = butterfly_pos(t, ev.seed);
            let bx = ledge.cx(bx_norm);
            let by = ledge.ay0 - ledge.peek * (0.65 + by_above);
            for k in 1..=4 {
                let (tx_n, ty_a) = butterfly_pos((t - k as f32 * 0.12).max(0.), ev.seed);
                dot(w, point(px(ledge.cx(tx_n)), px(ledge.ay0 - ledge.peek * (0.65 + ty_a))), (1.7 - k as f32 * 0.25) * s, hsla(0.14, 0.92, 0.72, 0.55 - k as f32 * 0.1));
            }
            let flap = 0.40 + 0.60 * (t * 16.0).sin().abs();
            let wing1 = if dark { hsla(0.88, 0.88, 0.74, 0.96) } else { hsla(0.88, 0.82, 0.58, 0.96) };
            let wing2 = if dark { hsla(0.13, 0.94, 0.72, 0.94) } else { hsla(0.11, 0.90, 0.54, 0.94) };
            ellipse(w, point(px(bx - 4.2 * s * flap), px(by - 2.0 * s)), 4.6 * s * flap, 3.4 * s, wing1);
            ellipse(w, point(px(bx + 4.2 * s * flap), px(by - 2.0 * s)), 4.6 * s * flap, 3.4 * s, wing1);
            ellipse(w, point(px(bx - 3.2 * s * flap), px(by + 2.2 * s)), 3.2 * s * flap, 2.4 * s, wing2);
            ellipse(w, point(px(bx + 3.2 * s * flap), px(by + 2.2 * s)), 3.2 * s * flap, 2.4 * s, wing2);
            ellipse(w, point(px(bx), px(by)), 1.2 * s, 3.6 * s, hsla(0.08, 0.3, 0.16, 0.95));
        }
        GroupEventKind::BallRollEdge => {
            let r = 6.2 * s;
            if p < 0.48 {
                let pass_phase = (t * 1.55) % 2.0;
                let ball_t = if pass_phase < 1.0 { pass_phase } else { 2.0 - pass_phase };
                let bx = ledge.cx(0.20 + ball_t * 0.60);
                let by = ledge.ay0 - r - (ball_t * std::f32::consts::PI).sin() * 30.0 * s;
                paint_toy_ball(w, bx, by, r, t * 9.0, 0.98, dark);
            } else if p < 0.62 {
                let rp = ((p - 0.48) / 0.14).clamp(0., 1.);
                let start_x = ledge.cx(0.5);
                let end_x = if ev.dir_right { ledge.ax1 + 4.0 * s } else { ledge.ax0 - 4.0 * s };
                let bx = start_x + (end_x - start_x) * rp;
                let hop = (rp * std::f32::consts::PI * 3.0).sin().abs() * (1.0 - rp) * 10.0 * s;
                paint_toy_ball(w, bx, ledge.ay0 - r - hop, r, t * 18.0 * if ev.dir_right { 1. } else { -1. }, 0.98, dark);
            }
        }
        GroupEventKind::FoodTugOfWar => {
            let cx = ledge.cx(ev.anchor_x);
            let fy = ledge.ay0 - ledge.peek * 0.42;
            if p < 0.76 {
                let fx = cx + (t * 5.2).sin() * 4.0 * s;
                let bag = match ev.diet {
                    Diet::Burger => hsla(0.09, 0.82, 0.56, 0.98),
                    Diet::Bamboo | Diet::Leaf => hsla(0.32, 0.72, 0.48, 0.98),
                    Diet::Carrot => hsla(0.07, 0.92, 0.55, 0.98),
                    _ => hsla(0.04, 0.88, 0.56, 0.98),
                };
                w.paint_quad(fill(Bounds::new(point(px(fx - 9.0 * s), px(fy - 7.5 * s)), size(px(18.0 * s), px(15.0 * s))), bag).corner_radii(px(4.0 * s)));
                w.paint_quad(fill(Bounds::new(point(px(fx - 9.0 * s), px(fy - 2.0 * s)), size(px(18.0 * s), px(4.0 * s))), hsla(0.13, 0.95, 0.65, 0.95)));
                for k in 0..4 {
                    let ang = t * 5.0 + k as f32 * 1.57;
                    let rx = fx + ang.cos() * (12.0 + (t * 8.0 + k as f32).sin().abs() * 5.0) * s;
                    let ry = fy - 4.0 * s + ang.sin() * 6.0 * s;
                    dot(w, point(px(rx), px(ry)), 1.6 * s, hsla(0.12, 0.92, 0.70, 0.88));
                }
            } else {
                let pop = ((p - 0.76) / 0.24).clamp(0., 1.);
                let heart = if dark { hsla(0.95, 0.88, 0.72, 1.0 - pop * 0.5) } else { hsla(0.96, 0.84, 0.56, 1.0 - pop * 0.5) };
                paint_mini_heart(w, cx, fy - 14.0 * s - pop * 12.0 * s, 4.0 * s, heart);
                for side in [-1.0f32, 1.0] {
                    dot(w, point(px(cx + side * (11.0 + pop * 12.0) * s), px(fy - 6.0 * s)), 3.2 * s, hsla(0.12, 0.92, 0.65, 0.92));
                }
            }
        }
        GroupEventKind::CartoonFight => {
            let cx = ledge.cx(ev.anchor_x);
            let fy = ledge.ay0 - ledge.peek * 0.55;
            if p < 0.68 {
                let puff_col = if dark { hsla(0.10, 0.14, 0.86, 0.86) } else { hsla(0.10, 0.18, 0.96, 0.92) };
                for k in 0..5 {
                    let ang = t * 7.5 + k as f32 * 1.256;
                    dot(w, point(px(cx + ang.cos() * 10.5 * s), px(fy + ang.sin() * 6.5 * s)), (6.5 + (t * 9.0 + k as f32).sin().abs() * 2.5) * s, puff_col);
                }
                for k in 0..3 {
                    let ang = -t * 5.0 + k as f32 * 2.1;
                    dot(w, point(px(cx + ang.cos() * 18.0 * s), px(fy - 10.0 * s + ang.sin() * 8.0 * s)), 2.4 * s, if k == 0 { hsla(0.01, 0.88, 0.58, 0.95) } else { hsla(0.13, 0.98, 0.64, 0.95) });
                }
            } else if p >= 0.82 {
                let mp = ((p - 0.82) / 0.18).clamp(0., 1.);
                paint_mini_heart(w, cx, fy - 12.0 * s - mp * 14.0 * s, 4.4 * s, if dark { hsla(0.96, 0.90, 0.74, 0.95) } else { hsla(0.96, 0.86, 0.56, 0.95) });
            }
        }
        GroupEventKind::PrankTickle => {
            if ev.member_xs.len() >= 2 && p >= 0.36 && p < 0.60 {
                let vx = ledge.cx(ev.member_xs[1]);
                let vy = ledge.ay0 - ledge.peek - 10.0 * s;
                for ang in [-2.4f32, -1.57, -0.74] {
                    let mut pb = PathBuilder::stroke(px(1.5 * s));
                    pb.move_to(point(px(vx + ang.cos() * 9.0 * s), px(vy - 4.0 * s + ang.sin() * 9.0 * s)));
                    pb.line_to(point(px(vx + ang.cos() * 14.5 * s), px(vy - 4.0 * s + ang.sin() * 14.5 * s)));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, hsla(0.13, 0.96, 0.64, 0.92));
                    }
                }
            }
        }
        GroupEventKind::GroupNapPile => {
            let cx = ledge.cx(ev.anchor_x);
            let z_col = if dark { hsla(0.60, 0.72, 0.82, 0.88) } else { hsla(0.62, 0.58, 0.42, 0.85) };
            for k in 0..4 {
                let zp = (t * 0.55 + k as f32 * 0.25) % 1.0;
                let zx = cx + ((k as f32 - 1.5) * 14.0 + (zp * 5.0).sin() * 4.5) * s;
                let zy = ledge.ay0 - ledge.peek * 0.85 - zp * 28.0 * s;
                let zs = (3.0 + zp * 2.5) * s;
                let mut pb = PathBuilder::stroke(px(1.4 * s));
                pb.move_to(point(px(zx - zs * 0.5), px(zy - zs * 0.5)));
                pb.line_to(point(px(zx + zs * 0.5), px(zy - zs * 0.5)));
                pb.line_to(point(px(zx - zs * 0.5), px(zy + zs * 0.5)));
                pb.line_to(point(px(zx + zs * 0.5), px(zy + zs * 0.5)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, hsla(z_col.h, z_col.s, z_col.l, z_col.a * (1.0 - zp)));
                }
            }
        }
        GroupEventKind::SharePicnic => {
            let cx = ledge.cx(ev.anchor_x);
            let by = ledge.ay0 - 8.0 * s;
            w.paint_quad(fill(Bounds::new(point(px(cx - 10.0 * s), px(by - 9.0 * s)), size(px(20.0 * s), px(9.5 * s))), hsla(0.09, 0.64, 0.46, 0.96)).corner_radii(px(2.5 * s)));
            arc_stroke(w, point(px(cx), px(by - 9.0 * s)), 7.5 * s, 6.5 * s, std::f32::consts::PI, std::f32::consts::TAU, 0., 1.8 * s, hsla(0.08, 0.55, 0.34, 0.96));
            dot(w, point(px(cx - 4.0 * s), px(by - 9.5 * s)), 3.2 * s, hsla(0.04, 0.86, 0.58, 0.96));
            dot(w, point(px(cx + 3.8 * s), px(by - 9.5 * s)), 3.0 * s, hsla(0.13, 0.92, 0.68, 0.96));
            let hp = (t * 0.7) % 1.0;
            paint_mini_heart(w, cx + (t * 2.4).sin() * 6.0 * s, ledge.ay0 - ledge.peek - 6.0 * s - hp * 16.0 * s, 3.6 * s, if dark { hsla(0.95, 0.88, 0.74, (1.0 - hp) * 0.9) } else { hsla(0.96, 0.84, 0.56, (1.0 - hp) * 0.9) });
        }
        GroupEventKind::DanceParty | GroupEventKind::TowerBounce | GroupEventKind::MusicBand => {
            let cx = ledge.cx(ev.anchor_x);
            let span = (ev.member_xs.len().max(2) as f32 * 24.0 * s).min(170.0 * s);
            for k in 0..8 {
                let fp = (t * 0.75 + k as f32 * 0.13) % 1.0;
                let kx = cx + ((k as f32 / 7.0 - 0.5) * 2.0 * span) + (t * 3.0 + k as f32).sin() * 6.0 * s;
                let ky = ledge.ay0 - ledge.peek - 4.0 * s - fp * 26.0 * s;
                dot(w, point(px(kx), px(ky)), 2.4 * s, hsla((k as f32 * 0.13 + 0.04) % 1.0, 0.88, if dark { 0.72 } else { 0.54 }, (1.0 - fp) * 0.92));
            }
        }
        GroupEventKind::CongaParade => {
            if let Some(&head_x) = ev.member_xs.first() {
                let hx = ledge.cx(head_x) + if ev.dir_right { 12.0 * s } else { -12.0 * s };
                let hy = ledge.ay0 - ledge.peek;
                let mut pb = PathBuilder::stroke(px(1.5 * s));
                pb.move_to(point(px(hx), px(hy + 6.0 * s)));
                pb.line_to(point(px(hx), px(hy - 13.0 * s)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, hsla(0.08, 0.35, 0.45, 0.95));
                }
                let dir = if ev.dir_right { -1.0 } else { 1.0 };
                poly(w, &[point(px(hx), px(hy - 13.0 * s)), point(px(hx + dir * 11.0 * s), px(hy - 9.5 * s + (t * 9.0).sin() * 2.0 * s)), point(px(hx), px(hy - 6.0 * s))], hsla(0.03, 0.88, 0.58, 0.96));
            }
            if ev.member_xs.len() >= 2 {
                if let Some(&tail_x) = ev.member_xs.last() {
                    let tx = ledge.cx(tail_x);
                    let ty = ledge.ay0 - ledge.peek - 13.0 * s + (t * 5.0).sin() * 2.5 * s;
                    let mut pb = PathBuilder::stroke(px(1.0 * s));
                    pb.move_to(point(px(tx), px(ledge.ay0 - ledge.peek + 4.0 * s)));
                    pb.line_to(point(px(tx), px(ty + 5.0 * s)));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, hsla(0., 0., if dark { 0.85 } else { 0.35 }, 0.7));
                    }
                    ellipse(w, point(px(tx), px(ty)), 5.2 * s, 6.2 * s, hsla(0.56, 0.86, 0.62, 0.92));
                }
            }
        }
        GroupEventKind::HideAndSeek => {}
        GroupEventKind::BubblePopParty => {
            let blower_x = if ev.dir_right { 0.16 } else { 0.84 };
            let sign = if ev.dir_right { 1.0 } else { -1.0 };
            for k in 0..6 {
                let bp = (t * 0.42 + k as f32 * 0.17) % 1.0;
                let bx = ledge.cx((blower_x + sign * (0.06 + bp * 0.68)).clamp(0.05, 0.95));
                let by = ledge.ay0 - ledge.peek * 0.75 - (12.0 + (bp * 5.0 + k as f32).sin() * 9.0 + bp * 10.0) * s;
                let r = (4.2 + (k % 3) as f32 * 1.4) * s;
                if bp > 0.86 {
                    let pp = (bp - 0.86) / 0.14;
                    let col = hsla(0.55 + k as f32 * 0.08, 0.88, 0.76, (1.0 - pp) * 0.9);
                    for a in 0..5 {
                        let ang = a as f32 * 1.256;
                        dot(w, point(px(bx + ang.cos() * r * (1.0 + pp)), px(by + ang.sin() * r * (1.0 + pp))), 1.3 * s, col);
                    }
                } else {
                    let hue = (0.54 + k as f32 * 0.09) % 1.0;
                    dot(w, point(px(bx), px(by)), r, hsla(hue, 0.80, if dark { 0.78 } else { 0.64 }, 0.28));
                    arc_stroke(w, point(px(bx), px(by)), r, r, 0., std::f32::consts::TAU, 0., 1.1 * s, hsla(hue, 0.86, if dark { 0.84 } else { 0.56 }, 0.78));
                    dot(w, point(px(bx - r * 0.34), px(by - r * 0.34)), r * 0.24, hsla(0., 0., 1., 0.85));
                }
            }
        }
        GroupEventKind::TagChase => {
            if (p - 0.5).abs() < 0.09 {
                let cx = ev.member_xs.first().map(|&x| ledge.cx(x)).unwrap_or_else(|| ledge.cx(0.5));
                let cy = ledge.ay0 - ledge.peek - 8.0 * s;
                let alpha = 1.0 - ((p - 0.5).abs() / 0.09);
                for a in 0..6 {
                    let ang = a as f32 * 1.047 + t * 5.0;
                    dot(w, point(px(cx + ang.cos() * 11.0 * s), px(cy + ang.sin() * 8.0 * s)), 2.2 * s, hsla(0.13, 0.98, 0.65, alpha));
                }
            }
        }
        GroupEventKind::StarWatchTogether => {}
        // ==================== PROP VISUAL 14 EVENT BARU ====================
        GroupEventKind::PlayVideoGame => {
            // TV konsol mini di tengah + layar game piksel berkedip + gamepad kecil di depan pemain!
            let cx = ledge.cx(ev.anchor_x);
            let ty = ledge.ay0 - 20.0 * s;
            let body = Bounds::new(point(px(cx - 14.0 * s), px(ty - 10.0 * s)), size(px(28.0 * s), px(20.0 * s)));
            w.paint_quad(fill(body, hsla(0.64, 0.22, if dark { 0.26 } else { 0.22 }, 0.98)).corner_radii(px(3.5 * s)));
            let screen = Bounds::new(point(px(cx - 11.5 * s), px(ty - 7.8 * s)), size(px(23.0 * s), px(14.0 * s)));
            let scr_hue = (0.52 + (t * 0.6).sin().abs() * 0.22) % 1.0;
            w.paint_quad(fill(screen, hsla(scr_hue, 0.78, 0.48, 0.95)).corner_radii(px(2.0 * s)));
            // Piksel karakter game bergerak di dalam layar TV
            let px1 = cx - 7.0 * s + (t * 5.0).sin().abs() * 14.0 * s;
            let py1 = ty - 2.0 * s + (t * 8.0).cos() * 3.0 * s;
            dot(w, point(px(px1), px(py1)), 2.0 * s, hsla(0.14, 0.98, 0.70, 0.98));
            dot(w, point(px(cx + 6.0 * s - (t * 4.0).sin().abs() * 10.0 * s), px(ty + 1.5 * s)), 1.8 * s, hsla(0.95, 0.92, 0.68, 0.98));
            // Gamepad mini di depan setiap pemain
            for &mx in &ev.member_xs {
                let gx = ledge.cx(mx);
                let gy = ledge.ay0 - 8.5 * s + (t * 14.0).sin() * 1.0 * s;
                w.paint_quad(fill(Bounds::new(point(px(gx - 6.0 * s), px(gy - 3.2 * s)), size(px(12.0 * s), px(6.4 * s))), hsla(0.65, 0.16, 0.20, 0.96)).corner_radii(px(3.0 * s)));
                dot(w, point(px(gx + 3.0 * s), px(gy)), 1.2 * s, hsla(0.02, 0.9, 0.62, 0.96));
                dot(w, point(px(gx - 3.0 * s), px(gy)), 1.2 * s, hsla(0.56, 0.9, 0.68, 0.96));
            }
        }
        GroupEventKind::SoccerMatch => {
            let goal = p >= 0.78;
            let bx = if goal {
                ledge.cx(if ev.dir_right { 0.91 } else { 0.09 })
            } else {
                ledge.cx(0.5 + 0.30 * (t * 2.1).sin())
            };
            let arc = if goal { 0. } else { ((t * 4.2).sin().abs()) * 16.0 * s };
            paint_soccer_ball(w, bx, ledge.ay0 - 5.5 * s - arc, 5.5 * s, t * 11.0);
            if goal {
                // Konfeti GOL! di sekitar gawang
                for k in 0..8 {
                    let ang = k as f32 * 0.785 + t * 3.0;
                    let dist = (8.0 + ((p - 0.78) / 0.22) * 24.0) * s;
                    dot(w, point(px(bx + ang.cos() * dist), px(ledge.ay0 - 18.0 * s + ang.sin() * dist * 0.6)), 2.4 * s, hsla((k as f32 * 0.14) % 1.0, 0.92, 0.64, 0.95));
                }
            }
        }
        GroupEventKind::FootRace => {
            // Debu kaki saat sprint & piala kecil saat finish!
            if p >= 0.18 && p < 0.82 {
                let dust = if dark { hsla(0.10, 0.18, 0.82, 0.65) } else { hsla(0.10, 0.22, 0.72, 0.65) };
                let trail = if ev.dir_right { -1.0 } else { 1.0 };
                for (i, &mx) in ev.member_xs.iter().enumerate() {
                    let dx = ledge.cx(mx) + trail * (12.0 + (t * 10.0 + i as f32).sin().abs() * 6.0) * s;
                    dot(w, point(px(dx), px(ledge.ay0 - 4.0 * s)), 3.2 * s, dust);
                }
            } else if p >= 0.82 {
                if let Some(&wx) = ev.member_xs.first() {
                    let tx = ledge.cx(wx);
                    let ty = ledge.ay0 - ledge.peek - 12.0 * s;
                    let gold = hsla(0.13, 0.94, 0.58, 0.98);
                    w.paint_quad(fill(Bounds::new(point(px(tx - 4.5 * s), px(ty - 5.0 * s)), size(px(9.0 * s), px(6.5 * s))), gold).corner_radii(px(2.0 * s)));
                    w.paint_quad(fill(Bounds::new(point(px(tx - 1.5 * s), px(ty + 1.5 * s)), size(px(3.0 * s), px(3.5 * s))), gold));
                    w.paint_quad(fill(Bounds::new(point(px(tx - 4.0 * s), px(ty + 4.5 * s)), size(px(8.0 * s), px(2.0 * s))), hsla(0.09, 0.7, 0.42, 0.98)));
                }
            }
        }
        GroupEventKind::CarRace => {
            // Mobil balap kartun warna-warni mengelilingi bagian bawah setiap peserta + roda berputar + asap knalpot!
            let dir = if ev.dir_right { 1.0 } else { -1.0 };
            let colors = [0.02f32, 0.58, 0.13, 0.34, 0.86, 0.76];
            for (rank, &mx) in ev.member_xs.iter().enumerate() {
                let cx = ledge.cx(mx);
                let cy = ledge.ay0 - 6.0 * s;
                let hue = colors[rank % colors.len()];
                let body = hsla(hue, 0.86, if dark { 0.56 } else { 0.50 }, 0.98);
                // Bodi mobil
                w.paint_quad(fill(Bounds::new(point(px(cx - 18.0 * s), px(cy - 8.5 * s)), size(px(36.0 * s), px(10.5 * s))), body).corner_radii(px(4.5 * s)));
                // Spoiler belakang
                let sx = cx - dir * 16.0 * s;
                w.paint_quad(fill(Bounds::new(point(px(sx - 3.0 * s), px(cy - 13.0 * s)), size(px(6.0 * s), px(5.0 * s))), hsla(hue, 0.86, 0.38, 0.98)).corner_radii(px(1.5 * s)));
                // Lampu depan kuning
                dot(w, point(px(cx + dir * 16.5 * s), px(cy - 4.5 * s)), 2.2 * s, hsla(0.14, 0.98, 0.76, 0.96));
                // Dua roda hitam bervelg putih
                for wx in [cx - 10.5 * s, cx + 10.5 * s] {
                    dot(w, point(px(wx), px(cy + 1.5 * s)), 4.6 * s, hsla(0., 0., 0.14, 0.98));
                    dot(w, point(px(wx), px(cy + 1.5 * s)), 2.0 * s, hsla(0., 0., 0.86, 0.96));
                }
                // Asap knalpot bulat di belakang
                if p < 0.84 {
                    let ep = (t * 4.0 + rank as f32 * 0.4) % 1.0;
                    let ex = cx - dir * (20.0 + ep * 14.0) * s;
                    let ey = cy - 2.0 * s - ep * 6.0 * s;
                    dot(w, point(px(ex), px(ey)), (2.5 + ep * 2.5) * s, hsla(0., 0., 0.88, (1.0 - ep) * 0.65));
                }
            }
        }
        GroupEventKind::FishingTogether => {
            let sign = if ev.dir_right { 1.0 } else { -1.0 };
            let rod_col = hsla(0.08, 0.58, if dark { 0.56 } else { 0.36 }, 0.96);
            let line_col = hsla(0., 0., if dark { 0.88 } else { 0.32 }, 0.72);
            for (rank, &mx) in ev.member_xs.iter().enumerate() {
                let hx = ledge.cx(mx) + sign * 8.0 * s;
                let hy = ledge.ay0 - 14.0 * s;
                let tip_x = hx + sign * 18.0 * s;
                let tip_y = hy - 16.0 * s + if p >= 0.58 && p < 0.80 { (t * 18.0).sin() * 3.5 * s } else { 0. };
                let mut pb = PathBuilder::stroke(px(1.8 * s));
                pb.move_to(point(px(hx), px(hy)));
                pb.line_to(point(px(tip_x), px(tip_y)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, rod_col);
                }
                // Tali & pelampung
                let bob_y = if p >= 0.58 && p < 0.80 {
                    ledge.ay0 - 2.0 * s + (t * 16.0).sin() * 2.5 * s
                } else {
                    ledge.ay0 - 5.0 * s + (t * 3.0 + rank as f32).sin() * 2.0 * s
                };
                let mut lpb = PathBuilder::stroke(px(1.0 * s));
                lpb.move_to(point(px(tip_x), px(tip_y)));
                lpb.line_to(point(px(tip_x + sign * 2.0 * s), px(bob_y)));
                if let Ok(path) = lpb.build() {
                    w.paint_path(path, line_col);
                }
                dot(w, point(px(tip_x + sign * 2.0 * s), px(bob_y)), 2.8 * s, hsla(0.02, 0.90, 0.56, 0.96));
                // Saat dapat tangkapan (p >= 0.80): ikan emas / bintang laut lucu melompat naik!
                if p >= 0.80 && rank == 0 {
                    let cp = ((p - 0.80) / 0.20).clamp(0., 1.);
                    let fx = tip_x + sign * 2.0 * s;
                    let fy = ledge.ay0 - 10.0 * s - (cp * std::f32::consts::PI).sin() * 28.0 * s;
                    ellipse(w, point(px(fx), px(fy)), 5.8 * s, 3.4 * s, hsla(0.09, 0.95, 0.58, 0.98));
                    poly(w, &[point(px(fx - 4.5 * s), px(fy)), point(px(fx - 8.5 * s), px(fy - 3.2 * s)), point(px(fx - 8.5 * s), px(fy + 3.2 * s))], hsla(0.06, 0.92, 0.52, 0.98));
                    dot(w, point(px(fx + 2.5 * s), px(fy - 0.8 * s)), 1.0 * s, hsla(0., 0., 0.1, 0.95));
                }
            }
        }
        GroupEventKind::SwimmingPool => {
            // Ombak air biru transparan di depan maskot + bebek karet mini + cipratan air!
            let cx = ledge.cx(ev.anchor_x);
            let pool_w = (ledge.mw * (ev.member_xs.len().max(2) as f32 * 0.95)).clamp(120. * s, (ledge.ax1 - ledge.ax0) * 0.86);
            let pool_h = 11.5 * s;
            let front_water = if dark { hsla(0.55, 0.82, 0.56, 0.56) } else { hsla(0.55, 0.88, 0.62, 0.52) };
            w.paint_quad(fill(Bounds::new(point(px(cx - pool_w * 0.5), px(ledge.ay0 - pool_h)), size(px(pool_w), px(pool_h))), front_water).corner_radii(px(4.0 * s)));
            // Garis buih ombak putih bergelombang
            let foam = hsla(0.55, 0.40, 0.96, 0.72);
            let waves = (pool_w / (18.0 * s)).max(4.) as usize;
            for i in 0..waves {
                let wx = cx - pool_w * 0.46 + i as f32 * (pool_w * 0.92 / waves as f32);
                let wy = ledge.ay0 - pool_h + (t * 4.5 + i as f32 * 1.1).sin() * 1.6 * s;
                ellipse(w, point(px(wx), px(wy)), 6.0 * s, 2.0 * s, foam);
            }
            // Bebek karet kuning mini ikut mengapung!
            let dx = cx + (t * 1.1).sin() * pool_w * 0.32;
            let dy = ledge.ay0 - pool_h - 1.5 * s + (t * 4.0).sin() * 1.5 * s;
            ellipse(w, point(px(dx), px(dy)), 4.6 * s, 3.0 * s, hsla(0.14, 0.96, 0.58, 0.98));
            dot(w, point(px(dx + 3.0 * s), px(dy - 2.6 * s)), 2.6 * s, hsla(0.14, 0.96, 0.60, 0.98));
            dot(w, point(px(dx + 5.2 * s), px(dy - 2.4 * s)), 1.2 * s, hsla(0.06, 0.95, 0.54, 0.98));
        }
        GroupEventKind::BalloonFlight => {
            // Ikat balon warna-warni melayang di atas setiap maskot yang terbang!
            let lift = if p < 0.20 { p / 0.20 } else if p < 0.80 { 1.0 } else { (1.0 - p) / 0.20 };
            let string_col = hsla(0., 0., if dark { 0.86 } else { 0.34 }, 0.72);
            let hues = [0.97f32, 0.56, 0.13, 0.36, 0.82, 0.06];
            for (rank, &mx) in ev.member_xs.iter().enumerate() {
                let cx = ledge.cx(mx);
                let float_wave = (t * 2.5 + rank as f32 * 1.2).sin();
                let alt = lift * (0.48 + 0.14 * (rank % 3) as f32 + 0.08 * float_wave) * ledge.mh;
                let hand_y = ledge.ay0 - ledge.peek * 0.6 - alt;
                for b in 0..2 {
                    let bx = cx + (if b == 0 { -6.0 } else { 6.5 } + float_wave * 2.5) * s;
                    let by = hand_y - (22.0 + b as f32 * 4.5) * s;
                    let mut pb = PathBuilder::stroke(px(1.0 * s));
                    pb.move_to(point(px(cx), px(hand_y)));
                    pb.line_to(point(px(bx), px(by + 6.5 * s)));
                    if let Ok(path) = pb.build() {
                        w.paint_path(path, string_col);
                    }
                    let hue = hues[(rank + b * 2) % hues.len()];
                    ellipse(w, point(px(bx), px(by)), 5.8 * s, 7.0 * s, hsla(hue, 0.88, if dark { 0.66 } else { 0.56 }, 0.94));
                    dot(w, point(px(bx - 1.8 * s), px(by - 2.2 * s)), 1.5 * s, hsla(0., 0., 1., 0.72));
                }
            }
        }
        GroupEventKind::CampfireStory => {
            let cx = ledge.cx(ev.anchor_x);
            let fy = ledge.ay0 - 2.0 * s;
            // Kayu bakar silang + api unggun berkedip hangat!
            w.paint_quad(fill(Bounds::new(point(px(cx - 10.0 * s), px(fy - 4.0 * s)), size(px(20.0 * s), px(4.5 * s))), hsla(0.07, 0.55, 0.30, 0.98)).corner_radii(px(2.0 * s)));
            let fl = 0.85 + 0.25 * (t * 12.0).sin().abs();
            poly(w, &[point(px(cx - 7.5 * s), px(fy - 3.0 * s)), point(px(cx + (t * 14.0).sin() * 2.0 * s), px(fy - 18.0 * s * fl)), point(px(cx + 7.5 * s), px(fy - 3.0 * s))], hsla(0.05, 0.96, 0.56, 0.94));
            poly(w, &[point(px(cx - 4.2 * s), px(fy - 3.0 * s)), point(px(cx), px(fy - 12.0 * s * fl)), point(px(cx + 4.2 * s), px(fy - 3.0 * s))], hsla(0.14, 0.98, 0.70, 0.96));
            // Bara kecil naik ke atas
            for k in 0..3 {
                let ep = (t * 0.9 + k as f32 * 0.33) % 1.0;
                dot(w, point(px(cx + (ep * 6.0 + k as f32).sin() * 6.0 * s), px(fy - 16.0 * s - ep * 22.0 * s)), 1.5 * s, hsla(0.10, 0.98, 0.72, (1.0 - ep) * 0.9));
            }
        }
        GroupEventKind::SnowballFight => {
            let cycle = (t * 1.4) % 1.0;
            let to_right = ((t * 1.4) as usize) % 2 == 0;
            let sx = ledge.cx(if to_right { 0.20 } else { 0.80 });
            let ex = ledge.cx(if to_right { 0.80 } else { 0.20 });
            if cycle <= 0.82 {
                let bp = cycle / 0.82;
                let bx = sx + (ex - sx) * bp;
                let by = ledge.ay0 - 18.0 * s - (bp * std::f32::consts::PI).sin() * 34.0 * s;
                dot(w, point(px(bx), px(by)), 4.6 * s, hsla(0.58, 0.28, 0.97, 0.98));
                dot(w, point(px(bx - 1.2 * s), px(by - 1.2 * s)), 1.5 * s, hsla(0., 0., 1., 0.9));
            } else {
                // SPLAT! Percikan salju putih!
                let sp = (cycle - 0.82) / 0.18;
                for k in 0..6 {
                    let ang = k as f32 * 1.047;
                    let d = (4.0 + sp * 14.0) * s;
                    dot(w, point(px(ex + ang.cos() * d), px(ledge.ay0 - 20.0 * s + ang.sin() * d)), 2.2 * s, hsla(0.56, 0.30, 0.98, 1.0 - sp));
                }
            }
        }
        GroupEventKind::JumpRopeTogether => {
            // Tali lompat panjang melengkung berputar di antara 2 pemutar!
            let lx = ledge.cx((ev.anchor_x - 0.17).clamp(0.06, 0.80)) + 8.0 * s;
            let rx = ledge.cx((ev.anchor_x + 0.17).clamp(0.20, 0.94)) - 8.0 * s;
            let hy = ledge.ay0 - 16.0 * s;
            let swing = (t * 5.2).sin();
            let mid_y = hy - swing * 24.0 * s;
            let col = if dark { hsla(0.13, 0.92, 0.72, 0.9) } else { hsla(0.04, 0.82, 0.48, 0.9) };
            let mut pb = PathBuilder::stroke(px(1.8 * s));
            pb.move_to(point(px(lx), px(hy)));
            pb.curve_to(point(px(rx), px(hy)), point(px((lx + rx) * 0.5), px(mid_y)));
            if let Ok(path) = pb.build() {
                w.paint_path(path, col);
            }
        }
        GroupEventKind::ComfortHug => {
            // Hati-hati hangat mengapung saat menghibur teman yang menangis
            let cx = ledge.cx(ev.anchor_x);
            let col = if dark { hsla(0.95, 0.90, 0.74, 0.92) } else { hsla(0.96, 0.86, 0.56, 0.92) };
            for k in 0..3 {
                let hp = (t * 0.7 + k as f32 * 0.33) % 1.0;
                let hx = cx + ((k as f32 - 1.0) * 14.0 + (hp * 5.0).sin() * 4.0) * s;
                let hy = ledge.ay0 - ledge.peek - 4.0 * s - hp * 24.0 * s;
                paint_mini_heart(w, hx, hy, 3.8 * s, hsla(col.h, col.s, col.l, (1.0 - hp) * 0.92));
            }
        }
        GroupEventKind::PaperPlaneFleet => {
            if p >= 0.22 {
                let fp = ((p - 0.22) / 0.78).clamp(0., 1.);
                let dir = if ev.dir_right { 1.0 } else { -1.0 };
                let hues = [0.56f32, 0.04, 0.13, 0.34, 0.86];
                for k in 0..ev.member_xs.len().min(5) {
                    let pp = (fp * 1.15 - k as f32 * 0.08).clamp(0., 1.);
                    let px_n = if ev.dir_right { 0.12 + pp * 0.80 } else { 0.88 - pp * 0.80 };
                    let x = ledge.cx(px_n);
                    let y = ledge.ay0 - ledge.peek - 6.0 * s - (pp * std::f32::consts::PI * 1.5 + k as f32).sin().abs() * 24.0 * s;
                    let col = hsla(hues[k % hues.len()], 0.86, if dark { 0.82 } else { 0.60 }, 0.96);
                    poly(
                        w,
                        &[
                            point(px(x + dir * 8.0 * s), px(y)),
                            point(px(x - dir * 7.0 * s), px(y - 4.5 * s)),
                            point(px(x - dir * 4.5 * s), px(y + 1.0 * s)),
                            point(px(x - dir * 7.0 * s), px(y + 4.5 * s)),
                        ],
                        col,
                    );
                }
            }
        }
        _ => extra::paint_overlay(ev, ledge, dark, w),
    }
}

fn paint_mini_heart(w: &mut Window, cx: f32, cy: f32, r: f32, col: Hsla) {
    dot(w, point(px(cx - r * 0.45), px(cy - r * 0.2)), r * 0.52, col);
    dot(w, point(px(cx + r * 0.45), px(cy - r * 0.2)), r * 0.52, col);
    poly(
        w,
        &[
            point(px(cx - r * 0.92), px(cy - r * 0.05)),
            point(px(cx + r * 0.92), px(cy - r * 0.05)),
            point(px(cx), px(cy + r * 0.95)),
        ],
        col,
    );
}
