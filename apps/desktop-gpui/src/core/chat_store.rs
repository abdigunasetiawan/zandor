//! ChatStore — port packages/core/src/chat/store.ts: state chat per sesi, langganan SSE per direktori,
//! muat riwayat, kirim prompt, batalkan, jawab izin & pertanyaan.
use super::chat::ChatState;
use super::engine::{EngineApi, ModelRef};
use super::types::{EngineEvent, PermissionReply};
use futures::StreamExt;
use gpui::{App, AppContext, Context, Entity, Global};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Folder chat yang menganggur selama ini dilepas: langganan SSE dihentikan dan instance engine-nya di-dispose
/// (opencode menahan ±50 MB per folder sampai di-dispose). Dibuka lagi otomatis saat sesi dibuka/dikirimi pesan.
const IDLE_DIR: Duration = Duration::from_secs(10 * 60);
const SWEEP_EVERY: Duration = Duration::from_secs(60);
/// Riwayat sesi yang tidak dilihat & tidak bekerja selama ini dilepas dari memori (dimuat ulang saat dibuka lagi).
const EVICT_AFTER: Duration = Duration::from_secs(10 * 60);
/// Paling banyak sekian riwayat sesi menganggur yang tetap di RAM (LRU, di luar sesi terpilih/bekerja/Arena). Tanpa
/// batas jumlah, membuka 30 sesi dalam < `EVICT_AFTER` menahan 30 riwayat (pola t3code/openchamber/kybern: TTL + cap).
const MAX_LOADED: usize = 8;

enum Msg {
    Event(EngineEvent),
    Reconnected(String),
}

const WORK_MODES_PREF: &str = "zandor.workModes";

fn parse_work_modes(raw: Option<&str>) -> HashMap<String, super::work_mode::WorkMode> {
    raw.and_then(|r| serde_json::from_str::<HashMap<String, String>>(r).ok())
        .map(|m| m.into_iter().map(|(k, v)| (k, super::work_mode::WorkMode::parse(&v))).filter(|(_, v)| *v != super::work_mode::WorkMode::Build).collect())
        .unwrap_or_default()
}

pub struct ChatStore {
    /// Ada notify yang tertunda untuk delta token (penggabungan render).
    delta_pending: bool,
    api: Option<EngineApi>,
    pub sessions: HashMap<String, ChatState>,
    dirs: HashMap<String, String>,
    /// Model terakhir yang dipakai tiap sesi (cache pref `zandor.sessionLastModels`) untuk logo indikator Sidebar
    /// tanpa harus memuat riwayat pesan sesi.
    last_models: HashMap<String, ModelRef>,
    /// Sesi yang sedang/sudah dicoba diisi model terakhirnya di latar (agar tidak diulang tiap render).
    model_probe: std::collections::HashSet<String>,
    /// Jumlah percobaan ulang memuat riwayat per sesi setelah error koneksi sementara (engine baru menyala/restart).
    load_retries: HashMap<String, u32>,
    subs: HashMap<String, Arc<AtomicBool>>,
    /// Aktivitas terakhir per direktori langganan (lihat `sweep_idle`).
    seen: HashMap<String, Instant>,
    /// Folder yang dilepas `sweep_idle`. Saat dilanggan lagi, muat ulang riwayat dilewati: folder itu menganggur
    /// (tidak ada event terlewat) dan muat ulang bisa berbalapan dengan pesan yang baru dikirim.
    released: std::collections::HashSet<String>,
    /// Terakhir sesi dibuka/dilihat/menerima event (lihat `evict_idle`).
    touched: HashMap<String, Instant>,
    /// Sesi yang riwayatnya dilepas `evict_idle`; dimuat ulang saat dibuka lagi.
    evicted: std::collections::HashSet<String>,
    tx:futures::channel::mpsc::UnboundedSender<Msg>,
    pub model: Option<ModelRef>,
    /// Log aktivitas: (waktu ms, ringkasan event) terbaru, maks 500.
    pub activity: std::collections::VecDeque<(f64, String)>,
    /// Mode izin: ask | auto-edit | auto-safe | auto-all (disimpan di prefs.json).
    pub permission_mode: String,
    /// Varian model (mis. tingkat penalaran); None = bawaan.
    pub variant: Option<String>,
    /// Override model & varian per sesi (dipakai agent anak mode Orkestrator, ADR-086).
    pub session_models: HashMap<String, (ModelRef, Option<String>)>,
    /// Override mode izin per sesi (dipakai agent anak mode Orkestrator, ADR-086).
    pub session_permission: HashMap<String, String>,
    /// Mode kerja per sesi (Grill me / Plan / Build), disimpan di prefs `zandor.workModes`.
    pub work_modes: HashMap<String, super::work_mode::WorkMode>,
    /// Mode untuk sesi baru yang belum dibuat (halaman sesi baru).
    /// `None` = ikuti Pengaturan → Mode kerja bawaan.
    pub draft_mode: Option<super::work_mode::WorkMode>,
    /// Override izin sesi sebelum pengaman Grill me/Plan dipasang (dikembalikan saat kembali ke Build).
    work_prev_perm: HashMap<String, Option<String>>,
    /// Mode kerja saat giliran terakhir dikirim (kartu tindak lanjut mengikuti giliran, bukan tab yang sedang dipilih).
    turn_modes: HashMap<String, super::work_mode::WorkMode>,
    /// Opsi tambahan model ACP pilihan pengguna (`provider/model` → id opsi → nilai), prefs `zandor.modelExtras`.
    pub model_extras: HashMap<String, HashMap<String, String>>,
    /// Ambang auto compact tetap per model (`provider/model` → token; 0 = mati), prefs `zandor.autoCompactTokens`.
    /// Model tanpa entri mengikuti bawaan (persentase di Pengaturan untuk engine; agent ACP meringkas sendiri).
    pub compact_tokens: HashMap<String, u64>,
    /// Antrean pesan per sesi (port queues/queuePaused di store.ts).
    pub queues: HashMap<String, Vec<QueuedMessage>>,
    pub queue_paused: std::collections::HashSet<String>,
    force_next: std::collections::HashSet<String>,
    q_seq: u64,
    /// Pesan yang disematkan per sesi (port pinnedMessages, kunci prefs zandor.pinnedMessages).
    pub pinned_messages: HashMap<String, Vec<String>>,
    /// Model yang disematkan (zandor.pinnedModels) dan terakhir dipakai (zandor.recentModels, maks 3), kunci provider/model.
    pub pinned_models: Vec<String>,
    pub recent_models: Vec<String>,
    /// Penamaan ulang judul (lihat `autotitle`): jumlah giliran pengguna yang sudah dinilai per sesi, supaya event
    /// `session.updated` yang beruntun tidak memicu panggilan model berulang untuk keadaan yang sama.
    retitled_at: HashMap<String, usize>,
    /// Kesimpulan + saran aksi per sesi (lihat `next_steps`); `ns_for` = id pesan pengguna yang sudah/sedang diringkas.
    pub next_steps: HashMap<String, Vec<super::next_steps::NextSteps>>,
    ns_for: HashMap<String, String>,
    /// Konteks: batas jendela asli per model (kunci provider/model) dan sesi yang idle berikutnya tidak boleh memicu
    /// auto compact (idle setelah ringkasan: token terakhir = permintaan ringkasan, bukan percakapan sebenarnya).
    ctx: ContextState,
}

#[derive(Default)]
struct ContextState {
    limits: HashMap<String, u64>,
    skip_idle: std::collections::HashSet<String>,
}

pub const MAX_QUEUE: usize = 50;
pub const MAX_RECENT: usize = 3;

