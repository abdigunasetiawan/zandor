//! Event kelompok tambahan rombongan maskot di atas composer: naik kereta/bus, main portal (dua varian),
//! layangan putus, bola jatuh ke jurang composer, angkat & buang teman, senam, tarik tambang, voli,
//! jungkat-jungkit, foto bersama, ulang tahun, sulap, dan lomba hula hoop.
//!
//! Satuan: posisi `pos_x` 0..1 sepanjang composer; `dy` = pecahan tinggi kotak maskot (`mh`), positif = turun.
//! Maskot yang `dy`-nya cukup besar hilang di balik tepi atas composer (dipotong di `ay0`) = "jatuh ke jurang".

use super::super::super::backdrop::{arc_stroke, dot, ellipse, poly, rnd};
use super::super::activities::{EyeMode, MascotActivity, MascotMood};
use super::{mk_pose, paint_soccer_ball, steer, ComposerLedge, EventSnapshot, GroupEvent, GroupEventKind, Member};
use gpui::{fill, hsla, point, px, size, Bounds, Hsla, PathBuilder, Window};
use std::f32::consts::{PI, TAU};

/// Jarak `dy` dari posisi berdiri ke mulut portal yang melayang di atas composer.
const PORTAL_SKY_DY: f32 = 1.35;
/// `dy` cukup dalam agar maskot sepenuhnya tersembunyi di balik tepi composer.
const HIDDEN_DY: f32 = 1.6;
/// Jarak antargerbong kereta (satuan lebar composer).
const TRAIN_GAP: f32 = 0.075;

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3.0 - 2.0 * x)
}

fn seg(p: f32, a: f32, b: f32) -> f32 {
    ((p - a) / (b - a).max(1e-4)).clamp(0., 1.)
}

/// Pasang pose dengan arah hadap maskot saat ini.
#[allow(clippy::too_many_arguments)]
fn set(m: &mut Member, act: MascotActivity, p: f32, t: f32, dy: f32, sx: f32, sy: f32, tilt: f32, eye: EyeMode, munch: f32, mood: MascotMood) {
    m.pose = mk_pose(act, p, t, m.facing_left, dy, sx, sy, tilt, eye, munch, mood);
}

fn idle(m: &mut Member, p: f32, t: f32, dy: f32, tilt: f32, eye: EyeMode, mood: MascotMood) {
    set(m, MascotActivity::Idle, p, t, dy, 1.0, 1.0, tilt, eye, 0., mood);
}

fn pos_of(members: &[Member], id: u32) -> Option<f32> {
    members.iter().find(|m| m.id == id).map(|m| m.pos_x)
}

/// Reaksi lucu setelah mendarat dari portal / dilempar: tertawa, kesal, atau sedih.
fn reaction(seed: u32, salt: u32) -> MascotMood {
    let r = rnd(seed, salt);
    if r < 0.40 {
        MascotMood::Laughing
    } else if r < 0.70 {
        MascotMood::Annoyed
    } else if r < 0.88 {
        MascotMood::Sad
    } else {
        MascotMood::Crying
    }
}

fn react_pose(m: &mut Member, mood: MascotMood, p: f32, t: f32, rank: usize) {
    let k = t * 9.0 + rank as f32;
    match mood {
        MascotMood::Laughing => idle(m, p, t, -0.05 * k.sin().abs(), -0.06 + k.sin() * 0.05, EyeMode::Happy, mood),
        MascotMood::Annoyed => idle(m, p, t, -0.03 * (t * 7.0).sin().max(0.), 0.05, EyeMode::Fierce, mood),
        MascotMood::Crying => idle(m, p, t, 0.05, (t * 16.0).sin() * 0.04, EyeMode::Crying, mood),
        _ => idle(m, p, t, 0.04, 0.05, EyeMode::Sad, mood),
    }
}

// ───────────────────────────── Tata letak bersama (dipakai koreografi & gambar) ─────────────────────────────

/// Posisi lokomotif kereta (kepala) untuk progres `p`.
fn train_head(p: f32, dir_right: bool, n: usize) -> f32 {
    let len = TRAIN_GAP * (n as f32 + 1.0);
    let (from, to) = if dir_right { (0.04 + len, 0.96) } else { (0.96 - len, 0.04) };
    let r = smooth(seg(p, 0.14, 0.86));
    from + (to - from) * r
}

struct PortalPlan {
    shooter_x: f32,
    edge_in: f32,
    sky_x: f32,
}

fn portal_plan(dir_right: bool) -> PortalPlan {
    if dir_right {
        PortalPlan { shooter_x: 0.60, edge_in: 0.96, sky_x: 0.30 }
    } else {
        PortalPlan { shooter_x: 0.40, edge_in: 0.04, sky_x: 0.70 }
    }
}

/// Posisi bola sepak (x composer, tinggi di atas tepi) pada event bola jatuh ke jurang; `None` saat sudah di luar tepi.
fn lost_ball(p: f32, t: f32, anchor: f32, dir_right: bool, n: usize) -> Option<(f32, f32)> {
    let half = (n as f32 - 1.0) * 0.5;
    let first = (anchor - half * 0.10).clamp(0.08, 0.92);
    let last = (anchor + half * 0.10).clamp(0.08, 0.92);
    let edge = if dir_right { 0.96 } else { 0.04 };
    if p < 0.40 {
        let ph = (t * 1.3) % 2.0;
        let f = if ph < 1.0 { ph } else { 2.0 - ph };
        Some((first + (last - first) * f, 0.30 * (f * PI).sin()))
    } else if p < 0.44 {
        Some((if dir_right { last } else { first }, 0.))
    } else if p < 0.64 {
        let f = seg(p, 0.44, 0.64);
        let from = if dir_right { last } else { first };
        Some((from + (edge - from) * f, 1.5 * (f * PI).sin()))
    } else {
        None
    }
}

fn volley_ball(t: f32, p: f32, anchor: f32) -> (f32, f32) {
    let xl = (anchor - 0.13).clamp(0.06, 0.94);
    let xr = (anchor + 0.13).clamp(0.06, 0.94);
    if p > 0.86 {
        // Bola memantul pelan di lantai setelah "bonk" mengenai kepala.
        let f = seg(p, 0.86, 1.0);
        return (xr + 0.06 * f, 0.6 * ((f * 3.0 * PI).sin().abs()) * (1.0 - f));
    }
    let k = (t / 1.5).floor() as i32;
    let f = (t / 1.5).fract();
    let (a, b) = if k % 2 == 0 { (xl, xr) } else { (xr, xl) };
    (a + (b - a) * f, 0.35 + 1.7 * (f * PI).sin())
}

/// Urutan gugur lomba hula hoop: waktu (progres) hoop jatuh per peringkat; pemenang = `f32::MAX`.
fn hula_drop(seed: u32, n: usize, rank: usize) -> f32 {
    let winner = (seed as usize) % n;
    if rank == winner {
        return f32::MAX;
    }
    let order = (rank + n - winner) % n; // 1..n-1
    0.30 + 0.52 * order as f32 / n as f32
}

// ───────────────────────────────────────────── Koreografi ─────────────────────────────────────────────

