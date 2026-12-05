//! Mesin kehidupan & 59 aktivitas maskot universal (9 aktivitas dasar + 50 aktivitas baru):
//! gerak/olahraga, kuliner/hobi, bermain/kreatif, teknologi/kerja, serta ekspresi/cuaca/fantasi.
//! Semua bekerja otomatis di atas tepi composer untuk seluruh 161 maskot.
use super::super::backdrop::{arc_stroke, dot, ellipse, poly, rnd};
use super::{MCtx, Mascot};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Pixels, Point, Window};

/// 59 variasi aktivitas hidup maskot di tepi atas composer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MascotActivity {
    // 9 aktivitas dasar
    Idle,
    Walk,
    Eat,
    Drink,
    Sleep,
    PlayBall,
    PlayButterfly,
    Vibe,
    Read,
    // A. Gerak & Olahraga (10)
    Jogging,
    JumpRope,
    Stretch,
    Yoga,
    Dance,
    Spin,
    Sneak,
    Hopscotch,
    Pushup,
    Skateboard,
    // B. Santai, Kuliner & Hobi Harian (10)
    SipBoba,
    EatRamen,
    EatIceCream,
    EatDonut,
    EatPopcorn,
    BrewCoffee,
    BakeCake,
    WaterPlant,
    Fishing,
    CampfireSnack,
    // C. Bermain & Kreatif (10)
    Paint,
    PlayGuitar,
    PlayDrum,
    BlowBubbles,
    FlyKite,
    PaperPlane,
    Juggle,
    Yoyo,
    Origami,
    BuildBlocks,
    // D. Teknologi, Kerja & Belajar (10)
    TypeLaptop,
    Gaming,
    TakePhoto,
    ListenHeadphones,
    WriteNote,
    UseMagnifier,
    ScienceLab,
    Stargaze,
    SolvePuzzle,
    CheckClock,
    // E. Ekspresi, Cuaca & Fantasi (10)
    Daydream,
    Yawn,
    Sneeze,
    Laugh,
    Cheer,
    WaveHello,
    MagicWand,
    Sunglasses,
    BalloonFloat,
    // F. Olahraga & hobi tambahan (8) + prop khusus event (1)
    LiftWeights,
    HulaHoop,
    Boxing,
    Basketball,
    Meditate,
    Sweep,
    Trumpet,
    Tennis,
    /// Memegang senjata portal — hanya dipakai di event kelompok portal, tidak diundi sebagai aktivitas solo.
    HoldPortalGun,
}

impl MascotActivity {
    pub const ALL: [MascotActivity; 67] = [
        Self::Idle,
        Self::Walk,
        Self::Eat,
        Self::Drink,
        Self::Sleep,
        Self::PlayBall,
        Self::PlayButterfly,
        Self::Vibe,
        Self::Read,
        Self::Jogging,
        Self::JumpRope,
        Self::Stretch,
        Self::Yoga,
        Self::Dance,
        Self::Spin,
        Self::Sneak,
        Self::Hopscotch,
        Self::Pushup,
        Self::Skateboard,
        Self::SipBoba,
        Self::EatRamen,
        Self::EatIceCream,
        Self::EatDonut,
        Self::EatPopcorn,
        Self::BrewCoffee,
        Self::BakeCake,
        Self::WaterPlant,
        Self::Fishing,
        Self::CampfireSnack,
        Self::Paint,
        Self::PlayGuitar,
        Self::PlayDrum,
        Self::BlowBubbles,
        Self::FlyKite,
        Self::PaperPlane,
        Self::Juggle,
        Self::Yoyo,
        Self::Origami,
        Self::BuildBlocks,
        Self::TypeLaptop,
        Self::Gaming,
        Self::TakePhoto,
        Self::ListenHeadphones,
        Self::WriteNote,
        Self::UseMagnifier,
        Self::ScienceLab,
        Self::Stargaze,
        Self::SolvePuzzle,
        Self::CheckClock,
        Self::Daydream,
        Self::Yawn,
        Self::Sneeze,
        Self::Laugh,
        Self::Cheer,
        Self::WaveHello,
        Self::MagicWand,
        Self::Sunglasses,
        Self::BalloonFloat,
        Self::LiftWeights,
        Self::HulaHoop,
        Self::Boxing,
        Self::Basketball,
        Self::Meditate,
        Self::Sweep,
        Self::Trumpet,
        Self::Tennis,
        Self::HoldPortalGun,
    ];

    /// Apakah aktivitas boleh diundi untuk maskot yang sedang sendiri (prop event-only tidak).
    pub fn solo_ok(self) -> bool {
        !matches!(self, Self::HoldPortalGun)
    }

    /// Apakah aktivitas ini berpindah posisi di sepanjang tepi atas composer.
    pub fn is_travel(self) -> bool {
        matches!(self, Self::Walk | Self::Jogging | Self::Sneak | Self::Hopscotch | Self::Skateboard)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EyeMode {
    Normal,
    Sleep,
    Happy,
    Look(f32, f32),
    /// Mata melebar terkejut / takjub (kaget diusili, lihat bola jatuh, nonton bintang).
    Surprised,
    /// Mata bersemangat / marah / geram dengan alis miring tajam ke dalam (`\` `/`).
    Fierce,
    /// Mata sedih murung dengan alis miring turun ke luar (`/` `\`).
    Sad,
    /// Mata berair / terpejam sedih sambil menangis (`>_<` / berkilau basah).
    Crying,
    /// Mata sayu mengantuk setengah tertutup.
    Sleepy,
    /// Mata menyipit tengil / usil percaya diri.
    Smug,
    /// Mata pusing berputar/lingkaran kecil.
    Dizzy,
    /// Mata berbinar-binar penuh semangat & kagum.
    Sparkle,
}

/// Suasana hati (mood) maskot — menentukan ekspresi mata, bahasa tubuh, dan efek visual di atas/sekitar kepala.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MascotMood {
    Neutral,
    Cheerful,
    Excited,
    Shy,
    Love,
    Sleepy,
    Sad,
    Crying,
    Angry,
    Furious,
    Surprised,
    Confused,
    Smug,
    Dizzy,
    /// Tertawa terbahak-bahak sampai keluar air mata.
    Laughing,
    /// Kesal/sebal (awan kusut di atas kepala).
    Annoyed,
    /// Takut/panik (keringat dingin & gemetar).
    Scared,
    /// Bangga (dada membusung, bintang emas).
    Proud,
    /// Bosan (titik-titik "…").
    Bored,
}

impl MascotMood {
    pub const ALL: [MascotMood; 19] = [
        Self::Neutral,
        Self::Cheerful,
        Self::Excited,
        Self::Shy,
        Self::Love,
        Self::Sleepy,
        Self::Sad,
        Self::Crying,
        Self::Angry,
        Self::Furious,
        Self::Surprised,
        Self::Confused,
        Self::Smug,
        Self::Dizzy,
        Self::Laughing,
        Self::Annoyed,
        Self::Scared,
        Self::Proud,
        Self::Bored,
    ];

    /// Ekspresi mata khas dari mood ini (dipakai saat aktivitas tidak memaksa mata tidur).
    pub fn eye_mode(self) -> Option<EyeMode> {
        match self {
            Self::Neutral => None,
            Self::Cheerful => Some(EyeMode::Happy),
            Self::Excited => Some(EyeMode::Sparkle),
            Self::Shy => Some(EyeMode::Happy),
            Self::Love => Some(EyeMode::Sparkle),
            Self::Sleepy => Some(EyeMode::Sleepy),
            Self::Sad => Some(EyeMode::Sad),
            Self::Crying => Some(EyeMode::Crying),
            Self::Angry | Self::Furious => Some(EyeMode::Fierce),
            Self::Surprised => Some(EyeMode::Surprised),
            Self::Confused => Some(EyeMode::Look(0.45, -0.35)),
            Self::Smug => Some(EyeMode::Smug),
            Self::Dizzy => Some(EyeMode::Dizzy),
            Self::Laughing => Some(EyeMode::Happy),
            Self::Annoyed => Some(EyeMode::Fierce),
            Self::Scared => Some(EyeMode::Surprised),
            Self::Proud => Some(EyeMode::Smug),
            Self::Bored => Some(EyeMode::Sleepy),
        }
    }

    /// Terapkan sentuhan bahasa tubuh & mata mood ke `pose` (halus, tidak merusak pose tidur/aksi penting).
    pub fn tint_pose(self, pose: &mut MascotPose, t: f32) {
        pose.mood = self;
        if matches!(pose.activity, MascotActivity::Sleep) || matches!(pose.eye_mode, EyeMode::Sleep) {
            return;
        }
        if let Some(em) = self.eye_mode() {
            if matches!(pose.eye_mode, EyeMode::Normal | EyeMode::Look(_, _)) {
                pose.eye_mode = em;
            }
        }
        match self {
            Self::Cheerful => {
                pose.dy -= 0.018 * (t * 6.0).sin().abs();
            }
            Self::Excited => {
                pose.dy -= 0.036 * (t * 9.5).sin().abs();
                pose.tilt += (t * 9.5).sin() * 0.04;
            }
            Self::Shy => {
                pose.tilt += (t * 3.0).sin() * 0.05;
                pose.dy += 0.012;
            }
            Self::Sad => {
                pose.dy += 0.032;
                pose.sy *= 0.96;
                pose.tilt += 0.035;
            }
            Self::Crying => {
                pose.dy += 0.035 + 0.012 * (t * 14.0).sin().abs();
                pose.tilt += (t * 16.0).sin() * 0.035;
            }
            Self::Angry => {
                pose.sx *= 1.03;
                pose.tilt += (t * 11.0).sin() * 0.045;
            }
            Self::Furious => {
                pose.sx *= 1.05;
                pose.sy *= 0.96;
                pose.dy -= 0.016 * (t * 18.0).sin().abs();
                pose.tilt += (t * 22.0).sin() * 0.06;
            }
            Self::Confused => {
                pose.tilt += 0.11;
            }
            Self::Dizzy => {
                pose.tilt += (t * 4.5).sin() * 0.14;
            }
            Self::Sleepy => {
                pose.dy += 0.02 + 0.01 * (t * 1.8).sin();
            }
            Self::Laughing => {
                let ha = (t * 13.0).sin().abs();
                pose.dy -= 0.04 * ha;
                pose.tilt += -0.06 + (t * 13.0).sin() * 0.05;
                pose.sy *= 1.0 + 0.03 * ha;
            }
            Self::Annoyed => {
                pose.sx *= 1.02;
                pose.dy -= 0.02 * (t * 7.0).sin().max(0.);
                pose.tilt += 0.03;
            }
            Self::Scared => {
                pose.tilt += (t * 34.0).sin() * 0.025;
                pose.sy *= 0.96;
                pose.dy += 0.015;
            }
            Self::Proud => {
                pose.tilt -= 0.06;
                pose.sy *= 1.03;
                pose.dy -= 0.01;
            }
            Self::Bored => {
                pose.dy += 0.025;
                pose.tilt += 0.06 + (t * 0.8).sin() * 0.02;
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diet {
    Snack,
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
    pub mood: MascotMood,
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
            mood: MascotMood::Neutral,
        }
    }
}

/// Mesin kehidupan maskot: mengatur perpindahan di sepanjang composer dan siklus acak 59 aktivitas.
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
        let start = 0.08 + rnd(seed, 193) * 0.84;
        Self::new_at(seed, start)
    }

    pub fn new_at(seed: u32, pos_x: f32) -> Self {
        let x = pos_x.clamp(0.04, 0.96);
        Self {
            pos_x: x,
            start_x: x,
            target_x: x,
            facing_left: x > 0.5,
            activity: MascotActivity::Idle,
            act_secs: 0.,
            duration: 1.2 + rnd(seed, 271) * 1.6,
            step: 0,
            seed,
            last_mascot: None,
        }
    }

    /// Sinkronkan posisi X ketika maskot baru kembali dari aktivitas kelompok ke mode solo.
    pub fn sync_pos(&mut self, pos_x: f32, facing_left: bool) {
        let x = pos_x.clamp(0.03, 0.97);
        self.pos_x = x;
        self.start_x = x;
        self.target_x = x;
        self.facing_left = facing_left;
    }

    /// Geser halus posisi (dipakai pemisah ruang pribadi agar maskot solo tidak saling menumpuk).
    pub fn nudge_pos(&mut self, dx: f32) {
        self.pos_x = (self.pos_x + dx).clamp(0.03, 0.97);
        self.start_x = (self.start_x + dx).clamp(0.03, 0.97);
        self.target_x = (self.target_x + dx).clamp(0.03, 0.97);
    }

    /// Paksa memilih aktivitas solo berikutnya segera (mis. sesaat setelah selesai event kelompok).
    pub fn finish_now(&mut self) {
        self.act_secs = self.duration;
    }

    /// Arahkan maskot solo langsung ke aktivitas tertentu (mis. ikut mengetik/fokus saat AI sibuk atau tidur saat lama diam).
    pub fn set_activity(&mut self, act: MascotActivity, dur: f32) {
        self.activity = act;
        self.act_secs = 0.;
        self.duration = dur.max(1.2);
        self.start_x = self.pos_x;
        self.target_x = self.pos_x;
    }

    pub fn facing_left(&self) -> bool {
        self.facing_left
    }

