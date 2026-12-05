//! Ekosistem multi-maskot (`MascotTroupe`): 1–8 maskot yang hidup bebas di sepanjang tepi atas composer.
//! Mendukung:
//! - Kemunculan acak langsung saat sesi baru / ganti suasana, plus kedatangan & kepergian bertahap yang lucu.
//! - Gerak bebas kontinyu di seluruh lebar composer (bukan titik tetap).
//! - Aktivitas bersamaan: bermain bersama semuanya, berkelompok kecil, maupun sendirian (59 aktivitas solo).
//! - 14 adegan sosial lucu & imut dengan prop lintas-composer (kejar kupu-kupu bersama, bola menggelinding
//!   dan jatuh ke ujung composer, rebutan makanan, berantem kartun, usil/jail, tidur bareng, piknik, dll.).
use super::super::backdrop::{arc_stroke, dot, ellipse, poly, rnd};
use super::activities::{Diet, EyeMode, MascotActivity, MascotLife, MascotPose};
use super::{paint_animated, Mascot};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};

pub const MIN_MASCOTS: usize = 1;
pub const MAX_MASCOTS: usize = 8;

/// Adegan sosial bersama (berkelompok 2–4 maskot atau ramai-ramai seluruh rombongan).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupEventKind {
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
}

impl GroupEventKind {
    pub const ALL: [GroupEventKind; 14] = [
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
    ];

    /// Rentang jumlah peserta ideal `(min, max)`.
    pub fn participants_range(self) -> (usize, usize) {
        match self {
            Self::PrankTickle => (2, 2),
            Self::CartoonFight => (2, 3),
            Self::FoodTugOfWar => (2, 4),
            Self::HideAndSeek | Self::BubblePopParty | Self::TagChase => (2, 6),
            Self::TowerBounce => (3, 8),
            Self::ChaseButterfly
            | Self::BallRollEdge
            | Self::GroupNapPile
            | Self::SharePicnic
            | Self::DanceParty
            | Self::CongaParade
            | Self::StarWatchTogether => (2, 8),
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
        )
    }

    fn base_duration(self, r: f32) -> f32 {
        match self {
            Self::PrankTickle => 6.4 + r * 1.8,
            Self::CartoonFight => 6.8 + r * 2.0,
            Self::FoodTugOfWar => 7.2 + r * 2.2,
            Self::BallRollEdge => 8.8 + r * 2.0,
            Self::ChaseButterfly => 8.5 + r * 3.0,
            Self::GroupNapPile => 9.5 + r * 3.5,
            Self::SharePicnic => 8.8 + r * 3.0,
            Self::DanceParty => 8.5 + r * 3.0,
            Self::CongaParade => 7.8 + r * 2.5,
            Self::HideAndSeek => 8.4 + r * 2.4,
            Self::BubblePopParty => 8.2 + r * 2.6,
            Self::TagChase => 8.0 + r * 2.6,
            Self::StarWatchTogether => 8.6 + r * 2.8,
            Self::TowerBounce => 7.2 + r * 2.2,
        }
    }
}

#[derive(Clone, Debug)]
enum Presence {
    EnterPeek { elapsed: f32, dur: f32 },
    EnterEdge { from_left: bool, start_x: f32, target_x: f32, elapsed: f32, dur: f32 },
    Active,
    Leaving { mode_dip: bool, to_left: bool, start_x: f32, elapsed: f32, dur: f32 },
}

impl Presence {
    fn is_active(&self) -> bool {
        matches!(self, Self::Active)
    }

    fn is_leaving(&self) -> bool {
        matches!(self, Self::Leaving { .. })
    }
}

#[derive(Clone, Debug)]
struct Member {
    id: u32,
    mascot: Mascot,
    is_lead: bool,
    pos_x: f32,
    facing_left: bool,
    life: MascotLife,
    presence: Presence,
    phase: f32,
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
}

/// Orkestrator kehidupan 1–8 maskot di sepanjang tepi atas composer.
#[derive(Clone, Debug)]
pub struct MascotTroupe {
    members: Vec<Member>,
    events: Vec<GroupEvent>,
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

    /// Pilih teman baru yang berbeda dari semua maskot yang sedang hadir.
    fn pick_friend(&mut self) -> Mascot {
        let taken: Vec<Mascot> = self.members.iter().map(|m| m.mascot).collect();
        let pool: Vec<Mascot> = Mascot::ALL.into_iter().filter(|m| !taken.contains(m)).collect();
        if pool.is_empty() {
            return Mascot::ALL[0];
        }
        let r = self.next_rand(503);
        pool[((r * pool.len() as f32) as usize) % pool.len()]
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
        best_x
    }

    /// Inisialisasi ulang rombongan saat sesi baru dibuat atau suasana/maskot diganti.
    /// Langsung memunculkan jumlah acak (1..=5) di posisi acak bebas; sebagian langsung hadir,
    /// sebagian bisa muncul bertahap lewat animasi intip, dan teman lain menyusul/pergi seiring waktu.
    pub fn reset_for_mood(&mut self, primary: Mascot, seed: u32) {
        self.seed = seed;
        self.step = 0;
        self.members.clear();
        self.events.clear();
        self.last_primary = Some(primary);

        // Jumlah awal acak 1..=5 agar sesi baru / ganti suasana kadang tenang (1-2) dan kadang langsung ramai (3-5)!
        let r_cnt = self.next_rand(313);
        let initial_count = if r_cnt < 0.16 {
            1
        } else if r_cnt < 0.42 {
            2
        } else if r_cnt < 0.68 {
            3
        } else if r_cnt < 0.88 {
            4
        } else {
            5
        };

        // Anggota utama (lead) selalu hadir sejak awal di posisi acak bebas.
        let lead_x = 0.10 + self.next_rand(359) * 0.80;
        self.spawn_member(primary, true, lead_x, Presence::Active);

        for i in 1..initial_count {
            let friend = self.pick_friend();
            let fx = self.pick_free_x();
            // Mayoritas langsung hadir; 1-2 teman terakhir bisa muncul dengan animasi intip cepat (bertahap manis).
            let r_ent = self.next_rand(389 + i as u32 * 17);
            let presence = if i >= 2 && r_ent < 0.45 {
                Presence::EnterPeek { elapsed: -(i as f32 * 0.35), dur: 0.95 }
            } else {
                Presence::Active
            };
            self.spawn_member(friend, false, fx, presence);
        }

        // Jadwalkan perubahan populasi & event sosial pertama dalam waktu dekat agar terasa langsung hidup.
        self.pop_timer = 7.5 + self.next_rand(419) * 9.5;
        self.event_timer = if initial_count >= 2 { 1.8 + self.next_rand(443) * 2.4 } else { 5.0 };
    }

    fn spawn_member(&mut self, mascot: Mascot, is_lead: bool, target_x: f32, presence: Presence) {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let m_seed = self.seed.wrapping_add(id.wrapping_mul(7919));
        let start_x = match &presence {
            Presence::EnterEdge { start_x, .. } => *start_x,
            _ => target_x,
        };
        let facing_left = match &presence {
            Presence::EnterEdge { from_left, .. } => !*from_left,
            _ => target_x > 0.5,
        };
        let mut life = MascotLife::new_at(m_seed, target_x);
        life.sync_pos(target_x, facing_left);
        let phase = rnd(m_seed, 173) * 5.0;
        self.members.push(Member {
            id,
            mascot,
            is_lead,
            pos_x: start_x,
            facing_left,
            life,
            presence,
            phase,
            pose: MascotPose::idle(),
        });
    }

    fn is_in_event(&self, member_id: u32) -> bool {
        self.events.iter().any(|e| e.members.contains(&member_id))
    }

