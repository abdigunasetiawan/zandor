//! Lapisan dekorasi panel chat: adegan latar (`chatBackdrop`) dan maskot di atas composer (`chatMascot`).
//! Entity terpisah agar hanya lapisan ini yang di-notify tiap frame. Animasi dibatasi `chatBackdropFps`, membeku saat
//! jendela tidak aktif, dan tidak berjalan sama sekali untuk adegan diam atau mode Hemat (0 fps).
use crate::core::settings::SettingsStore;
use crate::theme::Theme;
use crate::ui::backdrop::{self, Scene};
use crate::ui::mascot::{self, ChatSignal, CrowdPreset, Mascot};
use gpui::{canvas, div, point, prelude::*, AnyView, App, Bounds, ContentMask, Context, Entity, MouseButton, Pixels, Window};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// Adegan penuh di belakang isi chat.
    Scene,
    /// Maskot kecil yang duduk di atas composer.
    Mascot,
}

pub struct ChatBackdrop {
    layer: Layer,
    /// Jam animasi: hanya maju saat jendela aktif, jadi adegan membeku saat dijeda.
    clock: f32,
    last: Instant,
    pending: bool,
    troupe: mascot::MascotTroupe,
}

impl ChatBackdrop {
    pub fn new(layer: Layer, cx: &mut Context<Self>) -> Self {
        cx.observe(&SettingsStore::global(cx), |_, _, cx| cx.notify()).detach();
        Self { layer, clock: 0., last: Instant::now(), pending: false, troupe: mascot::MascotTroupe::new(fresh_seed()) }
    }

    fn resolve(cx: &gpui::App) -> (Option<Scene>, Option<Mascot>, u32, CrowdPreset) {
        use chrono::{Datelike, Timelike};
        let st = SettingsStore::global(cx).read(cx);
        let now = chrono::Local::now();
        let mut scene = backdrop::resolve(&st.str("chatBackdrop"), now.month(), now.day(), now.hour());
        // Ganti suasana tiap sesi: latar diundi per sesi (maskot "Ikuti latar" ikut pasangannya).
        if scene.is_some() && st.bool("chatBackdropShuffle") {
            if let Some(sh) = cx.try_global::<Shuffle>() {
                scene = Some(sh.scene);
            }
        }
        let crowd = CrowdPreset::from_setting(&st.str("chatMascotCrowd"));
        (scene, Mascot::resolve(&st.str("chatMascot"), scene), st.num("chatBackdropFps").max(0.) as u32, crowd)
    }
}

/// Status sinyal aktivitas chat/AI terkini agar rombongan maskot bisa bereaksi hidup.
struct LiveChatSignal {
    busy: bool,
    needs_attention: bool,
    has_error: bool,
    last_interaction: Instant,
    last_typing: Option<Instant>,
    celebrate_until: Option<Instant>,
}
impl gpui::Global for LiveChatSignal {}

fn read_chat_signal(cx: &gpui::App) -> ChatSignal {
    let now = Instant::now();
    let Some(s) = cx.try_global::<LiveChatSignal>() else {
        return ChatSignal::default();
    };
    let typing = s.last_typing.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(2400));
    let celebrate_secs = s
        .celebrate_until
        .and_then(|u| u.checked_duration_since(now))
        .map(|d| d.as_secs_f32())
        .unwrap_or(0.);
    ChatSignal {
        busy: s.busy,
        typing,
        needs_attention: s.needs_attention,
        has_error: s.has_error,
        idle_secs: now.saturating_duration_since(s.last_interaction).as_secs_f32(),
        celebrate_secs,
    }
}