pub(super) fn choreograph(ev: &GroupEvent, members: &mut [Member], dt: f32) {
    let n = ev.members.len();
    let t = ev.elapsed;
    let p = (t / ev.duration.max(0.1)).clamp(0., 1.);
    let dir = if ev.dir_right { 1.0 } else { -1.0 };
    let ids = ev.members.clone();
    let get = |members: &mut [Member], id: u32| members.iter().position(|m| m.id == id);

    match ev.kind {
        GroupEventKind::TrainRide => {
            let head = train_head(p, ev.dir_right, n);
            let bump = p > 0.48 && p < 0.54;
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let target = (head - dir * TRAIN_GAP * (rank as f32 + 1.0)).clamp(0.04, 0.96);
                if p < 0.14 {
                    m.pos_x = steer(m.pos_x, target, 0.6, dt);
                    m.facing_left = target < m.pos_x;
                    idle(m, p, t, -0.06 * (t * 9.0 + rank as f32).sin().abs(), 0.05, EyeMode::Sparkle, MascotMood::Excited);
                } else if p < 0.86 {
                    m.pos_x = target;
                    m.facing_left = !ev.dir_right;
                    let rumble = 0.012 * (t * 22.0 + rank as f32 * 1.7).sin();
                    if bump {
                        let f = seg(p, 0.48, 0.54);
                        idle(m, p, t, 0.12 - 0.30 * (f * PI).sin(), 0.10 * dir, EyeMode::Surprised, MascotMood::Surprised);
                    } else {
                        let mood = match rank % 4 {
                            0 => MascotMood::Excited,
                            1 => MascotMood::Cheerful,
                            2 => if p > 0.54 { MascotMood::Laughing } else { MascotMood::Cheerful },
                            _ => MascotMood::Love,
                        };
                        let act = if rank % 3 == 2 && p > 0.6 { MascotActivity::WaveHello } else { MascotActivity::Idle };
                        set(m, act, p, t, 0.12 + rumble, 1.0, 1.0, (t * 3.0 + rank as f32).sin() * 0.04, mood.eye_mode().unwrap_or(EyeMode::Happy), 0., mood);
                    }
                } else {
                    m.pos_x = target;
                    let f = seg(p, 0.86, 0.92);
                    set(m, MascotActivity::WaveHello, p, t, 0.12 * (1.0 - f) - 0.05 * (t * 8.0).sin().abs() * f, 1.0, 1.0, 0., EyeMode::Happy, 0., MascotMood::Cheerful);
                }
            }
        }
        GroupEventKind::PortalDrop => {
            let plan = portal_plan(ev.dir_right);
            let mut any_landed = false;
            for (rank, &mid) in ids.iter().enumerate().skip(1) {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let j = (rank - 1) as f32;
                let q = p - (0.20 + j * 0.13);
                let land_x = (plan.sky_x + (j - 0.5) * 0.08).clamp(0.05, 0.95);
                if q < 0. {
                    let wait = (plan.shooter_x - dir * 0.08 * (j + 1.0)).clamp(0.05, 0.95);
                    m.pos_x = steer(m.pos_x, wait, 0.4, dt);
                    m.facing_left = !ev.dir_right;
                    idle(m, p, t, -0.05 * (t * 8.0 + j).sin().abs(), 0., EyeMode::Sparkle, MascotMood::Excited);
                } else if q < 0.10 {
                    m.pos_x = steer(m.pos_x, plan.edge_in, 0.8, dt);
                    m.facing_left = !ev.dir_right;
                    idle(m, p, t, -0.07 * (t * 12.0).sin().abs(), 0.12 * dir, EyeMode::Sparkle, MascotMood::Excited);
                } else if q < 0.15 {
                    m.pos_x = plan.edge_in;
                    let f = seg(q, 0.10, 0.15);
                    set(m, MascotActivity::Idle, p, t, 0., 1.0 - 0.9 * f, 1.0 + 0.2 * f, 0.2 * dir, EyeMode::Happy, 0., MascotMood::Excited);
                } else if q < 0.19 {
                    m.pos_x = land_x;
                    idle(m, p, t, HIDDEN_DY + 1.0, 0., EyeMode::Surprised, MascotMood::Scared);
                } else if q < 0.29 {
                    m.pos_x = land_x;
                    let f = seg(q, 0.19, 0.29);
                    idle(m, p, t, -PORTAL_SKY_DY * (1.0 - f * f), (t * 14.0).sin() * 0.28, EyeMode::Surprised, MascotMood::Scared);
                } else if q < 0.34 {
                    m.pos_x = land_x;
                    let f = seg(q, 0.29, 0.34);
                    set(m, MascotActivity::Idle, p, t, 0.05 * (1.0 - f), 1.18 - 0.18 * f, 0.78 + 0.22 * f, 0., EyeMode::Dizzy, 0., MascotMood::Dizzy);
                } else {
                    any_landed = true;
                    let mood = reaction(ev.seed, 61 + rank as u32);
                    if mood == MascotMood::Annoyed {
                        if let Some(sx) = Some(plan.shooter_x) {
                            m.facing_left = sx < m.pos_x;
                        }
                    }
                    react_pose(m, mood, p, t, rank);
                }
            }
            if let Some(i) = ids.first().and_then(|id| get(members, *id)) {
                let m = &mut members[i];
                m.pos_x = steer(m.pos_x, plan.shooter_x, 0.4, dt);
                m.facing_left = if p < 0.10 { !ev.dir_right } else { ev.dir_right };
                let mood = if any_landed { MascotMood::Laughing } else { MascotMood::Smug };
                let recoil = if (0.04..0.16).contains(&p) { -0.03 * (t * 20.0).sin().abs() } else { 0. };
                set(m, MascotActivity::HoldPortalGun, p, t, recoil, 1.0, 1.0, if any_landed { -0.05 + (t * 12.0).sin() * 0.04 } else { 0. }, mood.eye_mode().unwrap_or(EyeMode::Happy), 0., mood);
            }
        }
        GroupEventKind::PortalLoop => {
            let shooter_x = 0.5;
            let e1 = if ev.dir_right { 0.04 } else { 0.96 };
            let e2 = 1.0 - e1;
            let out1 = if ev.dir_right { -1.0 } else { 1.0 };
            let x_d = (0.5f32 - out1 * 0.12).clamp(0.1, 0.9);
            let mut any_landed = false;
            for (rank, &mid) in ids.iter().enumerate().skip(1) {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let j = (rank - 1) as f32;
                let q = p - (0.12 + j * 0.30);
                let land_x = (x_d + j * 0.07 * -out1).clamp(0.05, 0.95);
                if q < 0. {
                    m.pos_x = steer(m.pos_x, (shooter_x + out1 * 0.08 * (j + 1.0)).clamp(0.05, 0.95), 0.4, dt);
                    m.facing_left = out1 < 0.;
                    idle(m, p, t, -0.04 * (t * 8.0).sin().abs(), 0., EyeMode::Sparkle, MascotMood::Excited);
                } else if q < 0.08 {
                    m.pos_x = steer(m.pos_x, e1, 0.9, dt);
                    m.facing_left = out1 < 0.;
                    idle(m, p, t, -0.07 * (t * 12.0).sin().abs(), 0.12 * out1, EyeMode::Sparkle, MascotMood::Excited);
                } else if q < 0.11 {
                    m.pos_x = e1;
                    let f = seg(q, 0.08, 0.11);
                    set(m, MascotActivity::Idle, p, t, 0., 1.0 - 0.9 * f, 1.0 + 0.2 * f, 0.2 * out1, EyeMode::Happy, 0., MascotMood::Excited);
                } else if q < 0.14 {
                    m.pos_x = e2;
                    idle(m, p, t, HIDDEN_DY + 1.0, 0., EyeMode::Surprised, MascotMood::Surprised);
                } else if q < 0.18 {
                    // Keluar dari portal di ujung seberang, melayang sebentar di atas jurang… lalu sadar.
                    m.pos_x = e2;
                    m.facing_left = out1 > 0.;
                    let f = seg(q, 0.14, 0.18);
                    set(m, MascotActivity::Idle, p, t, -0.55, 0.1 + 0.9 * f, 1.0, -0.15 * out1, EyeMode::Surprised, 0., MascotMood::Scared);
                } else if q < 0.24 {
                    m.pos_x = e2;
                    let f = seg(q, 0.18, 0.24);
                    idle(m, p, t, -0.55 + (HIDDEN_DY + 0.55) * f * f, (t * 16.0).sin() * 0.3, EyeMode::Crying, MascotMood::Scared);
                } else if q < 0.28 {
                    m.pos_x = land_x;
                    idle(m, p, t, HIDDEN_DY + 1.0, 0., EyeMode::Surprised, MascotMood::Scared);
                } else if q < 0.36 {
                    m.pos_x = land_x;
                    let f = seg(q, 0.28, 0.36);
                    idle(m, p, t, -PORTAL_SKY_DY * (1.0 - f * f), (t * 14.0).sin() * 0.25, EyeMode::Surprised, MascotMood::Scared);
                } else if q < 0.42 {
                    m.pos_x = land_x;
                    let f = seg(q, 0.36, 0.42);
                    set(m, MascotActivity::Idle, p, t, 0.05 * (1.0 - f), 1.18 - 0.18 * f, 0.78 + 0.22 * f, (t * 5.0).sin() * 0.12, EyeMode::Dizzy, 0., MascotMood::Dizzy);
                } else {
                    any_landed = true;
                    let mood = if rnd(ev.seed, 83 + rank as u32) < 0.55 { MascotMood::Laughing } else { MascotMood::Annoyed };
                    m.facing_left = shooter_x < m.pos_x;
                    react_pose(m, mood, p, t, rank);
                }
            }
            if let Some(i) = ids.first().and_then(|id| get(members, *id)) {
                let m = &mut members[i];
                m.pos_x = steer(m.pos_x, shooter_x, 0.4, dt);
                // Menembak A (ujung dekat), B (ujung seberang), lalu C (di jalur jatuh) & D (di atas composer).
                m.facing_left = if p < 0.08 { e1 < shooter_x } else if p < 0.24 { e2 < shooter_x } else { x_d < shooter_x };
                let panic = (0.24..0.34).contains(&p);
                let mood = if any_landed { MascotMood::Laughing } else if panic { MascotMood::Scared } else { MascotMood::Smug };
                set(m, MascotActivity::HoldPortalGun, p, t, if panic { -0.04 * (t * 14.0).sin().abs() } else { 0. }, 1.0, 1.0, 0., mood.eye_mode().unwrap_or(EyeMode::Happy), 0., mood);
            }
        }
        GroupEventKind::KiteFly => {
            let snapper = (ev.seed as usize) % n;
            let snapped = p >= 0.48;
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let slot = (ev.anchor_x + (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.11).clamp(0.06, 0.94);
                let sway = (t * 1.6 + rank as f32).sin();
                if rank == snapper && snapped {
                    let f = seg(p, 0.48, 0.80);
                    let chase = (slot + dir * 0.18 * f).clamp(0.05, 0.95);
                    m.pos_x = steer(m.pos_x, chase, 0.35, dt);
                    m.facing_left = !ev.dir_right;
                    if p < 0.56 {
                        idle(m, p, t, -0.10 * (t * 10.0).sin().abs(), 0.1 * dir, EyeMode::Surprised, MascotMood::Surprised);
                    } else if p < 0.78 {
                        idle(m, p, t, -0.14 * (t * 9.0).sin().abs(), 0.12 * dir, EyeMode::Sad, MascotMood::Sad);
                    } else {
                        idle(m, p, t, 0.05, (t * 16.0).sin() * 0.04, EyeMode::Crying, MascotMood::Crying);
                    }
                } else {
                    m.pos_x = steer(m.pos_x, slot, 0.3, dt);
                    m.facing_left = !ev.dir_right;
                    if !snapped {
                        idle(m, p, t, -0.02 * sway.abs(), sway * 0.05, EyeMode::Look(0.5 * dir, -0.9), if rank % 2 == 0 { MascotMood::Cheerful } else { MascotMood::Excited });
                    } else if p < 0.58 {
                        idle(m, p, t, 0., 0., EyeMode::Surprised, MascotMood::Surprised);
                    } else if rank % 2 == 0 {
                        idle(m, p, t, -0.04 * (t * 11.0).sin().abs(), -0.05, EyeMode::Happy, MascotMood::Laughing);
                    } else {
                        idle(m, p, t, 0.02, 0.04, EyeMode::Sad, MascotMood::Sad);
                    }
                }
            }
        }
        GroupEventKind::BallLostCry => {
            let edge = if ev.dir_right { 0.96 } else { 0.04 };
            let ball = lost_ball(p, t, ev.anchor_x, ev.dir_right, n);
            let kicker = if ev.dir_right { n - 1 } else { 0 };
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let slot = (ev.anchor_x + (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.10).clamp(0.08, 0.92);
                if p < 0.40 {
                    m.pos_x = steer(m.pos_x, slot, 0.3, dt);
                    let bx = ball.map(|b| b.0).unwrap_or(slot);
                    m.facing_left = bx < m.pos_x;
                    let near = (m.pos_x - bx).abs() < 0.06;
                    idle(m, p, t, if near { -0.10 * (t * 10.0).sin().abs() } else { -0.02 }, if near { 0.1 } else { 0. }, EyeMode::Happy, MascotMood::Cheerful);
                } else if p < 0.44 {
                    m.facing_left = !ev.dir_right;
                    if rank == kicker {
                        idle(m, p, t, 0., -0.2 * dir, EyeMode::Fierce, MascotMood::Excited);
                    } else {
                        idle(m, p, t, 0., 0., EyeMode::Look(dir, -0.4), MascotMood::Excited);
                    }
                } else if p < 0.56 {
                    m.facing_left = !ev.dir_right;
                    idle(m, p, t, 0., 0.05 * dir, EyeMode::Look(dir, -0.9), MascotMood::Surprised);
                } else if p < 0.70 {
                    let off = rank.abs_diff(kicker) as f32 * 0.07;
                    m.pos_x = steer(m.pos_x, (edge - dir * off).clamp(0.04, 0.96), 0.5, dt);
                    m.facing_left = !ev.dir_right;
                    idle(m, p, t, -0.07 * (t * 12.0).sin().abs(), 0.12 * dir, EyeMode::Surprised, MascotMood::Scared);
                } else if p < 0.77 {
                    m.facing_left = !ev.dir_right;
                    idle(m, p, t, 0.04, 0.22 * dir, EyeMode::Look(dir, 0.9), MascotMood::Sad);
                } else {
                    let crying = rank == kicker || rank % 2 == 0;
                    let mood = if crying { MascotMood::Crying } else { MascotMood::Sad };
                    idle(m, p, t, 0.06 + 0.012 * (t * 14.0).sin().abs(), (t * 15.0 + rank as f32).sin() * 0.04, mood.eye_mode().unwrap_or(EyeMode::Sad), mood);
                }
            }
        }
        GroupEventKind::ThrowFriend => {
            let edge = if ev.dir_right { 0.96 } else { 0.04 };
            let lifter = ids[0];
            let victim = ids[1];
            let v_now = pos_of(members, victim).unwrap_or(ev.anchor_x);
            // 1) Pengangkat
            if let Some(i) = get(members, lifter) {
                let m = &mut members[i];
                if p < 0.16 {
                    m.pos_x = steer(m.pos_x, (v_now - dir * 0.015).clamp(0.04, 0.96), 0.35, dt);
                    m.facing_left = v_now < m.pos_x;
                    set(m, MascotActivity::Sneak, p, t, 0.05, 1.06, 0.92, 0.06, EyeMode::Smug, 0., MascotMood::Smug);
                } else if p < 0.26 {
                    let f = seg(p, 0.16, 0.26);
                    set(m, MascotActivity::Idle, p, t, 0.03 * f, 1.0 + 0.08 * f, 1.0 - 0.10 * f, 0., EyeMode::Fierce, 0., MascotMood::Proud);
                } else if p < 0.46 {
                    m.pos_x = steer(m.pos_x, (edge - dir * 0.02).clamp(0.04, 0.96), 0.30, dt);
                    m.facing_left = !ev.dir_right;
                    set(m, MascotActivity::Idle, p, t, 0.03 - 0.04 * (t * 8.0).sin().abs(), 1.06, 0.92, 0.05 * dir, EyeMode::Fierce, 0., MascotMood::Proud);
                } else if p < 0.50 {
                    set(m, MascotActivity::Idle, p, t, 0.04, 1.08, 0.88, -0.12 * dir, EyeMode::Fierce, 0., MascotMood::Proud);
                } else if p < 0.76 {
                    let hop = (t * 7.0).sin().abs();
                    set(m, MascotActivity::Laugh, p, t, -0.04 * hop, 1.0, 1.0, 0.18 * dir * (1.0 - seg(p, 0.50, 0.56)), EyeMode::Happy, 0., MascotMood::Smug);
                } else {
                    let flee = (edge - dir * 0.30).clamp(0.05, 0.95);
                    if p > 0.88 {
                        m.pos_x = steer(m.pos_x, flee, 0.30, dt);
                        m.facing_left = ev.dir_right;
                    } else {
                        m.facing_left = !ev.dir_right;
                    }
                    idle(m, p, t, -0.04 * (t * 12.0).sin().abs(), 0., EyeMode::Surprised, MascotMood::Scared);
                }
            }
            let l_now = pos_of(members, lifter).unwrap_or(v_now);
            // 2) Korban yang diangkat & dibuang
            if let Some(i) = get(members, victim) {
                let m = &mut members[i];
                if p < 0.16 {
                    m.facing_left = !ev.dir_right;
                    set(m, MascotActivity::Eat, p, t, 0., 1.0, 1.0, 0., EyeMode::Happy, (t * 8.0).sin().abs(), MascotMood::Love);
                } else if p < 0.26 {
                    let f = smooth(seg(p, 0.16, 0.26));
                    m.pos_x = l_now;
                    idle(m, p, t, -0.62 * f, (t * 18.0).sin() * 0.12 * f, EyeMode::Surprised, MascotMood::Surprised);
                } else if p < 0.46 {
                    m.pos_x = l_now;
                    idle(m, p, t, -0.62 - 0.03 * (t * 8.0).sin().abs(), (t * 16.0).sin() * 0.22, EyeMode::Crying, MascotMood::Scared);
                } else if p < 0.50 {
                    m.pos_x = l_now;
                    idle(m, p, t, -0.52, -0.25 * dir, EyeMode::Crying, MascotMood::Scared);
                } else if p < 0.60 {
                    let f = seg(p, 0.50, 0.60);
                    m.pos_x = l_now + (edge - l_now) * f;
                    idle(m, p, t, -0.62 + (HIDDEN_DY + 0.62) * f * f - 0.7 * (f * PI).sin(), (t * 22.0).sin() * 0.35, EyeMode::Surprised, MascotMood::Scared);
                } else if p < 0.76 {
                    m.pos_x = edge;
                    idle(m, p, t, HIDDEN_DY + 1.0, 0., EyeMode::Fierce, MascotMood::Furious);
                } else if p < 0.90 {
                    m.pos_x = edge;
                    m.facing_left = ev.dir_right;
                    let f = seg(p, 0.76, 0.90);
                    idle(m, p, t, 1.0 * (1.0 - f) * (1.0 - f), (t * 20.0).sin() * 0.08, EyeMode::Fierce, MascotMood::Furious);
                } else {
                    m.pos_x = steer(m.pos_x, l_now, 0.35, dt);
                    m.facing_left = l_now < m.pos_x;
                    idle(m, p, t, -0.08 * (t * 11.0).sin().abs(), 0.1 * if m.facing_left { -1.0 } else { 1.0 }, EyeMode::Fierce, MascotMood::Furious);
                }
            }
            // 3) Penonton
            for (rank, &mid) in ids.iter().enumerate().skip(2) {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let spot = (edge - dir * (0.22 + rank as f32 * 0.07)).clamp(0.05, 0.95);
                if p > 0.26 {
                    m.pos_x = steer(m.pos_x, spot, 0.25, dt);
                }
                m.facing_left = !ev.dir_right;
                if (0.50..0.80).contains(&p) {
                    let laugh = rank % 3 != 1;
                    if laugh {
                        idle(m, p, t, -0.05 * (t * 12.0).sin().abs(), -0.06, EyeMode::Happy, MascotMood::Laughing);
                    } else {
                        idle(m, p, t, 0., 0., EyeMode::Surprised, MascotMood::Scared);
                    }
                } else {
                    idle(m, p, t, 0., 0., EyeMode::Surprised, MascotMood::Surprised);
                }
            }
        }
        GroupEventKind::GroupAerobics => {
            let move_ix = ((t / 2.4) as usize) % 3;
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let side = if rank % 2 == 1 { 1.0 } else { -1.0 };
                let slot = if rank == 0 { ev.anchor_x } else { ev.anchor_x + side * (0.10 + ((rank - 1) / 2) as f32 * 0.085) };
                m.pos_x = steer(m.pos_x, slot.clamp(0.05, 0.95), 0.3, dt);
                m.facing_left = if rank == 0 { (t * 0.4).sin() < 0. } else { side > 0. };
                let tl = t - 0.12 * rank as f32;
                let clumsy = rank == n - 1 && rank > 1 && p > 0.74;
                let mood = if rank == 0 { MascotMood::Proud } else if clumsy { MascotMood::Dizzy } else if rank % 2 == 0 { MascotMood::Excited } else { MascotMood::Cheerful };
                let eye = mood.eye_mode().unwrap_or(EyeMode::Happy);
                if clumsy {
                    idle(m, p, t, 0.06, (t * 4.0).sin() * 0.2, EyeMode::Dizzy, mood);
                    continue;
                }
                match move_ix {
                    0 => {
                        let j = (tl * 6.0).sin().abs();
                        set(m, MascotActivity::Idle, p, t, -0.12 * j, 1.0 + 0.08 * j, 1.0 - 0.04 * j, 0., eye, 0., mood);
                    }
                    1 => set(m, MascotActivity::Idle, p, t, 0., 1.0, 1.0, 0.22 * (tl * 3.0).sin(), eye, 0., mood),
                    _ => {
                        let sq = (tl * 3.5).cos().abs();
                        set(m, MascotActivity::Idle, p, t, 0.06 * (1.0 - sq), 1.04, 0.84 + 0.16 * sq, 0., eye, 0., mood);
                    }
                }
            }
        }
        GroupEventKind::RopeTug => {
            let winner_left = ev.seed % 2 == 0;
            let resolved = p >= 0.70;
            let shift = if resolved { (if winner_left { -0.06 } else { 0.06 }) * smooth(seg(p, 0.70, 0.76)) } else { 0.02 * (t * 1.3).sin() };
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let left = rank % 2 == 0;
                let tier = (rank / 2) as f32;
                let target = (ev.anchor_x + shift + if left { -(0.06 + tier * 0.07) } else { 0.06 + tier * 0.07 }).clamp(0.04, 0.96);
                m.pos_x = steer(m.pos_x, target, 0.35, dt);
                m.facing_left = !left;
                let lean = if left { -0.18 } else { 0.18 };
                if !resolved {
                    let strain = (t * 14.0 + rank as f32).sin();
                    set(m, MascotActivity::Idle, p, t, -0.015 * strain.abs(), 1.07, 0.93, lean + strain * 0.03, EyeMode::Fierce, 0., if p > 0.4 { MascotMood::Furious } else { MascotMood::Angry });
                } else {
                    let won = left == winner_left;
                    if won {
                        if p < 0.80 {
                            set(m, MascotActivity::Idle, p, t, 0.08, 1.05, 0.85, lean * 2.0, EyeMode::Surprised, 0., MascotMood::Surprised);
                        } else {
                            set(m, MascotActivity::Cheer, p, t, -0.08 * (t * 9.0).sin().abs(), 1.0, 1.0, 0., EyeMode::Happy, 0., MascotMood::Proud);
                        }
                    } else {
                        set(m, MascotActivity::Idle, p, t, 0.10, 1.08, 0.82, -lean * 1.6, EyeMode::Dizzy, 0., if p > 0.85 { MascotMood::Annoyed } else { MascotMood::Dizzy });
                    }
                }
            }
        }
        GroupEventKind::Volleyball => {
            let (bx, by) = volley_ball(t, p, ev.anchor_x);
            let bonked = n - 1;
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let left = rank % 2 == 0;
                let tier = (rank / 2) as f32;
                let home = (ev.anchor_x + if left { -(0.09 + tier * 0.08) } else { 0.09 + tier * 0.08 }).clamp(0.05, 0.95);
                let chase = if (bx < ev.anchor_x) == left { home + (bx - home) * 0.5 } else { home };
                m.pos_x = steer(m.pos_x, chase.clamp(0.05, 0.95), 0.35, dt);
                m.facing_left = !left;
                if p > 0.86 {
                    if rank == bonked {
                        idle(m, p, t, 0.03, (t * 5.0).sin() * 0.14, EyeMode::Dizzy, MascotMood::Dizzy);
                    } else {
                        idle(m, p, t, -0.05 * (t * 11.0 + rank as f32).sin().abs(), -0.05, EyeMode::Happy, MascotMood::Laughing);
                    }
                    continue;
                }
                let near = (m.pos_x - bx).abs() < 0.06 && by < 0.8;
                let jump = if near { 0.16 * (t * 8.0).sin().abs() } else { 0. };
                idle(m, p, t, -jump, if near { 0.08 } else { 0. }, if near { EyeMode::Fierce } else { EyeMode::Look(if bx < m.pos_x { -0.8 } else { 0.8 }, -0.7) }, if near { MascotMood::Excited } else { MascotMood::Cheerful });
            }
        }
        GroupEventKind::Seesaw => {
            let a = (t * 2.0).sin();
            let launch = p >= 0.78;
            let freeze = (0.78 * ev.duration * 2.0).sin();
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let side = if rank == 0 { -1.0 } else { 1.0 };
                m.pos_x = steer(m.pos_x, (ev.anchor_x + side * 0.075).clamp(0.05, 0.95), 0.35, dt);
                m.facing_left = side > 0.;
                if !launch {
                    let lift = a * side;
                    idle(m, p, t, 0.08 - 0.16 * lift, 0., if lift > 0.3 { EyeMode::Sparkle } else { EyeMode::Happy }, if lift > 0. { MascotMood::Excited } else { MascotMood::Cheerful });
                } else if rank == 1 {
                    let f = seg(p, 0.78, 0.92);
                    if f < 1.0 {
                        idle(m, p, t, 0.08 - 0.16 * freeze - 1.1 * (f * PI).sin(), (t * 12.0).sin() * 0.2, EyeMode::Surprised, MascotMood::Scared);
                    } else {
                        idle(m, p, t, 0.02, (t * 5.0).sin() * 0.1, EyeMode::Dizzy, MascotMood::Dizzy);
                    }
                } else {
                    let f = seg(p, 0.78, 0.92);
                    if f < 1.0 {
                        idle(m, p, t, 0.08 + 0.16 * freeze.abs(), 0., EyeMode::Surprised, MascotMood::Surprised);
                    } else {
                        idle(m, p, t, -0.05 * (t * 11.0).sin().abs(), -0.06, EyeMode::Happy, MascotMood::Laughing);
                    }
                }
            }
        }
        GroupEventKind::GroupPhoto => {
            let cam_x = if ev.dir_right { 0.10 } else { 0.90 };
            let toward_cam_left = cam_x < 0.5;
            let blinker = 1 + (ev.seed as usize) % (n - 1).max(1);
            let line_c = (ev.anchor_x).clamp(0.30, 0.70);
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let slot = (line_c + (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.075).clamp(0.05, 0.95);
                if rank == 0 && p < 0.32 {
                    m.pos_x = steer(m.pos_x, (cam_x + if toward_cam_left { 0.06f32 } else { -0.06 }).clamp(0.05, 0.95), 0.45, dt);
                    m.facing_left = toward_cam_left;
                    idle(m, p, t, 0., 0., EyeMode::Look(if toward_cam_left { -0.8 } else { 0.8 }, 0.2), MascotMood::Neutral);
                    continue;
                }
                let speed = if rank == 0 { 0.8 } else { 0.35 };
                m.pos_x = steer(m.pos_x, slot, speed, dt);
                m.facing_left = toward_cam_left;
                if p < 0.45 {
                    idle(m, p, t, if rank == 0 { -0.08 * (t * 12.0).sin().abs() } else { 0. }, 0., EyeMode::Happy, MascotMood::Cheerful);
                } else if p < 0.58 {
                    let flash = (0.55..0.58).contains(&p);
                    let (eye, mood) = if flash && rank == blinker {
                        (EyeMode::Sleep, MascotMood::Neutral)
                    } else {
                        match rank % 4 {
                            0 => (EyeMode::Sparkle, MascotMood::Excited),
                            1 => (EyeMode::Smug, MascotMood::Smug),
                            2 => (EyeMode::Happy, MascotMood::Cheerful),
                            _ => (EyeMode::Happy, MascotMood::Proud),
                        }
                    };
                    let act = if rank % 3 == 1 { MascotActivity::Cheer } else { MascotActivity::Idle };
                    set(m, act, p, t, -0.02 * (t * 3.0 + rank as f32).sin().abs(), 1.0, 1.0, (rank as f32 - 1.5) * 0.03, eye, 0., mood);
                } else if rank == blinker {
                    idle(m, p, t, 0.02, 0.05, EyeMode::Fierce, MascotMood::Annoyed);
                } else {
                    idle(m, p, t, -0.05 * (t * 11.0 + rank as f32).sin().abs(), -0.05, EyeMode::Happy, MascotMood::Laughing);
                }
            }
        }
        GroupEventKind::BirthdayCake => {
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let side = if rank % 2 == 1 { 1.0 } else { -1.0 };
                let slot = if rank == 0 { ev.anchor_x } else { ev.anchor_x + side * (0.11 + ((rank - 1) / 2) as f32 * 0.08) };
                m.pos_x = steer(m.pos_x, slot.clamp(0.05, 0.95), 0.3, dt);
                m.facing_left = if rank == 0 { false } else { side > 0. };
                let sway = (t * 3.0 + rank as f32 * 0.5).sin();
                if p < 0.40 {
                    let mood = if rank == 0 { MascotMood::Shy } else { MascotMood::Love };
                    set(m, MascotActivity::Idle, p, t, -0.01 * sway.abs(), 1.0, 1.0, sway * 0.08, EyeMode::Happy, if rank == 0 { 0. } else { 0.4 + 0.3 * (t * 5.0).sin().abs() }, mood);
                } else if p < 0.52 {
                    if rank == 0 {
                        let f = seg(p, 0.40, 0.48);
                        if p < 0.48 {
                            set(m, MascotActivity::Idle, p, t, -0.02 * f, 1.0 - 0.03 * f, 1.0 + 0.08 * f, -0.05 * f, EyeMode::Sleep, 0., MascotMood::Neutral);
                        } else {
                            set(m, MascotActivity::Idle, p, t, 0., 1.12, 0.94, 0.08, EyeMode::Sleep, 0.9, MascotMood::Neutral);
                        }
                    } else {
                        idle(m, p, t, 0., 0., EyeMode::Look(-side * 0.9, 0.2), MascotMood::Neutral);
                    }
                } else if p < 0.70 {
                    set(m, MascotActivity::Cheer, p, t, -0.10 * (t * 9.0 + rank as f32).sin().abs(), 1.0, 1.0, 0., EyeMode::Sparkle, 0., MascotMood::Excited);
                } else {
                    let chomp = (t * 9.0 + rank as f32).sin().abs();
                    set(m, MascotActivity::Idle, p, t, -0.02 * chomp, 1.0 + 0.03 * chomp, 1.0 - 0.03 * chomp, 0., EyeMode::Happy, chomp, MascotMood::Love);
                }
            }
        }
        GroupEventKind::MagicShow => {
            let mag_x = (ev.anchor_x - dir * 0.06).clamp(0.12, 0.88);
            let asst_x = (ev.anchor_x + dir * 0.06).clamp(0.12, 0.88);
            let far_x = if ev.dir_right { 0.94 } else { 0.06 };
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                match rank {
                    0 => {
                        m.pos_x = steer(m.pos_x, mag_x, 0.35, dt);
                        m.facing_left = !ev.dir_right;
                        let (act, eye, mood, tilt) = if p < 0.22 {
                            (MascotActivity::MagicWand, EyeMode::Smug, MascotMood::Proud, 0.)
                        } else if p < 0.45 {
                            (MascotActivity::Idle, EyeMode::Happy, MascotMood::Proud, 0.15 * dir * (t * 3.0).sin().max(0.))
                        } else if p < 0.62 {
                            (MascotActivity::MagicWand, EyeMode::Surprised, MascotMood::Scared, 0.)
                        } else {
                            (MascotActivity::Idle, EyeMode::Fierce, MascotMood::Annoyed, 0.)
                        };
                        set(m, act, p, t, 0., 1.0, 1.0, tilt, eye, 0., mood);
                    }
                    1 => {
                        if p < 0.24 {
                            m.pos_x = steer(m.pos_x, asst_x, 0.35, dt);
                            m.facing_left = ev.dir_right;
                            idle(m, p, t, 0., 0., EyeMode::Smug, MascotMood::Smug);
                        } else if p < 0.64 {
                            m.pos_x = far_x;
                            idle(m, p, t, HIDDEN_DY + 1.0, 0., EyeMode::Happy, MascotMood::Smug);
                        } else {
                            m.pos_x = far_x;
                            m.facing_left = ev.dir_right;
                            let pop = seg(p, 0.64, 0.70);
                            set(m, MascotActivity::WaveHello, p, t, 0.6 * (1.0 - pop) * (1.0 - pop) - 0.05 * (t * 10.0).sin().abs(), 1.0, 1.0, 0., EyeMode::Happy, 0., MascotMood::Laughing);
                        }
                    }
                    _ => {
                        let spot = (asst_x + dir * (0.10 + (rank - 2) as f32 * 0.08)).clamp(0.05, 0.95);
                        let spot = if (spot - far_x).abs() < 0.07 { (far_x - dir * 0.08).clamp(0.05, 0.95) } else { spot };
                        m.pos_x = steer(m.pos_x, spot, 0.3, dt);
                        m.facing_left = ev.dir_right;
                        let (eye, mood) = if p < 0.22 {
                            (EyeMode::Sparkle, MascotMood::Excited)
                        } else if p < 0.45 {
                            (EyeMode::Surprised, MascotMood::Surprised)
                        } else if p < 0.64 {
                            (EyeMode::Look(0.4, -0.3), MascotMood::Confused)
                        } else {
                            (EyeMode::Happy, MascotMood::Laughing)
                        };
                        let act = if (0.26..0.45).contains(&p) { MascotActivity::Cheer } else { MascotActivity::Idle };
                        set(m, act, p, t, 0., 1.0, 1.0, 0., eye, 0., mood);
                    }
                }
            }
        }
        GroupEventKind::HulaHoopContest => {
            for (rank, &mid) in ids.iter().enumerate() {
                let Some(i) = get(members, mid) else { continue };
                let m = &mut members[i];
                let slot = (ev.anchor_x + (rank as f32 - (n as f32 - 1.0) * 0.5) * 0.10).clamp(0.05, 0.95);
                m.pos_x = steer(m.pos_x, slot, 0.3, dt);
                let drop = hula_drop(ev.seed, n, rank);
                if p < drop {
                    if drop == f32::MAX && p > 0.84 {
                        set(m, MascotActivity::HulaHoop, p, t, -0.04 * (t * 8.0).sin().abs(), 1.0, 1.0, 0., EyeMode::Smug, 0., MascotMood::Proud);
                    } else {
                        let wig = (t * 9.0 + rank as f32).sin();
                        set(m, MascotActivity::HulaHoop, p, t, -0.01 * wig.abs(), 1.0 + 0.04 * wig, 1.0, 0.07 * wig, EyeMode::Fierce, 0., MascotMood::Excited);
                    }
                } else if p < drop + 0.06 {
                    idle(m, p, t, 0., 0., EyeMode::Surprised, MascotMood::Surprised);
                } else {
                    let mood = if rank % 2 == 0 { MascotMood::Annoyed } else { MascotMood::Sad };
                    react_pose(m, mood, p, t, rank);
                }
            }
        }
        _ => {}
    }
}