/// Port parsePinned: array string unik; selain itu kosong.
pub fn parse_keys(raw: Option<&str>) -> Vec<String> {
    let v: serde_json::Value = raw.and_then(|r| serde_json::from_str(r).ok()).unwrap_or_default();
    let mut out: Vec<String> = vec![];
    for x in v.as_array().into_iter().flatten().filter_map(|x| x.as_str()) {
        if !out.iter().any(|o| o == x) {
            out.push(x.to_string());
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct QueuedMessage {
    pub id: String,
    pub text: String,
    pub files: Vec<super::attachments::FileAttachment>,
}

fn prefs_path() -> std::path::PathBuf {
    super::services::app_data_dir().join("prefs.json")
}
/// Cache prefs.json di memori: dibaca dari disk sekali; tulis ke disk dilakukan di thread latar (tidak menahan UI).
static PREFS: std::sync::Mutex<Option<serde_json::Value>> = std::sync::Mutex::new(None);
/// Menserialkan penulisan ke disk agar snapshot terbaru selalu menang.
static PREFS_DISK: std::sync::Mutex<()> = std::sync::Mutex::new(());

const LAST_MODELS_PREF: &str = "zandor.sessionLastModels";

fn parse_last_models(raw: &str) -> HashMap<String, ModelRef> {
    serde_json::from_str::<HashMap<String, String>>(raw)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(k, v)| v.split_once('/').map(|(p, m)| (k, ModelRef { provider_id: p.to_string(), model_id: m.to_string() })))
        .collect()
}

fn last_models_json(m: &HashMap<String, ModelRef>) -> String {
    let map: HashMap<&String, String> = m.iter().map(|(k, v)| (k, format!("{}/{}", v.provider_id, v.model_id))).collect();
    serde_json::to_string(&map).unwrap_or_default()
}

fn with_prefs<R>(f: impl FnOnce(&mut serde_json::Value) -> R) -> R {
    let mut g = PREFS.lock().unwrap_or_else(|e| e.into_inner());
    let v = g.get_or_insert_with(|| std::fs::read_to_string(prefs_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(serde_json::json!({})));
    f(v)
}
pub fn read_pref(key: &str) -> Option<String> {
    with_prefs(|v| v.get(key)?.as_str().map(String::from))
}
pub fn write_pref(key: &str, val: &str) {
    let changed = with_prefs(|v| {
        if v.get(key).and_then(|x| x.as_str()) == Some(val) {
            return false;
        }
        v[key] = serde_json::json!(val);
        true
    });
    if !changed {
        return;
    }
    std::thread::spawn(|| {
        let _disk = PREFS_DISK.lock().unwrap_or_else(|e| e.into_inner());
        let snapshot = with_prefs(|v| v.to_string());
        let p = prefs_path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        // tulis atomik: berkas sementara lalu rename, supaya crash di tengah tulis tidak merusak prefs.json
        let tmp = p.with_extension("json.tmp");
        let res = std::fs::write(&tmp, snapshot).and_then(|_| std::fs::rename(&tmp, &p));
        if let Err(e) = res {
            eprintln!("[zandor] gagal menyimpan preferensi: {e}");
        }
    });
}

const PINNED_MSG_PREF: &str = "zandor.pinnedMessages";
const MODEL_EXTRAS_PREF: &str = "zandor.modelExtras";
const COMPACT_TOKENS_PREF: &str = "zandor.autoCompactTokens";

/// Port parsePinnedMessages: objek sesi → daftar id pesan (string saja).
pub fn parse_pinned(raw: Option<&str>) -> HashMap<String, Vec<String>> {
    let Some(v) = raw.and_then(|r| serde_json::from_str::<serde_json::Value>(r).ok()) else { return HashMap::new() };
    v.as_object()
        .map(|o| {
            o.iter()
                .filter_map(|(k, ids)| {
                    let ids: Vec<String> = ids.as_array()?.iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
                    (!ids.is_empty()).then(|| (k.clone(), ids))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Folder langganan yang boleh dilepas: subfolder langsung salah satu `roots` (folder `chats/`, bukan akarnya dan bukan
/// folder project) yang tidak `busy`. `roots` sudah berupa `path_key`.
fn idle_chat_dirs<'a>(subs: impl Iterator<Item = &'a String>, roots: &[String], busy: impl Fn(&str) -> bool) -> Vec<String> {
    subs.filter(|d| {
        let k = super::projects::path_key(d);
        roots.iter().any(|r| {
            let base = r.trim_end_matches(['/', '\\']);
            k.strip_prefix(base).and_then(|rest| rest.strip_prefix(['/', '\\'])).is_some_and(|name| !name.is_empty() && !name.contains(['/', '\\']))
        })
    })
    .filter(|d| !busy(d))
    .cloned()
    .collect()
}

/// Sesi di `touched` yang terakhir disentuh ≥ `after` lalu dan tidak `keep`.
/// Sesi yang riwayatnya boleh dilepas: yang tidak `keep` dan sudah ≥ `after` tidak disentuh, ditambah yang paling lama
/// tidak disentuh di luar `max` terbaru.
fn evictable(touched: &HashMap<String, Instant>, now: Instant, after: Duration, max: usize, keep: impl Fn(&str) -> bool) -> Vec<String> {
    let mut cand: Vec<(&String, &Instant)> = touched.iter().filter(|(sid, _)| !keep(sid)).collect();
    cand.sort_by(|a, b| b.1.cmp(a.1));
    cand.into_iter().enumerate().filter(|(i, (_, t))| *i >= max || now.saturating_duration_since(**t) >= after).map(|(_, (sid, _))| sid.clone()).collect()
}

fn model_key(m: &ModelRef) -> String {
    format!("{}/{}", m.provider_id, m.model_id)
}

fn notify(cx: &mut App, title: String, tone: crate::ui::ToastTone) {
    crate::ui::Toasts::show(crate::ui::ToastInput { title: title.into(), description: None, tone, timeout_ms: None, action: None }, cx);
}

struct ChatHandle(Entity<ChatStore>);
impl Global for ChatHandle {}

/// Batas percobaan ulang memuat riwayat sesi setelah error koneksi sementara.
const LOAD_RETRIES: u32 = 5;

/// Error memuat yang biasanya hilang sendiri: koneksi ke engine lokal terputus/ditolak saat engine menyala ulang.
fn is_transient_load_error(e: &str) -> bool {
    let l = e.to_lowercase();
    ["forcibly closed", "connection refused", "connection reset", "os error 10054", "os error 10061", "timed out", "broken pipe"].iter().any(|k| l.contains(k))
        || e == super::engine::ENGINE_OFF
}

impl ChatStore {
    pub fn init(cx: &mut App) -> Entity<ChatStore> {
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<Msg>();
        let e = cx.new(|_| ChatStore { delta_pending: false, api: None, sessions: HashMap::new(), dirs: HashMap::new(), subs: HashMap::new(), seen: HashMap::new(), released: Default::default(), touched: HashMap::new(), evicted: Default::default(), tx, model: None, activity: Default::default(), permission_mode: read_pref("zandor.permissionMode").filter(|m| super::composer::PERMISSION_MODES.contains(&m.as_str())).unwrap_or_else(|| super::composer::DEFAULT_PERMISSION_MODE.into()), variant: read_pref("zandor.variant").filter(|v| !v.is_empty()), session_models: HashMap::new(), session_permission: HashMap::new(), work_modes: parse_work_modes(read_pref(WORK_MODES_PREF).as_deref()), draft_mode: Default::default(), work_prev_perm: HashMap::new(), turn_modes: HashMap::new(), model_extras: read_pref(MODEL_EXTRAS_PREF).and_then(|r| serde_json::from_str(&r).ok()).unwrap_or_default(), compact_tokens: read_pref(COMPACT_TOKENS_PREF).and_then(|r| serde_json::from_str(&r).ok()).unwrap_or_default(), queues: HashMap::new(), queue_paused: Default::default(), force_next: Default::default(), q_seq: 0, pinned_messages: parse_pinned(read_pref(PINNED_MSG_PREF).as_deref()), pinned_models: parse_keys(read_pref("zandor.pinnedModels").as_deref()), recent_models: parse_keys(read_pref("zandor.recentModels").as_deref()).into_iter().take(MAX_RECENT).collect(), retitled_at: HashMap::new(), next_steps: HashMap::new(), ns_for: HashMap::new(), ctx: ContextState::default(), last_models: read_pref(LAST_MODELS_PREF).map(|r| parse_last_models(&r)).unwrap_or_default(), model_probe: Default::default(), load_retries: HashMap::new() });
        cx.set_global(ChatHandle(e.clone()));
        super::acp::host().set_permission_mode(&e.read(cx).permission_mode);
        super::acp::host().set_model_extras(e.read(cx).model_extras.clone());
        // Agent CLI aktif yang daftar modelnya belum pernah diambil: ambil di latar sekali saat mulai.
        let pending = super::acp::host().agents_needing_models();
        if !pending.is_empty() {
            let task = cx.background_spawn(async move {
                pending.into_iter().filter(|id| super::acp::host().refresh_models(id).is_ok()).count()
            });
            cx.spawn(async move |cx| {
                if task.await > 0 {
                    cx.update(super::services::EngineStatus::models_changed);
                }
            })
            .detach();
        }
        let weak = e.downgrade();
        cx.spawn(async move |cx| {
            while let Some(m) = rx.next().await {
                let Some(e) = weak.upgrade() else { break };
                cx.update(|cx| {
                    e.update(cx, |s, cx| match m {
                        Msg::Event(ev) => {
                            {
                                use super::types::{PartKind, SessionRunStatus, ToolStatus};
                                let entry: Option<(&'static str, &'static str, String)> = match &ev {
                                    EngineEvent::PartUpdated(p) => match &p.kind {
                                        PartKind::Tool { tool, state, .. } if state.status == ToolStatus::Error => Some(("tool", "error", format!("{tool}: {}", state.error.clone().unwrap_or_default()))),
                                        PartKind::Tool { tool, state, .. } if state.status == ToolStatus::Completed => Some(("tool", "info", format!("{tool} {}", state.title.clone().unwrap_or_default()))),
                                        _ => None,
                                    },
                                    EngineEvent::PermissionAsked(r) => Some(("tool", "warn", format!("izin diminta: {} {}", r.permission, r.patterns.join(", ")))),
                                    EngineEvent::PermissionReplied { reply, .. } => Some(("tool", "info", format!("izin dijawab: {reply:?}"))),
                                    EngineEvent::SessionError { error, .. } => Some(("chat", "error", format!("{}: {}", error.name, error.message))),
                                    EngineEvent::SessionStatus { status: SessionRunStatus::Retry { attempt, message }, .. } => Some(("chat", "warn", format!("coba ulang #{attempt}: {message}"))),
                                    EngineEvent::QuestionAsked(_) => Some(("chat", "info", "agent bertanya".to_string())),
                                    _ => None,
                                };
                                if let Some((src, lvl, msg)) = entry {
                                    super::activity::log(cx, src, lvl, msg);
                                }
                            }
                            if !matches!(ev, EngineEvent::PartDelta { .. }) {
                                let label = ev.name();
                                let sid = ev.session_id().unwrap_or("-").to_string();
                                s.activity.push_back((super::projects::now_ms(), format!("{label} · {sid}")));
                                while s.activity.len() > 500 {
                                    s.activity.pop_front();
                                }
                            }
                            if let EngineEvent::SessionUpdated { session_id, title, updated, .. } = &ev {
                                super::projects::ProjectStore::global(cx).update(cx, |p, cx| p.apply_session_update(session_id, title.as_deref(), *updated, cx));
                            }
                            if let EngineEvent::PermissionAsked(req) = &ev {
                                if s.maybe_auto_reply(req, cx) {
                                    return;
                                }
                            }
                            let Some(sid) = ev.session_id().map(str::to_string) else {
                                // galat global: tampilkan di semua sesi yang terbuka
                                for st in s.sessions.values_mut() {
                                    st.apply(&ev);
                                }
                                cx.notify();
                                return;
                            };
                            if let Some(d) = s.dirs.get(&sid) {
                                s.seen.insert(d.clone(), Instant::now());
                            }
                            if s.touched.contains_key(&sid) {
                                s.touched.insert(sid.clone(), Instant::now());
                            }
                            let is_delta = matches!(ev, EngineEvent::PartDelta { .. });
                            if let Some(st) = s.sessions.get_mut(&sid) {
                                if st.apply(&ev) {
                                    if is_delta {
                                        // Delta token: state langsung diperbarui, tetapi render digabung (maks ~30 Hz).
                                        if !s.delta_pending {
                                            s.delta_pending = true;
                                            cx.spawn(async move |this, cx| {
                                                cx.background_executor().timer(std::time::Duration::from_millis(33)).await;
                                                let _ = this.update(cx, |s, cx| {
                                                    s.delta_pending = false;
                                                    cx.notify();
                                                });
                                            })
                                            .detach();
                                        }
                                    } else {
                                        cx.notify();
                                    }
                                }
                            }
                            if !is_delta {
                                s.pump(&sid, false, cx);
                            }
                            if matches!(
                                ev,
                                EngineEvent::SessionStatus { status: super::types::SessionRunStatus::Idle, .. } | EngineEvent::SessionUpdated { title: Some(_), .. }
                            ) {
                                s.maybe_retitle(&sid, cx);
                            }
                            if matches!(ev, EngineEvent::SessionStatus { status: super::types::SessionRunStatus::Idle, .. }) {
                                s.maybe_next_steps(&sid, cx);
                                s.maybe_auto_compact(&sid, cx);
                                // Agent ACP baru melaporkan opsi model (Fast mode, Ultracode): muat ulang daftar model.
                                if super::acp::host().take_models_dirty() {
                                    cx.defer(super::services::EngineStatus::models_changed);
                                }
                            }
                            if matches!(ev, EngineEvent::SessionReload { .. }) && s.sessions.get(&sid).is_some_and(|st| st.loaded) {
                                s.load(&sid, cx);
                            }
                        }
                        Msg::Reconnected(dir) => {
                            if s.released.remove(&dir) {
                                return;
                            }
                            let ids: Vec<String> =
                                s.dirs.iter().filter(|(id, d)| **d == dir && !s.evicted.contains(*id)).map(|(id, _)| id.clone()).collect();
                            for id in ids {
                                s.load(&id, cx);
                            }
                        }
                    })
                });
            }
        })
        .detach();
        let weak = e.downgrade();
        cx.spawn(async move |cx| loop {
            cx.background_executor().timer(SWEEP_EVERY).await;
            let Some(e) = weak.upgrade() else { break };
            cx.update(|cx| {
                e.update(cx, |s, cx| {
                    s.sweep_idle(cx);
                    s.evict_idle(cx);
                })
            });
        })
        .detach();
        e
    }

    /// Apakah sesi masih butuh event engine (berjalan, menunggu izin/jawaban, atau punya antrean).
    /// Ada sesi yang masih bekerja/menunggu (dipakai penidur engine).
    pub fn any_hot(&self) -> bool {
        self.sessions.keys().any(|s| self.session_hot(s)) || self.queues.values().any(|q| !q.is_empty())
    }

    /// Seperti [`Self::any_hot`], hanya sesi yang sedang memakai engine OpenCode: giliran agent ACP berjalan langsung
    /// ke agent, dan sesi lokal tanpa pendamping engine tidak pernah menyentuh engine.
    pub fn any_hot_engine(&self) -> bool {
        let acp = super::acp::host();
        let engine_free = |sid: &str| acp.busy(sid) || super::local_sessions::is_local(sid) && super::local_sessions::with(|x| x.get(sid).is_some_and(|s| s.backing.is_none()));
        self.sessions.keys().any(|s| self.session_hot(s) && !engine_free(s)) || self.queues.iter().any(|(s, q)| !q.is_empty() && !engine_free(s))
    }

    /// Klien engine, atau klien offline bila engine belum menyala (untuk sesi lokal dan agent ACP).
    fn api_or_offline(&self) -> EngineApi {
        self.api.clone().unwrap_or_else(EngineApi::offline)
    }

    /// Tandai sesi sedang dilihat (panel Chat, Arena) agar riwayatnya tidak dilepas `evict_idle`. Murah: tanpa notify.
    pub fn touch(&mut self, sid: &str) {
        if let Some(t) = self.touched.get_mut(sid) {
            *t = Instant::now();
        }
    }

    /// Riwayat sesi ini sudah dilepas dari memori (lihat `evict_idle`); `open` memuatnya ulang.
    pub fn is_evicted(&self, sid: &str) -> bool {
        self.evicted.contains(sid)
    }

    /// Lepas riwayat pesan sesi yang ≥ `EVICT_AFTER` tidak dibuka/dilihat/menerima event (atau di luar `MAX_LOADED`
    /// terbaru), tidak sedang bekerja atau menunggu, dan bukan anak tugas Orkestrator yang masih aktif. Tanpa ini setiap
    /// sesi yang pernah dibuka (termasuk keluaran tool yang besar) tertahan di RAM sampai aplikasi ditutup. Sesi lokal/ACP
    /// ikut dilepas (transkripnya ada di berkas host ACP), kecuali yang berpendamping engine saat engine mati — memuat
    /// ulangnya butuh engine.
    pub fn evict_idle(&mut self, cx: &mut Context<Self>) {
        self.evict_with(EVICT_AFTER, MAX_LOADED, cx);
    }

    /// [`Self::evict_idle`] dengan batas sendiri (guard memori memakai batas yang lebih ketat).
    pub fn evict_with(&mut self, after: Duration, max: usize, cx: &mut Context<Self>) {
        let now = Instant::now();
        let active_children: std::collections::HashSet<String> =
            super::orchestrator::OrchestratorStore::try_global(cx).map(|o| o.read(cx).active_child_sessions()).unwrap_or_default();
        // Sesi terpilih tetap tampil di panel Chat walau lama tidak dirender ulang.
        let selected = super::projects::ProjectStore::try_global(cx).and_then(|p| p.read(cx).selection.session_id.clone());
        let engine_off = self.api.is_none();
        // Peserta Arena yang sedang tampil (sesi terpilih = sesi Arena) tidak ikut batas jumlah; tanpa ini tekanan
        // memori menggusur lalu Arena memuatnya ulang tiap putaran.
        let arena_keep: std::collections::HashSet<String> = selected
            .as_deref()
            .and_then(|s| super::arena::ArenaStore::try_global(cx).and_then(|a| a.read(cx).arena_of_session(s).map(|x| x.participants.iter().filter_map(|p| p.child_session_id.clone()).collect())))
            .unwrap_or_default();
        let ids = evictable(&self.touched, now, after, max, |sid| {
            selected.as_deref() == Some(sid)
                || (engine_off && super::local_sessions::is_local(sid) && super::local_sessions::with(|x| x.get(sid).is_some_and(|s| s.backing.is_some())))
                || super::acp::host().busy(sid)
                || arena_keep.contains(sid)
                || self.session_hot(sid)
                || active_children.contains(sid)
                || self.sessions.get(sid).is_none_or(|st| !st.loaded || st.messages.is_empty())
        });
        if ids.is_empty() {
            return;
        }
        for sid in ids {
            if let Some(st) = self.sessions.get_mut(&sid) {
                st.unload();
            }
            self.touched.remove(&sid);
            self.evicted.insert(sid);
        }
        cx.notify();
    }

    fn session_hot(&self, sid: &str) -> bool {
        self.sessions.get(sid).is_some_and(|s| s.busy() || !s.permissions.is_empty() || !s.questions.is_empty())
            || self.queues.get(sid).is_some_and(|q| !q.is_empty())
    }

    /// Lepas folder chat (subfolder `chats/`, bukan project) yang menganggur ≥ `IDLE_DIR`: hentikan SSE lalu
    /// dispose instance engine-nya. Folder dengan job hidup atau terminal (PTY) engine tidak disentuh.
    fn sweep_idle(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else { return };
        let data = super::services::app_data_dir();
        let roots: Vec<String> = std::iter::once(data.join("chats"))
            .chain(super::services::legacy_data_dir().map(|d| d.join("chats")))
            .map(|p| super::projects::path_key(&p.to_string_lossy()))
            .collect();
        let now = Instant::now();
        // Toleransi mengikuti pengaturan "Tidurkan engine" (bawaan 10 menit; "Jangan pernah" tetap 10 menit).
        let idle = super::services::sleep_after(super::settings::SettingsStore::global(cx).read(cx)).map_or(IDLE_DIR, |d| d.min(IDLE_DIR));
        // RAM komputer menipis (Batas memori): lokasi engine yang menganggur ±1 menit dilepas lebih cepat.
        let idle = if super::memguard::under_pressure() { idle.min(Duration::from_secs(60)) } else { idle };
        // Folder project ikut dilepas (bukan hanya folder chat); akar folder Chat (instance pancingan engine) tidak.
        let projects: Vec<String> = super::projects::ProjectStore::try_global(cx)
            .map(|p| p.read(cx).projects.iter().map(|p| super::projects::path_key(&p.path)).collect())
            .unwrap_or_default();
        let mut cand = idle_chat_dirs(self.subs.keys(), &roots, |d| {
            self.seen.get(d).is_some_and(|t| now.duration_since(*t) < idle)
                || self.dirs.iter().any(|(sid, sd)| sd == d && self.session_hot(sid))
        });
        cand.extend(self.subs.keys().filter(|d| projects.contains(&super::projects::path_key(d))).filter(|d| {
            !(self.seen.get(*d).is_some_and(|t| now.duration_since(*t) < idle) || self.dirs.iter().any(|(sid, sd)| sd == *d && self.session_hot(sid)))
        }).cloned());
        if cand.is_empty() {
            return;
        }
        let jobs = data.join("jobs");
        let task = cx.background_spawn(async move {
            let live = super::acp::host::live_job_dirs(&jobs);
            cand.into_iter()
                .filter(|d| !api.is_remote_dir(d) && !live.contains(&super::projects::path_key(d)))
                .filter(|d| api.pty_list(d).is_ok_and(|p| p.is_empty()))
                .collect::<Vec<String>>()
        });
        cx.spawn(async move |this, cx| {
            let safe = task.await;
            this.update(cx, |s, _| {
                let now = Instant::now();
                for d in safe {
                    // Periksa ulang: sesi bisa saja dipakai lagi selama pemeriksaan latar.
                    let fresh = s.seen.get(&d).is_some_and(|t| now.duration_since(*t) < idle);
                    if fresh || s.dirs.iter().any(|(sid, sd)| *sd == d && s.session_hot(sid)) {
                        continue;
                    }
                    let Some(stop) = s.subs.remove(&d) else { continue };
                    stop.store(true, Ordering::Relaxed);
                    s.seen.remove(&d);
                    s.released.insert(d.clone());
                    if let Some(api) = s.api.clone() {
                        std::thread::spawn(move || {
                            if let Err(e) = api.dispose_instance(&d) {
                                eprintln!("[zandor] dispose {d}: {}", e.0);
                            }
                        });
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// Nilai ulang judul sesi dari awal percakapan (lihat `autotitle`): sapaan pembuka tidak boleh jadi judul tetap.
    /// Dipanggil saat sesi idle dan saat engine mengirim judul; hanya berjalan sekali per giliran pengguna.
    fn maybe_retitle(&mut self, sid: &str, cx: &mut Context<Self>) {
        use super::autotitle::{self, Verdict};
        let (Some(st), Some(dir)) = (self.sessions.get(sid), self.dirs.get(sid).cloned()) else { return };
        if st.busy() || !st.loaded {
            return;
        }
        let turns = autotitle::user_turns(&st.messages);
        if turns == 0 || turns > autotitle::MAX_TURNS || self.retitled_at.get(sid).is_some_and(|n| *n >= turns) {
            return;
        }
        let transcript = autotitle::transcript(&st.messages);
        let pstore = super::projects::ProjectStore::global(cx);
        let Some((current, api)) = pstore.update(cx, |p, _| p.begin_retitle(sid)) else { return };
        self.retitled_at.insert(sid.to_string(), turns);
        // model kecil dari peran model; bila tidak diatur, model sesi (atau bawaan engine bila juga kosong)
        let small = crate::engine::read_small_model(&super::services::app_data_dir().join("model-roles.json"))
            .and_then(|m| m.split_once('/').map(|(p, m)| ModelRef { provider_id: p.to_string(), model_id: m.to_string() }));
        let model = small.or_else(|| self.model.clone());
        let prompt = autotitle::prompt(&current, &transcript);
        let sid = sid.to_string();
        let sid_bg = sid.clone();
        let work = cx.background_spawn(async move {
            let reply = api.complete_once(&dir, &prompt, model.as_ref()).map_err(|e| e.0)?;
            match autotitle::parse_reply(&reply) {
                Verdict::Title(t) => {
                    api.rename_session(&dir, &sid_bg, &t).map_err(|e| e.0)?;
                    Ok(Verdict::Title(t))
                }
                v => Ok(v),
            }
        });
        cx.spawn(async move |_, cx| {
            let res: Result<Verdict, String> = work.await;
            cx.update(|cx| {
                if let Err(e) = &res {
                    super::activity::log(cx, "chat", "warn", format!("penamaan ulang judul gagal: {e}"));
                }
                pstore.update(cx, |p, cx| match res {
                    Ok(Verdict::Title(t)) => p.finish_retitle(&sid, Some(t), true, cx),
                    Ok(Verdict::Keep) => p.finish_retitle(&sid, None, true, cx),
                    Ok(Verdict::NoTopic) | Err(_) => p.finish_retitle(&sid, None, false, cx),
                });
            });
        })
        .detach();
    }

    /// Buat kesimpulan + saran aksi untuk jawaban yang baru selesai (lihat `next_steps`). Model kecil (atau model sesi)
    /// yang menulisnya, bukan model yang menjawab, supaya hasilnya seragam di model apa pun.
    fn maybe_next_steps(&mut self, sid: &str, cx: &mut Context<Self>) {
        use super::next_steps as ns;
        if !super::settings::SettingsStore::global(cx).read(cx).bool("nextSteps") {
            return;
        }
        let (Some(st), Some(dir), Some(api)) = (self.sessions.get(sid), self.dirs.get(sid).cloned(), self.api.clone()) else { return };
        if st.busy() || !st.loaded || !st.permissions.is_empty() || !st.questions.is_empty() || self.queues.get(sid).is_some_and(|q| !q.is_empty()) {
            return;
        }
        let Some((user_id, request, answer, worked)) = ns::last_exchange(&st.messages) else { return };
        if !ns::worth_asking(&answer, worked) || self.ns_for.get(sid) == Some(&user_id) {
            return;
        }
        self.ns_for.insert(sid.to_string(), user_id.clone());
        let small = crate::engine::read_small_model(&super::services::app_data_dir().join("model-roles.json"))
            .and_then(|m| m.split_once('/').map(|(p, m)| ModelRef { provider_id: p.to_string(), model_id: m.to_string() }));
        let model = small.or_else(|| self.model.clone());
        let prompt = ns::prompt(&request, &answer);
        let uid = user_id.clone();
        let req = request.clone();
        let work = cx.background_spawn(async move {
            match api.complete_once(&dir, &prompt, model.as_ref()) {
                Ok(r) if ns::is_skip(&r) => None, // model menilai tak perlu kartu: hormati, tanpa cadangan
                Ok(r) => ns::parse_reply(&r, &uid).map(|n| ns::ground(n, &req, &answer)).filter(|n| !n.recap.is_empty() || !n.actions.is_empty()).or_else(|| ns::fallback(&answer, &uid)),
                Err(_) => ns::fallback(&answer, &uid),
            }
        });
        let sid = sid.to_string();
        cx.spawn(async move |this, cx| {
            let r = work.await;
            this.update(cx, |s, cx| {
                // kartu menetap di bawah jawabannya (juga bila pengguna sudah lanjut: tampil sebagai catatan, tanpa tombol)
                if let Some(n) = r {
                    let list = s.next_steps.entry(sid.clone()).or_default();
                    list.retain(|x| x.for_msg != n.for_msg);
                    list.push(n);
                    if list.len() > 50 {
                        list.remove(0);
                    }
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Pengguna mengklik satu aksi di kartu: tandai sebagai terpilih (kartu tetap tampil sebagai catatan) lalu kirim pesannya.
    pub fn choose_next_step(&mut self, sid: &str, for_msg: &str, idx: usize, cx: &mut Context<Self>) {
        let msg = self.next_steps.get_mut(sid).and_then(|v| v.iter_mut().find(|n| n.for_msg == for_msg)).and_then(|n| {
            let m = n.actions.get(idx).map(|a| a.message.clone());
            if m.is_some() {
                n.chosen = Some(idx);
            }
            m
        });
        if let Some(m) = msg {
            self.send(sid, m, cx);
        }
    }

    pub fn dismiss_next_step(&mut self, sid: &str, for_msg: &str, cx: &mut Context<Self>) {
        if let Some(v) = self.next_steps.get_mut(sid) {
            v.retain(|n| n.for_msg != for_msg);
        }
        cx.notify();
    }

    pub fn global(cx: &App) -> Entity<ChatStore> {
        cx.global::<ChatHandle>().0.clone()
    }
    pub fn try_global(cx: &App) -> Option<Entity<ChatStore>> {
        cx.try_global::<ChatHandle>().map(|h| h.0.clone())
    }

    /// Model global (pilihan composer) adalah agent ACP: sesi baru dibuat sebagai sesi lokal milik Zandor (B1).
    pub fn new_session_is_acp(cx: &App) -> bool {
        let Some(h) = cx.try_global::<ChatHandle>() else { return false };
        match h.0.read(cx).model.as_ref() {
            Some(m) => super::acp::is_acp_provider(&m.provider_id),
            // Daftar model belum dimuat (mis. saat aplikasi baru dibuka): pakai model tersimpan terakhir.
            None => {
                static SAVED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                *SAVED.get_or_init(|| read_pref("zandor.model").is_some_and(|k| k.split('/').next().is_some_and(super::acp::is_acp_provider)))
            }
        }
    }

    /// Mengirim ke sesi `id` (None = sesi baru) butuh engine OpenCode? Tidak, bila modelnya agent ACP dan sesinya
    /// sesi lokal tanpa pendamping engine (atau sesi baru, yang akan dibuat lokal).
    pub fn send_needs_engine(&self, id: Option<&str>, cx: &App) -> bool {
        let acp_model = match id {
            Some(id) => self.effective_model(id).0.is_some_and(|m| super::acp::is_acp_provider(&m.provider_id)),
            None => Self::new_session_is_acp(cx),
        };
        let local = id.is_none_or(|id| super::local_sessions::is_local(id) && super::local_sessions::with(|x| x.get(id).is_some_and(|s| s.backing.is_none())));
        !(acp_model && local)
    }

    /// Klien engine saat ini (bila engine sudah siap).
    pub fn api(&self) -> Option<EngineApi> {
        self.api.clone()
    }

    /// Direktori kerja sesi yang sedang terdaftar di `ChatStore`.
    #[allow(dead_code)]
    pub fn session_dir(&self, sid: &str) -> Option<String> {
        self.dirs.get(sid).cloned()
    }

    /// Apakah sesi sedang sibuk (berjalan atau mencoba ulang).
    pub fn is_busy(&self, sid: &str) -> bool {
        self.sessions.get(sid).is_some_and(|s| s.busy())
    }

    /// Setel atau hapus override model & varian khusus untuk satu sesi (tidak mengubah model global).
    pub fn set_session_model(&mut self, sid: &str, model: Option<(ModelRef, Option<String>)>, cx: &mut Context<Self>) {
        match model {
            Some(m) => {
                self.session_models.insert(sid.to_string(), m);
            }
            None => {
                self.session_models.remove(sid);
            }
        }
        cx.notify();
    }

    /// Ambil override model & varian khusus sesi (bila disetel).
    #[allow(dead_code)]
    pub fn session_model(&self, sid: &str) -> Option<(ModelRef, Option<String>)> {
        self.session_models.get(sid).cloned()
    }

    /// Model & varian efektif untuk `sid`: override sesi bila ada, selain itu model & varian global.
    pub fn effective_model(&self, sid: &str) -> (Option<ModelRef>, Option<String>) {
        resolve_effective_model(&self.session_models, sid, self.model.as_ref(), self.variant.as_deref())
    }

    /// Model untuk melanjutkan `sid` tanpa campur tangan pengguna (orkestrator membangunkan induk / mewarisi model
    /// induk): override sesi → model pesan terakhir sesi itu → model global. Berbeda dari `effective_model`, pilihan
    /// composer global tidak menimpa model yang sedang dipakai sesi, jadi tidak memicu serah terima konteks.
    pub fn resume_model(&self, sid: &str) -> (Option<ModelRef>, Option<String>) {
        if let Some((m, v)) = self.session_models.get(sid) {
            return (Some(m.clone()), v.clone());
        }
        let last = self.sessions.get(sid).and_then(|st| {
            st.messages.iter().rev().find_map(|m| Some(ModelRef { provider_id: m.info.provider_id.clone()?, model_id: m.info.model_id.clone()? }))
        });
        match last {
            Some(m) => {
                let v = if self.model.as_ref() == Some(&m) { self.variant.clone() } else { None };
                (Some(m), v)
            }
            None => (self.model.clone(), self.variant.clone()),
        }
    }

    /// Model untuk logo indikator sesi: override sesi → pesan terakhir yang termuat → cache model terakhir.
    /// `None` bila belum diketahui (tidak jatuh ke model global, agar logo tidak menyesatkan).
    pub fn logo_model(&self, sid: &str) -> Option<ModelRef> {
        if let Some((m, _)) = self.session_models.get(sid) {
            return Some(m.clone());
        }
        self.sessions
            .get(sid)
            .and_then(|st| st.messages.iter().rev().find_map(|m| Some(ModelRef { provider_id: m.info.provider_id.clone()?, model_id: m.info.model_id.clone()? })))
            .or_else(|| self.last_models.get(sid).cloned())
    }

    /// Catat model terakhir sesi ke cache (disimpan hanya bila berubah).
    fn note_model(&mut self, sid: &str, m: Option<ModelRef>) {
        let Some(m) = m else { return };
        if self.last_models.get(sid) == Some(&m) {
            return;
        }
        self.last_models.insert(sid.to_string(), m);
        write_pref(LAST_MODELS_PREF, &last_models_json(&self.last_models));
    }

    /// Isi model terakhir sesi yang belum ada di cache, di latar, satu per satu. Hanya saat engine sudah menyala
    /// (tidak membangunkan engine demi logo).
    pub fn probe_models(&mut self, items: Vec<(String, String)>, cx: &mut Context<Self>) {
        // Sesi lokal dibaca tanpa engine; sesi engine hanya bila engine sudah menyala.
        let (engine, local) = (self.api.clone(), self.api_or_offline());
        let todo: Vec<(EngineApi, String, String)> = items
            .into_iter()
            .filter(|(id, _)| !self.last_models.contains_key(id))
            .filter_map(|(id, dir)| {
                let api = if super::local_sessions::is_local(&id) { local.clone() } else { engine.clone()? };
                self.model_probe.insert(id.clone()).then_some((api, id, dir))
            })
            .collect();
        if todo.is_empty() {
            return;
        }
        let task = cx.background_spawn(async move {
            todo.into_iter()
                .filter_map(|(api, id, dir)| {
                    let msgs = api.list_messages(&dir, &id).ok()?;
                    let m = msgs.iter().rev().find_map(|m| Some(ModelRef { provider_id: m.info.provider_id.clone()?, model_id: m.info.model_id.clone()? }))?;
                    Some((id, m))
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            this.update(cx, |s, cx| {
                for (id, m) in found {
                    s.note_model(&id, Some(m));
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Setel atau hapus override mode izin khusus untuk satu sesi (diteruskan juga ke host ACP).
    pub fn set_session_permission(&mut self, sid: &str, mode: Option<String>, cx: &mut Context<Self>) {
        let valid = mode.filter(|m| super::composer::PERMISSION_MODES.contains(&m.as_str()));
        match valid {
            Some(m) => {
                super::acp::host().set_session_permission_mode(sid, Some(&m));
                self.session_permission.insert(sid.to_string(), m);
            }
            None => {
                super::acp::host().set_session_permission_mode(sid, None);
                self.session_permission.remove(sid);
            }
        }
        let pending: Vec<_> = self.sessions.get(sid).map(|s| s.permissions.clone()).unwrap_or_default();
        for p in pending {
            if self.maybe_auto_reply(&p, cx) {
                if let Some(st) = self.sessions.get_mut(&p.session_id) {
                    st.permissions.retain(|x| x.id != p.id);
                }
            }
        }
        cx.notify();
    }

    /// Mode izin efektif untuk `sid`: override sesi bila ada, selain itu mode izin global.
    pub fn effective_permission_mode(&self, sid: &str) -> &str {
        resolve_effective_permission(&self.session_permission, sid, &self.permission_mode)
    }

    pub fn set_api(&mut self, api: Option<EngineApi>, cx: &mut Context<Self>) {
        for (_, stop) in self.subs.drain() {
            stop.store(true, Ordering::Relaxed);
        }
        self.released.clear();
        self.api = api;
        // Engine tidur/mati: langganan dipasang ulang dengan klien offline agar event agent ACP tetap masuk.
        // Tidak lewat `open()`: itu menyetel ulang `touched` sehingga tiap tidur/bangun engine menunda pelepasan riwayat.
        {
            let opened: Vec<(String, String)> = self.dirs.iter().filter(|(a, _)| !self.evicted.contains(*a)).map(|(a, b)| (a.clone(), b.clone())).collect();
            for (id, dir) in opened {
                self.ensure_sub(&dir);
                if !self.sessions.get(&id).is_some_and(|s| s.loaded) {
                    self.load(&id, cx);
                }
            }
        }
        cx.notify();
    }

    fn ensure_sub(&mut self, dir: &str) {
        // Tanpa engine tetap berlangganan event agent ACP (klien offline); dipasang ulang saat engine menyala.
        let api = &self.api_or_offline();
        self.seen.insert(dir.to_string(), Instant::now());
        if self.subs.contains_key(dir) {
            return;
        }
        let (tx1, tx2, d) = (self.tx.clone(), self.tx.clone(), dir.to_string());
        let stop = api.subscribe(
            dir,
            move |ev| {
                let _ = tx1.unbounded_send(Msg::Event(ev));
            },
            move |ok| {
                if ok {
                    let _ = tx2.unbounded_send(Msg::Reconnected(d.clone()));
                }
            },
        );
        self.subs.insert(dir.to_string(), stop);
    }

    /// Buka sesi: pastikan langganan direktori & riwayat termuat.
    pub fn open(&mut self, dir: &str, id: &str, cx: &mut Context<Self>) {
        // Sesi yang belum pernah dibuka butuh engine. Pembukaan ulang (mis. tiap ProjectStore berubah) tidak
        // membangunkan, agar engine yang baru tertidur tidak langsung terbangun lagi.
        if !self.dirs.contains_key(id) && !super::local_sessions::is_local(id) {
            super::services::wake_engine(cx);
        }
        self.dirs.insert(id.to_string(), dir.to_string());
        self.sessions.entry(id.to_string()).or_insert_with(|| ChatState::new(id));
        self.evicted.remove(id);
        self.touched.insert(id.to_string(), Instant::now());
        self.ensure_sub(dir);
        if !self.sessions[id].loaded {
            self.load(id, cx);
            // Batas jumlah riwayat langsung berlaku saat banyak sesi dibuka cepat (tidak menunggu sapuan 60 detik).
            // Ditunda: `open` bisa dipanggil dari dalam update OrchestratorStore/ArenaStore, sedangkan `evict_with`
            // membaca store itu (membaca entity yang sedang di-update = panik GPUI).
            let me = cx.entity().downgrade();
            cx.defer(move |cx| {
                me.update(cx, |s, cx| s.evict_idle(cx)).ok();
            });
        }
    }

    /// Buka sesi yang baru saja dibuat (masih kosong): pasang langganan direktori dan tandai `loaded = true`
    /// tanpa memanggil `load()` agar tidak berbalapan dengan `send_as()` yang langsung dikirim.
    pub fn open_fresh(&mut self, dir: &str, id: &str) {
        self.dirs.insert(id.to_string(), dir.to_string());
        let st = self.sessions.entry(id.to_string()).or_insert_with(|| ChatState::new(id));
        st.loaded = true;
        self.evicted.remove(id);
        self.touched.insert(id.to_string(), Instant::now());
        self.ensure_sub(dir);
    }

    fn load(&mut self, id: &str, cx: &mut Context<Self>) {
        // Sesi lokal dimuat tanpa engine; sesi engine menunggu engine menyala (`set_api` memuat ulang).
        let api = if super::local_sessions::is_local(id) { Some(self.api_or_offline()) } else { self.api.clone() };
        let (Some(api), Some(dir)) = (api, self.dirs.get(id).cloned()) else { return };
        let id = id.to_string();
        let task = cx.background_spawn({
            let id = id.clone();
            async move {
                let msgs = api.list_messages(&dir, &id)?;
                let perms = api.list_permissions(&dir).unwrap_or_default();
                let qs = api.list_questions(&dir).unwrap_or_default();
                // Dari pesan yang sudah ada: `list_todos` memuat ulang seluruh riwayat (dua salinan di puncak memori).
                let todos = Some(EngineApi::todos_of(&id, &msgs));
                let revert = api.get_revert(&dir, &id).unwrap_or(None);
                let live = api.session_status(&dir, &id).ok();
                Ok::<_, super::engine::EngineError>((msgs, perms, qs, todos, revert, live))
            }
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                // Error koneksi sementara (engine baru menyala atau sempat restart): coba lagi sebentar lagi, jangan
                // langsung menandai sesi error — Orkestrator/Arena akan menganggapnya kegagalan agent.
                if let Err(e) = &r
                    && is_transient_load_error(&e.0)
                {
                    let n = s.load_retries.entry(id.clone()).or_insert(0);
                    *n += 1;
                    if *n <= LOAD_RETRIES {
                        let id2 = id.clone();
                        cx.spawn(async move |this, cx| {
                            cx.background_executor().timer(std::time::Duration::from_millis(1500)).await;
                            this.update(cx, |s, cx| {
                                if s.sessions.get(&id2).is_some_and(|st| !st.loaded) {
                                    s.load(&id2, cx);
                                }
                            })
                            .ok();
                        })
                        .detach();
                        return;
                    }
                }
                s.load_retries.remove(&id);
                let st = s.sessions.entry(id.clone()).or_insert_with(|| ChatState::new(&id));
                match r {
                    Ok((msgs, perms, qs, todos, revert, live)) => {
                        let perms = perms.into_iter().filter(|p| p.session_id == id).collect();
                        let qs = qs.into_iter().filter(|q| q.session_id == id).collect();
                        st.load(msgs, perms, revert, Some(qs), todos, live);
                        let last = st.messages.iter().rev().find_map(|m| Some(ModelRef { provider_id: m.info.provider_id.clone()?, model_id: m.info.model_id.clone()? }));
                        s.note_model(&id, last);
                    }
                    Err(e) => {
                        st.loaded = true;
                        st.error = Some(e.0);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn bg(&mut self, id: &str, cx: &mut Context<Self>, f: impl Fn(&EngineApi, &str) -> Result<(), super::engine::EngineError> + Send + Sync + 'static) {
        let Some(dir) = self.dirs.get(id).cloned() else { return };
        // Folder yang sempat dilepas karena menganggur: langganan dipasang lagi sebelum aksi dikirim. Saat engine tidur,
        // langganan dipasang ulang oleh `set_api` begitu engine bangun.
        self.ensure_sub(&dir);
        // Engine tidur dibangunkan dulu; aksi baru dikirim setelah siap. Sesi lokal milik agent ACP tidak butuh engine.
        let api = super::services::session_api(id, cx);
        let id = id.to_string();
        let f = std::sync::Arc::new(f);
        cx.spawn(async move |this, cx| {
            let res = match api.await {
                Ok(api) => {
                    let offline = api.is_offline();
                    let (f1, d1) = (f.clone(), dir.clone());
                    let r = cx.background_spawn(async move { f1(&api, &d1) }).await;
                    // Aksi ternyata butuh engine (mis. sesi lokal pindah ke model OpenCode): nyalakan lalu ulangi.
                    match r {
                        Err(e) if offline && e.0 == super::engine::ENGINE_OFF => match cx.update(|cx| super::services::ready_api(cx)).await {
                            Ok(api) => cx.background_spawn(async move { f(&api, &dir) }).await,
                            Err(e) => Err(super::engine::EngineError(e)),
                        },
                        r => r,
                    }
                }
                Err(e) => Err(super::engine::EngineError(e)),
            };
            if let Err(e) = res {
                this.update(cx, |s, cx| {
                    if let Some(st) = s.sessions.get_mut(&id) {
                        st.error = Some(e.0);
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Jawab izin otomatis sesuai mode (override sesi bila ada, selain itu mode global); true = ditangani.
    fn maybe_auto_reply(&mut self, req: &super::types::PermissionRequest, cx: &mut Context<Self>) -> bool {
        let mode = self.effective_permission_mode(&req.session_id);
        if !super::composer::auto_allowed(mode, req) {
            return false;
        }
        let Some(dir) = self.dirs.get(&req.session_id).cloned() else { return false };
        // Sama dengan `bg`: sesi agent ACP dijawab lewat host lokal tanpa engine OpenCode. Dulu memakai `self.api`, yang
        // kosong saat engine tidur, sehingga izin tool Zandor (mis. zandor_question) tetap muncul di mode Otomatis.
        let api = super::services::session_api(&req.session_id, cx);
        let (rid, sid, r2) = (req.id.clone(), req.session_id.clone(), req.clone());
        cx.spawn(async move |this, cx| {
            let res = match api.await {
                Ok(api) => cx.background_spawn(async move { api.reply_permission(&dir, &rid, PermissionReply::Once) }).await,
                Err(e) => Err(super::engine::EngineError(e)),
            };
            if let Err(e) = res {
                eprintln!("[zandor] gagal menjawab izin otomatis: {}", e.0);
                this.update(cx, |s, cx| {
                    if let Some(st) = s.sessions.get_mut(&sid) {
                        st.apply(&EngineEvent::PermissionAsked(r2));
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
        true
    }

    fn touch_recent(&mut self, m: &ModelRef) {
        let key = format!("{}/{}", m.provider_id, m.model_id);
        if self.recent_models.first() == Some(&key) {
            return;
        }
        let mut r = vec![key.clone()];
        r.extend(self.recent_models.iter().filter(|k| **k != key).cloned());
        r.truncate(MAX_RECENT);
        write_pref("zandor.recentModels", &serde_json::to_string(&r).unwrap_or_default());
        self.recent_models = r;
    }

    /// Sematkan/lepas model (kunci tetap tersimpan walau model hilang dari daftar).
    pub fn toggle_model_pin(&mut self, m: &ModelRef, cx: &mut Context<Self>) {
        let key = format!("{}/{}", m.provider_id, m.model_id);
        if let Some(i) = self.pinned_models.iter().position(|k| *k == key) {
            self.pinned_models.remove(i);
        } else {
            self.pinned_models.push(key);
        }
        write_pref("zandor.pinnedModels", &serde_json::to_string(&self.pinned_models).unwrap_or_default());
        cx.notify();
    }

    pub fn set_variant(&mut self, v: Option<String>, cx: &mut Context<Self>) {
        write_pref("zandor.variant", v.as_deref().unwrap_or(""));
        self.variant = v;
        cx.notify();
    }

    /// Pilih model dan simpan sebagai preferensi.
    pub fn select_model(&mut self, m: ModelRef, cx: &mut Context<Self>) {
        self.touch_recent(&m);
        write_pref("zandor.model", &format!("{}/{}", m.provider_id, m.model_id));
        self.model = Some(m);
        cx.notify();
    }

    /// Ganti model di tengah sesi `sid` dengan pengecekan konteks: bila riwayat sesi tidak muat (atau mepet ambang)
    /// di jendela model baru, riwayat diringkas lebih dulu dengan model LAMA (yang masih muat), lalu model diganti.
    /// Auto compact mati = hanya peringatan. Mengembalikan hasil pengecekan agar pemanggil bisa memberi tahu pengguna.
    pub fn switch_model(&mut self, sid: Option<&str>, m: ModelRef, cx: &mut Context<Self>) -> super::context_policy::SwitchFit {
        use super::context_policy::{switch_fit, SwitchFit};
        let (max, auto, thr) = Self::context_settings(cx);
        let used = sid.and_then(|s| self.context_used(s));
        let new_limit = super::context_policy::effective_limit(self.ctx.limits.get(&model_key(&m)).copied(), max);
        let same = self.model.as_ref().is_some_and(|c| c.provider_id == m.provider_id && c.model_id == m.model_id);
        // Pindah engine/agent (OpenCode ↔ agent ACP, atau antar agent ACP): konteks asli model lama tidak ikut; yang
        // dioper adalah teks riwayat sejak ringkasan terakhir. Ukur riwayat itu terhadap anggaran serah terima model
        // tujuan; sesi ACP yang sama (ganti model di agent yang sama) tetap diukur dari konteks asli.
        let cross = self.model.as_ref().is_some_and(|c| context_home(&c.provider_id) != context_home(&m.provider_id));
        let (fit, used) = match (same, cross, sid.and_then(|s| self.sessions.get(s))) {
            (true, _, _) => (SwitchFit::Unknown, used),
            (false, true, Some(st)) => {
                let need = super::acp::convert::history_tokens(&st.messages.iter().collect::<Vec<_>>());
                let budget = super::context_policy::handoff_budget(new_limit, 0, 0);
                (if need == 0 { SwitchFit::Unknown } else if need > budget { SwitchFit::NeedsCompact } else { SwitchFit::Fits }, Some(need as f64))
            }
            _ => (switch_fit(used, new_limit, thr), used),
        };
        if let (SwitchFit::NeedsCompact, Some(sid)) = (fit, sid) {
            let busy = self.sessions.get(sid).is_some_and(|s| s.busy());
            if auto && !busy {
                // compact menangkap self.model (lama) sebelum diganti di bawah.
                if cross {
                    self.compact_for_handoff(sid, cx);
                } else {
                    self.compact(sid, cx);
                }
                let i = cx.global::<crate::i18n::I18n>().clone();
                let (u, l) = (used.unwrap_or(0.), if cross { super::context_policy::handoff_budget(new_limit, 0, 0) } else { new_limit.unwrap_or(0) });
                let key = if cross { "context.handoffCompact" } else { "context.switchCompact" };
                notify(cx, i.tp(key, &[("used", &super::usage::format_tokens(u, matches!(i.locale, crate::i18n::Locale::Id))), ("limit", &super::usage::format_tokens(l as f64, matches!(i.locale, crate::i18n::Locale::Id)))]), crate::ui::ToastTone::Warning);
            } else {
                let i = cx.global::<crate::i18n::I18n>().clone();
                let (u, l) = (used.unwrap_or(0.), if cross { super::context_policy::handoff_budget(new_limit, 0, 0) } else { new_limit.unwrap_or(0) });
                let key = if cross { "context.handoffTight" } else { "context.switchTight" };
                notify(cx, i.tp(key, &[("used", &super::usage::format_tokens(u, matches!(i.locale, crate::i18n::Locale::Id))), ("limit", &super::usage::format_tokens(l as f64, matches!(i.locale, crate::i18n::Locale::Id)))]), crate::ui::ToastTone::Warning);
            }
        }
        self.select_model(m, cx);
        fit
    }

    /// Daftar batas jendela asli per model, dari daftar model engine.
    pub fn set_context_limits(&mut self, limits: HashMap<String, u64>) {
        super::context_policy::set_model_limits(limits.clone());
        self.ctx.limits = limits;
    }

    /// (batas maksimum buatan pengguna, auto compact aktif, ambang %) dari Pengaturan.
    fn context_settings(cx: &App) -> (u64, bool, f64) {
        let st = super::settings::SettingsStore::global(cx);
        let st = st.read(cx);
        (st.num("contextMax").max(0.) as u64, st.bool("autoCompact"), st.num("autoCompactAt").clamp(1., 100.))
    }

    /// Token konteks terakhir yang dilaporkan sesi (permintaan model terakhir).
    fn context_used(&self, sid: &str) -> Option<f64> {
        super::usage::session_usage(&self.sessions.get(sid)?.messages, None, None).context_tokens
    }

    /// Dipanggil saat sesi idle: ringkas otomatis bila konteks (terhadap batas model aktif + batas buatan pengguna)
    /// melewati ambang. Idle sesudah ringkasan dilewati satu kali agar tidak berulang.
    fn maybe_auto_compact(&mut self, sid: &str, cx: &mut Context<Self>) {
        if self.ctx.skip_idle.remove(sid) {
            return;
        }
        let (max, auto, thr) = Self::context_settings(cx);
        let Some(model) = self.effective_model(sid).0 else { return };
        if self.sessions.get(sid).is_none_or(|s| s.busy() || !s.loaded) {
            return;
        }
        // Ambang tetap pilihan pengguna (pemilih model): berlaku sama untuk engine dan agent ACP.
        if let Some(&tokens) = self.compact_tokens.get(&model_key(&model)) {
            if tokens == 0 || !self.context_used(sid).is_some_and(|u| u >= tokens as f64) {
                return;
            }
            self.compact(sid, cx);
            let i = cx.global::<crate::i18n::I18n>().clone();
            let loc = i.locale == crate::i18n::Locale::Id;
            notify(cx, i.tp("context.autoCompactedAt", &[("tokens", &super::usage::format_tokens(tokens as f64, loc))]), crate::ui::ToastTone::Info);
            return;
        }
        // Bawaan: agent ACP (Claude Code, Codex, Antigravity) meringkas konteksnya sendiri.
        if !auto || super::acp::is_acp_provider(&model.provider_id) {
            return;
        }
        let limit = super::context_policy::effective_limit(self.ctx.limits.get(&model_key(&model)).copied(), max);
        let used = self.context_used(sid);
        if !super::context_policy::should_auto_compact(used, limit, thr) {
            return;
        }
        let pct = used.zip(limit).map(|(u, l)| u / l as f64 * 100.).unwrap_or(thr);
        self.compact(sid, cx);
        let i = cx.global::<crate::i18n::I18n>().clone();
        notify(cx, i.tp("context.autoCompacted", &[("pct", &format!("{pct:.0}"))]), crate::ui::ToastTone::Info);
    }

    /// Pilihan opsi tambahan model ACP (Fast mode, Ultracode) yang tersimpan; `None` = ikut nilai agent.
    pub fn model_extra(&self, m: &ModelRef, id: &str) -> Option<&str> {
        self.model_extras.get(&model_key(m))?.get(id).map(String::as_str)
    }

    /// Ambang auto compact tetap untuk model `m`: `None` = bawaan, `Some(0)` = mati.
    pub fn compact_tokens_for(&self, m: &ModelRef) -> Option<u64> {
        self.compact_tokens.get(&model_key(m)).copied()
    }

    pub fn set_compact_tokens(&mut self, m: &ModelRef, tokens: Option<u64>, cx: &mut Context<Self>) {
        match tokens {
            Some(t) => self.compact_tokens.insert(model_key(m), t),
            None => self.compact_tokens.remove(&model_key(m)),
        };
        write_pref(COMPACT_TOKENS_PREF, &serde_json::to_string(&self.compact_tokens).unwrap_or_default());
        cx.notify();
    }

    /// Simpan pilihan opsi tambahan untuk model `m`; berlaku di giliran berikutnya.
    pub fn set_model_extra(&mut self, m: &ModelRef, id: &str, value: &str, cx: &mut Context<Self>) {
        self.model_extras.entry(model_key(m)).or_default().insert(id.to_string(), value.to_string());
        write_pref(MODEL_EXTRAS_PREF, &serde_json::to_string(&self.model_extras).unwrap_or_default());
        super::acp::host().set_model_extras(self.model_extras.clone());
        cx.notify();
    }

    pub fn set_permission_mode(&mut self, mode: &str, cx: &mut Context<Self>) {
        if mode == self.permission_mode {
            return;
        }
        self.permission_mode = mode.to_string();
        write_pref("zandor.permissionMode", mode);
        super::acp::host().set_permission_mode(mode);
        // permintaan yang menunggu ikut dijawab sesuai mode baru
        let pending: Vec<_> = self.sessions.values().flat_map(|s| s.permissions.clone()).collect();
        for p in pending {
            if self.maybe_auto_reply(&p, cx) {
                if let Some(st) = self.sessions.get_mut(&p.session_id) {
                    st.permissions.retain(|x| x.id != p.id);
                }
            }
        }
        cx.notify();
    }

    /// Jalankan panggilan engine di latar untuk sesi ini; hasil dikembalikan ke pemanggil.
    pub fn call<T: Send + 'static>(
        &self,
        id: &str,
        cx: &App,
        f: impl FnOnce(&EngineApi, &str) -> Result<T, super::engine::EngineError> + Send + 'static,
    ) -> gpui::Task<Result<T, String>> {
        let Some(dir) = self.dirs.get(id).cloned() else { return gpui::Task::ready(Err("sesi belum dimuat".into())) };
        let api = super::services::session_api(id, cx);
        cx.background_spawn(async move {
            let api = api.await?;
            f(&api, &dir).map_err(|e| e.0)
        })
    }

    pub fn list_commands(&self, dir: &str, cx: &App) -> gpui::Task<Vec<super::engine::EngineCommand>> {
        // Model agent ACP: perintah garis miring milik agent itu (Claude Code, Codex, Antigravity), bukan milik OpenCode.
        if let Some(m) = self.model.as_ref().filter(|m| super::acp::is_acp_provider(&m.provider_id)) {
            return gpui::Task::ready(super::acp::host().commands(&m.provider_id));
        }
        let api = super::services::ready_api(cx);
        let d = dir.to_string();
        cx.background_spawn(async move { api.await.map(|a| a.list_commands(&d).unwrap_or_default()).unwrap_or_default() })
    }

    pub fn find_files(&self, dir: &str, query: &str, cx: &App) -> gpui::Task<Result<Vec<String>, String>> {
        let (d, q) = (dir.to_string(), query.to_string());
        // Folder di komputer ini dicari langsung dari disk: `@`-mention tidak membangunkan engine.
        if !super::projects::ProjectStore::try_global(cx).is_some_and(|p| p.read(cx).is_remote_dir(&d)) {
            return cx.background_spawn(async move { Ok(super::local_fs::find_files(&d, &q, 30)) });
        }
        let api = super::services::ready_api(cx);
        cx.background_spawn(async move { api.await?.find_files(&d, &q, 30).map_err(|e| e.0) })
    }

    pub fn run_command(
        &mut self,
        id: &str,
        name: String,
        args: String,
        files: Vec<super::attachments::FileAttachment>,
        cx: &mut Context<Self>,
    ) {
        if let Some(st) = self.sessions.get_mut(id) {
            st.error = None;
            st.status = super::types::SessionRunStatus::Busy;
        }
        let sid = id.to_string();
        let (model, variant) = self.effective_model(id);
        self.bg(id, cx, move |api, dir| api.run_command(dir, &sid, &name, &args, model.as_ref(), variant.as_deref(), &files));
        cx.notify();
    }

    pub fn compact(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(model) = self.effective_model(id).0 else {
            if let Some(st) = self.sessions.get_mut(id) {
                st.error = Some("belum ada model; tambahkan provider terlebih dahulu".into());
            }
            cx.notify();
            return;
        };
        let sid = id.to_string();
        // idle setelah ringkasan jangan memicu auto compact lagi (lihat ContextState)
        self.ctx.skip_idle.insert(sid.clone());
        self.bg(id, cx, move |api, dir| api.summarize(dir, &sid, &model));
    }

    /// Ringkas dengan model aktif sebelum riwayat dioper ke engine/agent lain (ringkasan terlihat di transkrip).
    fn compact_for_handoff(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(model) = self.effective_model(id).0 else { return };
        let sid = id.to_string();
        self.ctx.skip_idle.insert(sid.clone());
        self.bg(id, cx, move |api, dir| api.summarize_for_handoff(dir, &sid, &model));
    }

    pub fn toggle_message_pin(&mut self, sid: &str, mid: &str, cx: &mut Context<Self>) {
        let cur = self.pinned_messages.entry(sid.to_string()).or_default();
        if let Some(p) = cur.iter().position(|x| x == mid) {
            cur.remove(p);
        } else {
            cur.push(mid.to_string());
        }
        self.pinned_messages.retain(|_, v| !v.is_empty());
        let json: serde_json::Map<String, serde_json::Value> = self.pinned_messages.iter().map(|(k, v)| (k.clone(), serde_json::json!(v))).collect();
        write_pref(PINNED_MSG_PREF, &serde_json::Value::Object(json).to_string());
        cx.notify();
    }

    /// Ulangi jawaban: kembalikan sesi ke pesan pengguna terakhir lalu kirim ulang isinya (port regenerate).
    pub fn regenerate(&mut self, id: &str, cx: &mut Context<Self>) -> Result<(), String> {
        let Some(st) = self.sessions.get(id) else { return Err("engine belum siap".into()) };
        if st.busy() {
            return Err("sesi sedang berjalan".into());
        }
        let user = st.visible().filter(|m| m.info.role == super::types::Role::User).last().cloned().ok_or("tidak ada pesan pengguna untuk diulang")?;
        let text = super::chat::message_text(&user);
        let files: Vec<super::attachments::FileAttachment> = user
            .parts
            .iter()
            .filter_map(|p| match &p.kind {
                super::types::PartKind::File { mime, filename, url } if !url.is_empty() => Some(super::attachments::FileAttachment { mime: mime.clone(), url: url.clone(), filename: filename.clone() }),
                _ => None,
            })
            .collect();
        if let Some(st) = self.sessions.get_mut(id) {
            st.revert = Some(user.info.id.clone());
            st.error = None;
            st.status = super::types::SessionRunStatus::Busy;
        }
        let sid = id.to_string();
        let mid = user.info.id.clone();
        let (model, variant) = self.effective_model(id);
        self.bg(id, cx, move |api, dir| {
            api.revert(dir, &sid, &mid)?;
            api.send_prompt(dir, &sid, &text, model.as_ref(), variant.as_deref(), &files)
        });
        cx.notify();
        Ok(())
    }

    /// Lanjutkan giliran yang terputus (lihat `resume`): kirim pesan pendek `visible` + catatan sintetis berisi
    /// permintaan awal dan ringkasan progres, supaya model melanjutkan alih-alih mengulang dari nol.
    pub fn resume(&mut self, id: &str, visible: String, cx: &mut Context<Self>) -> Result<(), String> {
        let Some(st) = self.sessions.get(id) else { return Err("engine belum siap".into()) };
        if st.busy() {
            return Err("sesi sedang berjalan".into());
        }
        let msgs: Vec<_> = st.visible().cloned().collect();
        let (request, progress) = super::resume::gather(&msgs).ok_or("tidak ada permintaan pengguna untuk dilanjutkan")?;
        let note = super::resume::build_note(&request, &progress, &st.todos);
        if let Some(st) = self.sessions.get_mut(id) {
            st.error = None;
            st.status = super::types::SessionRunStatus::Busy;
        }
        let sid = id.to_string();
        let (model, variant) = self.effective_model(id);
        self.bg(id, cx, move |api, dir| api.send_prompt_with(dir, &sid, &visible, model.as_ref(), variant.as_deref(), &[], std::slice::from_ref(&note)));
        cx.notify();
        Ok(())
    }

    /// Cabang baru dari pesan ini (port fork).
    pub fn fork(&self, id: &str, message_id: &str, cx: &mut Context<Self>) -> gpui::Task<Result<super::engine::SessionInfo, String>> {
        let Some(dir) = self.dirs.get(id).cloned() else { return gpui::Task::ready(Err("sesi belum dimuat".into())) };
        let api = super::services::session_api(id, cx);
        let (sid, mid) = (id.to_string(), message_id.to_string());
        cx.background_spawn(async move { api.await?.fork(&dir, &sid, Some(&mid)).map_err(|e| e.0) })
    }

    pub fn revert_to(&mut self, id: &str, message_id: &str, cx: &mut Context<Self>) {
        // Giliran agent ACP: engine tidak punya snapshot berkasnya, jadi /undo memulihkan berkas lewat jalur rewind
        // (patch dari transkrip) seperti OpenCode memulihkan dari snapshot.
        let acp_turns = self.sessions.get(id).is_some_and(|st| {
            st.messages.iter().filter(|m| super::types::msg_cmp(&m.info.id, message_id).is_ge()).any(|m| m.info.provider_id.as_deref().is_some_and(super::acp::is_acp_provider))
        });
        if acp_turns {
            let preview = self.rewind_preview(id, message_id, cx);
            let (sid, mid) = (id.to_string(), message_id.to_string());
            if let Some(st) = self.sessions.get_mut(id) {
                st.revert = Some(mid.clone());
            }
            cx.spawn(async move |this, cx| {
                let changes = preview.await.unwrap_or_default();
                let task = this.update(cx, |s, cx| s.rewind(&sid, &mid, super::rewind::RewindMode::Both, changes, cx));
                if let Ok(task) = task
                    && let Err(e) = task.await
                {
                    this.update(cx, |s, cx| {
                        if let Some(st) = s.sessions.get_mut(&sid) {
                            st.error = Some(e);
                        }
                        cx.notify();
                    })
                    .ok();
                }
            })
            .detach();
            cx.notify();
            return;
        }
        if let Some(st) = self.sessions.get_mut(id) {
            st.revert = Some(message_id.to_string());
        }
        let (sid, mid) = (id.to_string(), message_id.to_string());
        self.bg(id, cx, move |api, dir| api.revert(dir, &sid, &mid));
        cx.notify();
    }

    /// Daftar berkas yang akan terpengaruh bila sesi diputar balik ke `message_id` (diff tiap giliran sejak pesan itu).
    pub fn rewind_preview(&self, id: &str, message_id: &str, cx: &mut Context<Self>) -> gpui::Task<Result<Vec<super::rewind::FileChange>, String>> {
        let Some(dir) = self.dirs.get(id).cloned() else { return gpui::Task::ready(Err("sesi belum dimuat".into())) };
        let api = super::services::session_api(id, cx);
        let turns: Vec<String> = self
            .sessions
            .get(id)
            .map(|st| super::rewind::ids_from(st.messages.iter().filter(|m| m.info.role == super::types::Role::User).map(|m| m.info.id.as_str()), message_id))
            .unwrap_or_default();
        let local = self.sessions.get(id).map(|st| super::rewind::changes_from_messages(&st.messages, message_id)).unwrap_or_default();
        let sid = id.to_string();
        cx.background_spawn(async move {
            let api = api.await?;
            let mut all = vec![];
            for mid in turns {
                all.push(api.session_diff_for(&dir, &sid, Some(&mid)).map_err(|e| e.0)?);
            }
            // Engine tanpa snapshot (folder bukan git) mengembalikan diff kosong: pakai edit/write dari transkrip.
            if all.iter().all(|d| d.is_empty()) {
                all = vec![local];
            }
            Ok(super::rewind::merge_changes(all))
        })
    }

    /// Putar balik sesi ke `message_id` sesuai `mode`. Hasil: teks pesan (untuk composer) bila percakapan dipotong.
    pub fn rewind(&mut self, id: &str, message_id: &str, mode: super::rewind::RewindMode, changes: Vec<super::rewind::FileChange>, cx: &mut Context<Self>) -> gpui::Task<Result<Option<String>, String>> {
        use super::rewind::RewindMode;
        let Some(dir) = self.dirs.get(id).cloned() else { return gpui::Task::ready(Err("sesi belum dimuat".into())) };
        let api = super::services::session_api(id, cx);
        let Some(st) = self.sessions.get(id) else { return gpui::Task::ready(Err("sesi tidak ditemukan".into())) };
        if st.busy() {
            return gpui::Task::ready(Err("hentikan sesi sebelum rewind".into()));
        }
        let text = st.messages.iter().find(|m| m.info.id == message_id).map(super::chat::message_text);
        let cut: Vec<String> = super::rewind::ids_from(st.messages.iter().map(|m| m.info.id.as_str()), message_id);
        if mode == RewindMode::Both && let Some(st) = self.sessions.get_mut(id) {
            st.revert = Some(message_id.to_string());
        }
        let (sid, mid) = (id.to_string(), message_id.to_string());
        let task = cx.background_spawn(async move {
            let api = api.await?;
            match mode {
                RewindMode::Both => {
                    // Engine hanya memulihkan berkas bila ada snapshot git; di folder tanpa git revert cuma menyembunyikan pesan.
                    // Pulihkan berkas sendiri lebih dulu (gagal = berhenti sebelum percakapan disentuh).
                    // Berkas tanpa patch dilewati di sini: bila ada snapshot git, revert engine yang memulihkannya.
                    let with_patch: Vec<_> = changes.iter().filter(|c| !c.patches.is_empty()).cloned().collect();
                    // Isi sekarang dicatat lebih dulu supaya unrevert giliran agent ACP bisa menulisnya kembali.
                    let redo = snapshot_files(std::path::Path::new(&dir), &changes);
                    restore_files(std::path::Path::new(&dir), &with_patch)?;
                    api.revert(&dir, &sid, &mid).map_err(|e| e.0)?;
                    api.stash_redo_files(&sid, redo);
                }
                RewindMode::ConversationOnly => {
                    for m in cut.iter().rev() {
                        api.delete_message(&dir, &sid, m).map_err(|e| e.0)?;
                    }
                }
                RewindMode::CodeOnly => restore_files(std::path::Path::new(&dir), &changes)?,
            }
            Ok::<(), String>(())
        });
        let id = id.to_string();
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                // Gagal: bersihkan penanda revert lokal yang dipasang optimistis.
                if r.is_err() && mode == RewindMode::Both && let Some(st) = s.sessions.get_mut(&id) {
                    st.revert = None;
                }
                cx.notify();
            })
            .ok();
            r.map(|()| if mode.touches_conversation() { text } else { None })
        })
    }

    pub fn unrevert(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(st) = self.sessions.get_mut(id) {
            st.revert = None;
        }
        let sid = id.to_string();
        self.bg(id, cx, move |api, dir| api.unrevert(dir, &sid));
        cx.notify();
    }

    pub fn send(&mut self, id: &str, text: String, cx: &mut Context<Self>) {
        self.send_with(id, text, vec![], cx)
    }

    /// Mode kerja sesi; `None` = sesi baru (memakai `draft_mode`).
    /// Mode halaman sesi baru: pilihan pengguna, atau Pengaturan → Mode kerja bawaan.
    pub fn draft_work_mode(&self, cx: &gpui::App) -> super::work_mode::WorkMode {
        self.draft_mode.unwrap_or_else(|| super::work_mode::default_from(cx))
    }

    pub fn work_mode(&self, id: Option<&str>) -> super::work_mode::WorkMode {
        match id {
            Some(id) => self.work_modes.get(id).copied().unwrap_or_default(),
            None => self.draft_mode.unwrap_or_default(),
        }
    }

    /// Mode kerja yang menghasilkan giliran terakhir sesi. Setelah aplikasi dimulai ulang dibaca dari penanda instruksi
    /// sintetis di pesan pengguna terakhir; tanpa penanda = Build.
    pub fn turn_mode(&self, id: &str) -> super::work_mode::WorkMode {
        if let Some(m) = self.turn_modes.get(id) {
            return *m;
        }
        let Some(st) = self.sessions.get(id) else { return super::work_mode::WorkMode::Build };
        let msgs: Vec<_> = st.visible().collect();
        super::work_mode::mode_from_user(&msgs)
    }

    pub fn set_work_mode(&mut self, id: Option<&str>, mode: super::work_mode::WorkMode, cx: &mut Context<Self>) {
        match id {
            Some(id) => {
                let was = self.work_mode(Some(id));
                if was != mode && mode == super::work_mode::WorkMode::Build {
                    if let Some(prev) = self.work_prev_perm.remove(id) {
                        self.set_session_permission(id, prev, cx);
                    }
                }
                if mode == super::work_mode::WorkMode::Build {
                    self.work_modes.remove(id);
                } else {
                    self.work_modes.insert(id.to_string(), mode);
                }
                self.guard_work_mode(id, cx);
                let json: serde_json::Map<String, serde_json::Value> = self.work_modes.iter().map(|(k, v)| (k.clone(), serde_json::json!(v.id()))).collect();
                write_pref(WORK_MODES_PREF, &serde_json::Value::Object(json).to_string());
            }
            None => self.draft_mode = Some(mode),
        }
        cx.notify();
    }

    /// Pengaman Grill me/Plan: selama mode itu aktif, izin sesi dipaksa "ask" agar setiap perubahan berkas atau
    /// perintah meminta persetujuan pengguna. Override sebelumnya disimpan untuk dikembalikan saat ke Build.
    /// Model engine (OpenCode) tidak dipaksa "ask": larangan edit sudah dijaga agent `plan` engine, jadi perintah baca
    /// tidak perlu izin. Bila sesi pindah ke model engine, izin asli dikembalikan.
    fn guard_work_mode(&mut self, id: &str, cx: &mut Context<Self>) {
        let acp = self.effective_model(id).0.is_some_and(|m| super::acp::is_acp_provider(&m.provider_id));
        if !acp {
            if let Some(prev) = self.work_prev_perm.remove(id) {
                self.set_session_permission(id, prev, cx);
            }
            return;
        }
        if self.work_mode(Some(id)) == super::work_mode::WorkMode::Build || self.effective_permission_mode(id) == "ask" {
            return;
        }
        let prev = self.session_permission.get(id).cloned();
        self.work_prev_perm.entry(id.to_string()).or_insert(prev);
        self.set_session_permission(id, Some("ask".into()), cx);
    }

    /// Sesi baru dari halaman sesi baru: mode draf pindah ke sesi itu, halaman baru kembali ke Build.
    pub fn adopt_draft_mode(&mut self, id: &str, cx: &mut Context<Self>) {
        let m = self.draft_mode.take().unwrap_or_else(|| super::work_mode::default_from(cx));
        if m != super::work_mode::WorkMode::Build {
            self.set_work_mode(Some(id), m, cx);
        }
    }

    pub fn send_with(&mut self, id: &str, text: String, files: Vec<super::attachments::FileAttachment>, cx: &mut Context<Self>) {
        self.guard_work_mode(id, cx);
        let synthetic: Vec<String> = self.work_mode(Some(id)).instruction_for(cx).into_iter().collect();
        self.turn_modes.insert(id.to_string(), self.work_mode(Some(id)));
        if let Some(st) = self.sessions.get_mut(id) {
            st.error = None;
            st.status = super::types::SessionRunStatus::Busy;
        }
        let sid = id.to_string();
        let has_override = self.session_models.contains_key(id);
        let (model, variant) = self.effective_model(id);
        if !has_override
            && let Some(m) = model.clone()
        {
            self.touch_recent(&m);
        }
        let agent = self.work_mode(Some(id)).engine_agent();
        self.note_model(id, model.clone());
        self.bg(id, cx, move |api, dir| {
            if !model.as_ref().is_some_and(|m| super::acp::is_acp_provider(&m.provider_id)) {
                api.set_agent(dir, &sid, agent);
            }
            api.send_prompt_with(dir, &sid, &text, model.as_ref(), variant.as_deref(), &files, &synthetic)
        });
        cx.notify();
    }

    /// Kirim prompt dengan model, varian, dan teks sintetis eksplisit (tidak mengubah model global atau recentModels).
    /// Bila `model` adalah `None`, jatuh ke model efektif sesi (`effective_model`).
    pub fn send_as(
        &mut self,
        id: &str,
        text: String,
        model: Option<ModelRef>,
        variant: Option<String>,
        synthetic: Vec<String>,
        files: Vec<super::attachments::FileAttachment>,
        cx: &mut Context<Self>,
    ) {
        if let Some(st) = self.sessions.get_mut(id) {
            st.error = None;
            st.status = super::types::SessionRunStatus::Busy;
        }
        let sid = id.to_string();
        let (eff_model, eff_variant) = self.effective_model(id);
        let chosen_model = model.or(eff_model);
        let chosen_variant = variant.or(eff_variant);
        let agent = self.work_mode(Some(id)).engine_agent();
        self.turn_modes.insert(id.to_string(), self.work_mode(Some(id)));
        self.note_model(id, chosen_model.clone());
        self.bg(id, cx, move |api, dir| {
            if !chosen_model.as_ref().is_some_and(|m| super::acp::is_acp_provider(&m.provider_id)) {
                api.set_agent(dir, &sid, agent);
            }
            api.send_prompt_with(dir, &sid, &text, chosen_model.as_ref(), chosen_variant.as_deref(), &files, &synthetic)
        });
        cx.notify();
    }

    // ---------- antrean pesan ----------

    pub fn queue_of(&self, id: &str) -> &[QueuedMessage] {
        self.queues.get(id).map(Vec::as_slice).unwrap_or(&[])
    }

    fn set_queue(&mut self, id: &str, items: Vec<QueuedMessage>, cx: &mut Context<Self>) {
        if items.is_empty() {
            self.queues.remove(id);
            self.queue_paused.remove(id);
        } else {
            self.queues.insert(id.to_string(), items);
        }
        cx.notify();
    }

    /// Tambah pesan ke antrean sesi.
    pub fn enqueue(&mut self, id: &str, text: &str, files: Vec<super::attachments::FileAttachment>, cx: &mut Context<Self>) -> Result<String, String> {
        let t = text.trim();
        if !self.sessions.contains_key(id) {
            return Err("sesi tidak ditemukan".into());
        }
        if t.is_empty() && files.is_empty() {
            return Err("pesan kosong".into());
        }
        let mut cur = self.queue_of(id).to_vec();
        if cur.len() >= MAX_QUEUE {
            return Err(format!("antrean penuh (maks {MAX_QUEUE})"));
        }
        self.q_seq += 1;
        let qid = format!("q{}", self.q_seq);
        cur.push(QueuedMessage { id: qid.clone(), text: t.to_string(), files });
        self.set_queue(id, cur, cx);
        Ok(qid)
    }

    pub fn edit_queued(&mut self, id: &str, qid: &str, text: &str, cx: &mut Context<Self>) {
        let t = text.trim();
        let mut cur = self.queue_of(id).to_vec();
        let Some(item) = cur.iter_mut().find(|q| q.id == qid) else { return };
        if t.is_empty() && item.files.is_empty() {
            return self.remove_queued(id, qid, cx);
        }
        item.text = t.to_string();
        self.set_queue(id, cur, cx);
    }

    pub fn remove_queued(&mut self, id: &str, qid: &str, cx: &mut Context<Self>) {
        let cur: Vec<_> = self.queue_of(id).iter().filter(|q| q.id != qid).cloned().collect();
        self.set_queue(id, cur, cx);
    }

    /// Pindahkan item ke indeks `to` (0 = dikirim paling dulu).
    pub fn move_queued(&mut self, id: &str, qid: &str, to: isize, cx: &mut Context<Self>) {
        let mut cur = self.queue_of(id).to_vec();
        let Some(from) = cur.iter().position(|q| q.id == qid) else { return };
        let to = to.clamp(0, cur.len() as isize - 1) as usize;
        if to == from {
            return;
        }
        let item = cur.remove(from);
        cur.insert(to, item);
        self.set_queue(id, cur, cx);
    }

    /// Kirim langsung: pindah ke depan; bila agent bekerja, hentikan dulu lalu kirim saat idle.
    pub fn send_queued_now(&mut self, id: &str, qid: &str, cx: &mut Context<Self>) {
        self.move_queued(id, qid, 0, cx);
        if !self.queue_of(id).iter().any(|q| q.id == qid) {
            return;
        }
        self.queue_paused.remove(id);
        if self.sessions.get(id).is_some_and(|s| s.busy()) {
            self.force_next.insert(id.to_string());
            let sid = id.to_string();
            self.bg(id, cx, move |api, dir| api.abort(dir, &sid));
        }
        self.pump(id, true, cx);
    }

    pub fn resume_queue(&mut self, id: &str, cx: &mut Context<Self>) {
        self.queue_paused.remove(id);
        self.pump(id, true, cx);
    }

    /// Kirim pesan terdepan bila sesi idle dan antrean tidak dijeda.
    fn pump(&mut self, id: &str, force: bool, cx: &mut Context<Self>) {
        let Some(s) = self.sessions.get(id) else { return };
        if self.queue_of(id).is_empty() || self.api.is_none() {
            return;
        }
        let forced = force || self.force_next.contains(id);
        if s.busy() || !s.loaded || self.queue_paused.contains(id) {
            return;
        }
        if (s.error.is_some() && !forced) || !s.permissions.is_empty() || !s.questions.is_empty() {
            return;
        }
        let mut q = self.queue_of(id).to_vec();
        let head = q.remove(0);
        self.force_next.remove(id);
        self.set_queue(id, q, cx);
        self.send_with(id, head.text, head.files, cx);
    }

    pub fn abort(&mut self, id: &str, cx: &mut Context<Self>) {
        // Stop oleh pengguna menjeda antrean.
        if !self.queue_of(id).is_empty() && !self.force_next.contains(id) {
            self.queue_paused.insert(id.to_string());
        }
        let sid = id.to_string();
        self.bg(id, cx, move |api, dir| api.abort(dir, &sid));
    }

    pub fn reply_permission(&mut self, id: &str, req: &str, reply: PermissionReply, cx: &mut Context<Self>) {
        if let Some(st) = self.sessions.get_mut(id) {
            st.permissions.retain(|p| p.id != req);
        }
        let req = req.to_string();
        self.bg(id, cx, move |api, dir| api.reply_permission(dir, &req, reply));
        cx.notify();
    }

    pub fn reply_question(&mut self, id: &str, req: &str, answers: Option<Vec<Vec<String>>>, cx: &mut Context<Self>) {
        let mut asked = None;
        if let Some(st) = self.sessions.get_mut(id) {
            asked = st.questions.iter().find(|q| q.id == req).cloned();
            st.questions.retain(|q| q.id != req);
        }
        // Tool pertanyaan agent sudah berhenti menunggu: jawaban dikirim sebagai pesan baru.
        let host = super::acp::host();
        if host.is_detached_question(req) {
            host.question_done(req);
            if let (Some(q), Some(a)) = (asked, answers) {
                self.send(id, detached_answer_text(&q, &a), cx);
            }
            cx.notify();
            return;
        }
        let req = req.to_string();
        self.bg(id, cx, move |api, dir| match &answers {
            Some(a) => api.reply_question(dir, &req, a.clone()),
            None => api.reject_question(dir, &req),
        });
        cx.notify();
    }
}

/// Pesan jawaban untuk kartu pertanyaan yang tool-nya sudah berhenti menunggu.
fn detached_answer_text(q: &super::types::QuestionRequest, answers: &[Vec<String>]) -> String {
    let rows: Vec<String> = q
        .questions
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let a = answers.get(i).filter(|a| !a.is_empty()).map(|a| a.join(", ")).unwrap_or_else(|| "(tidak dijawab)".into());
            format!("{}. {}\n   Jawaban: {a}", i + 1, item.question)
        })
        .collect();
    format!("Jawaban saya untuk pertanyaan Anda:\n{}", rows.join("\n"))
}

/// Resolusi model & varian efektif per sesi: override sesi menang atas global.
pub(crate) fn resolve_effective_model(
    overrides: &HashMap<String, (ModelRef, Option<String>)>,
    sid: &str,
    global_model: Option<&ModelRef>,
    global_variant: Option<&str>,
) -> (Option<ModelRef>, Option<String>) {
    if let Some((m, v)) = overrides.get(sid) {
        (Some(m.clone()), v.clone())
    } else {
        (global_model.cloned(), global_variant.map(String::from))
    }
}

/// Resolusi mode izin efektif per sesi: override sesi menang atas global.
pub(crate) fn resolve_effective_permission<'a>(
    overrides: &'a HashMap<String, String>,
    sid: &str,
    global_mode: &'a str,
) -> &'a str {
    overrides.get(sid).map(String::as_str).unwrap_or(global_mode)
}

#[cfg(test)]
mod keys_tests {
    use super::*;

    #[test]
    fn hanya_sesi_lama_tak_disentuh_yang_dilepas() {
        let now = Instant::now();
        let after = Duration::from_secs(15 * 60);
        let ago = |s: u64| now.checked_sub(Duration::from_secs(s)).unwrap_or(now);
        let touched: HashMap<String, Instant> =
            [("lama", ago(20 * 60)), ("baru", ago(60)), ("lama-sibuk", ago(30 * 60)), ("pas", ago(15 * 60))].into_iter().map(|(k, t)| (k.to_string(), t)).collect();
        let mut ids = evictable(&touched, now, after, 8, |sid| sid == "lama-sibuk");
        ids.sort();
        assert_eq!(ids, vec!["lama".to_string(), "pas".to_string()]);
        // Batas jumlah: dari 10 sesi baru, hanya 8 terbaru yang tetap; yang dijaga tidak dihitung.
        let touched: HashMap<String, Instant> = (0..10).map(|i| (format!("s{i}"), ago(i))).chain([("jaga".to_string(), ago(100))]).collect();
        let mut ids = evictable(&touched, now, after, 8, |sid| sid == "jaga");
        ids.sort();
        assert_eq!(ids, vec!["s8".to_string(), "s9".to_string()]);
    }

    #[test]
    fn unload_melepas_riwayat_tapi_status_tetap() {
        let mut st = ChatState::new("ses_1");
        st.loaded = true;
        st.status = crate::core::types::SessionRunStatus::Busy;
        let rev = st.rev;
        st.unload();
        assert!(!st.loaded && st.messages.is_empty() && st.messages.capacity() == 0);
        assert!(st.busy());
        assert!(st.rev > rev, "rev naik agar cache giliran tampilan tidak dipakai ulang");
    }

    #[test]
    fn hanya_subfolder_chat_menganggur_yang_dilepas() {
        let roots = vec![crate::core::projects::path_key(r"C:\Data\ZandorDev\chats")];
        let subs: Vec<String> = [
            r"C:\Data\ZandorDev\chats",                     // akar chat: dipakai bersama, tidak dilepas
            r"C:\Data\ZandorDev\chats\chat-a",              // menganggur: dilepas
            r"c:/data/zandordev/chats/chat-b",              // ejaan lain tetap dikenali
            r"C:\Data\ZandorDev\chats\chat-sibuk",          // sibuk
            r"C:\Data\ZandorDev\chats\chat-a\nested",       // bukan subfolder langsung
            r"C:\Data\ZandorDev\chatsX\y",                  // awalan mirip, bukan di dalam chats
            r"C:\Proyek\app",                               // project
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let mut got = idle_chat_dirs(subs.iter(), &roots, |d| d.ends_with("chat-sibuk"));
        got.sort();
        assert_eq!(got, vec![r"C:\Data\ZandorDev\chats\chat-a".to_string(), r"c:/data/zandordev/chats/chat-b".to_string()]);
    }

    #[test]
    fn keys() {
        assert_eq!(super::parse_keys(Some(r#"["a",1,"a",null,"b"]"#)), vec!["a", "b"]);
        assert!(super::parse_keys(Some("{rusak")).is_empty());
        assert!(super::parse_keys(None).is_empty());
    }

    #[test]
    fn override_model_dan_izin_per_sesi() {
        let global_m = ModelRef { provider_id: "openai".into(), model_id: "gpt-5".into() };
        let child_m = ModelRef { provider_id: "acp-claude".into(), model_id: "sonnet".into() };
        let mut models = HashMap::new();
        models.insert("child-1".to_string(), (child_m.clone(), Some("high".into())));

        assert_eq!(resolve_effective_model(&models, "child-1", Some(&global_m), Some("low")), (Some(child_m), Some("high".into())));
        assert_eq!(resolve_effective_model(&models, "parent-1", Some(&global_m), Some("low")), (Some(global_m), Some("low".into())));

        let mut perms = HashMap::new();
        perms.insert("child-1".to_string(), "auto-edit".to_string());
        assert_eq!(resolve_effective_permission(&perms, "child-1", "ask"), "auto-edit");
        assert_eq!(resolve_effective_permission(&perms, "parent-1", "ask"), "ask");
    }
}

/// Pemilik konteks asli sebuah model: engine OpenCode (semua provider engine berbagi sesi) atau satu agent ACP.
fn context_home(provider_id: &str) -> &str {
    if super::acp::is_acp_provider(provider_id) { provider_id } else { "engine" }
}

/// Isi berkas sekarang (path absolut; `None` = belum ada) untuk redo sesudah rewind.
fn snapshot_files(dir: &std::path::Path, changes: &[super::rewind::FileChange]) -> Vec<(String, Option<String>)> {
    changes
        .iter()
        .filter_map(|c| {
            let path = if std::path::Path::new(&c.file).is_absolute() { std::path::PathBuf::from(&c.file) } else { dir.join(&c.file) };
            // Berkas ada tetapi bukan teks: dilewati (jangan sampai unrevert menghapusnya).
            let text = match std::fs::read_to_string(&path) {
                Ok(t) => Some(t),
                Err(_) if path.exists() => return None,
                Err(_) => None,
            };
            Some((path.to_string_lossy().into_owned(), text))
        })
        .collect()
}

/// Pulihkan berkas dari patch (mode "Hanya kode"). Semua berkas dihitung dulu; bila ada yang gagal tidak ada yang ditulis.
fn restore_files(dir: &std::path::Path, changes: &[super::rewind::FileChange]) -> Result<(), String> {
    let mut plan: Vec<(std::path::PathBuf, Option<String>)> = vec![];
    for c in changes {
        let path = if std::path::Path::new(&c.file).is_absolute() { std::path::PathBuf::from(&c.file) } else { dir.join(&c.file) };
        let cur = std::fs::read_to_string(&path).ok();
        plan.push((path, super::rewind::restore_text(cur.as_deref(), c)?));
    }
    for (path, text) in plan {
        match text {
            Some(t) => {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", path.display()))?;
                }
                std::fs::write(&path, t).map_err(|e| format!("{}: {e}", path.display()))?;
            }
            None => {
                if path.exists() {
                    std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                }
            }
        }
    }
    Ok(())
}