    fn pick_next(&mut self, mascot: Mascot) {
        self.step = self.step.wrapping_add(1);
        let id_hash = mascot.id().bytes().fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
        let h = self.seed.wrapping_add(self.step.wrapping_mul(131)).wrapping_add(id_hash);
        let r = rnd(h, 409);
        let r2 = rnd(h, 733);
        let r3 = rnd(h, 911);

        // Sering berpindah ke titik acak mana saja di sepanjang composer agar gerak terasa bebas & hidup;
        // selebihnya acak dari seluruh 59 aktivitas tanpa mengulang yang baru selesai.
        let mut next = if self.step == 1 || (!self.activity.is_travel() && (self.step % 3 == 0 || r3 < 0.22)) {
            let travels = [
                MascotActivity::Walk,
                MascotActivity::Skateboard,
                MascotActivity::Jogging,
                MascotActivity::Hopscotch,
                MascotActivity::Sneak,
            ];
            travels[((r * travels.len() as f32) as usize) % travels.len()]
        } else {
            let idx = ((r * MascotActivity::ALL.len() as f32) as usize) % MascotActivity::ALL.len();
            MascotActivity::ALL[idx]
        };
        if next == self.activity {
            let pos = MascotActivity::ALL.iter().position(|a| *a == next).unwrap_or(0);
            next = MascotActivity::ALL[(pos + 1 + (h as usize % 7)) % MascotActivity::ALL.len()];
        }
        if !next.solo_ok() {
            next = MascotActivity::Laugh;
        }

        self.activity = next;
        self.act_secs = 0.;

        if next.is_travel() {
            self.start_x = self.pos_x;
            // Titik tujuan benar-benar acak di sepanjang [0.04, 0.96] (bisa dekat, sedang, atau jauh ke ujung).
            let mut tx = 0.04 + r2 * 0.92;
            if (tx - self.pos_x).abs() < 0.14 {
                tx = (self.pos_x + if r3 < 0.5 { 0.24 + r2 * 0.35 } else { -(0.24 + r2 * 0.35) }).clamp(0.04, 0.96);
            }
            self.target_x = tx.clamp(0.04, 0.96);
            self.facing_left = self.target_x < self.start_x;
            let dist = (self.target_x - self.start_x).abs();
            let speed = match next {
                MascotActivity::Skateboard => 0.25,
                MascotActivity::Jogging => 0.21,
                MascotActivity::Hopscotch => 0.17,
                MascotActivity::Walk => 0.14,
                MascotActivity::Sneak => 0.09,
                _ => 0.14,
            };
            self.duration = (dist / speed).clamp(1.6, 5.8);
        } else {
            // Hadap acak natural (kecuali sangat dekat tepi agar prop depan tetap terlihat utuh)
            self.facing_left = if self.pos_x > 0.86 {
                true
            } else if self.pos_x < 0.14 {
                false
            } else {
                r3 < 0.5
            };
            self.duration = match next {
                MascotActivity::Idle => 2.2 + r2 * 1.8,
                MascotActivity::Sleep => 6.8 + r2 * 3.8,
                MascotActivity::Yawn | MascotActivity::Sneeze | MascotActivity::TakePhoto | MascotActivity::Stretch => 3.4 + r2 * 1.8,
                _ => 4.8 + r2 * 3.2,
            };
        }
    }