// ───────────────────────────────────────────── Gambar ─────────────────────────────────────────────

/// Y layar untuk koordinat kotak maskot `fy` (0 = atas kotak, ±0.61 = tepi composer saat `dy = 0`).
fn box_y(ledge: &ComposerLedge, fy: f32) -> f32 {
    ledge.ay0 - ledge.peek + fy * ledge.mh
}

fn stroke(w: &mut Window, pts: &[(f32, f32)], width: f32, col: Hsla) {
    let Some(&(x0, y0)) = pts.first() else { return };
    let mut pb = PathBuilder::stroke(px(width));
    pb.move_to(point(px(x0), px(y0)));
    for &(x, y) in &pts[1..] {
        pb.line_to(point(px(x), px(y)));
    }
    if let Ok(path) = pb.build() {
        w.paint_path(path, col);
    }
}

fn curve(w: &mut Window, a: (f32, f32), ctrl: (f32, f32), b: (f32, f32), width: f32, col: Hsla) {
    let mut pb = PathBuilder::stroke(px(width));
    pb.move_to(point(px(a.0), px(a.1)));
    pb.curve_to(point(px(b.0), px(b.1)), point(px(ctrl.0), px(ctrl.1)));
    if let Ok(path) = pb.build() {
        w.paint_path(path, col);
    }
}