/// Laporkan kondisi sesi chat & ketikan pengguna (dipanggil panel chat; ringan tanpa memicu render ulang panel chat).
pub fn report_chat_activity(
    busy: bool,
    typing_changed: bool,
    needs_attention: bool,
    has_error: bool,
    just_finished: bool,
    cx: &mut gpui::App,
) {
    let now = Instant::now();
    let (mut last_interaction, mut last_typing, mut celebrate_until) = match cx.try_global::<LiveChatSignal>() {
        Some(prev) => (prev.last_interaction, prev.last_typing, prev.celebrate_until),
        None => (now, None, None),
    };
    if busy || typing_changed || just_finished || needs_attention {
        last_interaction = now;
    }
    if typing_changed {
        last_typing = Some(now);
    }
    if just_finished {
        celebrate_until = Some(now + Duration::from_millis(3200));
    }
    cx.set_global(LiveChatSignal {
        busy,
        needs_attention,
        has_error,
        last_interaction,
        last_typing,
        celebrate_until,
    });
}

fn touch_mascot_interaction(cx: &mut gpui::App) {
    if let Some(prev) = cx.try_global::<LiveChatSignal>() {
        let next = LiveChatSignal {
            busy: prev.busy,
            needs_attention: prev.needs_attention,
            has_error: prev.has_error,
            last_interaction: Instant::now(),
            last_typing: prev.last_typing,
            celebrate_until: prev.celebrate_until,
        };
        cx.set_global(next);
    }
}

/// Latar hasil undian untuk sesi `key` (None = halaman sesi baru).
struct Shuffle {
    key: Option<String>,
    scene: Scene,
}
impl gpui::Global for Shuffle {}

/// Pelacak sesi & generasi rombongan maskot agar ganti sesi/suasana mengundi rombongan awal baru (1..=5 langsung muncul).
struct TroupeSession {
    key: Option<String>,
    generation: u64,
}
impl gpui::Global for TroupeSession {}

fn current_troupe_generation(cx: &gpui::App) -> u64 {
    cx.try_global::<TroupeSession>().map(|t| t.generation).unwrap_or(1)
}

fn bump_troupe_generation(cx: &mut gpui::App) {
    let (key, next) = match cx.try_global::<TroupeSession>() {
        Some(t) => (t.key.clone(), t.generation.wrapping_add(1).max(1)),
        None => (None, 2),
    };
    cx.set_global(TroupeSession { key, generation: next });
}

/// Hasilkan seed segar untuk pengacakan (gabungan waktu + penghitung monotonik agar klik cepat tetap berbeda).
fn fresh_seed() -> u32 {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_secs() as u32).wrapping_mul(1_000_003) ^ d.subsec_nanos())
        .unwrap_or(7);
    t ^ n.wrapping_mul(0x9E37_79B9)
}

/// Sinkronkan `Shuffle` (bila opsi acak tiap sesi aktif) ke `scene` dan segarkan lapisan dekorasi.
pub fn sync_scene(scene: Scene, cx: &mut gpui::App) {
    if let Some(sh) = cx.try_global::<Shuffle>() {
        let key = sh.key.clone();
        cx.set_global(Shuffle { key, scene });
    }
    bump_troupe_generation(cx);
    if let Some(d) = cx.try_global::<Decor>() {
        let (a, b) = (d.scene.clone(), d.mascot.clone());
        cx.defer(move |cx| {
            a.update(cx, |_, cx| cx.notify());
            b.update(cx, |_, cx| cx.notify());
        });
    }
}

/// Acak suasana (latar acak beserta maskot pasangannya yang sepaket dengan latar tersebut).
pub fn randomize_mood(cx: &mut gpui::App) -> (Scene, Mascot) {
    let (cur_scene, _, _, _) = ChatBackdrop::resolve(cx);
    let next_scene = backdrop::pick_other(fresh_seed(), cur_scene);
    let next_mascot = Mascot::for_scene(next_scene);
    SettingsStore::global(cx).update(cx, |s, cx| {
        let _ = s.set("chatBackdrop", serde_json::json!(next_scene.id()), cx);
        let _ = s.set("chatMascot", serde_json::json!("auto"), cx);
    });
    sync_scene(next_scene, cx);
    (next_scene, next_mascot)
}

