//! Penjaga memori ("Batas memori", pengaturan `memoryLimit`): agar pekerjaan AI tidak mendorong komputer melewati
//! batas RAM-nya. Memantau pemakaian RAM SELURUH komputer (bukan hanya Zandor) dari [`super::sysmon`] tiap
//! [`EVERY`], lalu bertingkat (pola t3code `HostResources`: none/elevated/severe + histeresis):
//!
//! - **Tinggi** (≥ batas − 10 poin): Zandor melepas yang bisa dimuat ulang — riwayat sesi menganggur, thumbnail,
//!   webview Browser yang tersembunyi, lokasi engine & agent ACP yang menganggur (lihat pemakai [`level`]).
//! - **Kritis** (≥ batas): seperti Tinggi, ditambah pesan baru ke AI ditahan (teks tetap di composer) dengan
//!   pemberitahuan. Pekerjaan yang sedang berjalan TIDAK dihentikan — membunuh proses di tengah menulis berkas lebih
//!   berbahaya daripada RAM penuh sesaat (alasan yang sama kami tidak memakai batas keras Job Object).
use gpui::App;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};

const EVERY: Duration = Duration::from_secs(5);
/// Jarak tingkat Tinggi di bawah batas (poin persen).
const ELEVATED_GAP: f64 = 10.;
/// Histeresis: tingkat baru turun setelah pemakaian ≥ sekian poin di bawah ambangnya (agar tidak berkedip).
const HYSTERESIS: f64 = 4.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pressure {
    Normal = 0,
    Elevated = 1,
    Severe = 2,
}

static LEVEL: AtomicU8 = AtomicU8::new(0);
/// Tingkat paksaan untuk uji (kait `dev_pressure`, build debug); 255 = tidak dipaksa.
static FORCED: AtomicU8 = AtomicU8::new(255);

/// Paksa tingkat tekanan (hanya dari kait uji). `None` = kembali membaca RAM komputer.
pub fn force(p: Option<Pressure>) {
    FORCED.store(p.map(|p| p as u8).unwrap_or(255), Ordering::Relaxed);
}

fn forced() -> Option<Pressure> {
    match FORCED.load(Ordering::Relaxed) {
        0 => Some(Pressure::Normal),
        1 => Some(Pressure::Elevated),
        2 => Some(Pressure::Severe),
        _ => None,
    }
}

/// Tingkat tekanan memori terakhir (murah; aman dipanggil dari thread mana pun).
pub fn level() -> Pressure {
    match LEVEL.load(Ordering::Relaxed) {
        2 => Pressure::Severe,
        1 => Pressure::Elevated,
        _ => Pressure::Normal,
    }
}

pub fn under_pressure() -> bool {
    level() >= Pressure::Elevated
}

/// Batas dari pengaturan (persen RAM komputer); `None` = penjaga mati.
pub fn limit_percent(st: &super::settings::SettingsStore) -> Option<f64> {
    match st.str("memoryLimit").as_str() {
        "off" => None,
        v => v.parse::<f64>().ok().filter(|p| (50. ..=99.).contains(p)).or(Some(90.)),
    }
}

/// Tingkat baru dari pemakaian `used` (%) dengan histeresis terhadap tingkat sebelumnya.
pub fn classify(used: f64, limit: f64, prev: Pressure) -> Pressure {
    let elevated = limit - ELEVATED_GAP;
    let up = if used >= limit {
        Pressure::Severe
    } else if used >= elevated {
        Pressure::Elevated
    } else {
        Pressure::Normal
    };
    if up >= prev {
        return up;
    }
    // Turun hanya bila sudah cukup jauh di bawah ambang tingkat sebelumnya.
    match prev {
        Pressure::Severe if used >= limit - HYSTERESIS => Pressure::Severe,
        Pressure::Severe | Pressure::Elevated if used >= elevated - HYSTERESIS => Pressure::Elevated,
        _ => up,
    }
}