fn rect(w: &mut Window, x: f32, y: f32, wd: f32, ht: f32, r: f32, col: Hsla) {
    w.paint_quad(fill(Bounds::new(point(px(x), px(y)), size(px(wd), px(ht))), col).corner_radii(px(r)));
}

/// Portal berpendar (biru/oranye) dengan bintik pusaran; `open` 0..1 untuk animasi membuka/menutup.
fn portal(w: &mut Window, cx: f32, cy: f32, rx: f32, ry: f32, hue: f32, open: f32, t: f32) {
    if open <= 0.02 {
        return;
    }
    let (rx, ry) = (rx * open, ry * open);
    let glow = hsla(hue, 0.95, 0.60, 0.22 * open);
    ellipse(w, point(px(cx), px(cy)), rx * 1.45, ry * 1.25, glow);
    ellipse(w, point(px(cx), px(cy)), rx, ry, hsla(hue, 0.85, 0.16, 0.92 * open));
    arc_stroke(w, point(px(cx), px(cy)), rx, ry, 0., TAU, 0., 2.6, hsla(hue, 0.98, 0.62, 0.98 * open));
    arc_stroke(w, point(px(cx), px(cy)), rx * 0.72, ry * 0.72, 0., TAU, 0., 1.0, hsla(hue, 0.9, 0.75, 0.6 * open));
    for k in 0..4 {
        let a = t * 3.0 + k as f32 * TAU / 4.0;
        let rr = 0.45 + 0.25 * ((t * 2.0 + k as f32).sin() * 0.5 + 0.5);
        dot(w, point(px(cx + a.cos() * rx * rr), px(cy + a.sin() * ry * rr)), (rx.min(ry) * 0.12).max(1.0), hsla(hue, 0.9, 0.82, 0.8 * open));
    }
}