/// Matikan latar chat dan maskot sekaligus dalam satu perintah.
pub fn turn_off_mood(cx: &mut gpui::App) {
    SettingsStore::global(cx).update(cx, |s, cx| {
        let _ = s.set("chatBackdrop", serde_json::json!("off"), cx);
        let _ = s.set("chatMascot", serde_json::json!("off"), cx);
    });
}

/// Nyalakan kembali latar chat & maskot ke mode otomatis sekaligus.
pub fn turn_auto_mood(cx: &mut gpui::App) {
    bump_troupe_generation(cx);
    SettingsStore::global(cx).update(cx, |s, cx| {
        let _ = s.set("chatBackdrop", serde_json::json!("auto"), cx);
        let _ = s.set("chatMascot", serde_json::json!("auto"), cx);
    });
}

/// Acak latar chat saja tanpa mengubah maskot yang sedang tampil (bila `chatMascot` = "auto", kunci ke maskot kini).
pub fn randomize_backdrop(cx: &mut gpui::App) -> Scene {
    let (cur_scene, cur_mascot, _, _) = ChatBackdrop::resolve(cx);
    let mascot_is_auto = SettingsStore::global(cx).read(cx).str("chatMascot") == "auto";
    let next_scene = backdrop::pick_other(fresh_seed(), cur_scene);
    SettingsStore::global(cx).update(cx, |s, cx| {
        if mascot_is_auto {
            let keep = cur_mascot.map(|m| m.id()).unwrap_or("off");
            let _ = s.set("chatMascot", serde_json::json!(keep), cx);
        }
        let _ = s.set("chatBackdrop", serde_json::json!(next_scene.id()), cx);
    });
    sync_scene(next_scene, cx);
    next_scene
}

/// Acak maskot saja tanpa mengubah latar chat.
pub fn randomize_mascot(cx: &mut gpui::App) -> Mascot {
    let (_, cur_mascot, _, _) = ChatBackdrop::resolve(cx);
    let next_mascot = mascot::pick_other(fresh_seed(), cur_mascot);
    bump_troupe_generation(cx);
    SettingsStore::global(cx).update(cx, |s, cx| {
        let _ = s.set("chatMascot", serde_json::json!(next_mascot.id()), cx);
    });
    next_mascot
}

/// Panggil 1 teman maskot baru segera (muncul dari balik composer / tanah).
pub fn invite_mascot_friend(cx: &mut gpui::App) -> Option<Mascot> {
    let (scene, _, _, crowd) = ChatBackdrop::resolve(cx);
    touch_mascot_interaction(cx);
    let mascot_ent = decor(cx).mascot.clone();
    mascot_ent.update(cx, |cb, cx| {
        let res = cb.troupe.invite_now(scene, crowd);
        cx.notify();
        res
    })
}

/// Mulai event sosial ramai bareng sekarang juga!
pub fn start_mascot_party(cx: &mut gpui::App) -> bool {
    let (scene, _, _, crowd) = ChatBackdrop::resolve(cx);
    touch_mascot_interaction(cx);
    let mascot_ent = decor(cx).mascot.clone();
    mascot_ent.update(cx, |cb, cx| {
        let ok = cb.troupe.start_party_now(scene, crowd);
        cx.notify();
        ok
    })
}

/// Lempar camilan atau bola mainan ke tengah tepi atas composer agar dikejar maskot!
pub fn toss_mascot_prop(cx: &mut gpui::App) {
    touch_mascot_interaction(cx);
    let mascot_ent = decor(cx).mascot.clone();
    mascot_ent.update(cx, |cb, cx| {
        let _ = cb.troupe.toss_prop_at(0.5, None);
        cx.notify();
    });
}