    /// Tambah 1 teman baru dengan animasi masuk bertahap (intip naik dari composer atau jalan masuk dari pinggir).
    fn invite_friend(&mut self) {
        if self.members.len() >= MAX_MASCOTS {
            return;
        }
        let friend = self.pick_friend();
        let target_x = self.pick_free_x();
        let r_mode = self.next_rand(701);
        let presence = if r_mode < 0.52 {
            Presence::EnterPeek { elapsed: 0., dur: 1.05 }
        } else {
            let from_left = target_x < 0.5;
            let start_x = if from_left { -0.07 } else { 1.07 };
            let dist = (target_x - start_x).abs();
            Presence::EnterEdge {
                from_left,
                start_x,
                target_x,
                elapsed: 0.,
                dur: (dist / 0.19).clamp(1.3, 3.6),
            }
        };
        self.spawn_member(friend, false, target_x, presence);
    }

    /// Minta 1 teman non-lead yang sedang tidak sibuk di event untuk pamit melambai lalu pergi.
    fn dismiss_friend(&mut self) {
        let non_leaving = self.members.iter().filter(|m| !m.presence.is_leaving()).count();
        if non_leaving <= MIN_MASCOTS {
            return;
        }
        let candidates: Vec<usize> = self
            .members
            .iter()
            .enumerate()
            .filter(|(_, m)| !m.is_lead && m.presence.is_active() && !self.is_in_event(m.id))
            .map(|(idx, _)| idx)
            .collect();
        if candidates.is_empty() {
            return;
        }
        let r = self.next_rand(751);
        let idx = candidates[((r * candidates.len() as f32) as usize) % candidates.len()];
        let mode_dip = self.next_rand(769) < 0.55;
        let m = &mut self.members[idx];
        let to_left = m.pos_x < 0.5;
        let start_x = m.pos_x;
        let exit_dur = if mode_dip {
            2.15
        } else {
            let edge = if to_left { -0.08 } else { 1.08 };
            1.1 + ((edge - start_x).abs() / 0.18).clamp(1.1, 3.2)
        };
        m.presence = Presence::Leaving { mode_dip, to_left, start_x, elapsed: 0., dur: exit_dur };
    }

    /// Atur dinamika bertambah/berkurangnya jumlah maskot (1..=8) secara bertahap dan alami.
    fn step_population(&mut self, dt: f32) {
        self.pop_timer -= dt;
        if self.pop_timer > 0. {
            return;
        }
        let r_next = self.next_rand(811);
        self.pop_timer = 10.5 + r_next * 13.5;

        let active_count = self.members.iter().filter(|m| !m.presence.is_leaving()).count();
        let r = self.next_rand(827);
        if active_count <= MIN_MASCOTS {
            if r < 0.82 {
                self.invite_friend();
            }
        } else if active_count >= MAX_MASCOTS {
            if r < 0.72 {
                self.dismiss_friend();
            }
        } else {
            // 2..=7: bisa bertambah (kadang 2 teman sekaligus jika masih <= 6!) atau berkurang
            let grow_chance = if active_count <= 3 { 0.65 } else if active_count <= 5 { 0.50 } else { 0.35 };
            if r < grow_chance {
                self.invite_friend();
                if active_count <= 5 && self.next_rand(853) < 0.28 {
                    self.invite_friend();
                }
            } else if r < grow_chance + 0.36 {
                self.dismiss_friend();
            }
        }
    }

    /// Bentuk event sosial baru: bisa semua bersama, kelompok kecil (2–4), atau biarkan solo!
    fn step_event_spawner(&mut self, dt: f32) {
        self.event_timer -= dt;
        if self.event_timer > 0. {
            return;
        }
        self.event_timer = 3.8 + self.next_rand(907) * 4.4;

        let free_ids: Vec<u32> = self
            .members
            .iter()
            .filter(|m| m.presence.is_active() && !self.is_in_event(m.id))
            .map(|m| m.id)
            .collect();
        if free_ids.len() < 2 || self.events.len() >= 3 {
            return;
        }

        let r_mode = self.next_rand(941);
        // 18% biarkan anggota bebas tetap solo (menikmati 59 aktivitas solo)
        if r_mode < 0.18 {
            return;
        }

        let total_active = self.members.iter().filter(|m| m.presence.is_active()).count();
        let want_all = free_ids.len() == total_active && total_active >= 2 && r_mode >= 0.68;

        // Pilih jenis event yang cocok dengan jumlah peserta bebas
        let pool: Vec<GroupEventKind> = GroupEventKind::ALL
            .into_iter()
            .filter(|k| {
                let (lo, _) = k.participants_range();
                lo <= free_ids.len()
                    && (!want_all || k.suits_all())
                    && !self.events.iter().any(|e| e.kind == *k)
            })
            .collect();
        if pool.is_empty() {
            return;
        }
        let kind = pool[((self.next_rand(971) * pool.len() as f32) as usize) % pool.len()];
        let (lo, hi) = kind.participants_range();
        let max_take = hi.min(free_ids.len());
        let count = if want_all {
            max_take
        } else if lo == max_take {
            lo
        } else {
            // Kelompok kecil (2..=4) supaya sisa rombongan bisa membentuk grup lain atau solo!
            let cap = max_take.min(4).max(lo);
            lo + ((self.next_rand(997) * (cap - lo + 1) as f32) as usize).min(cap - lo)
        };

        // Acak urutan pemilihan peserta agar selalu berganti pasangan/grup
        let mut shuffled = free_ids;
        for i in (1..shuffled.len()).rev() {
            let j = ((self.next_rand(1013 + i as u32) * (i + 1) as f32) as usize) % (i + 1);
            shuffled.swap(i, j);
        }
        let chosen: Vec<u32> = shuffled.into_iter().take(count).collect();

        // Tentukan titik pusat acak (bebas di sepanjang composer, bukan titik tetap)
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

        self.events.push(GroupEvent {
            kind,
            members: chosen,
            elapsed: 0.,
            duration,
            anchor_x,
            dir_right,
            seed: ev_seed,
        });
    }