fn portal_open(p: f32, at: f32) -> f32 {
    seg(p, at, at + 0.03) * (1.0 - seg(p, 0.94, 0.99))
}

/// Tembakan proyektil portal dari ujung senjata ke titik tujuan selama jendela `[a, b]`.
fn beam(w: &mut Window, from: (f32, f32), to: (f32, f32), p: f32, a: f32, b: f32, hue: f32, s: f32) {
    if p < a || p > b {
        return;
    }
    let f = seg(p, a, b);
    let x = from.0 + (to.0 - from.0) * f;
    let y = from.1 + (to.1 - from.1) * f;
    let tail = (f - 0.25).max(0.);
    let tx = from.0 + (to.0 - from.0) * tail;
    let ty = from.1 + (to.1 - from.1) * tail;
    stroke(w, &[(tx, ty), (x, y)], 2.0 * s, hsla(hue, 0.95, 0.65, 0.75));
    dot(w, point(px(x), px(y)), 3.2 * s, hsla(hue, 0.98, 0.70, 0.95));
}

fn gun_tip(ev: &EventSnapshot, ledge: &ComposerLedge, toward: f32) -> (f32, f32) {
    let sx = ev.member_xs.first().copied().unwrap_or(0.5);
    let d = if toward >= sx { 1.0 } else { -1.0 };
    (ledge.cx(sx) + d * ledge.mw * 0.04, box_y(ledge, 0.48))
}

fn poof(w: &mut Window, cx: f32, cy: f32, f: f32, s: f32, dark: bool) {
    if !(0. ..1.).contains(&f) {
        return;
    }
    let a = 1.0 - f;
    let puff = if dark { hsla(0.12, 0.20, 0.92, 0.8 * a) } else { hsla(0.10, 0.16, 0.90, 0.9 * a) };
    for k in 0..7 {
        let ang = k as f32 * 0.9 + f * 1.4;
        let dist = (4.0 + f * 22.0) * s;
        dot(w, point(px(cx + ang.cos() * dist), px(cy + ang.sin() * dist * 0.7)), (7.0 - f * 4.0).max(1.5) * s, puff);
    }
    for k in 0..3 {
        let ang = -2.4 + k as f32 * 0.85;
        let dist = (12.0 + f * 18.0) * s;
        dot(w, point(px(cx + ang.cos() * dist), px(cy - 6.0 * s + ang.sin() * dist * 0.6)), 2.2 * s, hsla(0.14, 0.96, 0.68, 0.9 * a));
    }
}

pub(super) fn paint_underlay(ev: &EventSnapshot, ledge: ComposerLedge, dark: bool, w: &mut Window) {
    let s = ledge.mw / 56.0;
    let t = ev.elapsed;
    let p = ev.progress;
    match ev.kind {
        GroupEventKind::TrainRide if ev.seed % 2 == 0 => {
            // Rel kereta tipis + bantalan rel sepanjang composer.
            let a = seg(p, 0.0, 0.08) * (1.0 - seg(p, 0.92, 1.0));
            let rail = if dark { hsla(0., 0., 0.70, 0.55 * a) } else { hsla(0., 0., 0.35, 0.5 * a) };
            let y = ledge.ay0 - 1.5 * s;
            stroke(w, &[(ledge.ax0 + 6.0 * s, y), (ledge.ax1 - 6.0 * s, y)], 1.2 * s, rail);
            let mut x = ledge.ax0 + 10.0 * s;
            while x < ledge.ax1 - 8.0 * s {
                rect(w, x, y - 1.0 * s, 4.0 * s, 2.4 * s, 0.5 * s, hsla(0.08, 0.4, if dark { 0.45 } else { 0.40 }, 0.6 * a));
                x += 12.0 * s;
            }
        }
        GroupEventKind::Volleyball => {
            let cx = ledge.cx(ev.anchor_x);
            let top = box_y(&ledge, -0.05);
            let pole = if dark { hsla(0., 0., 0.85, 0.9) } else { hsla(0., 0., 0.30, 0.9) };
            stroke(w, &[(cx, ledge.ay0), (cx, top)], 2.0 * s, pole);
            let net_h = 14.0 * s;
            rect(w, cx - 1.5 * s, top, 3.0 * s, net_h, 1.0 * s, if dark { hsla(0., 0., 0.9, 0.35) } else { hsla(0., 0., 0.2, 0.25) });
            for k in 0..4 {
                let y = top + k as f32 * net_h / 3.0;
                stroke(w, &[(cx - 3.0 * s, y), (cx + 3.0 * s, y)], 0.8 * s, pole);
            }
        }
        GroupEventKind::GroupAerobics => {
            // Boombox di samping instruktur.
            let bx = ledge.cx((ev.anchor_x + 0.055).clamp(0.05, 0.95)) + ledge.mw * 0.25;
            let by = ledge.ay0 - 13.0 * s;
            rect(w, bx - 12.0 * s, by, 24.0 * s, 13.0 * s, 2.5 * s, if dark { hsla(0.62, 0.15, 0.32, 0.95) } else { hsla(0.62, 0.12, 0.25, 0.95) });
            let beat = 1.0 + 0.12 * (t * 8.0).sin().abs();
            for ox in [-6.0f32, 6.0] {
                dot(w, point(px(bx + ox * s), px(by + 7.0 * s)), 4.0 * s * beat, hsla(0., 0., 0.12, 0.95));
                dot(w, point(px(bx + ox * s), px(by + 7.0 * s)), 1.6 * s, hsla(0., 0., 0.6, 0.9));
            }
            stroke(w, &[(bx - 8.0 * s, by), (bx - 6.0 * s, by - 4.0 * s), (bx + 6.0 * s, by - 4.0 * s), (bx + 8.0 * s, by)], 1.2 * s, hsla(0., 0., 0.5, 0.9));
        }
        GroupEventKind::GroupPhoto => {
            // Tripod + kamera di sisi; lampu merah hitung mundur berkedip.
            let cam_x = if ev.dir_right { 0.10 } else { 0.90 };
            let cx = ledge.cx(cam_x);
            let top = box_y(&ledge, 0.30);
            let leg = if dark { hsla(0., 0., 0.8, 0.9) } else { hsla(0., 0., 0.3, 0.9) };
            stroke(w, &[(cx, top), (cx - 8.0 * s, ledge.ay0)], 1.4 * s, leg);
            stroke(w, &[(cx, top), (cx + 8.0 * s, ledge.ay0)], 1.4 * s, leg);
            stroke(w, &[(cx, top), (cx, ledge.ay0)], 1.4 * s, leg);
            rect(w, cx - 9.0 * s, top - 10.0 * s, 18.0 * s, 11.0 * s, 2.0 * s, hsla(0., 0., 0.18, 0.96));
            let lens_dir = if cam_x < 0.5 { 1.0 } else { -1.0 };
            dot(w, point(px(cx + lens_dir * 4.0 * s), px(top - 4.5 * s)), 3.4 * s, hsla(0.6, 0.3, 0.45, 0.98));
            if (0.32..0.55).contains(&p) && (t * 4.0).fract() < 0.5 {
                dot(w, point(px(cx - lens_dir * 6.0 * s), px(top - 8.0 * s)), 1.4 * s, hsla(0.0, 0.95, 0.55, 0.98));
            }
        }
        _ => {}
    }
}