/// Ubah preset keramaian rombongan (`solo`, `calm`, `lively`, `party`).
pub fn set_mascot_crowd(mode: &str, cx: &mut gpui::App) {
    let mode_s = mode.to_string();
    SettingsStore::global(cx).update(cx, |s, cx| {
        let _ = s.set("chatMascotCrowd", serde_json::json!(mode_s), cx);
    });
    if let Some(d) = cx.try_global::<Decor>() {
        let b = d.mascot.clone();
        cx.defer(move |cx| {
            b.update(cx, |_, cx| cx.notify());
        });
    }
}

fn norm_x_from_anchor(pos_x: Pixels, anchor: &Rc<Cell<Option<Bounds<Pixels>>>>) -> Option<f32> {
    let a = anchor.get()?;
    let w = f32::from(a.size.width).max(1.);
    Some(((f32::from(pos_x) - f32::from(a.origin.x)) / w).clamp(0.02, 0.98))
}

/// Dipanggil panel chat tiap render: bila sesi aktif berganti (sesi baru dibuat/dibuka), undi rombongan maskot baru
/// (dan undi latar baru yang berbeda bila opsi "Ganti suasana tiap sesi" aktif).
pub fn on_session(key: Option<String>, cx: &mut gpui::App) {
    // 1) Deteksi pergantian sesi untuk mengundi rombongan awal maskot (kecuali transisi None -> Some saat pesan pertama dikirim).
    let prev_troupe = cx.try_global::<TroupeSession>().map(|t| (t.key.clone(), t.generation));
    let mut mascot_dirty = false;
    match prev_troupe {
        None => {
            cx.set_global(TroupeSession { key: key.clone(), generation: 1 });
        }
        Some((prev_k, epoch)) if prev_k != key => {
            let next_epoch = if prev_k.is_none() && key.is_some() {
                epoch
            } else {
                mascot_dirty = true;
                epoch.wrapping_add(1).max(1)
            };
            cx.set_global(TroupeSession { key: key.clone(), generation: next_epoch });
        }
        _ => {}
    }

    // 2) Bila opsi "Ganti suasana tiap sesi" aktif, undi juga latar baru.
    let mut scene_dirty = false;
    if SettingsStore::global(cx).read(cx).bool("chatBackdropShuffle") {
        let prev = cx.try_global::<Shuffle>().map(|s| (s.key.clone(), s.scene));
        if !prev.as_ref().is_some_and(|(k, _)| *k == key) {
            cx.set_global(Shuffle { key, scene: backdrop::pick_other(fresh_seed(), prev.map(|p| p.1)) });
            scene_dirty = true;
        }
    }

    if scene_dirty || mascot_dirty {
        // lapisan dirender sebelum view chat dalam frame yang sama → segarkan setelahnya
        let (a, b) = { let d = decor(cx); (d.scene.clone(), d.mascot.clone()) };
        cx.defer(move |cx| {
            if scene_dirty {
                a.update(cx, |_, cx| cx.notify());
            }
            b.update(cx, |_, cx| cx.notify());
        });
    }
}

/// Lapisan dekorasi bersama. Digambar oleh layout sebagai saudara view chat (bukan anaknya): notify tiap frame
/// animasi hanya menandai layout kotor, sedangkan view chat yang di-cache (`.cached()`) tidak dirender ulang.
struct Decor {
    scene: Entity<ChatBackdrop>,
    mascot: Entity<ChatBackdrop>,
    /// Batas pembungkus composer (koordinat jendela), dicatat panel chat saat prepaint.
    anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
}
impl gpui::Global for Decor {}

fn decor(cx: &mut App) -> &Decor {
    if !cx.has_global::<Decor>() {
        let scene = cx.new(|cx| ChatBackdrop::new(Layer::Scene, cx));
        let mascot = cx.new(|cx| ChatBackdrop::new(Layer::Mascot, cx));
        cx.set_global(Decor { scene, mascot, anchor: Rc::new(Cell::new(None)) });
    }
    cx.global::<Decor>()
}