    /// Majukan seluruh simulasi rombongan sebesar `dt` detik dan kembalikan snapshot frame siap gambar.
    pub fn advance(&mut self, dt: f32, primary: Mascot, generation: u64, animate: bool) -> TroupeFrame {
        if self.members.is_empty() || self.last_generation != generation {
            self.last_generation = generation;
            let new_seed = self.seed.wrapping_add((generation as u32).wrapping_mul(0x9E37_79B9)).wrapping_add(13);
            self.reset_for_mood(primary, new_seed);
        } else if self.last_primary != Some(primary) {
            self.last_primary = Some(primary);
            if let Some(lead) = self.members.iter_mut().find(|m| m.is_lead) {
                lead.mascot = primary;
            }
            // Hindari duplikat bila teman kebetulan sama dengan primary baru
            for idx in 0..self.members.len() {
                if !self.members[idx].is_lead && self.members[idx].mascot == primary {
                    let replacement = self.pick_friend();
                    self.members[idx].mascot = replacement;
                }
            }
        }

        let dt = if animate { dt.clamp(0., 0.25) } else { 0. };

        if animate {
            self.step_population(dt);
            self.step_event_spawner(dt);

            // 1) Update fase masuk/keluar anggota
            let mut finished_leaving = Vec::new();
            for m in &mut self.members {
                match &mut m.presence {
                    Presence::EnterPeek { elapsed, dur } => {
                        *elapsed += dt;
                        let p = (*elapsed / (*dur).max(0.1)).clamp(0., 1.);
                        if *elapsed < 0. {
                            m.pose = MascotPose { dy: 1.05, ..MascotPose::idle() };
                        } else {
                            // Muncul naik dari balik composer dengan efek membal manis
                            let inv = 1.0 - p;
                            let bounce = (p * std::f32::consts::PI * 2.2).sin() * 0.08 * inv;
                            let dy = inv * inv * 0.92 - bounce;
                            m.pose = MascotPose {
                                activity: if p > 0.65 { MascotActivity::WaveHello } else { MascotActivity::Idle },
                                progress: p,
                                act_secs: *elapsed,
                                flip_x: m.facing_left,
                                dy,
                                sx: 1.0 + 0.08 * (1.0 - p),
                                sy: 1.0 - 0.06 * (1.0 - p),
                                tilt: (p * 10.0).sin() * 0.05 * inv,
                                eye_mode: if p > 0.45 { EyeMode::Happy } else { EyeMode::Normal },
                                munch: 0.,
                            };
                            if p >= 1.0 {
                                m.presence = Presence::Active;
                                m.life.sync_pos(m.pos_x, m.facing_left);
                            }
                        }
                    }
                    Presence::EnterEdge { from_left, start_x, target_x, elapsed, dur } => {
                        *elapsed += dt;
                        let p = (*elapsed / (*dur).max(0.1)).clamp(0., 1.);
                        let ease = p * p * (3.0 - 2.0 * p);
                        m.pos_x = *start_x + (*target_x - *start_x) * ease;
                        m.facing_left = !*from_left;
                        let hop = (*elapsed * 8.2).sin().abs();
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: *elapsed,
                            flip_x: m.facing_left,
                            dy: -0.065 * hop,
                            sx: 1.0 + 0.04 * (1.0 - hop),
                            sy: 1.0 - 0.04 * (1.0 - hop),
                            tilt: (*elapsed * 8.2).sin() * 0.065,
                            eye_mode: EyeMode::Happy,
                            munch: 0.,
                        };
                        if p >= 1.0 {
                            m.pos_x = *target_x;
                            m.presence = Presence::Active;
                            m.life.sync_pos(m.pos_x, m.facing_left);
                        }
                    }
                    Presence::Leaving { mode_dip, to_left, start_x, elapsed, dur } => {
                        *elapsed += dt;
                        let t = *elapsed;
                        if t < 1.05 {
                            // Melambai pamit dulu sebelum pergi
                            m.pose = MascotPose {
                                activity: MascotActivity::WaveHello,
                                progress: (t / 1.05).clamp(0., 1.),
                                act_secs: t,
                                flip_x: m.facing_left,
                                dy: -0.04 * (t * 8.0).sin().abs(),
                                sx: 1.0,
                                sy: 1.0,
                                tilt: (t * 8.5).sin() * 0.09,
                                eye_mode: EyeMode::Happy,
                                munch: 0.,
                            };
                        } else if *mode_dip {
                            let p = ((t - 1.05) / (*dur - 1.05).max(0.2)).clamp(0., 1.);
                            m.pose = MascotPose {
                                activity: MascotActivity::Idle,
                                progress: p,
                                act_secs: t,
                                flip_x: m.facing_left,
                                dy: p * p * 0.96,
                                sx: 1.0 - 0.04 * p,
                                sy: 1.0 + 0.04 * p,
                                tilt: 0.,
                                eye_mode: EyeMode::Happy,
                                munch: 0.,
                            };
                            if p >= 1.0 {
                                finished_leaving.push(m.id);
                            }
                        } else {
                            let p = ((t - 1.05) / (*dur - 1.05).max(0.2)).clamp(0., 1.);
                            let edge = if *to_left { -0.08 } else { 1.08 };
                            m.pos_x = *start_x + (edge - *start_x) * p;
                            m.facing_left = *to_left;
                            let hop = (t * 7.8).sin().abs();
                            m.pose = MascotPose {
                                activity: MascotActivity::Idle,
                                progress: p,
                                act_secs: t,
                                flip_x: m.facing_left,
                                dy: -0.055 * hop,
                                sx: 1.0,
                                sy: 1.0,
                                tilt: (t * 7.8).sin() * 0.06,
                                eye_mode: EyeMode::Normal,
                                munch: 0.,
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

            // 2) Update event sosial aktif dan koreografi tiap peserta
            let mut finished_events = Vec::new();
            for (ei, ev) in self.events.iter_mut().enumerate() {
                ev.elapsed += dt;
                if ev.elapsed >= ev.duration || ev.members.len() < 2 {
                    finished_events.push(ei);
                }
            }
            // Kembalikan anggota event yang selesai ke mode solo dari posisi terakhirnya
            for &ei in finished_events.iter().rev() {
                let ev = self.events.remove(ei);
                for mid in ev.members {
                    if let Some(m) = self.members.iter_mut().find(|m| m.id == mid) {
                        m.life.sync_pos(m.pos_x, m.facing_left);
                        m.life.finish_now();
                    }
                }
            }

            // Kumpulkan daftar anggota yang ikut event
            let in_event_ids: Vec<u32> = self.events.iter().flat_map(|e| e.members.iter().copied()).collect();

            // 3) Majukan anggota solo (yang Active & tidak sedang ikut event)
            for m in &mut self.members {
                if m.presence.is_active() && !in_event_ids.contains(&m.id) {
                    let (nx, pose) = m.life.advance(dt, m.mascot, true);
                    m.pos_x = nx;
                    m.facing_left = m.life.facing_left();
                    m.pose = pose;
                }
            }

            // Pemisahan ruang pribadi halus untuk anggota solo agar tidak saling bertumpuk pas satu titik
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
                        self.members[ia].pos_x = self.members[ia].life.pos_x;
                        self.members[ib].life.nudge_pos(sign * push);
                        self.members[ib].pos_x = self.members[ib].life.pos_x;
                    }
                }
            }

            // 4) Koreografi setiap event sosial aktif
            let events_clone = self.events.clone();
            for ev in &events_clone {
                apply_event_choreography(ev, &mut self.members, dt);
            }
        } else {
            // Mode Hemat (0 fps): tampilkan pose diam rapi
            for m in &mut self.members {
                m.pose = MascotPose { flip_x: m.facing_left, ..MascotPose::idle() };
            }
        }

        // Bangun snapshot render (urutkan ringan agar z-order stabil)
        let render_members: Vec<RenderMember> = self
            .members
            .iter()
            .filter(|m| !matches!(m.presence, Presence::EnterPeek { elapsed, .. } if elapsed < 0.))
            .map(|m| RenderMember {
                mascot: m.mascot,
                pos_x: m.pos_x,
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

        TroupeFrame { members: render_members, events: event_snapshots }
    }
}

/// Gerakkan `cur` mulus mendekati `target` dengan kecepatan maksimum `speed` (unit normalized/detik).
fn steer(cur: f32, target: f32, speed: f32, dt: f32) -> f32 {
    let diff = target - cur;
    let max_step = speed * dt;
    if diff.abs() <= max_step { target } else { cur + diff.signum() * max_step }
}

/// Posisi kupu-kupu bebas melintasi composer pada detik `t` untuk `ChaseButterfly`.
fn butterfly_pos(t: f32, seed: u32) -> (f32, f32) {
    let ph = rnd(seed, 1103) * 6.28;
    let x = (0.5 + 0.39 * (t * 0.85 + ph).sin() + 0.08 * (t * 2.1 + ph * 1.7).cos()).clamp(0.06, 0.94);
    let y_above = 0.24 + 0.22 * (t * 1.65 + ph).sin().abs() + 0.06 * (t * 3.7).cos();
    (x, y_above)
}

/// Terapkan koreografi posisi & pose untuk seluruh peserta dalam satu `GroupEvent`.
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
                    // Tiap maskot mengejar posisi kupu-kupu dengan offset kecil agar terlihat riuh & alami
                    let spread = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.068;
                    let target = (bx + spread).clamp(0.04, 0.96);
                    let speed = 0.26 + (rank % 3) as f32 * 0.035;
                    let prev = m.pos_x;
                    m.pos_x = steer(m.pos_x, target, speed, dt);
                    m.facing_left = bx < m.pos_x - 0.01 || (m.pos_x - prev) < -0.0005;
                    let near = ((m.pos_x - bx).abs() < 0.14) && by < 0.36;
                    let run = (t * 9.5 + rank as f32 * 1.3).sin().abs();
                    let leap = if near { (t * 6.5 + rank as f32).sin().abs() * 0.19 } else { 0. };
                    m.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: m.facing_left,
                        dy: -0.055 * run - leap,
                        sx: 1.0 - 0.06 * leap.min(0.14),
                        sy: 1.0 + 0.10 * leap.min(0.14),
                        tilt: if m.facing_left { -0.10 } else { 0.10 } * run,
                        eye_mode: if near { EyeMode::Surprised } else { EyeMode::Look(if m.facing_left { -0.8 } else { 0.8 }, -0.9) },
                        munch: 0.,
                    };
                }
            }
        }
        GroupEventKind::BallRollEdge => {
            let edge_x = if ev.dir_right { 0.94 } else { 0.06 };
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    if p < 0.48 {
                        // Fase 1: Main oper-operan bola
                        let slot = (0.20 + (rank as f32 / (n - 1).max(1) as f32) * 0.60).clamp(0.08, 0.92);
                        m.pos_x = steer(m.pos_x, slot, 0.24, dt);
                        let pass_phase = (t * 1.55) % 2.0;
                        let ball_t = if pass_phase < 1.0 { pass_phase } else { 2.0 - pass_phase };
                        let ball_x = 0.20 + ball_t * 0.60;
                        m.facing_left = ball_x < m.pos_x;
                        let near = (m.pos_x - ball_x).abs() < 0.12;
                        let kick = if near { (t * 10.0).sin().abs() * 0.14 } else { 0.03 * (t * 4.5 + rank as f32).sin().abs() };
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: t,
                            flip_x: m.facing_left,
                            dy: -kick,
                            sx: 1.0,
                            sy: 1.0 + 0.05 * kick,
                            tilt: if near { (t * 10.0).sin() * 0.12 } else { 0. },
                            eye_mode: EyeMode::Happy,
                            munch: 0.,
                        };
                    } else if p < 0.72 {
                        // Fase 2: Bola menggelinding cepat ke ujung → maskot berlari mengejar ke ujung!
                        let offset = if ev.dir_right { -(rank as f32 * 0.062) } else { rank as f32 * 0.062 };
                        let target = (edge_x + offset).clamp(0.04, 0.96);
                        m.pos_x = steer(m.pos_x, target, 0.34, dt);
                        m.facing_left = !ev.dir_right;
                        let sprint = (t * 12.0 + rank as f32).sin().abs();
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: t,
                            flip_x: m.facing_left,
                            dy: -0.07 * sprint,
                            sx: 1.03,
                            sy: 0.97,
                            tilt: if ev.dir_right { 0.14 } else { -0.14 },
                            eye_mode: EyeMode::Surprised,
                            munch: 0.,
                        };
                    } else {
                        // Fase 3: Melongok ke bawah ujung composer melihat bola jatuh!
                        let offset = if ev.dir_right { -(rank as f32 * 0.062) } else { rank as f32 * 0.062 };
                        let target = (edge_x + offset).clamp(0.04, 0.96);
                        m.pos_x = steer(m.pos_x, target, 0.25, dt);
                        m.facing_left = !ev.dir_right;
                        let laugh_end = p > 0.89;
                        let lean = if ev.dir_right { 0.18 } else { -0.18 };
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: t,
                            flip_x: m.facing_left,
                            dy: if laugh_end { -0.05 * (t * 10.0).sin().abs() } else { 0.03 },
                            sx: 1.0,
                            sy: 1.0,
                            tilt: if laugh_end { (t * 9.0).sin() * 0.08 } else { lean },
                            eye_mode: if laugh_end { EyeMode::Happy } else { EyeMode::Look(if ev.dir_right { 0.9 } else { -0.9 }, 1.0) },
                            munch: 0.,
                        };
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
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: t,
                            flip_x: m.facing_left,
                            dy: -0.02 * strain.abs(),
                            sx: 1.07,
                            sy: 0.93,
                            // Condong menarik menjauhi pusat makanan!
                            tilt: if left_side { -0.17 } else { 0.17 } + strain * 0.03,
                            eye_mode: EyeMode::Fierce,
                            munch: 0.,
                        };
                    } else {
                        // Pop! Makanan terbagi → sama-sama mengunyah senang!
                        let chomp = (t * 9.0 + rank as f32).sin().abs();
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: t,
                            flip_x: m.facing_left,
                            dy: -0.04 * chomp,
                            sx: 1.0 + 0.04 * chomp,
                            sy: 1.0 - 0.04 * chomp,
                            tilt: (t * 4.0 + rank as f32).sin() * 0.05,
                            eye_mode: EyeMode::Happy,
                            munch: chomp,
                        };
                    }
                }
            }
        }
        GroupEventKind::CartoonFight => {
            let makeup = p >= 0.72;
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let left_side = rank % 2 == 0;
                    let gap = if makeup { 0.09 } else { 0.036 + 0.024 * (t * 11.0 + rank as f32).sin().abs() };
                    let extra = (rank / 2) as f32 * 0.05;
                    let target = (ev.anchor_x + if left_side { -(gap + extra) } else { gap + extra }).clamp(0.05, 0.95);
                    m.pos_x = steer(m.pos_x, target, 0.34, dt);
                    m.facing_left = !left_side;
                    if !makeup {
                        let rumble = (t * 17.0 + rank as f32 * 2.1).sin();
                        let hop = (t * 11.5 + rank as f32 * 1.4).sin().abs();
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: t,
                            flip_x: m.facing_left,
                            dy: -0.095 * hop,
                            sx: 1.0 + 0.07 * rumble,
                            sy: 1.0 - 0.07 * rumble,
                            tilt: rumble * 0.19,
                            eye_mode: EyeMode::Fierce,
                            munch: 0.,
                        };
                    } else {
                        // Selesai berantem → saling tersenyum baikan!
                        let sway = (t * 4.5 + rank as f32).sin();
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: t,
                            flip_x: m.facing_left,
                            dy: -0.025 * sway.abs(),
                            sx: 1.0,
                            sy: 1.0,
                            tilt: sway * 0.07,
                            eye_mode: EyeMode::Happy,
                            munch: 0.,
                        };
                    }
                }
            }
        }
        GroupEventKind::PrankTickle => {
            // Member 0 = si jahil, Member 1 = korban!
            let victim_x = ev.anchor_x.clamp(0.22, 0.78);
            let from_left = ev.dir_right;
            let sign = if from_left { -1.0 } else { 1.0 };
            let prankster_id = ev.members[0];
            let victim_id = ev.members[1];

            if let Some(prankster) = members.iter_mut().find(|m| m.id == prankster_id) {
                if p < 0.36 {
                    // Mengendap pelan mendekati belakang korban
                    let sp = (p / 0.36).clamp(0., 1.);
                    let start = (victim_x + sign * 0.24).clamp(0.05, 0.95);
                    let end = (victim_x + sign * 0.068).clamp(0.05, 0.95);
                    prankster.pos_x = steer(prankster.pos_x, start + (end - start) * sp, 0.26, dt);
                    prankster.facing_left = !from_left;
                    prankster.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: prankster.facing_left,
                        dy: 0.04,
                        sx: 1.06,
                        sy: 0.90,
                        tilt: -sign * 0.12,
                        eye_mode: EyeMode::Look(-sign * 0.9, 0.),
                        munch: 0.,
                    };
                } else if p < 0.56 {
                    // BOO! Melompat mengagetkan / menggelitik!
                    let burst = ((p - 0.36) / 0.20).clamp(0., 1.);
                    prankster.facing_left = !from_left;
                    prankster.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: prankster.facing_left,
                        dy: -0.14 * (burst * std::f32::consts::PI).sin(),
                        sx: 0.96,
                        sy: 1.08,
                        tilt: -sign * 0.16,
                        eye_mode: EyeMode::Happy,
                        munch: 0.,
                    };
                } else {
                    // Tertawa terpingkal lalu kabur lari kecil!
                    let flee_x = (victim_x + sign * 0.30).clamp(0.05, 0.95);
                    prankster.pos_x = steer(prankster.pos_x, flee_x, 0.26, dt);
                    prankster.facing_left = from_left;
                    let giggle = (t * 14.0).sin().abs();
                    prankster.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: prankster.facing_left,
                        dy: -0.075 * giggle,
                        sx: 1.0 + 0.05 * giggle,
                        sy: 1.0 - 0.04 * giggle,
                        tilt: (t * 14.0).sin() * 0.12,
                        eye_mode: EyeMode::Happy,
                        munch: 0.,
                    };
                }
            }

            if let Some(victim) = members.iter_mut().find(|m| m.id == victim_id) {
                if p < 0.36 {
                    // Korban sedang santai / mengantuk tidak sadar apa-apa!
                    victim.pos_x = steer(victim.pos_x, victim_x, 0.22, dt);
                    victim.facing_left = from_left; // membelakangi si jahil!
                    victim.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: victim.facing_left,
                        dy: 0.02 * (t * 2.0).sin(),
                        sx: 1.0,
                        sy: 0.98,
                        tilt: (t * 1.4).sin() * 0.04,
                        eye_mode: EyeMode::Sleep,
                        munch: 0.,
                    };
                } else if p < 0.58 {
                    // KAGET MELONCAT TINGGI!
                    let sp = ((p - 0.36) / 0.22).clamp(0., 1.);
                    let jump = (sp * std::f32::consts::PI).sin();
                    victim.facing_left = !from_left;
                    victim.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: victim.facing_left,
                        dy: -0.25 * jump,
                        sx: 0.90 + 0.10 * (1.0 - jump),
                        sy: 1.14 * jump + (1.0 - jump),
                        tilt: (t * 22.0).sin() * 0.09,
                        eye_mode: EyeMode::Surprised,
                        munch: 0.,
                    };
                } else {
                    // Mengejar si jahil dengan gemas!
                    let chase_x = (victim_x + sign * 0.21).clamp(0.05, 0.95);
                    victim.pos_x = steer(victim.pos_x, chase_x, 0.24, dt);
                    victim.facing_left = from_left;
                    let run = (t * 11.5).sin().abs();
                    victim.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: victim.facing_left,
                        dy: -0.065 * run,
                        sx: 1.0,
                        sy: 1.0,
                        tilt: sign * 0.13,
                        eye_mode: EyeMode::Fierce,
                        munch: 0.,
                    };
                }
            }
        }
        GroupEventKind::GroupNapPile => {
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let offset = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.064;
                    let target = (ev.anchor_x + offset).clamp(0.05, 0.95);
                    m.pos_x = steer(m.pos_x, target, 0.20, dt);
                    let lean_in = if offset < -0.01 { 0.09 } else if offset > 0.01 { -0.09 } else { 0.02 * (t * 1.3).sin() };
                    let breath = (t * 1.9 + rank as f32 * 0.7).sin();
                    m.facing_left = offset > 0.;
                    m.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: m.facing_left,
                        dy: 0.075 + 0.014 * breath,
                        sx: 1.05 + 0.03 * breath,
                        sy: 0.90 - 0.03 * breath,
                        tilt: lean_in,
                        eye_mode: EyeMode::Sleep,
                        munch: 0.,
                    };
                }
            }
        }
        GroupEventKind::SharePicnic => {
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let side = if rank % 2 == 0 { -1.0 } else { 1.0 };
                    let tier = (rank / 2) as f32;
                    let target = (ev.anchor_x + side * (0.085 + tier * 0.068)).clamp(0.05, 0.95);
                    m.pos_x = steer(m.pos_x, target, 0.22, dt);
                    m.facing_left = side > 0.;
                    let chew = (t * 8.2 + rank as f32 * 1.1).sin().abs();
                    m.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: m.facing_left,
                        dy: -0.028 * chew,
                        sx: 1.0 + 0.035 * chew,
                        sy: 1.0 - 0.035 * chew,
                        tilt: -side * 0.045,
                        eye_mode: EyeMode::Happy,
                        munch: chew,
                    };
                }
            }
        }
        GroupEventKind::DanceParty => {
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let offset = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.095;
                    let target = (ev.anchor_x + offset).clamp(0.05, 0.95);
                    m.pos_x = steer(m.pos_x, target, 0.24, dt);
                    let beat = (t * 6.8 + rank as f32 * 0.55).sin();
                    let bounce = beat.abs();
                    m.facing_left = beat < 0.;
                    m.pose = MascotPose {
                        activity: if rank == 0 { MascotActivity::PlayGuitar } else { MascotActivity::Idle },
                        progress: p,
                        act_secs: t,
                        flip_x: if rank == 0 { offset > 0. } else { m.facing_left },
                        dy: -0.095 * bounce,
                        sx: 1.0 + 0.06 * (1.0 - bounce),
                        sy: 1.0 + 0.07 * bounce,
                        tilt: beat * 0.14,
                        eye_mode: EyeMode::Happy,
                        munch: 0.,
                    };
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
                    let target = (head_x + trail_dir * rank as f32 * 0.072).clamp(0.04, 0.96);
                    m.pos_x = steer(m.pos_x, target, 0.30, dt);
                    m.facing_left = !ev.dir_right;
                    let march = (t * 8.8 - rank as f32 * 0.65).sin();
                    let hop = march.abs();
                    m.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: m.facing_left,
                        dy: -0.08 * hop,
                        sx: 1.0 + 0.04 * (1.0 - hop),
                        sy: 1.0 + 0.04 * hop,
                        tilt: march * 0.10,
                        eye_mode: EyeMode::Happy,
                        munch: 0.,
                    };
                }
            }
        }
        GroupEventKind::HideAndSeek => {
            // Member 0 = pencari; sisanya bersembunyi turun di balik tepi composer lalu sesekali mengintip!
            let found = p >= 0.78;
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    if rank == 0 {
                        let scan = 0.5 + 0.28 * (t * 1.15).sin();
                        m.pos_x = steer(m.pos_x, if found { ev.anchor_x } else { scan }, 0.22, dt);
                        m.facing_left = (t * 2.2).sin() < 0.;
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: t,
                            flip_x: m.facing_left,
                            dy: if found { -0.10 * (t * 9.0).sin().abs() } else { -0.025 * (t * 5.0).sin().abs() },
                            sx: 1.0,
                            sy: 1.0,
                            tilt: (t * 2.6).sin() * 0.09,
                            eye_mode: if found { EyeMode::Happy } else { EyeMode::Look((t * 2.2).sin(), 0.25) },
                            munch: 0.,
                        };
                    } else {
                        let hide_x = (0.12 + ((rank as f32 * 0.31 + rnd(ev.seed, 1201)) % 0.76)).clamp(0.08, 0.92);
                        m.pos_x = steer(m.pos_x, hide_x, 0.26, dt);
                        if !found {
                            // Sesekali mengintip sebentar lalu cepat turun lagi!
                            let cycle = (t * 0.75 + rank as f32 * 0.9) % 2.4;
                            let peeking = cycle < 0.75;
                            let dy = if peeking {
                                let k = (cycle / 0.75 * std::f32::consts::PI).sin();
                                0.58 - k * 0.44
                            } else {
                                0.60
                            };
                            m.pose = MascotPose {
                                activity: MascotActivity::Idle,
                                progress: p,
                                act_secs: t,
                                flip_x: m.facing_left,
                                dy,
                                sx: 1.0,
                                sy: 1.0,
                                tilt: 0.,
                                eye_mode: if peeking { EyeMode::Look(0., -0.4) } else { EyeMode::Sleep },
                                munch: 0.,
                            };
                        } else {
                            // Ketahuan! Loncat keluar tertawa!
                            let hop = (t * 10.0 + rank as f32).sin().abs();
                            m.pose = MascotPose {
                                activity: MascotActivity::Idle,
                                progress: p,
                                act_secs: t,
                                flip_x: m.facing_left,
                                dy: -0.14 * hop,
                                sx: 1.0,
                                sy: 1.05,
                                tilt: (t * 9.0 + rank as f32).sin() * 0.11,
                                eye_mode: EyeMode::Happy,
                                munch: 0.,
                            };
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
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: t,
                            flip_x: m.facing_left,
                            dy: -0.02 * puff,
                            sx: 1.0 + 0.05 * puff,
                            sy: 1.0 - 0.03 * puff,
                            tilt: sign * 0.06,
                            eye_mode: EyeMode::Happy,
                            munch: 0.,
                        };
                    } else {
                        let lane = (blower_x + sign * (0.20 + (rank as f32 * 0.14) + 0.12 * (t * 1.6 + rank as f32).sin())).clamp(0.06, 0.94);
                        let prev = m.pos_x;
                        m.pos_x = steer(m.pos_x, lane, 0.26, dt);
                        m.facing_left = (m.pos_x - prev) < -0.0005;
                        let pop_jump = (t * 5.2 + rank as f32 * 1.4).sin().max(0.).powf(2.0);
                        m.pose = MascotPose {
                            activity: MascotActivity::Idle,
                            progress: p,
                            act_secs: t,
                            flip_x: m.facing_left,
                            dy: -0.18 * pop_jump,
                            sx: 1.0 - 0.05 * pop_jump,
                            sy: 1.0 + 0.08 * pop_jump,
                            tilt: (t * 4.0 + rank as f32).sin() * 0.09,
                            eye_mode: if pop_jump > 0.45 { EyeMode::Surprised } else { EyeMode::Happy },
                            munch: 0.,
                        };
                    }
                }
            }
        }
        GroupEventKind::TagChase => {
            // Setengah pertama: member 0 mengejar; setengah kedua: TAG! berganti member 1 mengejar balik!
            let swapped = p >= 0.5;
            let wave = (t * 1.35).sin();
            let dir = if swapped { -1.0 } else { 1.0 };
            let runner_x = (0.5 + 0.36 * wave * dir).clamp(0.06, 0.94);
            let chaser_x = (runner_x - dir * 0.12 * wave.cos().signum()).clamp(0.05, 0.95);
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let is_chaser = (rank == 0 && !swapped) || (rank == 1 && swapped);
                    let target = if is_chaser {
                        chaser_x
                    } else {
                        (runner_x + (rank as f32 * 0.065) * -dir).clamp(0.05, 0.95)
                    };
                    let prev = m.pos_x;
                    m.pos_x = steer(m.pos_x, target, 0.34, dt);
                    m.facing_left = (m.pos_x - prev) < -0.0005;
                    let stride = (t * 12.5 + rank as f32).sin().abs();
                    m.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: m.facing_left,
                        dy: -0.085 * stride,
                        sx: 1.03,
                        sy: 0.97,
                        tilt: if m.facing_left { -0.14 } else { 0.14 },
                        eye_mode: if is_chaser { EyeMode::Fierce } else { EyeMode::Happy },
                        munch: 0.,
                    };
                }
            }
        }
        GroupEventKind::StarWatchTogether => {
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let offset = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.075;
                    let target = (ev.anchor_x + offset).clamp(0.05, 0.95);
                    m.pos_x = steer(m.pos_x, target, 0.18, dt);
                    let star_pass = (p > 0.28 && p < 0.48) || (p > 0.66 && p < 0.86);
                    m.facing_left = !ev.dir_right;
                    m.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: m.facing_left,
                        dy: if star_pass { -0.04 } else { 0.01 * (t * 2.0 + rank as f32).sin() },
                        sx: 1.0,
                        sy: if star_pass { 1.04 } else { 1.0 },
                        tilt: if ev.dir_right { -0.06 } else { 0.06 },
                        eye_mode: if star_pass { EyeMode::Surprised } else { EyeMode::Look(if ev.dir_right { 0.5 } else { -0.5 }, -1.0) },
                        munch: 0.,
                    };
                }
            }
        }
        GroupEventKind::TowerBounce => {
            for (rank, &mid) in ev.members.iter().enumerate() {
                if let Some(m) = members.iter_mut().find(|m| m.id == mid) {
                    let offset = (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.088;
                    let target = (ev.anchor_x + offset).clamp(0.05, 0.95);
                    m.pos_x = steer(m.pos_x, target, 0.24, dt);
                    // Efek gelombang (Mexican wave) melompat bergiliran!
                    let wave = (t * 4.4 - rank as f32 * 0.72).sin().max(0.).powf(2.4);
                    m.facing_left = offset > 0.;
                    m.pose = MascotPose {
                        activity: MascotActivity::Idle,
                        progress: p,
                        act_secs: t,
                        flip_x: m.facing_left,
                        dy: -0.22 * wave,
                        sx: 1.0 - 0.08 * wave,
                        sy: 1.0 + 0.12 * wave,
                        tilt: (t * 4.4 - rank as f32 * 0.72).cos() * 0.08 * wave,
                        eye_mode: EyeMode::Happy,
                        munch: 0.,
                    };
                }
            }
        }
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
    /// Konversi `pos_x ∈ 0..=1` ke pusat X layar (px).
    fn cx(&self, pos_x: f32) -> f32 {
        self.min_x + (self.max_x - self.min_x) * pos_x + self.mw * 0.5
    }
}