pub(super) fn paint_overlay(ev: &EventSnapshot, ledge: ComposerLedge, dark: bool, w: &mut Window) {
    let s = ledge.mw / 56.0;
    let t = ev.elapsed;
    let p = ev.progress;
    let n = ev.member_xs.len();
    let dir = if ev.dir_right { 1.0 } else { -1.0 };
    match ev.kind {
        GroupEventKind::TrainRide => {
            if n == 0 || p < 0.13 || p > 0.90 {
                return;
            }
            let span = (ledge.max_x - ledge.min_x).max(1.0);
            let cw = (TRAIN_GAP * span * 0.94).min(ledge.mw * 0.95);
            let ch = ledge.peek * 0.42;
            let base = ledge.ay0 - 3.5 * s;
            let head_x = ledge.cx(ev.member_xs[0] + dir * TRAIN_GAP);
            let rumble = (t * 22.0).sin() * 0.6 * s;
            let is_bus = ev.seed % 2 == 1;
            let wheel = |w: &mut Window, x: f32| {
                let spin = t * 12.0 * dir;
                dot(w, point(px(x), px(base + 0.5 * s)), 3.2 * s, hsla(0., 0., 0.14, 0.98));
                dot(w, point(px(x + spin.cos() * 1.6 * s), px(base + 0.5 * s + spin.sin() * 1.6 * s)), 0.9 * s, hsla(0., 0., 0.7, 0.95));
            };
            if is_bus {
                // Bus mini kuning: satu badan panjang dari penumpang paling belakang sampai moncong.
                let tail = ledge.cx(ev.member_xs[n - 1]) - dir * cw * 0.55;
                let nose = head_x + dir * cw * 0.25;
                let (x0, x1) = if tail < nose { (tail, nose) } else { (nose, tail) };
                rect(w, x0, base - ch + rumble, x1 - x0, ch, 4.0 * s, hsla(0.13, 0.92, 0.56, 0.98));
                rect(w, x0, base - ch * 0.40 + rumble, x1 - x0, 2.2 * s, 0.5 * s, hsla(0.02, 0.8, 0.5, 0.95));
                let front = if dir > 0. { x1 } else { x0 };
                dot(w, point(px(front - dir * 3.0 * s), px(base - ch * 0.62 + rumble)), 2.2 * s, hsla(0.14, 0.9, 0.85, 0.98));
                rect(w, front - if dir > 0. { 9.0 * s } else { 0. }, base - ch - 7.0 * s + rumble, 9.0 * s, 8.0 * s, 2.0 * s, hsla(0.55, 0.5, 0.75, 0.9));
                wheel(w, x0 + 8.0 * s);
                wheel(w, x1 - 8.0 * s);
                return;
            }
            // Lokomotif: badan, kabin, cerobong + kepulan asap ke belakang.
            let body = if dark { hsla(0.98, 0.70, 0.52, 0.98) } else { hsla(0.98, 0.74, 0.48, 0.98) };
            rect(w, head_x - cw * 0.5, base - ch + rumble, cw, ch, 3.0 * s, body);
            let cab_x = head_x - dir * cw * 0.25 - cw * 0.22;
            rect(w, cab_x, base - ch * 1.9 + rumble, cw * 0.44, ch * 0.95, 2.0 * s, body);
            rect(w, cab_x + cw * 0.08, base - ch * 1.7 + rumble, cw * 0.28, ch * 0.45, 1.5 * s, hsla(0.55, 0.5, 0.8, 0.9));
            let chim_x = head_x + dir * cw * 0.22;
            rect(w, chim_x - 2.5 * s, base - ch - 7.0 * s + rumble, 5.0 * s, 7.0 * s, 1.0 * s, hsla(0., 0., 0.2, 0.96));
            for k in 0..4 {
                let ph = (t * 1.6 + k as f32 * 0.25).fract();
                let puff = if dark { hsla(0., 0., 0.85, 0.55 * (1.0 - ph)) } else { hsla(0., 0., 0.6, 0.5 * (1.0 - ph)) };
                dot(w, point(px(chim_x - dir * ph * 26.0 * s), px(base - ch - 9.0 * s - ph * 14.0 * s)), (2.5 + ph * 4.0) * s, puff);
            }
            dot(w, point(px(head_x + dir * cw * 0.5), px(base - ch * 0.5 + rumble)), 2.0 * s, hsla(0.14, 0.95, 0.80, 0.98));
            wheel(w, head_x - cw * 0.25);
            wheel(w, head_x + cw * 0.25);
            // Gerbong per penumpang (warna-warni) + sambungan.
            let mut prev = head_x;
            for (k, &x) in ev.member_xs.iter().enumerate() {
                let cx = ledge.cx(x);
                let hue = [0.55f32, 0.12, 0.33, 0.78, 0.04, 0.48][k % 6];
                stroke(w, &[(prev, base - 3.0 * s), (cx, base - 3.0 * s)], 1.4 * s, hsla(0., 0., 0.25, 0.9));
                rect(w, cx - cw * 0.45, base - ch + rumble * if k % 2 == 0 { 1.0 } else { -1.0 }, cw * 0.9, ch, 2.5 * s, hsla(hue, 0.72, if dark { 0.56 } else { 0.52 }, 0.97));
                rect(w, cx - cw * 0.45, base - ch + 1.5 * s, cw * 0.9, 1.6 * s, 0.5 * s, hsla(hue, 0.6, 0.78, 0.9));
                wheel(w, cx - cw * 0.26);
                wheel(w, cx + cw * 0.26);
                prev = cx;
            }
        }
        GroupEventKind::PortalDrop => {
            let plan = portal_plan(ev.dir_right);
            let ex = ledge.cx(plan.edge_in) + dir * ledge.mw * 0.30;
            let ey = ledge.ay0 - ledge.peek * 0.5;
            let sky = (ledge.cx(plan.sky_x), box_y(&ledge, 0.1 - PORTAL_SKY_DY));
            portal(w, ex, ey, 6.0 * s, ledge.peek * 0.55, 0.58, portal_open(p, 0.10), t);
            portal(w, sky.0, sky.1, ledge.mw * 0.55, 6.0 * s, 0.08, portal_open(p, 0.16), t);
            beam(w, gun_tip(ev, &ledge, plan.edge_in), (ex, ey), p, 0.04, 0.10, 0.58, s);
            beam(w, gun_tip(ev, &ledge, plan.sky_x), sky, p, 0.10, 0.16, 0.08, s);
        }
        GroupEventKind::PortalLoop => {
            let e1 = if ev.dir_right { 0.04 } else { 0.96 };
            let e2 = 1.0 - e1;
            let out1 = if ev.dir_right { -1.0 } else { 1.0 };
            let x_d = (0.5f32 - out1 * 0.12).clamp(0.1, 0.9);
            let a = (ledge.cx(e1) + out1 * ledge.mw * 0.30, ledge.ay0 - ledge.peek * 0.5);
            let b = (ledge.cx(e2) - out1 * ledge.mw * 0.42, box_y(&ledge, -0.55 + 0.38));
            let c = (ledge.cx(e2), ledge.ay0 - 2.5 * s);
            let d = (ledge.cx(x_d), box_y(&ledge, 0.1 - PORTAL_SKY_DY));
            portal(w, a.0, a.1, 6.0 * s, ledge.peek * 0.55, 0.58, portal_open(p, 0.08), t);
            portal(w, b.0, b.1, 6.0 * s, ledge.mh * 0.40, 0.08, portal_open(p, 0.13), t);
            portal(w, c.0, c.1, ledge.mw * 0.50, 5.0 * s, 0.58, portal_open(p, 0.26), t);
            portal(w, d.0, d.1, ledge.mw * 0.55, 6.0 * s, 0.08, portal_open(p, 0.30), t);
            beam(w, gun_tip(ev, &ledge, e1), a, p, 0.03, 0.08, 0.58, s);
            beam(w, gun_tip(ev, &ledge, e2), b, p, 0.08, 0.13, 0.08, s);
            beam(w, gun_tip(ev, &ledge, e2), c, p, 0.22, 0.26, 0.58, s);
            beam(w, gun_tip(ev, &ledge, x_d), d, p, 0.26, 0.30, 0.08, s);
        }
        GroupEventKind::KiteFly => {
            let snapper = (ev.seed as usize) % n.max(1);
            for (k, &x) in ev.member_xs.iter().enumerate() {
                let hand = (ledge.cx(x) + dir * ledge.mw * 0.16, box_y(&ledge, 0.50));
                let hue = [0.02f32, 0.56, 0.14, 0.82, 0.33][k % 5];
                let mut kx = hand.0 + dir * (34.0 + k as f32 * 6.0) * s + (t * 1.5 + k as f32).sin() * 6.0 * s;
                let mut ky = box_y(&ledge, -0.2) - (46.0 + (k % 3) as f32 * 12.0) * s + (t * 2.0 + k as f32).cos() * 5.0 * s;
                let mut alpha = 1.0;
                let string = hsla(0., 0., if dark { 0.85 } else { 0.35 }, 0.6);
                if k == snapper && p >= 0.48 {
                    let age = seg(p, 0.48, 1.0);
                    kx += dir * age * 160.0 * s;
                    ky -= age * 70.0 * s;
                    alpha = 1.0 - age;
                    // Tali putus: sisa menjuntai di tangan + ujung tali ikut terbang.
                    curve(w, hand, (hand.0 + dir * 10.0 * s, hand.1 - 6.0 * s), (hand.0 + dir * 16.0 * s, hand.1 - 18.0 * s + (t * 5.0).sin() * 3.0 * s), 1.0, string);
                    curve(w, (kx, ky), (kx - dir * 8.0 * s, ky + 14.0 * s), (kx - dir * 4.0 * s, ky + 26.0 * s), 1.0, Hsla { a: 0.6 * alpha, ..string });
                } else {
                    curve(w, hand, ((hand.0 + kx) * 0.5, (hand.1 + ky) * 0.5 + 12.0 * s), (kx, ky), 1.0, string);
                }
                if alpha < 0.04 {
                    continue;
                }
                let r = 7.0 * s;
                poly(w, &[point(px(kx), px(ky - r * 1.3)), point(px(kx + r), px(ky)), point(px(kx), px(ky + r * 1.4)), point(px(kx - r), px(ky))], hsla(hue, 0.86, 0.58, 0.96 * alpha));
                poly(w, &[point(px(kx), px(ky - r * 1.3)), point(px(kx + r), px(ky)), point(px(kx), px(ky))], hsla((hue + 0.12) % 1.0, 0.9, 0.66, 0.96 * alpha));
                for j in 0..3 {
                    let ty = ky + r * 1.4 + (j as f32 + 1.0) * 4.0 * s;
                    let tx = kx + (t * 6.0 + j as f32).sin() * 2.5 * s;
                    dot(w, point(px(tx), px(ty)), 1.4 * s, hsla((hue + 0.5) % 1.0, 0.85, 0.6, 0.9 * alpha));
                }
            }
        }
        GroupEventKind::BallLostCry => {
            if let Some((bx, by)) = lost_ball(p, t, ev.anchor_x, ev.dir_right, n) {
                let cy = ledge.ay0 - 6.0 * s - by * 44.0 * s;
                paint_soccer_ball(w, ledge.cx(bx), cy, 6.0 * s, t * 8.0 * dir);
            }
        }
        GroupEventKind::ThrowFriend => {
            let edge = if ev.dir_right { 0.96 } else { 0.04 };
            let ex = ledge.cx(edge);
            if (0.50..0.60).contains(&p) {
                // Garis "wuush" mengikuti lemparan.
                let col = if dark { hsla(0.55, 0.4, 0.85, 0.6) } else { hsla(0.55, 0.4, 0.45, 0.6) };
                for k in 0..3 {
                    let y = box_y(&ledge, -0.4 + k as f32 * 0.18);
                    stroke(w, &[(ex - dir * (30.0 + k as f32 * 6.0) * s, y), (ex - dir * (14.0 + k as f32 * 4.0) * s, y + 3.0 * s)], 1.4 * s, col);
                }
            }
            // Debu & bintang saat tercebur ke "jurang" composer, lalu tangan mencengkeram tepi saat memanjat naik.
            poof(w, ex, ledge.ay0 - 4.0 * s, seg(p, 0.56, 0.64) + if p < 0.56 { -1.0 } else { 0. }, s * 0.8, dark);
            if (0.74..0.80).contains(&p) {
                for k in [-1.0f32, 1.0] {
                    dot(w, point(px(ex + k * 9.0 * s), px(ledge.ay0 - 1.5 * s)), 3.0 * s, if dark { hsla(0.08, 0.5, 0.75, 0.95) } else { hsla(0.08, 0.5, 0.55, 0.95) });
                }
            }
        }
        GroupEventKind::GroupAerobics => {
            let bx = ledge.cx((ev.anchor_x + 0.055).clamp(0.05, 0.95)) + ledge.mw * 0.25;
            for i in 0..2 {
                let ph = (t * 0.8 + i as f32 * 0.5).fract();
                let col = hsla(0.12 + i as f32 * 0.45, 0.85, if dark { 0.72 } else { 0.50 }, (1.0 - ph) * 0.9);
                let x = bx + (ph * 18.0 - 6.0) * s;
                let y = ledge.ay0 - 18.0 * s - ph * 22.0 * s;
                dot(w, point(px(x), px(y)), 2.2 * s, col);
                stroke(w, &[(x + 2.0 * s, y), (x + 2.0 * s, y - 7.0 * s), (x + 5.0 * s, y - 5.0 * s)], 1.1 * s, col);
            }
        }
        GroupEventKind::RopeTug => {
            if n < 2 {
                return;
            }
            let lo = ev.member_xs.iter().copied().fold(1.0f32, f32::min);
            let hi = ev.member_xs.iter().copied().fold(0.0f32, f32::max);
            let y = box_y(&ledge, 0.52);
            let rope = hsla(0.09, 0.55, if dark { 0.62 } else { 0.48 }, 0.98);
            let (x0, x1) = (ledge.cx(lo) - ledge.mw * 0.2, ledge.cx(hi) + ledge.mw * 0.2);
            let slack = if p >= 0.70 { 8.0 * s } else { 0.5 * s * (t * 14.0).sin() };
            curve(w, (x0, y), ((x0 + x1) * 0.5, y + slack), (x1, y), 2.2 * s, rope);
            let mid = (x0 + x1) * 0.5;
            let fy = y + slack * 0.5;
            poly(w, &[point(px(mid), px(fy)), point(px(mid - 4.0 * s), px(fy + 9.0 * s)), point(px(mid + 4.0 * s), px(fy + 9.0 * s))], hsla(0.0, 0.85, 0.55, 0.98));
        }
        GroupEventKind::Volleyball => {
            let (bx, by) = volley_ball(t, p, ev.anchor_x);
            let x = ledge.cx(bx);
            let y = ledge.ay0 - 6.0 * s - by * 34.0 * s;
            dot(w, point(px(x), px(y)), 5.5 * s, hsla(0.14, 0.30, 0.96, 0.98));
            let a = t * 9.0;
            stroke(w, &[(x - a.cos() * 5.0 * s, y - a.sin() * 5.0 * s), (x + a.cos() * 5.0 * s, y + a.sin() * 5.0 * s)], 1.0 * s, hsla(0.58, 0.8, 0.5, 0.9));
            stroke(w, &[(x - a.sin() * 4.0 * s, y + a.cos() * 4.0 * s), (x + a.sin() * 4.0 * s, y - a.cos() * 4.0 * s)], 1.0 * s, hsla(0.12, 0.9, 0.55, 0.9));
            if (0.86..0.90).contains(&p) {
                let hx = ledge.cx(ev.member_xs[n - 1]);
                for k in 0..3 {
                    let a = t * 6.0 + k as f32 * 2.1;
                    dot(w, point(px(hx + a.cos() * 9.0 * s), px(box_y(&ledge, 0.0) + a.sin() * 3.0 * s)), 1.8 * s, hsla(0.14, 0.96, 0.62, 0.95));
                }
            }
        }
        GroupEventKind::Seesaw => {
            if n < 2 {
                return;
            }
            let launch = p >= 0.78;
            let a = if launch { (0.78 * (t / p.max(0.01)) * 2.0).sin() } else { (t * 2.0).sin() };
            let xl = ledge.cx(ev.member_xs[0]) - ledge.mw * 0.15;
            let xr = ledge.cx(ev.member_xs[1]) + ledge.mw * 0.15;
            let yl = box_y(&ledge, 0.60 + 0.08 + 0.16 * a);
            let yr = box_y(&ledge, 0.60 + 0.08 - 0.16 * a);
            let mid = ((xl + xr) * 0.5, (yl + yr) * 0.5);
            poly(w, &[point(px(mid.0), px(mid.1)), point(px(mid.0 - 7.0 * s), px(ledge.ay0)), point(px(mid.0 + 7.0 * s), px(ledge.ay0))], if dark { hsla(0.08, 0.35, 0.55, 0.98) } else { hsla(0.08, 0.4, 0.42, 0.98) });
            stroke(w, &[(xl, yl), (xr, yr)], 3.2 * s, hsla(0.02, 0.75, 0.55, 0.98));
        }
        GroupEventKind::GroupPhoto => {
            if (0.55..0.62).contains(&p) {
                // Kilatan blitz menyapu rombongan.
                let f = seg(p, 0.55, 0.62);
                let lo = ev.member_xs.iter().copied().fold(1.0f32, f32::min);
                let hi = ev.member_xs.iter().copied().fold(0.0f32, f32::max);
                let x0 = ledge.cx(lo) - ledge.mw * 0.6;
                let x1 = ledge.cx(hi) + ledge.mw * 0.6;
                rect(w, x0, ledge.ay0 - ledge.peek * 1.3, x1 - x0, ledge.peek * 1.3, 8.0 * s, hsla(0.14, 0.4, 0.98, 0.45 * (1.0 - f)));
            }
            if p >= 0.60 {
                // Foto polaroid hasil jepretan melayang di atas rombongan; satu wajah terpejam.
                let f = smooth(seg(p, 0.60, 0.70));
                let fade = 1.0 - seg(p, 0.94, 1.0);
                let cx = ledge.cx(ev.anchor_x.clamp(0.30, 0.70));
                let pw = (n as f32 * 9.0 + 14.0) * s;
                let ph = 26.0 * s;
                let py = ledge.ay0 - ledge.peek - 10.0 * s - ph - 10.0 * s * f;
                let tilt_dx = (t * 1.5).sin() * 1.5 * s;
                rect(w, cx - pw * 0.5 + tilt_dx, py, pw, ph, 2.0 * s, hsla(0., 0., 0.98, 0.98 * f * fade));
                rect(w, cx - pw * 0.5 + 3.0 * s + tilt_dx, py + 3.0 * s, pw - 6.0 * s, ph - 9.0 * s, 1.0 * s, hsla(0.55, 0.45, 0.78, 0.98 * f * fade));
                let blinker = 1 + (ev.seed as usize) % (n - 1).max(1);
                for k in 0..n {
                    let fx = cx - pw * 0.5 + 7.0 * s + k as f32 * 9.0 * s + tilt_dx;
                    let fy = py + ph - 11.0 * s;
                    dot(w, point(px(fx + 2.0 * s), px(fy)), 3.6 * s, hsla((k as f32 * 0.17) % 1.0, 0.6, 0.62, 0.98 * f * fade));
                    let eye = hsla(0., 0., 0.12, 0.95 * f * fade);
                    if k == blinker {
                        stroke(w, &[(fx + 0.4 * s, fy - 0.6 * s), (fx + 3.6 * s, fy - 0.6 * s)], 0.8 * s, eye);
                    } else {
                        dot(w, point(px(fx + 1.0 * s), px(fy - 0.8 * s)), 0.7 * s, eye);
                        dot(w, point(px(fx + 3.0 * s), px(fy - 0.8 * s)), 0.7 * s, eye);
                    }
                }
            }
        }
        GroupEventKind::BirthdayCake => {
            let cx = ledge.cx(ev.anchor_x);
            let base = ledge.ay0;
            let cw = 30.0 * s;
            rect(w, cx - cw * 0.5, base - 12.0 * s, cw, 12.0 * s, 2.5 * s, hsla(0.95, 0.70, if dark { 0.74 } else { 0.78 }, 0.98));
            rect(w, cx - cw * 0.35, base - 21.0 * s, cw * 0.7, 9.0 * s, 2.0 * s, hsla(0.10, 0.65, 0.92, 0.98));
            for k in 0..5 {
                dot(w, point(px(cx - cw * 0.4 + k as f32 * cw * 0.2), px(base - 12.0 * s)), 2.0 * s, hsla(0.95, 0.75, 0.92, 0.98));
            }
            let lit = p < 0.50;
            for k in 0..3 {
                let x = cx + (k as f32 - 1.0) * 6.0 * s;
                rect(w, x - 1.0 * s, base - 28.0 * s, 2.0 * s, 7.0 * s, 0.5 * s, hsla(0.55 + k as f32 * 0.2, 0.7, 0.65, 0.98));
                if lit {
                    let fl = 1.0 + 0.2 * (t * 14.0 + k as f32).sin();
                    ellipse(w, point(px(x), px(base - 31.0 * s)), 1.7 * s, 2.8 * s * fl, hsla(0.10, 0.98, 0.60, 0.95));
                    dot(w, point(px(x), px(base - 30.5 * s)), 0.9 * s, hsla(0.14, 0.9, 0.9, 0.98));
                } else {
                    let ph = seg(p, 0.50, 0.70);
                    if ph < 1.0 {
                        dot(w, point(px(x + (t * 4.0).sin() * 2.0 * s), px(base - 32.0 * s - ph * 14.0 * s)), (1.5 + ph * 2.0) * s, hsla(0., 0., 0.75, 0.6 * (1.0 - ph)));
                    }
                }
            }
            if lit && p < 0.40 {
                // Not lagu "selamat ulang tahun" melayang.
                for i in 0..2 {
                    let ph = (t * 0.7 + i as f32 * 0.5).fract();
                    let col = hsla(0.85 + i as f32 * 0.25, 0.85, if dark { 0.75 } else { 0.52 }, (1.0 - ph) * 0.9);
                    let x = cx + ((i as f32 - 0.5) * 40.0 + (ph * 6.0).sin() * 6.0) * s;
                    let y = ledge.ay0 - ledge.peek - ph * 26.0 * s;
                    dot(w, point(px(x), px(y)), 2.0 * s, col);
                    stroke(w, &[(x + 1.8 * s, y), (x + 1.8 * s, y - 6.0 * s)], 1.0 * s, col);
                }
            }
            let cf = seg(p, 0.50, 0.85);
            if cf > 0. && cf < 1.0 {
                // Konfeti meledak lalu jatuh pelan.
                for k in 0..18 {
                    let ang = -PI * (0.1 + 0.8 * rnd(ev.seed, 200 + k));
                    let sp = (30.0 + 50.0 * rnd(ev.seed, 300 + k)) * s;
                    let x = cx + ang.cos() * sp * cf;
                    let y = base - 30.0 * s + ang.sin() * sp * cf * 1.2 + cf * cf * 60.0 * s;
                    let col = hsla(rnd(ev.seed, 400 + k), 0.85, 0.6, 0.95 * (1.0 - cf));
                    rect(w, x, y, 2.4 * s, 1.4 * s, 0.3 * s, col);
                }
            }
        }
        GroupEventKind::MagicShow => {
            if n == 0 {
                return;
            }
            // Topi pesulap di atas kepala pesulap.
            let mx = ledge.cx(ev.member_xs[0]);
            let hy = box_y(&ledge, 0.10);
            rect(w, mx - 9.0 * s, hy - 1.0 * s, 18.0 * s, 2.4 * s, 1.0 * s, hsla(0., 0., 0.12, 0.98));
            rect(w, mx - 5.5 * s, hy - 12.0 * s, 11.0 * s, 11.5 * s, 1.0 * s, hsla(0., 0., 0.14, 0.98));
            rect(w, mx - 5.5 * s, hy - 4.5 * s, 11.0 * s, 2.0 * s, 0.4 * s, hsla(0.0, 0.85, 0.5, 0.98));
            let asst_x = (ev.anchor_x + dir * 0.06).clamp(0.12, 0.88);
            let far_x = if ev.dir_right { 0.94 } else { 0.06 };
            let py = ledge.ay0 - ledge.peek * 0.5;
            poof(w, ledge.cx(asst_x), py, seg(p, 0.22, 0.30) + if p < 0.22 { -1.0 } else { 0. }, s, dark);
            poof(w, ledge.cx(far_x), py, seg(p, 0.62, 0.70) + if p < 0.62 { -1.0 } else { 0. }, s, dark);
        }
        GroupEventKind::HulaHoopContest => {
            // Hoop yang sudah jatuh tergeletak di kaki peserta yang gugur.
            for (k, &x) in ev.member_xs.iter().enumerate() {
                let drop = hula_drop(ev.seed, n, k);
                if p >= drop {
                    let f = seg(p, drop, drop + 0.04);
                    let cx = ledge.cx(x);
                    let y = box_y(&ledge, 0.50) + (ledge.ay0 - 2.0 * s - box_y(&ledge, 0.50)) * f;
                    let col = hsla((k as f32 * 0.21) % 1.0, 0.85, if dark { 0.66 } else { 0.54 }, 0.95);
                    arc_stroke(w, point(px(cx), px(y)), ledge.mw * 0.36, 3.0 * s, 0., TAU, 0., 2.2, col);
                }
                if drop == f32::MAX && p > 0.84 {
                    let cx = ledge.cx(x);
                    let pulse = 0.6 + 0.4 * (t * 6.0).sin().abs();
                    poly(w, &star_pts(cx, box_y(&ledge, -0.12), 5.0 * s * pulse), hsla(0.13, 0.96, 0.62, 0.95));
                }
            }
        }
        _ => {}
    }
}