pub fn init(cx: &mut App) {
    cx.spawn(async move |cx| {
        let mut warned: Option<Instant> = None;
        loop {
            cx.background_executor().timer(EVERY).await;
            cx.update(|cx| {
                let limit = super::settings::SettingsStore::try_global(cx).and_then(|s| limit_percent(s.read(cx)));
                let snap = super::sysmon::snapshot();
                let next = match (limit, snap) {
                    (Some(limit), Some(s)) if s.mem_total > 0 => classify(s.system.mem as f64 * 100. / s.mem_total as f64, limit, level()),
                    _ => Pressure::Normal,
                };
                let next = forced().unwrap_or(next);
                let prev = level();
                LEVEL.store(next as u8, Ordering::Relaxed);
                if next >= Pressure::Elevated {
                    shed(next, cx);
                }
                if next == Pressure::Severe && prev < Pressure::Severe && warned.is_none_or(|t| t.elapsed() > Duration::from_secs(300)) {
                    warned = Some(Instant::now());
                    notify(cx);
                }
            });
        }
    })
    .detach();
}

/// Lepas yang bisa dimuat ulang. Dipanggil tiap `EVERY` selama tekanan (murah bila tidak ada lagi yang dilepas).
fn shed(p: Pressure, cx: &mut App) {
    if let Some(chat) = super::chat_store::ChatStore::try_global(cx) {
        let (after, keep) = if p == Pressure::Severe { (Duration::from_secs(30), 1) } else { (Duration::from_secs(120), 3) };
        chat.update(cx, |c, cx| c.evict_with(after, keep, cx));
    }
    crate::ui::thumb::trim(if p == Pressure::Severe { 0 } else { 8 << 20 }, cx);
}

fn notify(cx: &mut App) {
    let i = cx.global::<crate::i18n::I18n>().clone();
    crate::ui::Toasts::show(
        crate::ui::ToastInput {
            title: i.t("memguard.severe.title").into(),
            description: Some(i.t("memguard.severe.body").into()),
            tone: crate::ui::ToastTone::Warning,
            // Menetap sampai ditutup (None = hilang 5 dtk): peringatan ini tidak boleh terlewat.
            timeout_ms: Some(0),
            action: None,
        },
        cx,
    );
}

/// Boleh memulai pekerjaan AI baru? Saat Kritis: tampilkan alasannya dan kembalikan `false` (teks tidak dibuang
/// pemanggil). Pekerjaan yang berjalan tidak diperiksa di sini.
pub fn allow_new_work(cx: &mut App) -> bool {
    if level() != Pressure::Severe {
        return true;
    }
    let i = cx.global::<crate::i18n::I18n>().clone();
    let pct = super::sysmon::snapshot().filter(|s| s.mem_total > 0).map(|s| (s.system.mem * 100 / s.mem_total).to_string()).unwrap_or_default();
    crate::ui::Toasts::show(
        crate::ui::ToastInput {
            title: i.t("memguard.blocked.title").into(),
            description: Some(i.tp("memguard.blocked.body", &[("pct", &pct)]).into()),
            tone: crate::ui::ToastTone::Warning,
            // Muncul tiap kali mengirim: berbatas waktu agar tidak menumpuk (peringatan Kritis sendiri menetap).
            timeout_ms: Some(8000),
            action: None,
        },
        cx,
    );
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tingkat_naik_sesuai_ambang() {
        assert_eq!(classify(50., 90., Pressure::Normal), Pressure::Normal);
        assert_eq!(classify(80., 90., Pressure::Normal), Pressure::Elevated);
        assert_eq!(classify(91., 90., Pressure::Normal), Pressure::Severe);
    }

    #[test]
    fn turun_dengan_histeresis() {
        // Baru turun sedikit di bawah batas: tetap Kritis; jauh di bawah: Tinggi; jauh di bawah Tinggi: Normal.
        assert_eq!(classify(88., 90., Pressure::Severe), Pressure::Severe);
        assert_eq!(classify(84., 90., Pressure::Severe), Pressure::Elevated);
        assert_eq!(classify(77., 90., Pressure::Elevated), Pressure::Elevated);
        assert_eq!(classify(75., 90., Pressure::Elevated), Pressure::Normal);
    }
}