/// Gambar seluruh rombongan maskot + prop event di dalam area terpotong `ay0` (di atas tepi composer).
pub fn paint_troupe(frame: &TroupeFrame, ledge: ComposerLedge, dark: bool, secs: f32, w: &mut Window) {
    // 1) Prop latar belakang event (mis. tikar piknik, jejak bintang jatuh)
    for ev in &frame.events {
        paint_event_underlay(ev, ledge, dark, w);
    }

    // 2) Gambar seluruh maskot (1..=8) dengan animasi & ekspresi masing-masing
    for m in &frame.members {
        let mx = ledge.min_x + (ledge.max_x - ledge.min_x) * m.pos_x;
        let mb = Bounds::new(
            point(px(mx), px(ledge.ay0 - ledge.peek)),
            size(px(ledge.mw), px(ledge.mh)),
        );
        paint_animated(m.mascot, mb, m.pose, dark, secs + m.phase, w);
    }

    // 3) Prop latar depan event (kupu-kupu, bola di atas composer, makanan rebutan, awan berantem, tanda !/?, gelembung, konfeti)
    for ev in &frame.events {
        paint_event_overlay(ev, ledge, dark, w);
    }
}

/// Gambar prop yang sengaja jatuh melewati tepi kiri/kanan composer (di luar potongan `ay0`),
/// seperti bola yang menggelinding lalu jatuh dari sudut composer!
pub fn paint_troupe_overflow(frame: &TroupeFrame, ledge: ComposerLedge, dark: bool, w: &mut Window) {
    for ev in &frame.events {
        if ev.kind == GroupEventKind::BallRollEdge && ev.progress >= 0.62 && ev.progress < 0.88 {
            let fp = ((ev.progress - 0.62) / 0.26).clamp(0., 1.);
            let s = ledge.mw / 56.0;
            let r = 6.2 * s;
            let corner_x = if ev.dir_right { ledge.ax1 + 4.0 * s } else { ledge.ax0 - 4.0 * s };
            let out_dir = if ev.dir_right { 1.0 } else { -1.0 };
            let bx = corner_x + out_dir * fp * 22.0 * s;
            // Jatuh parabolik ke bawah sisi composer lalu memudar halus!
            let by = ledge.ay0 - r * 0.6 + fp * fp * 84.0 * s;
            let alpha = (1.0 - ((fp - 0.55).max(0.) / 0.45)).clamp(0., 1.);
            if alpha > 0.04 {
                paint_toy_ball(w, bx, by, r, ev.elapsed * 14.0 * out_dir, alpha, dark);
            }
        }
    }
}