/// (latar, maskot) untuk ditumpuk layout di bawah dan di atas view chat.
pub fn layers(cx: &mut App) -> (AnyView, AnyView) {
    let d = decor(cx);
    (d.scene.clone().into(), d.mascot.clone().into())
}

/// Penanda tak kasatmata di pembungkus composer: mencatat posisinya agar maskot bisa mengintip tepat di atasnya,
/// sekaligus menyediakan pita interaksi mouse/klik/lempar camilan khusus di margin `MASCOT_PEEK_REM` di atas composer
/// (tidak pernah menutupi isi chat maupun kolom ketik).
pub fn anchor_probe(cx: &mut App) -> impl IntoElement {
    let d = decor(cx);
    let anchor = d.anchor.clone();
    let mascot_ent = d.mascot.clone();
    let visible = mascot_visible(cx);
    let peek = cx.global::<Theme>().rem(MASCOT_PEEK_REM);

    let a_move = anchor.clone();
    let m_move = mascot_ent.clone();
    let a_left = anchor.clone();
    let m_left = mascot_ent.clone();
    let a_right = anchor.clone();
    let m_right = mascot_ent;

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(canvas(move |b, _, _| anchor.set(Some(b)), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        .when(visible, move |el| {
            el.child(
                div()
                    .id("mascot-hit-strip")
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(-peek)
                    .h(peek)
                    .on_mouse_move(move |e, _, cx| {
                        if let Some(xn) = norm_x_from_anchor(e.position.x, &a_move) {
                            touch_mascot_interaction(cx);
                            m_move.update(cx, |cb, _| cb.troupe.on_hover(xn));
                        }
                    })
                    .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                        if let Some(xn) = norm_x_from_anchor(e.position.x, &a_left) {
                            let (scene, _, _, crowd) = ChatBackdrop::resolve(cx);
                            touch_mascot_interaction(cx);
                            m_left.update(cx, |cb, cx| {
                                let _ = cb.troupe.on_click(xn, false, scene, crowd);
                                cx.notify();
                            });
                        }
                    })
                    .on_mouse_down(MouseButton::Right, move |e, _, cx| {
                        if let Some(xn) = norm_x_from_anchor(e.position.x, &a_right) {
                            let (scene, _, _, crowd) = ChatBackdrop::resolve(cx);
                            touch_mascot_interaction(cx);
                            m_right.update(cx, |cb, cx| {
                                let _ = cb.troupe.on_click(xn, true, scene, crowd);
                                cx.notify();
                            });
                        }
                    }),
            )
        })
}

/// Tinggi bagian maskot yang tampak di atas composer (rem); sisanya tersembunyi di balik composer.
pub const MASCOT_PEEK_REM: f32 = 2.3;

/// Apakah maskot sedang tampil (dipakai panel chat untuk memberi ruang di atas composer).
pub fn mascot_visible(cx: &gpui::App) -> bool {
    ChatBackdrop::resolve(cx).1.is_some()
}