fn star_pts(cx: f32, cy: f32, r: f32) -> Vec<gpui::Point<gpui::Pixels>> {
    (0..10)
        .map(|k| {
            let a = -PI / 2.0 + k as f32 * PI / 5.0;
            let rr = if k % 2 == 0 { r } else { r * 0.45 };
            point(px(cx + a.cos() * rr), px(cy + a.sin() * rr))
        })
        .collect()
}

/// Prop yang jatuh melewati ujung composer (di luar potongan `ay0`): bola sepak yang hilang ke jurang.
pub(super) fn paint_overflow(ev: &EventSnapshot, ledge: ComposerLedge, w: &mut Window) {
    if ev.kind != GroupEventKind::BallLostCry || ev.progress < 0.64 || ev.progress > 0.86 {
        return;
    }
    let s = ledge.mw / 56.0;
    let fp = seg(ev.progress, 0.64, 0.86);
    let r = 6.0 * s;
    let out = if ev.dir_right { 1.0 } else { -1.0 };
    let corner = if ev.dir_right { ledge.ax1 + 4.0 * s } else { ledge.ax0 - 4.0 * s };
    let bx = corner + out * fp * 26.0 * s;
    let by = ledge.ay0 - r * 0.6 + fp * fp * 110.0 * s;
    let alpha = (1.0 - (fp - 0.55).max(0.) / 0.45).clamp(0., 1.);
    if alpha > 0.04 {
        dot(w, point(px(bx), px(by)), r * 1.25, hsla(0., 0., 0.5, 0.12 * alpha));
        paint_soccer_ball(w, bx, by, r, ev.elapsed * 10.0 * out);
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    const EXTRA: [GroupEventKind; 14] = [
        GroupEventKind::TrainRide,
        GroupEventKind::PortalDrop,
        GroupEventKind::PortalLoop,
        GroupEventKind::KiteFly,
        GroupEventKind::BallLostCry,
        GroupEventKind::ThrowFriend,
        GroupEventKind::GroupAerobics,
        GroupEventKind::RopeTug,
        GroupEventKind::Volleyball,
        GroupEventKind::Seesaw,
        GroupEventKind::GroupPhoto,
        GroupEventKind::BirthdayCake,
        GroupEventKind::MagicShow,
        GroupEventKind::HulaHoopContest,
    ];

    /// Jalankan satu event dari awal sampai selesai; kembalikan (dy terkecil, dy terbesar) peserta.
    fn run(kind: GroupEventKind, dir_right: bool) -> (f32, f32) {
        let mut tr = MascotTroupe::new(5);
        for _ in 0..60 {
            let _ = tr.advance(0.1, Mascot::Cat, 1, None, CrowdPreset::Party, ChatSignal::default(), true);
        }
        tr.events.clear();
        tr.event_timer = 1e6;
        let ids: Vec<u32> = tr.members.iter().filter(|m| m.presence.is_active()).map(|m| m.id).collect();
        let (lo, hi) = kind.participants_range();
        assert!(ids.len() >= lo, "{kind:?}: peserta kurang ({})", ids.len());
        let chosen: Vec<u32> = ids.into_iter().take(hi).collect();
        tr.events.push(GroupEvent { kind, members: chosen.clone(), elapsed: 0., duration: kind.base_duration(0.5), anchor_x: 0.5, dir_right, seed: 9 });
        let (mut lo_dy, mut hi_dy) = (0f32, 0f32);
        for _ in 0..400 {
            let f = tr.advance(0.05, Mascot::Cat, 1, None, CrowdPreset::Party, ChatSignal::default(), true);
            if !tr.events.iter().any(|e| e.kind == kind) {
                break;
            }
            for m in tr.members.iter().filter(|m| chosen.contains(&m.id)) {
                assert!(m.pose.dy.is_finite() && m.pose.sx.is_finite(), "{kind:?}: pose tidak valid");
                lo_dy = lo_dy.min(m.pose.dy);
                hi_dy = hi_dy.max(m.pose.dy);
            }
            for m in &f.members {
                assert!((0.03..=0.97).contains(&m.pos_x), "{kind:?}: keluar tepi composer {}", m.pos_x);
            }
        }
        (lo_dy, hi_dy)
    }

    #[test]
    fn event_tambahan_berjalan_aman_dua_arah() {
        for kind in EXTRA {
            assert!(GroupEventKind::ALL.contains(&kind));
            let _ = run(kind, true);
            let _ = run(kind, false);
        }
    }

    #[test]
    fn portal_jatuh_dari_atas_dan_lempar_ke_jurang() {
        let (lo, hi) = run(GroupEventKind::PortalDrop, true);
        assert!(lo < -1.0 && hi > 1.0, "portal: harus masuk (tersembunyi) lalu jatuh dari atas: {lo}..{hi}");
        let (lo, hi) = run(GroupEventKind::PortalLoop, false);
        assert!(lo < -1.0 && hi > 1.0, "portal ganda: jatuh ke jurang lalu keluar di atas: {lo}..{hi}");
        let (_, hi) = run(GroupEventKind::ThrowFriend, true);
        assert!(hi > 1.0, "korban harus terlempar ke jurang composer");
    }

    #[test]
    fn senjata_portal_tidak_diundi_solo_dan_hujan_dihapus() {
        let mut life = MascotLife::new(3);
        for _ in 0..20000 {
            let (_, pose) = life.advance(0.15, Mascot::Cat, true);
            assert_ne!(pose.activity, MascotActivity::HoldPortalGun);
        }
        assert!(!format!("{:?}", GroupEventKind::ALL).contains("Umbrella"));
        assert!(!format!("{:?}", MascotActivity::ALL).contains("Umbrella"));
    }
}