fn paint_toy_ball(w: &mut Window, x: f32, y: f32, r: f32, spin: f32, alpha: f32, dark: bool) {
    let base = if dark { hsla(0.03, 0.86, 0.62, alpha) } else { hsla(0.03, 0.84, 0.54, alpha) };
    let stripe = hsla(0.14, 0.94, 0.66, alpha);
    let hi = hsla(0., 0., 1., 0.62 * alpha);
    dot(w, point(px(x), px(y)), r, base);
    // Garis melengkung berputar agar bola tampak menggelinding nyata!
    let sx = spin.cos() * r * 0.42;
    let sy = spin.sin() * r * 0.42;
    dot(w, point(px(x + sx), px(y + sy)), r * 0.42, stripe);
    dot(w, point(px(x - r * 0.30), px(y - r * 0.32)), r * 0.24, hi);
}

fn paint_event_underlay(ev: &EventSnapshot, ledge: ComposerLedge, dark: bool, w: &mut Window) {
    let s = ledge.mw / 56.0;
    let t = ev.elapsed;
    match ev.kind {
        GroupEventKind::SharePicnic => {
            // Tikar piknik kotak-kotak hangat tepat di tepi atas composer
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
        GroupEventKind::StarWatchTogether => {
            // Bintang jatuh & kunang-kunang hangat di atas rombongan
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
            // Bintang jatuh melintas cepat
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
        _ => {}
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
            // Jejak titik putus-putus lucu di belakang kupu-kupu
            for k in 1..=4 {
                let (tx_n, ty_a) = butterfly_pos((t - k as f32 * 0.12).max(0.), ev.seed);
                let tx = ledge.cx(tx_n);
                let ty = ledge.ay0 - ledge.peek * (0.65 + ty_a);
                dot(w, point(px(tx), px(ty)), (1.7 - k as f32 * 0.25) * s, hsla(0.14, 0.92, 0.72, 0.55 - k as f32 * 0.1));
            }
            // Kupu-kupu cantik bersayap berkepak!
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
                // Bola memantul melambung di antara para maskot
                let pass_phase = (t * 1.55) % 2.0;
                let ball_t = if pass_phase < 1.0 { pass_phase } else { 2.0 - pass_phase };
                let bx = ledge.cx(0.20 + ball_t * 0.60);
                let arc = (ball_t * std::f32::consts::PI).sin();
                let by = ledge.ay0 - r - arc * 30.0 * s;
                paint_toy_ball(w, bx, by, r, t * 9.0, 0.98, dark);
            } else if p < 0.62 {
                // Bola menggelinding cepat menuju ujung composer!
                let rp = ((p - 0.48) / 0.14).clamp(0., 1.);
                let start_x = ledge.cx(0.5);
                let end_x = if ev.dir_right { ledge.ax1 + 4.0 * s } else { ledge.ax0 - 4.0 * s };
                let bx = start_x + (end_x - start_x) * rp;
                let hop = (rp * std::f32::consts::PI * 3.0).sin().abs() * (1.0 - rp) * 10.0 * s;
                let by = ledge.ay0 - r - hop;
                paint_toy_ball(w, bx, by, r, t * 18.0 * if ev.dir_right { 1. } else { -1. }, 0.98, dark);
            } else if p < 0.89 {
                // Tanda "?" dan tetes keringat di atas maskot yang melongok ke bawah ujung composer!
                let col_q = if dark { hsla(0.13, 0.95, 0.74, 0.95) } else { hsla(0.08, 0.88, 0.46, 0.95) };
                let sweat = hsla(0.55, 0.88, 0.72, 0.9);
                for (i, &mx) in ev.member_xs.iter().take(3).enumerate() {
                    let qx = ledge.cx(mx);
                    let qy = ledge.ay0 - ledge.peek - 9.0 * s - (t * 5.0 + i as f32).sin().abs() * 3.0 * s;
                    if i % 2 == 0 {
                        // Simbol tanda tanya mini `?`
                        arc_stroke(w, point(px(qx), px(qy - 3.0 * s)), 2.8 * s, 2.8 * s, -std::f32::consts::PI, 0.35, 0., 1.5 * s, col_q);
                        dot(w, point(px(qx), px(qy + 2.4 * s)), 1.2 * s, col_q);
                    } else {
                        // Tetes keringat biru lucu
                        ellipse(w, point(px(qx + 5.0 * s), px(qy)), 2.0 * s, 3.0 * s, sweat);
                    }
                }
            }
        }
        GroupEventKind::FoodTugOfWar => {
            let cx = ledge.cx(ev.anchor_x);
            let fy = ledge.ay0 - ledge.peek * 0.42;
            if p < 0.76 {
                let wobble = (t * 5.2).sin() * 4.0 * s;
                let fx = cx + wobble;
                // Bungkus snack raksasa / makanan rebutan di tengah
                let bag = match ev.diet {
                    Diet::Burger => hsla(0.09, 0.82, 0.56, 0.98),
                    Diet::Bamboo | Diet::Leaf => hsla(0.32, 0.72, 0.48, 0.98),
                    Diet::Carrot => hsla(0.07, 0.92, 0.55, 0.98),
                    _ => hsla(0.04, 0.88, 0.56, 0.98),
                };
                let b = Bounds::new(point(px(fx - 9.0 * s), px(fy - 7.5 * s)), size(px(18.0 * s), px(15.0 * s)));
                w.paint_quad(fill(b, bag).corner_radii(px(4.0 * s)));
                let band = Bounds::new(point(px(fx - 9.0 * s), px(fy - 2.0 * s)), size(px(18.0 * s), px(4.0 * s)));
                w.paint_quad(fill(band, hsla(0.13, 0.95, 0.65, 0.95)));
                // Remah-remah & garis tegangan tarik-menarik!
                for k in 0..4 {
                    let ang = t * 5.0 + k as f32 * 1.57;
                    let rx = fx + ang.cos() * (12.0 + (t * 8.0 + k as f32).sin().abs() * 5.0) * s;
                    let ry = fy - 4.0 * s + ang.sin() * 6.0 * s;
                    dot(w, point(px(rx), px(ry)), 1.6 * s, hsla(0.12, 0.92, 0.70, 0.88));
                }
            } else {
                // POP! Terbagi & percikan bintang senang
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
            if p < 0.72 {
                // Awan debu kartun berputar + kilatan bintang lucu!
                let puff_col = if dark { hsla(0.10, 0.14, 0.86, 0.86) } else { hsla(0.10, 0.18, 0.96, 0.92) };
                for k in 0..5 {
                    let ang = t * 7.5 + k as f32 * 1.256;
                    let px_c = cx + ang.cos() * 10.5 * s;
                    let py_c = fy + ang.sin() * 6.5 * s;
                    dot(w, point(px(px_c), px(py_c)), (6.5 + (t * 9.0 + k as f32).sin().abs() * 2.5) * s, puff_col);
                }
                // Kilatan kuning & tanda `!` merah-oranye di atas awan
                let spark = hsla(0.13, 0.98, 0.64, 0.95);
                let red = hsla(0.01, 0.88, 0.58, 0.95);
                for k in 0..3 {
                    let ang = -t * 5.0 + k as f32 * 2.1;
                    let sx = cx + ang.cos() * 18.0 * s;
                    let sy = fy - 10.0 * s + ang.sin() * 8.0 * s;
                    dot(w, point(px(sx), px(sy)), 2.4 * s, if k == 0 { red } else { spark });
                }
            } else {
                // Baikan! Hati kecil naik di antara mereka
                let mp = ((p - 0.72) / 0.28).clamp(0., 1.);
                let heart = if dark { hsla(0.96, 0.90, 0.74, 0.95) } else { hsla(0.96, 0.86, 0.56, 0.95) };
                paint_mini_heart(w, cx, fy - 12.0 * s - mp * 14.0 * s, 4.4 * s, heart);
            }
        }
        GroupEventKind::PrankTickle => {
            if ev.member_xs.len() >= 2 {
                let vx = ledge.cx(ev.member_xs[1]);
                let vy = ledge.ay0 - ledge.peek - 10.0 * s;
                if p >= 0.36 && p < 0.62 {
                    // Tanda `!` kaget besar + garis letupan BOO!
                    let alert = hsla(0.02, 0.92, 0.58, 0.98);
                    let b = Bounds::new(point(px(vx - 1.6 * s), px(vy - 9.0 * s)), size(px(3.2 * s), px(8.5 * s)));
                    w.paint_quad(fill(b, alert).corner_radii(px(1.6 * s)));
                    dot(w, point(px(vx), px(vy + 2.4 * s)), 1.9 * s, alert);
                    // Garis sinar kaget
                    for ang in [-2.4f32, -1.57, -0.74] {
                        let mut pb = PathBuilder::stroke(px(1.5 * s));
                        pb.move_to(point(px(vx + ang.cos() * 9.0 * s), px(vy - 4.0 * s + ang.sin() * 9.0 * s)));
                        pb.line_to(point(px(vx + ang.cos() * 14.5 * s), px(vy - 4.0 * s + ang.sin() * 14.5 * s)));
                        if let Ok(path) = pb.build() {
                            w.paint_path(path, hsla(0.13, 0.96, 0.64, 0.92));
                        }
                    }
                } else if p >= 0.62 {
                    // Percikan tawa di atas si jahil!
                    let px_j = ledge.cx(ev.member_xs[0]);
                    let giggle_col = hsla(0.13, 0.95, 0.66, 0.92);
                    for k in 0..3 {
                        let gx = px_j + (k as f32 - 1.0) * 6.5 * s;
                        let gy = vy - (t * 8.0 + k as f32).sin().abs() * 5.0 * s;
                        dot(w, point(px(gx), px(gy)), 1.9 * s, giggle_col);
                    }
                }
            }
        }
        GroupEventKind::GroupNapPile => {
            // Awan Zzz berirama melayang dari tumpukan tidur bersama
            let cx = ledge.cx(ev.anchor_x);
            let z_col = if dark { hsla(0.60, 0.72, 0.82, 0.88) } else { hsla(0.62, 0.58, 0.42, 0.85) };
            for k in 0..4 {
                let zp = (t * 0.55 + k as f32 * 0.25) % 1.0;
                let zx = cx + ((k as f32 - 1.5) * 14.0 + (zp * 5.0).sin() * 4.5) * s;
                let zy = ledge.ay0 - ledge.peek * 0.85 - zp * 28.0 * s;
                let zs = (3.0 + zp * 2.5) * s;
                let col = hsla(z_col.h, z_col.s, z_col.l, z_col.a * (1.0 - zp));
                let mut pb = PathBuilder::stroke(px(1.4 * s));
                pb.move_to(point(px(zx - zs * 0.5), px(zy - zs * 0.5)));
                pb.line_to(point(px(zx + zs * 0.5), px(zy - zs * 0.5)));
                pb.line_to(point(px(zx - zs * 0.5), px(zy + zs * 0.5)));
                pb.line_to(point(px(zx + zs * 0.5), px(zy + zs * 0.5)));
                if let Ok(path) = pb.build() {
                    w.paint_path(path, col);
                }
            }
        }
        GroupEventKind::SharePicnic => {
            // Keranjang snack + boba di tengah tikar + hati mengapung
            let cx = ledge.cx(ev.anchor_x);
            let by = ledge.ay0 - 8.0 * s;
            let basket = Bounds::new(point(px(cx - 10.0 * s), px(by - 9.0 * s)), size(px(20.0 * s), px(9.5 * s)));
            w.paint_quad(fill(basket, hsla(0.09, 0.64, 0.46, 0.96)).corner_radii(px(2.5 * s)));
            arc_stroke(w, point(px(cx), px(by - 9.0 * s)), 7.5 * s, 6.5 * s, std::f32::consts::PI, std::f32::consts::TAU, 0., 1.8 * s, hsla(0.08, 0.55, 0.34, 0.96));
            // Snack & kue kecil di dalam keranjang
            dot(w, point(px(cx - 4.0 * s), px(by - 9.5 * s)), 3.2 * s, hsla(0.04, 0.86, 0.58, 0.96));
            dot(w, point(px(cx + 3.8 * s), px(by - 9.5 * s)), 3.0 * s, hsla(0.13, 0.92, 0.68, 0.96));
            // Hati senang melayang
            let hp = (t * 0.7) % 1.0;
            let heart = if dark { hsla(0.95, 0.88, 0.74, (1.0 - hp) * 0.9) } else { hsla(0.96, 0.84, 0.56, (1.0 - hp) * 0.9) };
            paint_mini_heart(w, cx + (t * 2.4).sin() * 6.0 * s, ledge.ay0 - ledge.peek - 6.0 * s - hp * 16.0 * s, 3.6 * s, heart);
        }
        GroupEventKind::DanceParty | GroupEventKind::TowerBounce => {
            // Konfeti & not musik warna-warni melayang ceria di atas seluruh rombongan!
            let cx = ledge.cx(ev.anchor_x);
            let span = (ev.member_xs.len().max(2) as f32 * 24.0 * s).min(170.0 * s);
            for k in 0..8 {
                let fp = (t * 0.75 + k as f32 * 0.13) % 1.0;
                let kx = cx + ((k as f32 / 7.0 - 0.5) * 2.0 * span) + (t * 3.0 + k as f32).sin() * 6.0 * s;
                let ky = ledge.ay0 - ledge.peek - 4.0 * s - fp * 26.0 * s;
                let hue = (k as f32 * 0.13 + 0.04) % 1.0;
                let col = hsla(hue, 0.88, if dark { 0.72 } else { 0.54 }, (1.0 - fp) * 0.92);
                dot(w, point(px(kx), px(ky)), 2.4 * s, col);
            }
        }
        GroupEventKind::CongaParade => {
            // Bendera kecil di pemimpin barisan + balon di ekor barisan!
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
                let wave = (t * 9.0).sin() * 2.0 * s;
                poly(
                    w,
                    &[
                        point(px(hx), px(hy - 13.0 * s)),
                        point(px(hx + dir * 11.0 * s), px(hy - 9.5 * s + wave)),
                        point(px(hx), px(hy - 6.0 * s)),
                    ],
                    hsla(0.03, 0.88, 0.58, 0.96),
                );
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
                    dot(w, point(px(tx - 1.6 * s), px(ty - 2.0 * s)), 1.4 * s, hsla(0., 0., 1., 0.7));
                }
            }
        }
        GroupEventKind::HideAndSeek => {
            if p < 0.78 {
                if let Some(&sx) = ev.member_xs.first() {
                    let qx = ledge.cx(sx);
                    let qy = ledge.ay0 - ledge.peek - 10.0 * s - (t * 4.0).sin().abs() * 3.0 * s;
                    let col = if dark { hsla(0.14, 0.94, 0.74, 0.95) } else { hsla(0.08, 0.86, 0.46, 0.95) };
                    arc_stroke(w, point(px(qx), px(qy - 3.0 * s)), 2.9 * s, 2.9 * s, -std::f32::consts::PI, 0.35, 0., 1.5 * s, col);
                    dot(w, point(px(qx), px(qy + 2.5 * s)), 1.3 * s, col);
                }
            }
        }
        GroupEventKind::BubblePopParty => {
            let blower_x = if ev.dir_right { 0.16 } else { 0.84 };
            let sign = if ev.dir_right { 1.0 } else { -1.0 };
            for k in 0..6 {
                let bp = (t * 0.42 + k as f32 * 0.17) % 1.0;
                let bx = ledge.cx((blower_x + sign * (0.06 + bp * 0.68)).clamp(0.05, 0.95));
                let by = ledge.ay0 - ledge.peek * 0.75 - (12.0 + (bp * 5.0 + k as f32).sin() * 9.0 + bp * 10.0) * s;
                let r = (4.2 + (k % 3) as f32 * 1.4) * s;
                if bp > 0.86 {
                    // POP! Percikan cincin kecil!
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
            // Kilatan *TAG!* saat pertukaran pengejar di tengah durasi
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