impl Render for ChatBackdrop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (scene, mascot, fps, crowd) = Self::resolve(cx);
        let t = cx.global::<Theme>().clone();
        let dark = t.dark;
        let animate = match (self.layer, scene, mascot) {
            (Layer::Scene, Some(s), _) => s.animated() && fps > 0,
            (Layer::Mascot, _, Some(_)) => fps > 0,
            _ => return div().into_any_element(),
        };
        let now = Instant::now();
        let dt = if window.is_window_active() { (now - self.last).as_secs_f32().min(0.25) } else { 0. };
        self.clock += dt;
        self.last = now;
        // Mode Hemat: bingkai diam pada detik tetap agar adegan tetap terlihat utuh.
        let secs = if animate { self.clock + 3.0 } else { 3.0 };
        if animate && !self.pending {
            self.pending = true;
            // Jendela tidak aktif: animasi dijeda, cukup cek ulang tiap detik (frame yang sama, biaya minimal).
            let frame = if window.is_window_active() { Duration::from_micros(1_000_000 / fps.clamp(1, 120) as u64) } else { Duration::from_secs(1) };
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(frame).await;
                this.update(cx, |s, cx| {
                    s.pending = false;
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        match (self.layer, scene, mascot) {
            (Layer::Scene, Some(scene), _) => {
                // GPUI tidak memotong anak mengikuti sudut membulat: sudut panel ditutup ulang (radius panel − border).
                let (bg, line) = (t.colors.bg, t.colors.border_soft);
                // Gaya panel "rapat": panel siku tanpa border, jadi sudut latar tidak ditutup.
                let flush = crate::core::settings::SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).str("panelStyle") == "flush");
                let r = if flush { 0. } else { f32::from(t.rem(crate::theme::rem::RADIUS_LG)) - 1. };
                let head_h = t.rem(crate::theme::rem::PANEL_HEADER_HEIGHT);
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(
                        canvas(|_, _, _| (), move |b, _, w, _| {
                            // Kepala panel (baris tab + klaster titlebar) tetap solid; adegan mulai di bawahnya
                            // dan memakai tinggi sisa panel sepenuhnya.
                            let head = head_h.min(b.size.height);
                            let below = Bounds::new(point(b.origin.x, b.origin.y + head), gpui::size(b.size.width, b.size.height - head));
                            backdrop::paint(scene, below, dark, secs, w);
                            w.paint_quad(gpui::fill(Bounds::new(b.origin, gpui::size(b.size.width, head)), bg));
                            backdrop::round_corners(b, r, bg, line, w);
                        })
                        .size_full(),
                    )
                    .into_any_element()
            }
            (Layer::Mascot, _, Some(m)) => {
                // Rombongan 1–8 maskot yang mengintip & hidup bebas di sepanjang tepi atas composer:
                // selaras latar/cuaca, punya sifat khas, teman mungil, balon obrolan, bereaksi ke chat/AI & mouse!
                let generation = current_troupe_generation(cx);
                let signal = read_chat_signal(cx);
                let frame = self.troupe.advance(dt, m, generation, scene, crowd, signal, animate);
                let (mw, mh) = (f32::from(t.rem(4.)), f32::from(t.rem(3.5)));
                let (peek, pad) = (f32::from(t.rem(MASCOT_PEEK_REM)), f32::from(t.rem(0.9)));
                let anchor = cx.try_global::<Decor>().map(|d| d.anchor.clone());
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(
                        canvas(|_, _, _| (), move |slot, _, w, _| {
                            let Some(a) = anchor.as_ref().and_then(|a| a.get()) else { return };
                            let (ax0, ax1, ay0) = (f32::from(a.origin.x), f32::from(a.origin.x + a.size.width), f32::from(a.origin.y));
                            let min_x = ax0 + pad;
                            let max_x = (ax1 - pad - mw).max(min_x);
                            let ledge = mascot::ComposerLedge { ax0, ax1, ay0, min_x, max_x, mw, mh, peek };
                            let clip = Bounds::from_corners(
                                slot.origin,
                                point(slot.origin.x + slot.size.width, gpui::px(ay0.max(f32::from(slot.origin.y)))),
                            );
                            w.with_content_mask(Some(ContentMask { bounds: clip }), |w| {
                                mascot::paint_troupe(&frame, ledge, dark, secs, w);
                            });
                            // Prop yang memang jatuh melewati ujung kiri/kanan composer (mis. bola jatuh!) digambar di luar potongan `ay0`.
                            w.with_content_mask(Some(ContentMask { bounds: slot }), |w| {
                                mascot::paint_troupe_overflow(&frame, ledge, dark, w);
                            });
                        })
                        .size_full(),
                    )
                    .into_any_element()
            }
            _ => div().into_any_element(),
        }
    }
}