    /// Majukan jam kehidupan sebanyak `dt` detik; kembalikan `(pos_x ∈ 0..=1, MascotPose)`.
    pub fn advance(&mut self, dt: f32, mascot: Mascot, animate: bool) -> (f32, MascotPose) {
        if !animate {
            return (self.pos_x, MascotPose::idle());
        }
        if self.last_mascot != Some(mascot) {
            self.last_mascot = Some(mascot);
            self.act_secs = 0.;
            self.activity = MascotActivity::Idle;
            self.duration = 1.8;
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
            mood: MascotMood::Neutral,
        };
        let ease = p * p * (3.0 - 2.0 * p);

        match self.activity {
            MascotActivity::Walk => {
                self.pos_x = self.start_x + (self.target_x - self.start_x) * ease;
                let stride = (t * 7.8).sin();
                let hop = stride.abs();
                pose.dy = -0.055 * hop;
                pose.sx = 1.0 + 0.045 * (1.0 - hop) - 0.03 * hop;
                pose.sy = 1.0 - 0.045 * (1.0 - hop) + 0.04 * hop;
                pose.tilt = 0.045 * (0.6 + 0.4 * stride);
                pose.eye_mode = EyeMode::Look(0.8, 0.0);
            }
            MascotActivity::Jogging => {
                self.pos_x = self.start_x + (self.target_x - self.start_x) * ease;
                let stride = (t * 11.5).sin();
                let hop = stride.abs();
                pose.dy = -0.08 * hop;
                pose.sx = 1.0 + 0.05 * (1.0 - hop) - 0.04 * hop;
                pose.sy = 1.0 - 0.05 * (1.0 - hop) + 0.055 * hop;
                pose.tilt = 0.09 + 0.03 * stride;
                pose.eye_mode = EyeMode::Look(0.95, -0.05);
            }
            MascotActivity::Sneak => {
                self.pos_x = self.start_x + (self.target_x - self.start_x) * ease;
                let creep = (t * 4.5).sin().abs();
                pose.dy = 0.055 - 0.015 * creep;
                pose.sx = 1.07;
                pose.sy = 0.90;
                pose.tilt = 0.07;
                pose.eye_mode = EyeMode::Look(if (t * 1.4).sin() > 0. { 0.9 } else { -0.8 }, -0.1);
            }
            MascotActivity::Hopscotch => {
                self.pos_x = self.start_x + (self.target_x - self.start_x) * ease;
                let hop = (t * 5.6).sin().abs();
                pose.dy = -0.14 * hop.powf(0.8);
                pose.sx = 1.0 + 0.06 * (1.0 - hop) - 0.05 * hop;
                pose.sy = 1.0 - 0.06 * (1.0 - hop) + 0.08 * hop;
                pose.tilt = 0.05 * (t * 2.8).sin();
                pose.eye_mode = EyeMode::Happy;
            }
            MascotActivity::Skateboard => {
                self.pos_x = self.start_x + (self.target_x - self.start_x) * ease;
                let carve = (t * 3.8).sin();
                pose.dy = -0.055 - 0.015 * (t * 7.6).sin().abs();
                pose.tilt = 0.09 + 0.045 * carve;
                pose.eye_mode = EyeMode::Look(0.95, 0.0);
            }
            MascotActivity::JumpRope => {
                let phase = (t * 5.2).rem_euclid(std::f32::consts::TAU);
                let jump = (phase.sin()).max(0.0);
                pose.dy = -0.13 * jump;
                pose.sx = 1.0 + 0.05 * (1.0 - jump) - 0.04 * jump;
                pose.sy = 1.0 - 0.05 * (1.0 - jump) + 0.07 * jump;
                pose.eye_mode = EyeMode::Happy;
            }
            MascotActivity::Stretch => {
                let s_wave = (p * std::f32::consts::PI).sin();
                pose.dy = -0.05 * s_wave;
                pose.sx = 1.0 - 0.11 * s_wave;
                pose.sy = 1.0 + 0.16 * s_wave;
                pose.tilt = 0.04 * (t * 2.0).sin() * s_wave;
                pose.eye_mode = if s_wave > 0.45 { EyeMode::Happy } else { EyeMode::Normal };
            }
            MascotActivity::Yoga => {
                let lift = (t / 0.8).min(1.0) * ((self.duration - t) / 0.7).clamp(0.0, 1.0);
                pose.dy = -0.11 * lift - 0.025 * (t * 2.0).sin() * lift;
                pose.sy = 1.0 + 0.02 * (t * 1.4).sin();
                pose.eye_mode = if lift > 0.35 { EyeMode::Sleep } else { EyeMode::Normal };
            }
            MascotActivity::Dance => {
                let beat = (t * 6.4).sin();
                let bounce = (t * 12.8).sin().abs();
                pose.tilt = 0.11 * beat;
                pose.dy = -0.06 * bounce;
                pose.sx = 1.0 + 0.055 * (1.0 - bounce);
                pose.sy = 1.0 - 0.045 * (1.0 - bounce) + 0.055 * bounce;
                pose.eye_mode = EyeMode::Happy;
            }
            MascotActivity::Spin => {
                let turn = (t * 4.2).sin();
                pose.flip_x = turn < 0.0;
                pose.sx = turn.abs().max(0.28);
                pose.dy = -0.06 * (t * 8.4).sin().abs();
                pose.eye_mode = EyeMode::Happy;
            }
            MascotActivity::Pushup => {
                let rep = (t * 3.8).sin() * 0.5 + 0.5;
                pose.dy = 0.08 * rep;
                pose.sx = 1.0 + 0.08 * rep;
                pose.sy = 1.0 - 0.11 * rep;
                pose.tilt = 0.06;
                pose.eye_mode = if rep > 0.6 { EyeMode::Happy } else { EyeMode::Look(0.6, 0.5) };
            }
            MascotActivity::Eat
            | MascotActivity::EatRamen
            | MascotActivity::EatIceCream
            | MascotActivity::EatDonut
            | MascotActivity::EatPopcorn
            | MascotActivity::CampfireSnack => {
                let chew = (t * 6.5).sin() * 0.5 + 0.5;
                let happy_phase = (t * 0.9).sin() > 0.25;
                pose.munch = chew;
                pose.tilt = 0.055 + 0.025 * chew;
                pose.sx = 1.0 + 0.04 * chew;
                pose.sy = 1.0 - 0.04 * chew;
                pose.dy = 0.012 * chew;
                pose.eye_mode = if happy_phase { EyeMode::Happy } else { EyeMode::Look(0.75, 0.55) };
            }
            MascotActivity::Drink | MascotActivity::SipBoba | MascotActivity::BrewCoffee => {
                let sip = ((t * 1.5).sin()).max(0.0);
                pose.munch = sip * 0.55;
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
            MascotActivity::PlayBall | MascotActivity::Yoyo => {
                let bounce = (t * 4.4).sin().abs();
                pose.dy = -0.065 * bounce.powf(1.3);
                pose.sx = 1.0 + 0.04 * (1.0 - bounce);
                pose.sy = 1.0 - 0.04 * (1.0 - bounce) + 0.045 * bounce;
                pose.tilt = 0.035 * (t * 4.4).cos();
                pose.eye_mode = EyeMode::Look(0.85, 0.4 - bounce * 0.9);
            }
            MascotActivity::FlyKite if self.step % 3 == 0 && p > 0.6 => {
                // Momen lucu: tali layangan putus! Melongo lalu sedih melihat layangan terbang.
                pose.munch = 0.6;
                pose.dy = 0.03 - 0.06 * (t * 9.0).sin().abs() * (1.0 - (p - 0.6) / 0.4).max(0.);
                pose.tilt = -0.05;
                pose.eye_mode = if p < 0.72 { EyeMode::Surprised } else { EyeMode::Crying };
                pose.mood = MascotMood::Sad;
            }
            MascotActivity::PlayButterfly | MascotActivity::Juggle | MascotActivity::FlyKite | MascotActivity::PaperPlane => {
                let orbit = t * 2.2;
                let hop = (t * 3.8).sin().abs();
                pose.dy = -0.045 * hop * ((t * 1.3).sin().max(0.0));
                pose.tilt = 0.055 * orbit.cos();
                pose.eye_mode = EyeMode::Look(orbit.cos() * 0.85, -0.78);
            }
            MascotActivity::Vibe | MascotActivity::PlayGuitar | MascotActivity::PlayDrum | MascotActivity::ListenHeadphones => {
                let beat = (t * 5.0).sin();
                let bounce = (t * 10.0).sin().abs();
                pose.tilt = 0.08 * beat;
                pose.dy = -0.038 * bounce;
                pose.sx = 1.0 + 0.032 * (1.0 - bounce);
                pose.sy = 1.0 - 0.032 * (1.0 - bounce) + 0.035 * bounce;
                pose.eye_mode = if (t * 0.9).sin() > -0.25 { EyeMode::Happy } else { EyeMode::Normal };
            }
            MascotActivity::Read
            | MascotActivity::WriteNote
            | MascotActivity::Origami
            | MascotActivity::BuildBlocks
            | MascotActivity::SolvePuzzle
            | MascotActivity::BakeCake => {
                let nod = (t * 1.6).sin();
                pose.tilt = 0.05 + 0.015 * nod;
                pose.dy = 0.015;
                pose.eye_mode = EyeMode::Look(0.7, 0.68);
            }
            MascotActivity::TypeLaptop | MascotActivity::Gaming => {
                let tap = (t * 14.0).sin().abs();
                pose.tilt = 0.065 + 0.012 * (t * 7.0).sin();
                pose.dy = 0.01 - 0.015 * tap;
                pose.sx = 1.0 + 0.02 * tap;
                pose.sy = 1.0 - 0.02 * tap;
                pose.eye_mode = EyeMode::Look(0.85, 0.35);
            }
            MascotActivity::Paint | MascotActivity::WaterPlant | MascotActivity::ScienceLab | MascotActivity::MagicWand => {
                let wave = (t * 3.2).sin();
                pose.tilt = 0.045 + 0.035 * wave;
                pose.dy = -0.02 * wave.abs();
                pose.eye_mode = EyeMode::Look(0.8, -0.15 + 0.25 * wave);
            }
            MascotActivity::BlowBubbles | MascotActivity::Fishing => {
                let puff = (t * 1.8).sin();
                pose.tilt = 0.04 + 0.02 * puff;
                pose.sx = 1.0 + 0.03 * puff.max(0.);
                pose.eye_mode = EyeMode::Look(0.85, -0.35);
            }
            MascotActivity::TakePhoto | MascotActivity::UseMagnifier | MascotActivity::Stargaze | MascotActivity::CheckClock => {
                let focus = (t * 1.5).sin();
                pose.tilt = 0.05 + 0.02 * focus;
                pose.eye_mode = EyeMode::Look(0.85, if self.activity == MascotActivity::Stargaze { -0.8 } else { 0.1 });
            }
            MascotActivity::Daydream => {
                pose.tilt = -0.045 + 0.02 * (t * 1.1).sin();
                pose.sy = 1.0 + 0.02 * (t * 1.6).sin();
                pose.eye_mode = EyeMode::Look(0.45, -0.85);
            }
            MascotActivity::Yawn => {
                let yw = (p * std::f32::consts::PI).sin();
                pose.munch = yw * 0.95;
                pose.sy = 1.0 + 0.09 * yw;
                pose.sx = 1.0 - 0.05 * yw;
                pose.tilt = -0.05 * yw;
                pose.eye_mode = if yw > 0.3 { EyeMode::Sleep } else { EyeMode::Normal };
            }
            MascotActivity::Sneeze => {
                // Tarik napas mundur di p=0.25..0.55 lalu bersin melompat di p=0.58!
                if p < 0.55 {
                    let windup = ((p - 0.15) / 0.40).clamp(0., 1.);
                    pose.tilt = -0.11 * windup;
                    pose.sy = 1.0 + 0.08 * windup;
                    pose.sx = 1.0 - 0.05 * windup;
                    pose.eye_mode = EyeMode::Sleep;
                } else if p < 0.72 {
                    let burst = 1.0 - (p - 0.55) / 0.17;
                    pose.tilt = 0.15 * burst;
                    pose.dy = -0.09 * burst;
                    pose.sx = 1.0 + 0.11 * burst;
                    pose.sy = 1.0 - 0.08 * burst;
                    pose.munch = burst;
                    pose.eye_mode = EyeMode::Happy;
                } else {
                    pose.eye_mode = EyeMode::Normal;
                }
            }
            MascotActivity::Laugh | MascotActivity::Cheer | MascotActivity::WaveHello => {
                let bob = (t * 9.5).sin().abs();
                pose.dy = -0.075 * bob;
                pose.tilt = 0.06 * (t * 4.75).sin();
                pose.sx = 1.0 + 0.045 * (1.0 - bob);
                pose.sy = 1.0 - 0.045 * (1.0 - bob) + 0.05 * bob;
                pose.eye_mode = EyeMode::Happy;
            }
            MascotActivity::LiftWeights => {
                // Angkat barbel: jongkok menahan → dorong ke atas kepala → tahan → turun (siklus 2,2 d).
                let cyc = (t / 2.2).fract();
                let lift = if cyc < 0.35 { cyc / 0.35 } else if cyc < 0.7 { 1.0 } else { 1.0 - (cyc - 0.7) / 0.3 };
                let strain = (t * 30.0).sin() * 0.012 * (1.0 - lift);
                pose.sy = 0.90 + 0.12 * lift;
                pose.sx = 1.06 - 0.06 * lift;
                pose.dy = 0.03 * (1.0 - lift) - 0.03 * lift;
                pose.tilt = strain;
                pose.eye_mode = if lift > 0.9 { EyeMode::Sparkle } else { EyeMode::Fierce };
            }
            MascotActivity::HulaHoop => {
                let wig = (t * 9.0).sin();
                pose.sx = 1.0 + 0.04 * wig;
                pose.tilt = 0.07 * wig;
                pose.dy = -0.01 * wig.abs();
                pose.eye_mode = EyeMode::Happy;
            }
            MascotActivity::Boxing => {
                let jab = (t * 6.0).sin();
                pose.dy = -0.03 * (t * 12.0).sin().abs();
                pose.tilt = 0.08 * jab.max(0.);
                pose.sx = 1.0 + 0.04 * jab.max(0.);
                pose.eye_mode = EyeMode::Fierce;
            }
            MascotActivity::Basketball => {
                let dribble = (t * 6.2).sin().abs();
                pose.dy = -0.02 * dribble;
                pose.tilt = 0.05;
                pose.eye_mode = if p > 0.62 { EyeMode::Sparkle } else { EyeMode::Look(0.6, 0.6) };
            }
            MascotActivity::Meditate => {
                let rise = (t / 1.2).min(1.0) * ((self.duration - t) / 0.8).clamp(0., 1.);
                pose.dy = -0.10 * rise - 0.02 * (t * 1.6).sin() * rise;
                pose.sy = 1.0 + 0.02 * (t * 1.1).sin();
                pose.eye_mode = EyeMode::Sleep;
            }
            MascotActivity::Sweep => {
                let sw = (t * 3.4).sin();
                pose.tilt = 0.08 * sw;
                pose.dy = 0.01;
                pose.eye_mode = EyeMode::Look(0.7, 0.8);
            }
            MascotActivity::Trumpet => {
                let blow = (t * 4.0).sin().abs();
                pose.sx = 1.0 + 0.06 * blow;
                pose.tilt = -0.06 - 0.03 * blow;
                pose.munch = 0.3;
                pose.eye_mode = EyeMode::Sleep;
            }
            MascotActivity::Tennis => {
                let hit = (t * 3.2).sin();
                pose.tilt = 0.06 * hit;
                pose.dy = -0.02 * hit.abs();
                pose.eye_mode = EyeMode::Look(0.5, -0.8);
            }
            MascotActivity::HoldPortalGun => {
                pose.tilt = 0.03 * (t * 2.0).sin();
                pose.eye_mode = EyeMode::Smug;
            }
            MascotActivity::Sunglasses => {
                let cool = (t * 2.2).sin();
                pose.tilt = 0.05 * cool;
                pose.dy = -0.02 * cool.abs();
                pose.eye_mode = EyeMode::Normal;
            }
            MascotActivity::BalloonFloat => {
                let lift = (t / 0.9).min(1.0) * ((self.duration - t) / 0.8).clamp(0.0, 1.0);
                pose.dy = -0.16 * lift - 0.03 * (t * 2.1).sin() * lift;
                pose.tilt = 0.055 * (t * 1.5).cos() * lift;
                pose.eye_mode = EyeMode::Happy;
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

fn stroke_line(w: &mut Window, a: Point<Pixels>, b: Point<Pixels>, width: f32, col: Hsla) {
    let mut pb = PathBuilder::stroke(px(width));
    pb.move_to(a);
    pb.line_to(b);
    if let Ok(path) = pb.build() {
        w.paint_path(path, col);
    }
}

fn mini_heart(w: &mut Window, pt: Point<Pixels>, hr: f32, col: Hsla) {
    dot(w, point(pt.x - px(hr * 0.55), pt.y), hr * 0.65, col);
    dot(w, point(pt.x + px(hr * 0.55), pt.y), hr * 0.65, col);
    poly(
        w,
        &[
            point(pt.x - px(hr * 1.15), pt.y + px(hr * 0.2)),
            point(pt.x + px(hr * 1.15), pt.y + px(hr * 0.2)),
            point(pt.x, pt.y + px(hr * 1.4)),
        ],
        col,
    );
}

fn mini_note(w: &mut Window, pt: Point<Pixels>, s: f32, col: Hsla) {
    ellipse(w, pt, s * 0.042, s * 0.032, col);
    let mut pb = PathBuilder::stroke(px(1.6));
    pb.move_to(point(pt.x + px(s * 0.034), pt.y));
    pb.line_to(point(pt.x + px(s * 0.034), pt.y - px(s * 0.14)));
    pb.line_to(point(pt.x + px(s * 0.10), pt.y - px(s * 0.10)));
    if let Ok(path) = pb.build() {
        w.paint_path(path, col);
    }
}

fn mini_sparkle(w: &mut Window, pt: Point<Pixels>, r: f32, col: Hsla) {
    let ir = r * 0.28;
    poly(
        w,
        &[
            point(pt.x, pt.y - px(r)),
            point(pt.x + px(ir), pt.y - px(ir)),
            point(pt.x + px(r), pt.y),
            point(pt.x + px(ir), pt.y + px(ir)),
            point(pt.x, pt.y + px(r)),
            point(pt.x - px(ir), pt.y + px(ir)),
            point(pt.x - px(r), pt.y),
            point(pt.x - px(ir), pt.y - px(ir)),
        ],
        col,
    );
}

fn mini_steam(w: &mut Window, m: &MCtx, bx: f32, by: f32, t: f32, count: u32) {
    for i in 0..count {
        let ph = (t * 0.85 + i as f32 / count.max(1) as f32).rem_euclid(1.0);
        let sx_f = bx + 0.025 * (t * 3.0 + i as f32 * 2.).sin();
        let sy_f = by - ph * 0.26;
        dot(w, m.raw(sx_f, sy_f), m.s * (0.022 + ph * 0.022), hsla(0., 0., if m.dark { 0.95 } else { 0.55 }, (1. - ph) * 0.48));
    }
}

/// Gambar properti & partikel untuk seluruh 59 aktivitas hidup maskot.
pub(super) fn paint_activity_overlay(kind: Mascot, m: &MCtx, w: &mut Window) {
    let t = m.pose.act_secs;
    let p = m.pose.progress;
    let d = m.facing_sign();
    let s = m.s;
    let front_x = 0.5 + d * 0.36;
    let ledge_y = 0.61;

    match m.pose.activity {
        MascotActivity::Walk | MascotActivity::Hopscotch => {
            let dust_c = hsla(0.1, 0.15, if m.dark { 0.85 } else { 0.45 }, 1.);
            for i in 0..3u32 {
                let ph = (t * 2.2 + i as f32 * 0.33).rem_euclid(1.0);
                dot(w, m.raw(0.5 - d * (0.24 + ph * 0.24), 0.64 - ph * 0.10), s * (0.028 + ph * 0.025), Hsla { a: (1.0 - ph) * 0.42, ..dust_c });
            }
        }
        MascotActivity::Jogging => {
            // Garis angin cepat + tetes keringat olahraga
            let wind = hsla(0.56, 0.45, if m.dark { 0.85 } else { 0.45 }, 0.55);
            for j in 0..2 {
                let ph = (t * 3.5 + j as f32 * 0.5).rem_euclid(1.0);
                let y = 0.36 + j as f32 * 0.14;
                stroke_line(w, m.raw(0.5 - d * (0.28 + ph * 0.16), y), m.raw(0.5 - d * (0.42 + ph * 0.16), y), 1.5, Hsla { a: (1. - ph) * 0.6, ..wind });
            }
            let sw_ph = (t * 2.4).rem_euclid(1.0);
            dot(w, m.raw(0.5 - d * (0.18 + sw_ph * 0.10), 0.24 + sw_ph * 0.12), s * 0.024, hsla(0.55, 0.88, 0.72, (1. - sw_ph) * 0.85));
        }
        MascotActivity::Sneak => {
            // Tanda seru/intip samar di atas kepala saat mengendap-endap
            let col = hsla(0.13, 0.85, if m.dark { 0.82 } else { 0.45 }, 0.65);
            for i in 0..3 {
                let ph = (t * 1.4 + i as f32 * 0.33).rem_euclid(1.0);
                dot(w, m.raw(0.5 - d * (0.20 + i as f32 * 0.08), 0.63), s * 0.016, Hsla { a: (1. - ph) * 0.45, ..col });
            }
        }
        MascotActivity::Skateboard => {
            // Papan skateboard + 2 roda berputar tepat di tepi composer + garis angin cepat
            let deck_c = hsla(0.02, 0.84, 0.56, 0.96);
            let wheel_c = hsla(0.14, 0.92, 0.62, 0.96);
            let bc = m.raw(0.5, 0.61);
            let db = Bounds::new(point(bc.x - px(s * 0.34), bc.y - px(s * 0.035)), size(px(s * 0.68), px(s * 0.055)));
            w.paint_quad(fill(db, deck_c).corner_radii(px(3.)));
            for ox in [-0.20f32, 0.20f32] {
                dot(w, point(bc.x + px(s * ox), bc.y + px(s * 0.032)), s * 0.042, wheel_c);
                dot(w, point(bc.x + px(s * ox), bc.y + px(s * 0.032)), s * 0.018, hsla(0., 0., 0.15, 0.9));
            }
            stroke_line(w, m.raw(0.5 - d * 0.38, 0.52), m.raw(0.5 - d * 0.56, 0.52), 1.6, hsla(0.55, 0.5, 0.85, 0.55));
        }
        MascotActivity::JumpRope => {
            // Tali lompat melengkung melewati atas & bawah maskot sinkron dengan lompatan
            let phase = (t * 5.2).rem_euclid(std::f32::consts::TAU);
            let rope_y = 0.56 - 0.58 * phase.sin();
            let col = hsla(0.92, 0.82, if m.dark { 0.72 } else { 0.52 }, 0.88);
            let mut pb = PathBuilder::stroke(px(1.8));
            pb.move_to(m.raw(0.18, 0.56));
            pb.curve_to(m.raw(0.82, 0.56), m.raw(0.5, rope_y));
            if let Ok(path) = pb.build() {
                w.paint_path(path, col);
            }
        }
        MascotActivity::Stretch => {
            let sw = (p * std::f32::consts::PI).sin();
            if sw > 0.2 {
                let col = hsla(0.14, 0.94, 0.72, sw * 0.85);
                mini_sparkle(w, m.raw(0.24, 0.14), s * 0.07 * sw, col);
                mini_sparkle(w, m.raw(0.76, 0.12), s * 0.06 * sw, col);
            }
        }
        MascotActivity::Yoga => {
            let lift = (t / 0.8).min(1.0) * ((1.0 - p) * 5.0).clamp(0.0, 1.0);
            let aura = hsla(0.78, 0.72, if m.dark { 0.76 } else { 0.54 }, 0.45 * lift);
            arc_stroke(w, m.raw(0.5, 0.62), s * 0.34, s * 0.08, 0., std::f32::consts::TAU, 0., 1.6, aura);
            mini_sparkle(w, m.raw(0.5 + 0.32 * (t * 1.6).cos(), 0.22 + 0.08 * (t * 2.2).sin()), s * 0.055 * lift, hsla(0.48, 0.85, 0.76, 0.85 * lift));
        }
        MascotActivity::Dance => {
            for i in 0..4u32 {
                let ph = (t * 1.1 + i as f32 * 0.25).rem_euclid(1.0);
                let col = hsla((i as f32 * 0.23 + t * 0.2).rem_euclid(1.0), 0.9, 0.68, (1. - ph) * 0.9);
                let pt = m.raw(0.2 + i as f32 * 0.2, 0.14 - ph * 0.32);
                mini_sparkle(w, pt, s * 0.065, col);
            }
        }
        MascotActivity::Spin => {
            let col = hsla(0.13, 0.94, 0.68, 0.88);
            for i in 0..3u32 {
                let a = t * 5.0 + i as f32 * std::f32::consts::TAU / 3.0;
                let pt = m.raw(0.5 + 0.28 * a.cos(), 0.10 + 0.07 * a.sin());
                mini_sparkle(w, pt, s * 0.055, col);
            }
        }
        MascotActivity::Pushup => {
            let ph = (t * 2.2).rem_euclid(1.0);
            let drop_c = hsla(0.55, 0.9, 0.72, (1. - ph) * 0.85);
            dot(w, m.raw(0.5 + d * (0.24 + ph * 0.08), 0.28 - ph * 0.10 + ph * ph * 0.18), s * 0.025, drop_c);
        }
        MascotActivity::Eat => {
            let chew_bob = 0.015 * (t * 6.5).sin().abs();
            let fc = m.raw(front_x, ledge_y - chew_bob);
            paint_food(kind.diet(), fc, s, m.dark, w);
            let crumb = hsla(0.10, 0.72, 0.62, 1.);
            for i in 0..3u32 {
                let ph = (t * 2.4 + i as f32 * 0.35).rem_euclid(1.0);
                dot(w, m.raw(0.5 + d * (0.14 + ph * 0.14) + (i as f32 - 1.) * 0.03, 0.52 + ph * 0.14), s * 0.016, Hsla { a: (1.0 - ph) * 0.75, ..crumb });
            }
        }
        MascotActivity::Drink => {
            let sip_lift = ((t * 1.5).sin()).max(0.0) * 0.055;
            let cup_x = front_x - d * sip_lift * 0.6;
            let cup_y = ledge_y - 0.03 - sip_lift;
            let cc = m.raw(cup_x, cup_y);
            let cup_c = if m.dark { hsla(0.56, 0.55, 0.72, 0.96) } else { hsla(0.05, 0.68, 0.58, 0.96) };
            let b = Bounds::new(point(cc.x - px(s * 0.085), cc.y - px(s * 0.10)), size(px(s * 0.17), px(s * 0.18)));
            w.paint_quad(fill(b, cup_c).corner_radii(px(3.5)));
            let rim = Bounds::new(point(cc.x - px(s * 0.095), cc.y - px(s * 0.115)), size(px(s * 0.19), px(s * 0.035)));
            w.paint_quad(fill(rim, hsla(0., 0., 0.96, 0.96)).corner_radii(px(2.)));
            stroke_line(w, point(cc.x, cc.y - px(s * 0.11)), point(cc.x - px(d * s * 0.06), cc.y - px(s * 0.21)), 1.8, hsla(0.95, 0.78, 0.68, 0.95));
            mini_steam(w, m, cup_x, cup_y - 0.14, t, 2);
        }
        MascotActivity::SipBoba => {
            let sip = ((t * 1.6).sin()).max(0.0) * 0.05;
            let cx = front_x - d * sip * 0.5;
            let cy = ledge_y - 0.04 - sip;
            let cc = m.raw(cx, cy);
            let b = Bounds::new(point(cc.x - px(s * 0.08), cc.y - px(s * 0.11)), size(px(s * 0.16), px(s * 0.20)));
            w.paint_quad(fill(b, hsla(0.09, 0.45, 0.80, 0.96)).corner_radii(px(3.)));
            // Mutiara boba hitam di dasar gelas + sedotan besar
            for ox in [-0.04f32, 0.0, 0.04] {
                dot(w, point(cc.x + px(s * ox), cc.y + px(s * 0.055)), s * 0.022, hsla(0.06, 0.3, 0.12, 0.96));
            }
            stroke_line(w, point(cc.x, cc.y - px(s * 0.10)), point(cc.x - px(d * s * 0.05), cc.y - px(s * 0.23)), 3.2, hsla(0.96, 0.72, 0.66, 0.96));
        }
        MascotActivity::EatRamen => {
            let cc = m.raw(front_x, ledge_y - 0.01);
            // Mangkuk ramen merah + mie kuning + sumpit naik-turun + uap
            ellipse(w, point(cc.x, cc.y + px(s * 0.02)), s * 0.13, s * 0.085, hsla(0.01, 0.76, 0.48, 0.98));
            ellipse(w, point(cc.x, cc.y - px(s * 0.025)), s * 0.11, s * 0.04, hsla(0.13, 0.88, 0.68, 0.98));
            let lift = 0.05 * (t * 4.5).sin().abs();
            stroke_line(w, m.raw(front_x, ledge_y - 0.04 - lift), m.raw(front_x + d * 0.14, ledge_y - 0.18 - lift), 1.6, hsla(0.08, 0.55, 0.44, 0.96));
            stroke_line(w, m.raw(front_x - d * 0.03, ledge_y - 0.04 - lift), m.raw(front_x + d * 0.11, ledge_y - 0.20 - lift), 1.6, hsla(0.08, 0.55, 0.44, 0.96));
            mini_steam(w, m, front_x, ledge_y - 0.12, t, 2);
        }
        MascotActivity::EatIceCream => {
            let bob = 0.02 * (t * 5.0).sin().abs();
            let cc = m.raw(front_x, ledge_y - 0.04 - bob);
            poly(w, &[point(cc.x - px(s * 0.065), cc.y), point(cc.x + px(s * 0.065), cc.y), point(cc.x, cc.y + px(s * 0.14))], hsla(0.09, 0.65, 0.58, 0.98));
            dot(w, point(cc.x, cc.y - px(s * 0.04)), s * 0.072, hsla(0.95, 0.82, 0.74, 0.98));
            dot(w, point(cc.x, cc.y - px(s * 0.115)), s * 0.058, hsla(0.48, 0.68, 0.74, 0.98));
        }
        MascotActivity::EatDonut => {
            let bob = 0.02 * (t * 6.0).sin().abs();
            let cc = m.raw(front_x, ledge_y - 0.03 - bob);
            dot(w, cc, s * 0.095, hsla(0.09, 0.72, 0.62, 0.98));
            dot(w, cc, s * 0.082, hsla(0.94, 0.82, 0.70, 0.98));
            dot(w, cc, s * 0.032, hsla(0.08, 0.3, if m.dark { 0.14 } else { 0.92 }, 0.95));
            for (ox, oy, h) in [(-0.045f32, -0.03f32, 0.14f32), (0.045, -0.02, 0.55), (0.0, 0.05, 0.35)] {
                dot(w, point(cc.x + px(s * ox), cc.y + px(s * oy)), s * 0.014, hsla(h, 0.92, 0.64, 0.98));
            }
        }
        MascotActivity::EatPopcorn => {
            let cc = m.raw(front_x, ledge_y - 0.02);
            let box_b = Bounds::new(point(cc.x - px(s * 0.085), cc.y - px(s * 0.09)), size(px(s * 0.17), px(s * 0.17)));
            w.paint_quad(fill(box_b, hsla(0.0, 0.84, 0.54, 0.98)).corner_radii(px(2.5)));
            let st = Bounds::new(point(cc.x - px(s * 0.028), cc.y - px(s * 0.09)), size(px(s * 0.056), px(s * 0.17)));
            w.paint_quad(fill(st, hsla(0., 0., 0.97, 0.98)));
            for ox in [-0.055f32, 0.0, 0.055] {
                dot(w, point(cc.x + px(s * ox), cc.y - px(s * 0.11)), s * 0.038, hsla(0.13, 0.78, 0.88, 0.98));
            }
            let pop_ph = (t * 2.5).rem_euclid(1.0);
            dot(w, m.raw(front_x - d * pop_ph * 0.12, ledge_y - 0.14 - (pop_ph * std::f32::consts::PI).sin() * 0.12), s * 0.026, hsla(0.13, 0.85, 0.90, 0.95));
        }
        MascotActivity::BrewCoffee => {
            let cc = m.raw(front_x, ledge_y - 0.02);
            let pot = Bounds::new(point(cc.x - px(s * 0.09), cc.y - px(s * 0.11)), size(px(s * 0.18), px(s * 0.18)));
            w.paint_quad(fill(pot, hsla(0.06, 0.45, 0.28, 0.96)).corner_radii(px(4.)));
            stroke_line(w, point(cc.x - px(d * s * 0.09), cc.y - px(s * 0.04)), point(cc.x - px(d * s * 0.16), cc.y - px(s * 0.10)), 2.2, hsla(0.06, 0.4, 0.36, 0.96));
            mini_steam(w, m, front_x, ledge_y - 0.14, t, 3);
        }
        MascotActivity::BakeCake => {
            let cc = m.raw(front_x, ledge_y - 0.02);
            let b = Bounds::new(point(cc.x - px(s * 0.10), cc.y - px(s * 0.07)), size(px(s * 0.20), px(s * 0.14)));
            w.paint_quad(fill(b, hsla(0.11, 0.62, 0.82, 0.98)).corner_radii(px(3.)));
            let top = Bounds::new(point(cc.x - px(s * 0.105), cc.y - px(s * 0.085)), size(px(s * 0.21), px(s * 0.045)));
            w.paint_quad(fill(top, hsla(0.96, 0.78, 0.82, 0.98)).corner_radii(px(3.)));
            dot(w, point(cc.x, cc.y - px(s * 0.11)), s * 0.032, hsla(0.99, 0.88, 0.52, 0.98));
            mini_sparkle(w, m.raw(front_x, ledge_y - 0.22 - 0.03 * (t * 3.).sin()), s * 0.05, hsla(0.13, 0.95, 0.70, 0.9));
        }
        MascotActivity::WaterPlant => {
            let pot_c = m.raw(front_x + d * 0.06, ledge_y);
            poly(w, &[point(pot_c.x - px(s * 0.07), pot_c.y - px(s * 0.06)), point(pot_c.x + px(s * 0.07), pot_c.y - px(s * 0.06)), point(pot_c.x + px(s * 0.05), pot_c.y + px(s * 0.06)), point(pot_c.x - px(s * 0.05), pot_c.y + px(s * 0.06))], hsla(0.05, 0.62, 0.50, 0.98));
            let grow = 0.5 + 0.5 * p;
            stroke_line(w, point(pot_c.x, pot_c.y - px(s * 0.06)), point(pot_c.x, pot_c.y - px(s * (0.12 + 0.08 * grow))), 2.2, hsla(0.34, 0.7, 0.45, 0.98));
            dot(w, point(pot_c.x, pot_c.y - px(s * (0.13 + 0.08 * grow))), s * 0.048 * grow, hsla(0.95, 0.86, 0.66, 0.98));
            // Tetes air jatuh ke pot
            for i in 0..2u32 {
                let ph = (t * 2.8 + i as f32 * 0.5).rem_euclid(1.0);
                dot(w, m.raw(front_x + d * 0.04, ledge_y - 0.24 + ph * 0.16), s * 0.018, hsla(0.56, 0.9, 0.72, (1. - ph) * 0.9));
            }
        }
        MascotActivity::Fishing => {
            let rod_tip = m.raw(0.5 + d * 0.48, 0.14 + 0.025 * (t * 2.2).sin());
            stroke_line(w, m.raw(0.5 + d * 0.16, 0.52), rod_tip, 1.8, hsla(0.08, 0.55, 0.46, 0.96));
            let bob_y = 0.56 + 0.04 * (t * 2.6).sin();
            stroke_line(w, rod_tip, m.raw(0.5 + d * 0.48, bob_y), 1.0, hsla(0., 0., 0.85, 0.75));
            dot(w, m.raw(0.5 + d * 0.48, bob_y), s * 0.036, hsla(0.0, 0.9, 0.58, 0.96));
        }
        MascotActivity::CampfireSnack => {
            let fc = m.raw(front_x + d * 0.05, ledge_y + 0.01);
            let fl = 0.85 + 0.15 * (t * 8.0).sin();
            poly(w, &[point(fc.x - px(s * 0.08), fc.y + px(s * 0.04)), point(fc.x, fc.y - px(s * 0.13 * fl)), point(fc.x + px(s * 0.08), fc.y + px(s * 0.04))], hsla(0.06, 0.95, 0.56, 0.95));
            poly(w, &[point(fc.x - px(s * 0.04), fc.y + px(s * 0.04)), point(fc.x, fc.y - px(s * 0.08 * fl)), point(fc.x + px(s * 0.04), fc.y + px(s * 0.04))], hsla(0.14, 0.96, 0.72, 0.95));
            // Tusuk marshmallow
            let tip = m.raw(front_x + d * 0.04, ledge_y - 0.11);
            stroke_line(w, m.raw(0.5 + d * 0.16, 0.52), tip, 1.4, hsla(0.08, 0.45, 0.52, 0.95));
            dot(w, tip, s * 0.036, hsla(0.10, 0.25, 0.96, 0.98));
        }
        MascotActivity::Paint => {
            let ec = m.raw(front_x + d * 0.04, ledge_y - 0.05);
            let cv = Bounds::new(point(ec.x - px(s * 0.10), ec.y - px(s * 0.11)), size(px(s * 0.20), px(s * 0.19)));
            w.paint_quad(fill(cv, hsla(0.12, 0.25, 0.96, 0.96)).corner_radii(px(2.)).border_widths(px(1.5)).border_color(hsla(0.08, 0.45, 0.45, 0.95)));
            dot(w, point(ec.x - px(s * 0.03), ec.y - px(s * 0.03)), s * 0.035, hsla(0.95, 0.85, 0.62, 0.9));
            dot(w, point(ec.x + px(s * 0.04), ec.y + px(s * 0.01)), s * 0.032, hsla(0.56, 0.85, 0.62, 0.9));
            let br_y = ledge_y - 0.07 + 0.05 * (t * 5.0).sin();
            stroke_line(w, m.raw(0.5 + d * 0.18, 0.54), m.raw(front_x, br_y), 2.0, hsla(0.07, 0.6, 0.42, 0.96));
        }
        MascotActivity::PlayGuitar => {
            let gc = m.raw(0.5 + d * 0.14, 0.55);
            ellipse(w, gc, s * 0.11, s * 0.085, hsla(0.07, 0.76, 0.50, 0.98));
            dot(w, gc, s * 0.032, hsla(0.07, 0.4, 0.22, 0.98));
            stroke_line(w, gc, m.raw(0.5 + d * 0.36, 0.42), 3.0, hsla(0.08, 0.55, 0.36, 0.98));
            let ph = (t * 0.9).rem_euclid(1.0);
            mini_note(w, m.raw(0.5 + d * (0.28 + ph * 0.18), 0.26 - ph * 0.34), s, hsla(0.11, 0.94, 0.66, (1. - ph) * 0.95));
        }
        MascotActivity::PlayDrum => {
            let dc = m.raw(front_x, ledge_y - 0.01);
            let b = Bounds::new(point(dc.x - px(s * 0.11), dc.y - px(s * 0.07)), size(px(s * 0.22), px(s * 0.14)));
            w.paint_quad(fill(b, hsla(0.01, 0.84, 0.52, 0.98)).corner_radii(px(3.)));
            ellipse(w, point(dc.x, dc.y - px(s * 0.07)), s * 0.11, s * 0.032, hsla(0.12, 0.25, 0.95, 0.98));
            let beat = (t * 10.0).sin();
            stroke_line(w, m.raw(0.5 + d * 0.18, 0.48), m.raw(front_x - d * 0.03, ledge_y - 0.09 - beat.max(0.) * 0.06), 1.6, hsla(0.10, 0.6, 0.72, 0.98));
            stroke_line(w, m.raw(0.5 + d * 0.22, 0.48), m.raw(front_x + d * 0.04, ledge_y - 0.09 - (-beat).max(0.) * 0.06), 1.6, hsla(0.10, 0.6, 0.72, 0.98));
        }
        MascotActivity::BlowBubbles => {
            for i in 0..4u32 {
                let ph = (t * 0.55 + i as f32 * 0.25).rem_euclid(1.0);
                let bx = 0.5 + d * (0.22 + ph * 0.40) + 0.03 * (ph * 6.28 + i as f32).sin();
                let by = 0.46 - ph * 0.54;
                let r = s * (0.04 + ph * 0.045);
                let bc = m.raw(bx, by);
                let bb = Bounds::new(point(bc.x - px(r), bc.y - px(r)), size(px(r * 2.), px(r * 2.)));
                let col = hsla((0.52 + i as f32 * 0.12).rem_euclid(1.0), 0.78, 0.80, (1. - ph) * 0.85);
                w.paint_quad(fill(bb, Hsla { a: col.a * 0.16, ..col }).corner_radii(px(r)).border_widths(px(1.3)).border_color(col));
                dot(w, point(bc.x - px(r * 0.35), bc.y - px(r * 0.35)), r * 0.2, hsla(0., 0., 1., (1. - ph) * 0.8));
            }
        }
        MascotActivity::FlyKite => {
            // `munch > 0.5` = tali layangan putus (diset `MascotLife`): layangan terbang menjauh & memudar.
            let snapped = m.pose.munch > 0.5;
            let age = if snapped { ((p - 0.6) / 0.4).clamp(0., 1.) } else { 0. };
            let kx = 0.5 + d * (0.44 + age * 0.9) + 0.07 * (t * 1.9).sin();
            let ky = -0.14 - age * 0.7 + 0.06 * (t * 2.7).cos();
            let kc = m.raw(kx, ky);
            let fade = 1.0 - age;
            let string_c = hsla(0., 0., if m.dark { 0.85 } else { 0.35 }, 0.7);
            if snapped {
                // Sisa tali menjuntai dari tangan + potongan tali ikut terbang bersama layangan.
                stroke_line(w, m.raw(0.5 + d * 0.18, 0.50), m.raw(0.5 + d * 0.30, 0.30 + 0.04 * (t * 5.0).sin()), 1.1, string_c);
                stroke_line(w, kc, m.raw(kx - d * 0.12, ky + 0.22), 1.0, Hsla { a: 0.6 * fade, ..string_c });
                if fade < 0.05 {
                    return;
                }
                poly(w, &[point(kc.x, kc.y - px(s * 0.11)), point(kc.x + px(s * 0.085), kc.y), point(kc.x, kc.y + px(s * 0.12)), point(kc.x - px(s * 0.085), kc.y)], hsla(0.02, 0.88, 0.58, 0.96 * fade));
                return;
            }
            stroke_line(w, m.raw(0.5 + d * 0.18, 0.50), kc, 1.1, string_c);
            poly(w, &[point(kc.x, kc.y - px(s * 0.11)), point(kc.x + px(s * 0.085), kc.y), point(kc.x, kc.y + px(s * 0.12)), point(kc.x - px(s * 0.085), kc.y)], hsla(0.02, 0.88, 0.58, 0.96));
            poly(w, &[point(kc.x, kc.y - px(s * 0.11)), point(kc.x + px(s * 0.085), kc.y), point(kc.x, kc.y)], hsla(0.14, 0.94, 0.64, 0.96));
        }
        MascotActivity::PaperPlane => {
            let ph = (t * 0.45).rem_euclid(1.0);
            let px_f = 0.5 + d * (-0.15 + ph * 0.95);
            let py_f = 0.20 - (ph * std::f32::consts::PI).sin() * 0.32;
            let pc = m.raw(px_f, py_f);
            let fade = (ph * 5.).min(1.) * ((1. - ph) * 4.).min(1.);
            poly(w, &[point(pc.x + px(d * s * 0.11), pc.y), point(pc.x - px(d * s * 0.09), pc.y - px(s * 0.06)), point(pc.x - px(d * s * 0.06), pc.y + px(s * 0.05))], hsla(0., 0., 0.96, 0.94 * fade));
        }
        MascotActivity::Juggle => {
            let hues = [0.02f32, 0.14, 0.56];
            for (i, hue) in hues.into_iter().enumerate() {
                let a = t * 4.8 + i as f32 * std::f32::consts::TAU / 3.0;
                let pt = m.raw(0.5 + 0.34 * a.cos(), 0.24 - 0.30 * a.sin().abs());
                dot(w, pt, s * 0.055, hsla(hue, 0.90, 0.60, 0.96));
            }
        }
        MascotActivity::Yoyo => {
            let drop = (t * 4.4).sin().abs();
            let y_end = 0.36 + drop * 0.25;
            stroke_line(w, m.raw(front_x, 0.34), m.raw(front_x, y_end), 1.2, hsla(0., 0., 0.85, 0.8));
            dot(w, m.raw(front_x, y_end), s * 0.058, hsla(0.84, 0.86, 0.60, 0.98));
            dot(w, m.raw(front_x, y_end), s * 0.025, hsla(0.14, 0.94, 0.72, 0.98));
        }
        MascotActivity::Origami => {
            let oc = m.raw(front_x, ledge_y - 0.02);
            let col = hsla(0.54, 0.82, 0.70, 0.98);
            poly(w, &[point(oc.x - px(s * 0.10), oc.y), point(oc.x, oc.y - px(s * 0.10)), point(oc.x + px(s * 0.10), oc.y + px(s * 0.02)), point(oc.x, oc.y + px(s * 0.05))], col);
            poly(w, &[point(oc.x - px(s * 0.02), oc.y - px(s * 0.02)), point(oc.x - px(s * 0.09), oc.y - px(s * 0.12)), point(oc.x + px(s * 0.03), oc.y - px(s * 0.04))], hsla(0.54, 0.75, 0.82, 0.98));
        }
        MascotActivity::BuildBlocks => {
            let cols = [hsla(0.02, 0.84, 0.58, 0.98), hsla(0.14, 0.92, 0.60, 0.98), hsla(0.56, 0.82, 0.58, 0.98)];
            let stack = ((p * 3.6).ceil() as usize).clamp(1, 3);
            for i in 0..stack {
                let bc = m.raw(front_x, ledge_y + 0.01 - i as f32 * 0.095);
                let sz = s * 0.095;
                let bb = Bounds::new(point(bc.x - px(sz * 0.5), bc.y - px(sz * 0.5)), size(px(sz), px(sz)));
                w.paint_quad(fill(bb, cols[i]).corner_radii(px(2.)));
            }
        }
        MascotActivity::TypeLaptop => {
            let lc = m.raw(front_x, ledge_y);
            let metal = hsla(0.60, 0.12, if m.dark { 0.74 } else { 0.44 }, 0.98);
            let screen = hsla(0.54, 0.85, 0.68, 0.85 + 0.12 * (t * 8.0).sin());
            let base = Bounds::new(point(lc.x - px(s * 0.13), lc.y), size(px(s * 0.26), px(s * 0.04)));
            w.paint_quad(fill(base, metal).corner_radii(px(1.5)));
            poly(w, &[point(lc.x + px(d * s * 0.07), lc.y), point(lc.x + px(d * s * 0.14), lc.y - px(s * 0.16)), point(lc.x + px(d * s * 0.10), lc.y - px(s * 0.16)), point(lc.x + px(d * s * 0.03), lc.y)], metal);
            dot(w, point(lc.x + px(d * s * 0.04), lc.y - px(s * 0.09)), s * 0.045, Hsla { a: 0.35, ..screen });
        }
        MascotActivity::Gaming => {
            let gc = m.raw(front_x, ledge_y - 0.02);
            let pad = Bounds::new(point(gc.x - px(s * 0.11), gc.y - px(s * 0.055)), size(px(s * 0.22), px(s * 0.11)));
            w.paint_quad(fill(pad, hsla(0.66, 0.25, 0.24, 0.98)).corner_radii(px(5.)));
            dot(w, point(gc.x + px(s * 0.055), gc.y - px(s * 0.01)), s * 0.02, hsla(0.02, 0.9, 0.6, 0.98));
            dot(w, point(gc.x + px(s * 0.025), gc.y + px(s * 0.015)), s * 0.02, hsla(0.36, 0.85, 0.56, 0.98));
            let ph = (t * 1.4).rem_euclid(1.0);
            mini_sparkle(w, m.raw(front_x, 0.24 - ph * 0.28), s * 0.055, hsla(0.14, 0.96, 0.68, (1. - ph) * 0.9));
        }
        MascotActivity::TakePhoto => {
            let cc = m.raw(front_x, ledge_y - 0.05);
            let cam = Bounds::new(point(cc.x - px(s * 0.10), cc.y - px(s * 0.065)), size(px(s * 0.20), px(s * 0.13)));
            w.paint_quad(fill(cam, hsla(0.62, 0.14, 0.28, 0.98)).corner_radii(px(3.)));
            dot(w, cc, s * 0.042, hsla(0.55, 0.6, 0.72, 0.98));
            // Kilatan flash sekejap tiap ~1.6 detik
            let fl = t % 1.6;
            if fl < 0.14 {
                let a = 1.0 - fl / 0.14;
                mini_sparkle(w, point(cc.x + px(d * s * 0.08), cc.y - px(s * 0.09)), s * 0.16 * a, hsla(0.14, 0.3, 0.98, a * 0.95));
            }
        }
        MascotActivity::ListenHeadphones => {
            let hc = m.raw(0.5, 0.35 + m.pose.dy);
            let col = hsla(0.98, 0.82, 0.56, 0.96);
            arc_stroke(w, hc, s * 0.26, s * 0.24, std::f32::consts::PI, std::f32::consts::TAU, 0., 2.8, col);
            for dir in [-1.0f32, 1.0] {
                ellipse(w, point(hc.x + px(dir * s * 0.26), hc.y + px(s * 0.04)), s * 0.055, s * 0.085, col);
            }
            let ph = (t * 0.85).rem_euclid(1.0);
            mini_note(w, m.raw(0.5 + 0.30 * (if t as u32 % 2 == 0 { 1. } else { -1. }), 0.14 - ph * 0.32), s, hsla(0.55, 0.9, 0.72, (1. - ph) * 0.9));
        }
        MascotActivity::WriteNote => {
            let nc = m.raw(front_x, ledge_y);
            let pad = Bounds::new(point(nc.x - px(s * 0.10), nc.y - px(s * 0.06)), size(px(s * 0.20), px(s * 0.12)));
            w.paint_quad(fill(pad, hsla(0.13, 0.35, 0.95, 0.98)).corner_radii(px(2.)));
            let scrib = 0.03 * (t * 11.0).sin();
            stroke_line(w, m.raw(front_x + scrib, ledge_y - 0.02), m.raw(front_x + d * 0.09 + scrib, ledge_y - 0.18), 2.2, hsla(0.12, 0.92, 0.58, 0.98));
        }
        MascotActivity::UseMagnifier => {
            let mc = m.raw(front_x, ledge_y - 0.11 + 0.03 * (t * 2.2).sin());
            let rim = hsla(0.08, 0.55, 0.42, 0.98);
            stroke_line(w, point(mc.x - px(d * s * 0.05), mc.y + px(s * 0.06)), point(mc.x - px(d * s * 0.12), mc.y + px(s * 0.15)), 2.8, rim);
            let r = s * 0.085;
            let bb = Bounds::new(point(mc.x - px(r), mc.y - px(r)), size(px(r * 2.), px(r * 2.)));
            w.paint_quad(fill(bb, hsla(0.55, 0.75, 0.86, 0.35)).corner_radii(px(r)).border_widths(px(2.0)).border_color(rim));
        }
        MascotActivity::ScienceLab => {
            let fc = m.raw(front_x, ledge_y);
            poly(w, &[point(fc.x - px(s * 0.095), fc.y + px(s * 0.05)), point(fc.x + px(s * 0.095), fc.y + px(s * 0.05)), point(fc.x + px(s * 0.035), fc.y - px(s * 0.10)), point(fc.x - px(s * 0.035), fc.y - px(s * 0.10))], hsla(0.36, 0.88, 0.56, 0.92));
            for i in 0..3u32 {
                let ph = (t * 1.3 + i as f32 * 0.33).rem_euclid(1.0);
                dot(w, m.raw(front_x + 0.02 * (t * 4. + i as f32).sin(), ledge_y - 0.12 - ph * 0.28), s * 0.026, hsla(0.38, 0.92, 0.70, (1. - ph) * 0.9));
            }
        }
        MascotActivity::Stargaze => {
            let tc = m.raw(front_x, ledge_y - 0.06);
            stroke_line(w, point(tc.x, tc.y), point(tc.x - px(s * 0.07), tc.y + px(s * 0.12)), 1.6, hsla(0.6, 0.15, 0.5, 0.95));
            stroke_line(w, point(tc.x, tc.y), point(tc.x + px(s * 0.07), tc.y + px(s * 0.12)), 1.6, hsla(0.6, 0.15, 0.5, 0.95));
            stroke_line(w, point(tc.x - px(d * s * 0.06), tc.y + px(s * 0.03)), point(tc.x + px(d * s * 0.14), tc.y - px(s * 0.10)), 4.2, hsla(0.58, 0.55, 0.72, 0.98));
            mini_sparkle(w, m.raw(0.5 + d * 0.45, -0.08 + 0.03 * (t * 2.).sin()), s * 0.07, hsla(0.14, 0.96, 0.74, 0.92));
        }
        MascotActivity::SolvePuzzle => {
            let rc = m.raw(front_x, ledge_y - 0.03 - 0.015 * (t * 3.5).sin().abs());
            let sz = s * 0.055;
            for gx in 0..2 {
                for gy in 0..2 {
                    let col = hsla(((gx * 2 + gy) as f32 * 0.24 + (t * 0.6).floor() * 0.18).rem_euclid(1.0), 0.88, 0.58, 0.98);
                    let bb = Bounds::new(point(rc.x + px((gx as f32 - 1.) * sz), rc.y + px((gy as f32 - 1.) * sz)), size(px(sz - 1.), px(sz - 1.)));
                    w.paint_quad(fill(bb, col).corner_radii(px(1.5)));
                }
            }
        }
        MascotActivity::CheckClock => {
            let cc = m.raw(front_x, ledge_y - 0.06);
            dot(w, cc, s * 0.085, hsla(0.12, 0.85, 0.62, 0.98));
            dot(w, cc, s * 0.068, hsla(0., 0., 0.97, 0.98));
            let a = t * 5.0;
            stroke_line(w, cc, point(cc.x + px(a.cos() * s * 0.05), cc.y + px(a.sin() * s * 0.05)), 1.4, hsla(0., 0., 0.12, 0.95));
        }
        MascotActivity::Daydream => {
            let cl = hsla(0., 0., if m.dark { 0.95 } else { 0.98 }, 0.88);
            dot(w, m.raw(0.5 + d * 0.20, 0.14), s * 0.026, cl);
            dot(w, m.raw(0.5 + d * 0.28, 0.04), s * 0.040, cl);
            let bc = m.raw(0.5 + d * 0.36, -0.10 + 0.02 * (t * 2.).sin());
            ellipse(w, bc, s * 0.15, s * 0.10, cl);
            mini_heart(w, bc, s * 0.038, hsla(0.95, 0.86, 0.64, 0.95));
        }
        MascotActivity::Yawn => {
            let yw = (p * std::f32::consts::PI).sin();
            if yw > 0.25 {
                dot(w, m.raw(0.5 + d * 0.16, 0.36), s * 0.022 * yw, hsla(0.56, 0.9, 0.78, 0.85 * yw));
            }
        }
        MascotActivity::Sneeze => {
            if p >= 0.55 && p < 0.80 {
                let s_ph = (p - 0.55) / 0.25;
                let puff = hsla(0.56, 0.45, 0.92, (1. - s_ph) * 0.85);
                for j in -1..=1 {
                    let pt = m.raw(0.5 + d * (0.28 + s_ph * 0.28), 0.44 + j as f32 * 0.05 * s_ph);
                    dot(w, pt, s * (0.025 + s_ph * 0.02), puff);
                }
            }
        }
        MascotActivity::Laugh => {
            for i in 0..3u32 {
                let ph = (t * 1.4 + i as f32 * 0.33).rem_euclid(1.0);
                let pt = m.raw(0.5 + (i as f32 - 1.) * 0.24, 0.12 - ph * 0.30);
                mini_sparkle(w, pt, s * 0.06, hsla(0.13, 0.95, 0.68, (1. - ph) * 0.92));
            }
        }
        MascotActivity::Cheer => {
            // Bendera kecil + konfeti warna-warni beterbangan
            let wave = 0.04 * (t * 8.0).sin();
            let top = m.raw(front_x, 0.22 + wave);
            stroke_line(w, m.raw(front_x, 0.58), top, 1.8, hsla(0.08, 0.45, 0.45, 0.96));
            poly(w, &[top, point(top.x + px(d * s * 0.16), top.y + px(s * 0.05)), point(top.x, top.y + px(s * 0.11))], hsla(0.98, 0.88, 0.58, 0.98));
            for i in 0..5u32 {
                let ph = (t * 1.1 + i as f32 * 0.2).rem_euclid(1.0);
                let cx = 0.2 + i as f32 * 0.15 + 0.04 * (t * 4. + i as f32).sin();
                let cy = 0.12 - (ph * std::f32::consts::PI).sin() * 0.28;
                dot(w, m.raw(cx, cy), s * 0.026, hsla((i as f32 * 0.2).rem_euclid(1.0), 0.92, 0.64, (1. - ph) * 0.95));
            }
        }
        MascotActivity::WaveHello => {
            let ph = (t * 1.1).rem_euclid(1.0);
            mini_heart(w, m.raw(0.5 + d * 0.24, 0.12 - ph * 0.30), s * 0.044, hsla(0.96, 0.88, 0.68, (1. - ph) * 0.95));
            mini_sparkle(w, m.raw(0.5 - d * 0.26, 0.16 - ph * 0.24), s * 0.055, hsla(0.14, 0.95, 0.70, (1. - ph) * 0.9));
        }
        MascotActivity::MagicWand => {
            let tip = m.raw(front_x + d * 0.06, 0.26 + 0.07 * (t * 3.6).sin());
            stroke_line(w, m.raw(0.5 + d * 0.16, 0.54), tip, 2.0, hsla(0.76, 0.55, 0.48, 0.98));
            mini_sparkle(w, tip, s * 0.085, hsla(0.14, 0.98, 0.72, 0.98));
            for i in 0..4u32 {
                let ph = (t * 1.3 + i as f32 * 0.25).rem_euclid(1.0);
                let pt = m.raw(front_x + d * (0.06 + ph * 0.22) + 0.04 * (ph * 6.28 + i as f32).sin(), 0.24 - ph * 0.28);
                dot(w, pt, s * 0.024, hsla((0.78 + i as f32 * 0.11).rem_euclid(1.0), 0.92, 0.74, (1. - ph) * 0.95));
            }
        }
        MascotActivity::LiftWeights => {
            // Barbel dengan dua pasang piringan; naik turun sinkron dengan pose + keringat saat menahan.
            let cyc = (t / 2.2).fract();
            let lift = if cyc < 0.35 { cyc / 0.35 } else if cyc < 0.7 { 1.0 } else { 1.0 - (cyc - 0.7) / 0.3 };
            let by = 0.50 - 0.52 * lift;
            let bar = hsla(0., 0., if m.dark { 0.82 } else { 0.40 }, 0.98);
            stroke_line(w, m.raw(0.06, by), m.raw(0.94, by), 2.4, bar);
            for (fx, k) in [(0.10f32, 1.0f32), (0.90, 1.0), (0.16, 0.7), (0.84, 0.7)] {
                ellipse(w, m.raw(fx, by), s * 0.035, s * 0.11 * k, hsla(0., 0., if m.dark { 0.30 } else { 0.18 }, 0.96));
            }
            if lift < 0.6 {
                let ph = (t * 1.8).fract();
                dot(w, m.raw(0.5 + d * (0.26 + ph * 0.06), 0.22 + ph * 0.16), s * 0.024, hsla(0.55, 0.85, 0.72, (1. - ph) * 0.9));
            } else if lift >= 1.0 {
                mini_sparkle(w, m.raw(0.5 - d * 0.30, 0.02), s * 0.05, hsla(0.14, 0.96, 0.70, 0.9));
            }
        }
        MascotActivity::HulaHoop => {
            // Simpai berputar di pinggang; bagian depan lebih tebal agar terasa melingkar.
            let wig = (t * 9.0).sin();
            let c = m.raw(0.5 + 0.05 * wig, 0.50 + 0.02 * (t * 9.0).cos());
            let col = hsla((t * 0.12).fract(), 0.85, if m.dark { 0.66 } else { 0.54 }, 0.95);
            arc_stroke(w, c, s * 0.40, s * 0.08, std::f32::consts::PI, std::f32::consts::TAU, 0.06 * wig, 1.4, Hsla { a: 0.55, ..col });
            arc_stroke(w, c, s * 0.40, s * 0.08, 0., std::f32::consts::PI, 0.06 * wig, 2.6, col);
        }
        MascotActivity::Boxing => {
            // Sarung tinju bergantian menjotos samsak yang berayun.
            let jab = (t * 6.0).sin();
            let hit = jab.max(0.);
            let sway = (t * 6.0 - 0.6).sin().max(0.) * 0.05;
            let bag_x = 0.5 + d * (0.66 + sway);
            stroke_line(w, m.raw(0.5 + d * 0.66, -0.20), m.raw(bag_x, 0.08), 1.2, hsla(0., 0., if m.dark { 0.8 } else { 0.35 }, 0.8));
            let top = m.raw(bag_x, 0.08);
            let bb = Bounds::new(point(top.x - px(s * 0.09), top.y), size(px(s * 0.18), px(s * 0.40)));
            w.paint_quad(fill(bb, hsla(0.0, 0.62, if m.dark { 0.46 } else { 0.40 }, 0.97)).corner_radii(px(s * 0.06)));
            let glove = hsla(0.99, 0.86, 0.54, 0.98);
            dot(w, m.raw(0.5 + d * (0.24 + 0.16 * hit), 0.40), s * 0.07, glove);
            dot(w, m.raw(0.5 + d * (0.20 + 0.14 * (-jab).max(0.)), 0.50), s * 0.065, glove);
            if hit > 0.93 {
                mini_sparkle(w, m.raw(bag_x - d * 0.08, 0.30), s * 0.08, hsla(0.13, 0.96, 0.70, 0.95));
            }
        }
        MascotActivity::Basketball => {
            let orange = hsla(0.07, 0.88, 0.55, 0.98);
            let seam = hsla(0.05, 0.6, 0.22, 0.9);
            if p < 0.62 {
                let bounce = (t * 6.2).sin().abs();
                let bc = m.raw(front_x, 0.36 + 0.21 * bounce);
                dot(w, bc, s * 0.075, orange);
                stroke_line(w, point(bc.x - px(s * 0.075), bc.y), point(bc.x + px(s * 0.075), bc.y), 1.0, seam);
            } else {
                // Gaya akhir: bola berputar di ujung jari di atas kepala!
                let bc = m.raw(0.5 + d * 0.10, -0.06);
                dot(w, bc, s * 0.085, orange);
                let a = t * 14.0;
                stroke_line(w, point(bc.x - px(a.cos() * s * 0.085), bc.y - px(a.sin() * s * 0.03)), point(bc.x + px(a.cos() * s * 0.085), bc.y + px(a.sin() * s * 0.03)), 1.0, seam);
                stroke_line(w, m.raw(0.5 + d * 0.10, 0.03), m.raw(0.5 + d * 0.14, 0.30), 1.4, hsla(0., 0., if m.dark { 0.85 } else { 0.35 }, 0.6));
                mini_sparkle(w, m.raw(0.5 + d * 0.30, -0.10), s * 0.05, hsla(0.14, 0.96, 0.70, 0.9));
            }
        }
        MascotActivity::Meditate => {
            // Bantal duduk + aura lembut + titik cahaya yang mengorbit pelan.
            ellipse(w, m.raw(0.5, 0.63), s * 0.30, s * 0.05, hsla(0.76, 0.55, if m.dark { 0.55 } else { 0.62 }, 0.85));
            let aura = hsla(0.50, 0.70, if m.dark { 0.75 } else { 0.55 }, 0.28 + 0.12 * (t * 1.4).sin().abs());
            arc_stroke(w, m.raw(0.5, 0.36), s * 0.46, s * 0.40, 0., std::f32::consts::TAU, 0., 1.4, aura);
            for k in 0..3 {
                let a = t * 1.1 + k as f32 * 2.094;
                dot(w, m.raw(0.5 + 0.44 * a.cos(), 0.34 + 0.34 * a.sin()), s * 0.022, hsla(0.14, 0.9, 0.72, 0.85));
            }
        }
        MascotActivity::Sweep => {
            let sw = (t * 3.4).sin();
            let head = m.raw(0.5 + d * (0.42 + 0.12 * sw), 0.60);
            stroke_line(w, m.raw(0.5 + d * 0.12, 0.34), head, 2.0, hsla(0.08, 0.50, 0.42, 0.96));
            poly(w, &[point(head.x - px(s * 0.09), head.y + px(s * 0.02)), point(head.x + px(s * 0.09), head.y + px(s * 0.02)), point(head.x + px(s * 0.04), head.y - px(s * 0.09)), point(head.x - px(s * 0.04), head.y - px(s * 0.09))], hsla(0.12, 0.70, 0.58, 0.96));
            for i in 0..3u32 {
                let ph = (t * 2.0 + i as f32 * 0.33).fract();
                dot(w, point(head.x + px(d * s * (0.06 + ph * 0.16)), head.y - px(s * ph * 0.14)), s * (0.02 + ph * 0.02), hsla(0.1, 0.12, if m.dark { 0.8 } else { 0.55 }, (1. - ph) * 0.5));
            }
        }
        MascotActivity::Trumpet => {
            let gold = hsla(0.12, 0.88, 0.56, 0.98);
            stroke_line(w, m.raw(0.5 + d * 0.18, 0.50), m.raw(0.5 + d * 0.50, 0.44), 2.6, gold);
            let bell = m.raw(0.5 + d * 0.54, 0.43);
            poly(w, &[point(bell.x - px(d * s * 0.06), bell.y - px(s * 0.02)), point(bell.x + px(d * s * 0.05), bell.y - px(s * 0.09)), point(bell.x + px(d * s * 0.05), bell.y + px(s * 0.07)), point(bell.x - px(d * s * 0.06), bell.y + px(s * 0.02))], gold);
            for i in 0..2u32 {
                let ph = (t * 0.9 + i as f32 * 0.5).fract();
                mini_note(w, m.raw(0.5 + d * (0.62 + ph * 0.22), 0.36 - ph * 0.30), s * 0.08, hsla(0.12 + i as f32 * 0.4, 0.85, if m.dark { 0.74 } else { 0.50 }, (1. - ph) * 0.95));
            }
        }
        MascotActivity::Tennis => {
            let hit = (t * 3.2).sin();
            let hc = m.raw(0.5 + d * 0.40, 0.28 + 0.05 * hit);
            stroke_line(w, m.raw(0.5 + d * 0.18, 0.52), hc, 2.0, hsla(0.0, 0.0, if m.dark { 0.85 } else { 0.30 }, 0.95));
            ellipse(w, hc, s * 0.10, s * 0.12, hsla(0.58, 0.6, 0.6, 0.25));
            arc_stroke(w, hc, s * 0.10, s * 0.12, 0., std::f32::consts::TAU, 0., 1.6, hsla(0.98, 0.80, 0.52, 0.98));
            let ball_y = 0.16 - 0.34 * (t * 3.2).sin().abs();
            dot(w, m.raw(0.5 + d * 0.40, ball_y), s * 0.045, hsla(0.20, 0.90, 0.58, 0.98));
        }
        MascotActivity::HoldPortalGun => {
            // Senjata portal: badan putih-abu, cincin oranye, ujung laras biru berdenyut.
            let pulse = 0.6 + 0.4 * (t * 7.0).sin().abs();
            let body = [m.raw(0.5 + d * 0.12, 0.44), m.raw(0.5 + d * 0.50, 0.42), m.raw(0.5 + d * 0.50, 0.54), m.raw(0.5 + d * 0.12, 0.56)];
            poly(w, &body, hsla(0.0, 0.0, if m.dark { 0.88 } else { 0.94 }, 0.98));
            stroke_line(w, m.raw(0.5 + d * 0.30, 0.42), m.raw(0.5 + d * 0.30, 0.55), 2.2, hsla(0.08, 0.95, 0.56, 0.98));
            stroke_line(w, m.raw(0.5 + d * 0.12, 0.56), m.raw(0.5 + d * 0.16, 0.66), 2.4, hsla(0., 0., 0.30, 0.95));
            let tip = m.raw(0.5 + d * 0.54, 0.48);
            dot(w, tip, s * 0.07 * pulse, hsla(0.57, 0.95, 0.62, 0.35));
            dot(w, tip, s * 0.035, hsla(0.57, 0.95, 0.70, 0.98));
        }
        MascotActivity::Sunglasses => {
            // Kacamata hitam keren tepat di garis mata (`fy ≈ 0.41`) + kilau silang di lensa
            let lc = m.p(0.41, 0.41);
            let rc = m.p(0.59, 0.41);
            let dark_g = hsla(0.66, 0.18, 0.10, 0.95);
            m.rect_centered(w, lc, s * 0.16, s * 0.10, 3., dark_g);
            m.rect_centered(w, rc, s * 0.16, s * 0.10, 3., dark_g);
            stroke_line(w, lc, rc, 2.0, dark_g);
            let glint = ((t * 1.8).sin()).max(0.0);
            if glint > 0.35 {
                mini_sparkle(w, point(lc.x - px(s * 0.04), lc.y - px(s * 0.02)), s * 0.055 * glint, hsla(0., 0., 1., 0.95 * glint));
            }
        }
        MascotActivity::BalloonFloat => {
            let bx = 0.5 + d * 0.24 + 0.04 * (t * 1.7).sin();
            let by = -0.20 + m.pose.dy;
            let bc = m.raw(bx, by);
            stroke_line(w, m.raw(0.5 + d * 0.14, 0.46 + m.pose.dy), point(bc.x, bc.y + px(s * 0.12)), 1.2, hsla(0., 0., if m.dark { 0.85 } else { 0.35 }, 0.75));
            ellipse(w, bc, s * 0.11, s * 0.135, hsla(0.99, 0.88, 0.58, 0.96));
            dot(w, point(bc.x - px(s * 0.035), bc.y - px(s * 0.045)), s * 0.028, hsla(0., 0., 1., 0.45));
        }
        MascotActivity::Sleep => {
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
            let ang = t * 2.1;
            let pt = m.raw(0.5 + 0.36 * ang.cos(), 0.06 + 0.12 * (ang * 2.0).sin());
            let fl = 0.45 + 0.55 * (t * 11.0).sin().abs();
            let wc = hsla(0.88, 0.86, if m.dark { 0.74 } else { 0.58 }, 0.95);
            ellipse(w, point(pt.x - px(s * 0.055 * fl), pt.y), s * 0.065 * fl, s * 0.05, wc);
            ellipse(w, point(pt.x + px(s * 0.055 * fl), pt.y), s * 0.065 * fl, s * 0.05, wc);
            dot(w, pt, s * 0.02, hsla(0.13, 0.95, 0.65, 0.95));
        }
        MascotActivity::Vibe => {
            for i in 0..3u32 {
                let ph = (t * 0.55 + i as f32 * 0.33).rem_euclid(1.0);
                let nx = 0.5 + (if i % 2 == 0 { 1.0 } else { -1.0 }) * (0.20 + ph * 0.18) + 0.03 * (ph * 6.28).sin();
                let ny = 0.18 - ph * 0.44;
                let fade = (ph * 4.0).min(1.0) * (1.0 - ph);
                let pt = m.raw(nx, ny);
                let col = hsla(if i == 1 { 0.95 } else { 0.54 + i as f32 * 0.14 }, 0.88, if m.dark { 0.74 } else { 0.52 }, 0.9 * fade);
                if i == 1 {
                    mini_heart(w, pt, s * 0.042, col);
                } else {
                    mini_note(w, pt, s, col);
                }
            }
        }
        MascotActivity::Read => {
            let bc = m.raw(front_x, ledge_y - 0.01);
            let cover = hsla(0.60, 0.58, if m.dark { 0.52 } else { 0.42 }, 0.96);
            let page = hsla(0.12, 0.25, 0.96, 0.96);
            poly(w, &[point(bc.x, bc.y + px(s * 0.04)), point(bc.x - px(s * 0.14), bc.y), point(bc.x - px(s * 0.12), bc.y - px(s * 0.09)), point(bc.x, bc.y - px(s * 0.05))], cover);
            poly(w, &[point(bc.x, bc.y + px(s * 0.04)), point(bc.x + px(s * 0.14), bc.y), point(bc.x + px(s * 0.12), bc.y - px(s * 0.09)), point(bc.x, bc.y - px(s * 0.05))], cover);
            poly(w, &[point(bc.x, bc.y + px(s * 0.02)), point(bc.x - px(s * 0.115), bc.y - px(s * 0.01)), point(bc.x - px(s * 0.10), bc.y - px(s * 0.08)), point(bc.x, bc.y - px(s * 0.05))], page);
            poly(w, &[point(bc.x, bc.y + px(s * 0.02)), point(bc.x + px(s * 0.115), bc.y - px(s * 0.01)), point(bc.x + px(s * 0.10), bc.y - px(s * 0.08)), point(bc.x, bc.y - px(s * 0.05))], page);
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

/// Gambar camilan tematik sesuai jenis maskot saat aktivitas makan (ikan diganti kemasan snack renyah!).
fn paint_food(diet: Diet, c: Point<Pixels>, s: f32, dark: bool, w: &mut Window) {
    let r = s * 0.085;
    match diet {
        Diet::Snack => {
            // Kemasan snack warna-warni dengan keripik keemasan mengintip di atas & pita bintang
            let bag = hsla(0.99, 0.84, if dark { 0.56 } else { 0.50 }, 0.98);
            let stripe = hsla(0.13, 0.95, 0.64, 0.98);
            let chip = hsla(0.11, 0.88, 0.66, 0.98);
            // 2 keping keripik renyah mengintip dari atas kemasan
            ellipse(w, point(c.x - px(r * 0.32), c.y - px(r * 0.85)), r * 0.42, r * 0.28, chip);
            ellipse(w, point(c.x + px(r * 0.28), c.y - px(r * 0.92)), r * 0.40, r * 0.26, hsla(0.10, 0.86, 0.58, 0.98));
            // Badan kantong snack
            let b = Bounds::new(point(c.x - px(r * 0.82), c.y - px(r * 0.72)), size(px(r * 1.64), px(r * 1.56)));
            w.paint_quad(fill(b, bag).corner_radii(px(3.)));
            let band = Bounds::new(point(c.x - px(r * 0.82), c.y - px(r * 0.12)), size(px(r * 1.64), px(r * 0.42)));
            w.paint_quad(fill(band, stripe));
            dot(w, point(c.x, c.y + px(r * 0.08)), r * 0.24, hsla(0., 0., 0.98, 0.95));
        }
        Diet::Bamboo => {
            let green = hsla(0.34, 0.65, if dark { 0.52 } else { 0.42 }, 0.96);
            stroke_line(w, point(c.x - px(r), c.y + px(r * 0.6)), point(c.x + px(r), c.y - px(r * 1.1)), 4.2, green);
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
            stroke_line(w, point(c.x - px(r * 0.9), c.y), point(c.x + px(r * 1.1), c.y), 1.2, hsla(0.30, 0.6, 0.75, 0.8));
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

/// Gambar efek visual suasana hati (mood) di sekitar/atas maskot — bekerja otomatis untuk semua 161 maskot.
pub(super) fn paint_mood_overlay(m: &MCtx, w: &mut Window) {
    let mood = m.pose.mood;
    if matches!(mood, MascotMood::Neutral) {
        return;
    }
    let s = m.s;
    let t = m.secs;
    let dark = m.dark;
    let head = m.p(0.5, 0.08);
    let top_r = m.p(0.76, 0.14);
    let top_l = m.p(0.24, 0.14);

    match mood {
        MascotMood::Neutral => {}
        MascotMood::Cheerful => {
            // Kilau ceria kuning hangat yang melompat kecil
            let col = if dark { hsla(0.13, 0.96, 0.74, 0.90) } else { hsla(0.11, 0.92, 0.52, 0.90) };
            for (k, ox, oy) in [(0, -0.24f32, -0.02f32), (1, 0.26, -0.05)] {
                let pulse = 0.5 + 0.5 * (t * 6.0 + k as f32 * 2.1).sin().abs();
                let pt = point(head.x + px(s * ox), head.y + px(s * (oy - 0.05 * pulse)));
                dot(w, pt, s * 0.032 * (0.7 + 0.4 * pulse), col);
            }
        }
        MascotMood::Excited => {
            // Percikan bintang heboh warna-warni di atas kepala
            for k in 0..4 {
                let ang = -2.6 + k as f32 * 0.65 + (t * 4.0).sin() * 0.15;
                let dist = s * (0.24 + 0.08 * (t * 8.0 + k as f32).sin().abs());
                let pt = point(head.x + px(ang.cos() * dist), head.y + px(ang.sin() * dist));
                let col = hsla((0.12 + k as f32 * 0.22) % 1.0, 0.92, if dark { 0.72 } else { 0.54 }, 0.92);
                dot(w, pt, s * 0.035, col);
            }
        }
        MascotMood::Shy => {
            // Pipi merona pink hangat di kedua sisi wajah
            let blush = hsla(0.96, 0.88, if dark { 0.72 } else { 0.64 }, 0.58);
            for fx in [0.30f32, 0.70] {
                let pt = m.p(fx, 0.46);
                ellipse(w, pt, s * 0.082, s * 0.044, blush);
            }
        }
        MascotMood::Love => {
            // Hati-hati pink kecil melayang naik penuh kasih sayang
            let heart = if dark { hsla(0.95, 0.90, 0.74, 0.92) } else { hsla(0.96, 0.86, 0.56, 0.92) };
            for k in 0..2 {
                let hp = (t * 0.75 + k as f32 * 0.5) % 1.0;
                let hx = head.x + px(s * (if k == 0 { -0.14 } else { 0.16 } + (hp * 5.0).sin() * 0.06));
                let hy = head.y - px(s * (0.04 + hp * 0.28));
                let r = s * 0.048 * (1.0 - hp * 0.35);
                let col = hsla(heart.h, heart.s, heart.l, heart.a * (1.0 - hp));
                dot(w, point(hx - px(r * 0.45), hy - px(r * 0.2)), r * 0.52, col);
                dot(w, point(hx + px(r * 0.45), hy - px(r * 0.2)), r * 0.52, col);
                poly(w, &[point(hx - px(r * 0.9), hy), point(hx + px(r * 0.9), hy), point(hx, hy + px(r * 0.95))], col);
            }
        }
        MascotMood::Sleepy => {
            // Gelembung kantuk / z kecil lembut di sisi kepala
            let col = if dark { hsla(0.58, 0.70, 0.82, 0.78) } else { hsla(0.60, 0.55, 0.48, 0.78) };
            let zp = (t * 0.6) % 1.0;
            let pt = point(top_r.x + px(s * 0.06), top_r.y - px(s * (0.02 + zp * 0.22)));
            let r = s * (0.036 + zp * 0.025);
            arc_stroke(w, pt, r, r, 0., std::f32::consts::TAU, 0., 1.2, hsla(col.h, col.s, col.l, col.a * (1.0 - zp)));
        }
        MascotMood::Sad => {
            // Awan mendung kecil + rintik murung di atas kepala
            let cloud = if dark { hsla(0.60, 0.22, 0.58, 0.84) } else { hsla(0.60, 0.20, 0.46, 0.82) };
            let cy = head.y - px(s * 0.14);
            dot(w, point(head.x - px(s * 0.09), cy), s * 0.075, cloud);
            dot(w, point(head.x + px(s * 0.09), cy), s * 0.070, cloud);
            dot(w, point(head.x, cy - px(s * 0.035)), s * 0.090, cloud);
            let drop_col = hsla(0.56, 0.78, if dark { 0.74 } else { 0.52 }, 0.82);
            for k in 0..2 {
                let dp = (t * 1.6 + k as f32 * 0.5) % 1.0;
                let dx = head.x + px(s * if k == 0 { -0.05 } else { 0.06 });
                let dy = cy + px(s * (0.07 + dp * 0.14));
                ellipse(w, point(dx, dy), s * 0.016, s * 0.028, hsla(drop_col.h, drop_col.s, drop_col.l, 0.85 * (1.0 - dp)));
            }
        }
        MascotMood::Crying => {
            // Aliran & tetes air mata biru mengucur dari kedua sudut mata!
            let tear = hsla(0.55, 0.90, if dark { 0.76 } else { 0.56 }, 0.90);
            for (side, fx) in [(-1.0f32, 0.35f32), (1.0, 0.65)] {
                let eye_pt = m.p(fx, 0.42);
                // Genangan kecil di bawah mata
                ellipse(w, point(eye_pt.x, eye_pt.y + px(s * 0.045)), s * 0.050, s * 0.026, hsla(tear.h, tear.s, tear.l, 0.65));
                // 2 tetes air mata meluncur jatuh
                for k in 0..2 {
                    let tp = (t * 2.2 + k as f32 * 0.5 + if side > 0. { 0.2 } else { 0. }) % 1.0;
                    let tx = eye_pt.x + px(side * s * (0.03 + tp * 0.07));
                    let ty = eye_pt.y + px(s * (0.04 + tp * 0.24));
                    ellipse(w, point(tx, ty), s * 0.022, s * 0.034, hsla(tear.h, tear.s, tear.l, 0.92 * (1.0 - tp * 0.7)));
                }
            }
        }
        MascotMood::Angry => {
            // Simbol urat marah kartun (`💢`) merah-oranye di samping dahi + sedikit uap!
            let red = hsla(0.01, 0.92, if dark { 0.62 } else { 0.52 }, 0.95);
            let p0 = point(top_r.x + px(s * 0.02), top_r.y - px(s * 0.04));
            let r = s * 0.062;
            let pulse = 0.88 + 0.20 * (t * 10.0).sin().abs();
            let rr = r * pulse;
            // Empat sudut siku kartun `💢`
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let mut pb = PathBuilder::stroke(px(1.5));
                pb.move_to(point(p0.x + px(sx * rr), p0.y + px(sy * rr * 0.22)));
                pb.line_to(point(p0.x + px(sx * rr * 0.28), p0.y + px(sy * rr * 0.28)));
                pb.line_to(point(p0.x + px(sx * rr * 0.22), p0.y + px(sy * rr)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, red);
                }
            }
        }
        MascotMood::Furious => {
            // Geram! Simbol `💢` berkedip + kepulan uap panas dari kiri & kanan kepala!
            let red = hsla(0.0, 0.96, if dark { 0.62 } else { 0.50 }, 0.96);
            let steam = hsla(0.04, 0.88, if dark { 0.78 } else { 0.60 }, 0.80);
            let p0 = point(head.x, head.y - px(s * 0.08));
            let rr = s * (0.068 + 0.018 * (t * 16.0).sin().abs());
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let mut pb = PathBuilder::stroke(px(1.6));
                pb.move_to(point(p0.x + px(sx * rr), p0.y + px(sy * rr * 0.22)));
                pb.line_to(point(p0.x + px(sx * rr * 0.28), p0.y + px(sy * rr * 0.28)));
                pb.line_to(point(p0.x + px(sx * rr * 0.22), p0.y + px(sy * rr)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, red);
                }
            }
            for (side, base) in [(-1.0f32, top_l), (1.0, top_r)] {
                let sp = (t * 2.1 + if side > 0. { 0.45 } else { 0. }) % 1.0;
                let sx = base.x + px(side * s * (0.06 + sp * 0.18));
                let sy = base.y - px(s * (0.02 + sp * 0.16));
                dot(w, point(sx, sy), s * (0.045 + sp * 0.03), hsla(steam.h, steam.s, steam.l, 0.85 * (1.0 - sp)));
            }
        }
        MascotMood::Surprised => {
            // Tanda seru `!` kaget di atas kepala
            let col = hsla(0.04, 0.94, if dark { 0.66 } else { 0.54 }, 0.95);
            let b = Bounds::new(point(head.x - px(s * 0.024), head.y - px(s * 0.22)), size(px(s * 0.048), px(s * 0.12)));
            w.paint_quad(fill(b, col).corner_radii(px(1.5)));
            dot(w, point(head.x, head.y - px(s * 0.06)), s * 0.028, col);
        }
        MascotMood::Confused => {
            // Tanda tanya `?` kecil mengapung di samping atas kepala
            let col = if dark { hsla(0.14, 0.94, 0.74, 0.94) } else { hsla(0.08, 0.88, 0.46, 0.94) };
            let qx = top_r.x + px(s * 0.04);
            let qy = top_r.y - px(s * 0.08 + (t * 3.5).sin().abs() * s * 0.04);
            arc_stroke(w, point(qx, qy - px(s * 0.04)), s * 0.048, s * 0.048, -std::f32::consts::PI, 0.35, 0., 1.5, col);
            dot(w, point(qx, qy + px(s * 0.045)), s * 0.022, col);
        }
        MascotMood::Smug => {
            // Kilau bintang jahil miring di samping kepala
            let col = if dark { hsla(0.14, 0.96, 0.76, 0.92) } else { hsla(0.11, 0.92, 0.50, 0.92) };
            let pt = point(top_r.x + px(s * 0.06), top_r.y - px(s * 0.04));
            let r = s * (0.045 + 0.015 * (t * 7.0).sin().abs());
            stroke_line(w, point(pt.x - px(r), pt.y), point(pt.x + px(r), pt.y), 1.4, col);
            stroke_line(w, point(pt.x, pt.y - px(r)), point(pt.x, pt.y + px(r)), 1.4, col);
        }
        MascotMood::Dizzy => {
            // 3 bintang kuning kecil berputar mengorbit di atas kepala!
            let col = if dark { hsla(0.14, 0.98, 0.74, 0.94) } else { hsla(0.11, 0.94, 0.50, 0.94) };
            let cy = head.y - px(s * 0.11);
            for k in 0..3 {
                let ang = t * 5.2 + k as f32 * 2.094;
                let sx = head.x + px(ang.cos() * s * 0.18);
                let sy = cy + px(ang.sin() * s * 0.055);
                dot(w, point(sx, sy), s * 0.032, col);
            }
        }
        MascotMood::Laughing => {
            // Tertawa terbahak: air mata bahagia memercik keluar + garis "ha-ha" bergetar di atas kepala.
            let tear = hsla(0.55, 0.90, if dark { 0.78 } else { 0.58 }, 0.9);
            for (side, fx) in [(-1.0f32, 0.33f32), (1.0, 0.67)] {
                let tp = (t * 2.6 + if side > 0. { 0.5 } else { 0. }).fract();
                let e = m.p(fx, 0.40);
                dot(w, point(e.x + px(side * s * (0.06 + tp * 0.12)), e.y - px(s * (tp * 0.10 - tp * tp * 0.16))), s * 0.022, Hsla { a: tear.a * (1.0 - tp), ..tear });
            }
            let col = if dark { hsla(0.13, 0.94, 0.74, 0.9) } else { hsla(0.10, 0.90, 0.48, 0.9) };
            for k in 0..3 {
                let jig = (t * 18.0 + k as f32).sin() * s * 0.012;
                let x = head.x + px(s * (-0.12 + k as f32 * 0.12));
                let y = head.y - px(s * (0.12 + (k % 2) as f32 * 0.04)) + px(jig);
                stroke_line(w, point(x - px(s * 0.03), y), point(x + px(s * 0.03), y - px(s * 0.04)), 1.5, col);
            }
        }
        MascotMood::Annoyed => {
            // Awan kusut kecil (coretan melingkar) di atas kepala.
            let col = if dark { hsla(0.0, 0.0, 0.72, 0.85) } else { hsla(0.0, 0.0, 0.32, 0.85) };
            let c = point(top_r.x + px(s * 0.02), top_r.y - px(s * 0.10));
            for k in 0..4 {
                let a = t * 6.0 + k as f32 * 1.7;
                let off = point(c.x + px(a.cos() * s * 0.03), c.y + px(a.sin() * s * 0.02));
                arc_stroke(w, off, s * (0.04 + k as f32 * 0.008), s * 0.03, 0., std::f32::consts::TAU, a * 0.3, 1.1, col);
            }
        }
        MascotMood::Scared => {
            // Tetes keringat dingin besar di sisi kepala + garis gemetar.
            let sweat = hsla(0.56, 0.85, if dark { 0.76 } else { 0.60 }, 0.92);
            let sp = (t * 1.2).fract();
            let c = point(top_l.x - px(s * 0.02), top_l.y + px(s * (0.04 + sp * 0.10)));
            ellipse(w, c, s * 0.03, s * 0.045, sweat);
            poly(w, &[point(c.x - px(s * 0.025), c.y - px(s * 0.02)), point(c.x + px(s * 0.025), c.y - px(s * 0.02)), point(c.x, c.y - px(s * 0.08))], sweat);
            let line = if dark { hsla(0.6, 0.3, 0.8, 0.6) } else { hsla(0.6, 0.3, 0.4, 0.6) };
            for side in [-1.0f32, 1.0] {
                let base = m.p(if side < 0. { 0.10 } else { 0.90 }, 0.36);
                let j = (t * 30.0).sin() * s * 0.01;
                stroke_line(w, point(base.x + px(side * s * 0.04 + j), base.y - px(s * 0.04)), point(base.x + px(side * s * 0.08 + j), base.y - px(s * 0.02)), 1.2, line);
                stroke_line(w, point(base.x + px(side * s * 0.04 - j), base.y + px(s * 0.03)), point(base.x + px(side * s * 0.08 - j), base.y + px(s * 0.03)), 1.2, line);
            }
        }
        MascotMood::Proud => {
            // Bintang emas berkilau di atas kepala + kilau kecil di sampingnya.
            let gold = if dark { hsla(0.13, 0.96, 0.66, 0.95) } else { hsla(0.11, 0.92, 0.50, 0.95) };
            let c = point(head.x, head.y - px(s * (0.16 + 0.02 * (t * 3.0).sin())));
            let r = s * 0.07;
            let mut pts = Vec::with_capacity(10);
            for k in 0..10 {
                let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
                let rr = if k % 2 == 0 { r } else { r * 0.45 };
                pts.push(point(c.x + px(a.cos() * rr), c.y + px(a.sin() * rr)));
            }
            poly(w, &pts, gold);
            mini_sparkle(w, point(c.x + px(s * 0.14), c.y + px(s * 0.04)), s * 0.035 * (0.6 + 0.4 * (t * 5.0).sin().abs()), gold);
        }
        MascotMood::Bored => {
            // Titik-titik "…" muncul satu per satu di samping kepala.
            let col = if dark { hsla(0.0, 0.0, 0.78, 0.85) } else { hsla(0.0, 0.0, 0.38, 0.85) };
            let shown = ((t * 1.2).fract() * 4.0) as usize;
            for k in 0..shown.min(3) {
                dot(w, point(top_r.x + px(s * (0.04 + k as f32 * 0.06)), top_r.y - px(s * 0.04)), s * 0.02, col);
            }
        }
    }
}
