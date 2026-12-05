//! Agent ACP yang didukung: definisi, konfigurasi pengguna, dan pencarian cara menjalankannya.
//!
//! Zandor tidak memegang kredensial agent. Tiap agent memakai login CLI resminya sendiri (langganan Claude, ChatGPT,
//! atau akun Google). Claude Code dan Codex butuh adaptor ACP resmi dari npm (versi dikunci, dipasang ke folder data
//! Zandor atas permintaan pengguna); Antigravity punya server ACP bawaan (`agy acp`).
use super::rpc::Launch;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub struct AgentDef {
    /// Kunci stabil (konfigurasi, nama berkas).
    pub id: &'static str,
    /// `provider_id` model di pemilih model (`acp-<id>`).
    pub provider_id: &'static str,
    pub name: &'static str,
    /// CLI resmi yang harus terpasang dan sudah login (untuk petunjuk dan pemeriksaan).
    pub cli: &'static str,
    pub login: &'static str,
    /// Adaptor npm (paket, versi, berkas skrip di dalam paket). None = CLI punya mode ACP sendiri.
    pub adapter: Option<(&'static str, &'static str, &'static str)>,
    /// Argumen untuk CLI ber-ACP bawaan (mis. `agy acp`).
    pub native_args: &'static [&'static str],
    /// Lokasi tambahan biner CLI (relatif ke folder profil pengguna) bila tidak ada di PATH.
    pub home_bins: &'static [&'static str],
    /// Variabel lingkungan kredensial yang dibuang agar agent memakai login langganan, bukan kunci API ambien
    /// (mis. kunci provider OpenCode yang ikut terwarisi). Pengguna bisa memakai kunci lewat login CLI itu sendiri.
    pub strip_env: &'static [&'static str],
    /// Variabel lingkungan yang menunjuk folder home CLI (dipakai untuk akun terpisah).
    pub home_env: &'static str,
    /// Folder home CLI bawaan, relatif ke folder profil pengguna (mis. `.claude`).
    pub home_dir: &'static str,
    /// Argumen CLI untuk login (dijalankan Zandor dari tombol Masuk).
    pub login_args: &'static [&'static str],
    /// CLI membuka browser sendiri saat login. Bila false, Zandor yang membuka tautannya.
    pub login_opens_browser: bool,
    /// Isi home bawaan yang ikut dipakai akun terpisah (skill, aturan, pengaturan): folder ditautkan (junction),
    /// berkas disalin sekali. Kredensial tidak pernah ikut.
    pub shared: &'static [&'static str],
    /// Berkas kredensial di home (untuk menandai "sudah masuk"). Kosong = tidak bisa diketahui dari berkas.
    pub signed_in_files: &'static [&'static str],
    /// Variabel tambahan untuk akun terpisah (mis. memaksa simpanan berkas, bukan keyring OS bersama).
    pub account_env: &'static [(&'static str, &'static str)],
    /// `home_env` menunjuk folder profil pengguna (USERPROFILE/HOME), bukan home CLI: CLI lalu memakai
    /// `<folder akun>/<home_dir>`. Untuk CLI yang tidak punya variabel home sendiri (agy 1.5 mengabaikan GEMINI_HOME).
    pub profile_home: bool,
}

pub const AGENTS: [AgentDef; 3] = [
    AgentDef {
        id: "claude",
        provider_id: "acp-claude",
        name: "Claude Code",
        cli: "claude",
        login: "claude auth login",
        adapter: Some(("@agentclientprotocol/claude-agent-acp", "0.109.1", "dist/index.js")),
        native_args: &[],
        home_bins: &[".local/bin/claude.exe", ".local/bin/claude"],
        strip_env: &["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_BASE_URL", "CLAUDE_CODE_USE_BEDROCK", "CLAUDE_CODE_USE_VERTEX", "CLAUDE_CODE_OAUTH_TOKEN"],
        home_env: "CLAUDE_CONFIG_DIR",
        home_dir: ".claude",
        login_args: &["auth", "login", "--claudeai"],
        login_opens_browser: true,
        shared: &["skills", "commands", "agents", "plugins", "CLAUDE.md", "settings.json"],
        signed_in_files: &[".credentials.json"],
        account_env: &[],
        profile_home: false,
    },
    AgentDef {
        id: "codex",
        provider_id: "acp-codex",
        name: "Codex",
        cli: "codex",
        login: "codex login",
        adapter: Some(("@agentclientprotocol/codex-acp", "2.9.0", "dist/index.js")),
        native_args: &[],
        home_bins: &["AppData/Local/Programs/OpenAI/Codex/bin/codex.exe"],
        strip_env: &["OPENAI_API_KEY", "CODEX_API_KEY", "OPENAI_BASE_URL"],
        home_env: "CODEX_HOME",
        home_dir: ".codex",
        login_args: &["login"],
        login_opens_browser: true,
        shared: &["skills", "prompts", "AGENTS.md", "config.toml"],
        signed_in_files: &["auth.json"],
        account_env: &[],
        profile_home: false,
    },
    AgentDef {
        id: "antigravity",
        provider_id: "acp-antigravity",
        name: "Gemini (Antigravity)",
        cli: "agy",
        login: "agy",
        adapter: None,
        native_args: &["acp"],
        home_bins: &[".gemini/bin/agy.exe", ".gemini/bin/agy"],
        strip_env: &["GEMINI_API_KEY", "GOOGLE_API_KEY", "GOOGLE_GENAI_USE_VERTEXAI"],
        // agy 1.5 mengabaikan GEMINI_HOME dan selalu memakai `~/.gemini` (diuji: 1.5.20), jadi akun dipisah lewat
        // folder profil: USERPROFILE/HOME = folder akun, home CLI = `<folder akun>/.gemini`.
        home_env: "USERPROFILE",
        home_dir: ".gemini",
        // `agy acp --login` mencetak tautan Google lalu membaca kode dari halaman Antigravity (ditempel pengguna).
        login_args: &["acp", "--login"],
        login_opens_browser: false,
        shared: &["config/skills", "antigravity-cli/skills", "AGENTS.md", "GEMINI.md", "config/skills.json"],
        signed_in_files: &["antigravity-cli/antigravity-oauth-token"],
        // agy menyimpan login Google di SATU entri keyring OS untuk semua profil, kecuali ia mengira berjalan lewat
        // SSH; dengan ini login tiap akun disimpan sebagai berkas di GEMINI_HOME-nya (pola yang sama dengan T3 Code).
        account_env: &[("AGY_ACP_FORCE_FILE_STORAGE", "1"), ("SSH_CONNECTION", "127.0.0.1 0 127.0.0.1 0"), ("AGY_CLI_DISABLE_AUTO_UPDATE", "true")],
        profile_home: true,
    },
];

pub fn by_id(id: &str) -> Option<&'static AgentDef> {
    AGENTS.iter().find(|a| a.id == id)
}

pub fn by_provider(provider_id: &str) -> Option<&'static AgentDef> {
    AGENTS.iter().find(|a| a.provider_id == provider_id)
}

pub fn is_acp_provider(provider_id: &str) -> bool {
    by_provider(provider_id).is_some()
}

/// Konfigurasi satu agent (berkas `acp/agents.json`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentConfig {
    /// Model agent tampil di pemilih model dan bisa dipakai. Bawaan mati sampai pengguna mengaktifkan.
    pub enabled: bool,
    /// Perintah ACP kustom (menggantikan deteksi otomatis), mis. jalur `claude-agent-acp` buatan sendiri.
    pub command: Option<String>,
    pub args: Vec<String>,
    /// Akun terpisah (folder home sendiri). Kosong = hanya login sistem.
    pub accounts: Vec<AgentAccount>,
    /// Akun yang dipakai. None = login sistem (home bawaan CLI, mis. `~/.claude`).
    pub active_account: Option<String>,
}

/// Satu akun agent: folder home sendiri di `<acp>/accounts/<agent>/<id>`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentAccount {
    pub id: String,
    pub label: String,
}

impl AgentConfig {
    /// Akun aktif yang masih terdaftar (None = login sistem).
    pub fn active(&self) -> Option<&AgentAccount> {
        let id = self.active_account.as_deref()?;
        self.accounts.iter().find(|a| a.id == id)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentsConfig {
    pub agents: BTreeMap<String, AgentConfig>,
}

impl AgentsConfig {
    pub fn get(&self, id: &str) -> AgentConfig {
        self.agents.get(id).cloned().unwrap_or_default()
    }
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self).unwrap_or_default()).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| e.to_string())
    }
}

/// Mengapa agent belum bisa dijalankan.
#[derive(Clone, Debug, PartialEq)]
pub enum Missing {
    /// CLI resmi tidak ditemukan (pengguna perlu memasang dan login).
    Cli,
    /// Adaptor npm belum dipasang (bisa dipasang dari Pengaturan bila npm ada).
    Adapter { npm: bool },
    /// Node.js tidak ditemukan (adaptor npm butuh node).
    Node,
    /// Perintah kustom tidak ada.
    Command(String),
}

/// Cari program di PATH (Windows: ikut PATHEXT).
pub fn which(name: &str) -> Option<PathBuf> {
    let p = Path::new(name);
    if p.components().count() > 1 {
        return p.is_file().then(|| p.to_path_buf());
    }
    let exts: Vec<String> = if cfg!(windows) {
        let mut v: Vec<String> = std::env::var("PATHEXT").unwrap_or_else(|_| ".EXE;.CMD;.BAT;.COM".into()).split(';').filter(|e| !e.is_empty()).map(|e| e.to_lowercase()).collect();
        v.insert(0, String::new());
        v
    } else {
        vec![String::new()]
    };
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for e in &exts {
            let c = dir.join(format!("{name}{e}"));
            // Di Windows berkas tanpa ekstensi (skrip sh dari npm) tidak bisa dijalankan langsung.
            if c.is_file() && (!cfg!(windows) || !e.is_empty() || Path::new(name).extension().is_some()) {
                return Some(c);
            }
        }
    }
    None
}

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}

/// Biner CLI resmi agent (PATH lalu lokasi pemasangan bawaan).
pub fn find_cli(def: &AgentDef) -> Option<PathBuf> {
    which(def.cli).or_else(|| {
        let h = home()?;
        def.home_bins.iter().map(|b| h.join(b)).find(|p| p.is_file())
    })
}

/// Folder pemasangan adaptor milik Zandor: `<data>/acp/tools/<id>@<versi>`.
pub fn adapter_dir(tools: &Path, def: &AgentDef) -> Option<PathBuf> {
    let (_, ver, _) = def.adapter?;
    Some(tools.join(format!("{}@{ver}", def.id)))
}

/// Skrip adaptor yang sudah terpasang (None = belum).
pub fn adapter_script(tools: &Path, def: &AgentDef) -> Option<PathBuf> {
    let (pkg, _, script) = def.adapter?;
    let p = adapter_dir(tools, def)?.join("node_modules").join(pkg).join(script);
    p.is_file().then_some(p)
}

/// Tentukan cara menjalankan agent. `tools` = folder adaptor milik Zandor.
pub fn resolve(def: &AgentDef, cfg: &AgentConfig, tools: &Path) -> Result<Launch, Missing> {
    let env_remove: Vec<String> = def.strip_env.iter().map(|s| s.to_string()).collect();
    if let Some(cmd) = cfg.command.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
        let program = which(cmd).ok_or_else(|| Missing::Command(cmd.to_string()))?;
        return Ok(Launch { program, args: cfg.args.clone(), env_remove, env_set: vec![] });
    }
    match def.adapter {
        None => {
            let program = find_cli(def).ok_or(Missing::Cli)?;
            Ok(Launch { program, args: def.native_args.iter().map(|s| s.to_string()).collect(), env_remove, env_set: vec![] })
        }
        Some((pkg, ..)) => {
            // Adaptor tetap butuh CLI yang sudah login (kredensial dan konfigurasi milik CLI itu).
            if find_cli(def).is_none() {
                return Err(Missing::Cli);
            }
            let Some(script) = adapter_script(tools, def) else {
                // Adaptor global yang dipasang pengguna sendiri (`npm i -g ...`).
                let bin = pkg.rsplit('/').next().unwrap_or(pkg);
                if let Some(program) = which(bin) {
                    return Ok(Launch { program, args: vec![], env_remove, env_set: vec![] });
                }
                return Err(Missing::Adapter { npm: which("npm").is_some() });
            };
            let node = which("node").ok_or(Missing::Node)?;
            Ok(Launch { program: node, args: vec![script.display().to_string()], env_remove, env_set: vec![] })
        }
    }
}

/// Pasang adaptor npm ke folder milik Zandor (versi dikunci). Memblokir; panggil dari latar.
pub fn install_adapter(def: &AgentDef, tools: &Path) -> Result<(), String> {
    let (pkg, ver, _) = def.adapter.ok_or("agent ini tidak memakai adaptor")?;
    let dir = adapter_dir(tools, def).ok_or("folder adaptor tidak diketahui")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let npm = which("npm").ok_or("npm tidak ditemukan; pasang Node.js terlebih dahulu")?;
    let launch = Launch {
        program: npm,
        args: vec!["install".into(), "--no-audit".into(), "--no-fund".into(), "--omit=dev".into(), "--prefix".into(), dir.display().to_string(), format!("{pkg}@{ver}")],
        ..Default::default()
    };
    let out = super::rpc::command(&launch).current_dir(&dir).output().map_err(|e| format!("gagal menjalankan npm: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let last: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).rev().take(4).collect();
        return Err(format!("npm gagal: {}", last.into_iter().rev().collect::<Vec<_>>().join(" | ")));
    }
    if adapter_script(tools, def).is_none() {
        return Err("npm selesai, tetapi berkas adaptor tidak ditemukan".into());
    }
    Ok(())
}

// ---------------- akun (home CLI terpisah) ----------------

/// Id akun aman untuk nama folder.
pub fn valid_account_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Folder home akun: `<acp_root>/accounts/<agent>/<id>`.
pub fn account_dir(acp_root: &Path, def: &AgentDef, id: &str) -> Option<PathBuf> {
    valid_account_id(id).then(|| acp_root.join("accounts").join(def.id).join(id))
}

/// Home bawaan CLI (login sistem), mis. `~/.claude`.
pub fn default_home(def: &AgentDef) -> Option<PathBuf> {
    home().map(|h| h.join(def.home_dir))
}

/// Folder home CLI di dalam folder akun `dir` (sama dengan `dir`, kecuali CLI berbasis folder profil).
pub fn cli_home(def: &AgentDef, dir: &Path) -> PathBuf {
    if def.profile_home { dir.join(def.home_dir) } else { dir.to_path_buf() }
}

/// Variabel lingkungan untuk menjalankan CLI dengan home akun `dir`.
pub fn account_env(def: &AgentDef, dir: &Path) -> Vec<(String, String)> {
    let mut v = vec![(def.home_env.to_string(), dir.display().to_string())];
    if def.profile_home {
        v.push(("HOME".to_string(), dir.display().to_string()));
    }
    v.extend(def.account_env.iter().map(|(k, val)| (k.to_string(), val.to_string())));
    v
}

/// Variabel lingkungan yang selalu dipasang saat menjalankan agent (apa pun akunnya).
/// Claude Code: tool daftar tugas (TodoWrite / TaskCreate+TaskUpdate) hanya aktif bila
/// `CLAUDE_CODE_ENABLE_TODO_TOOLS` benar di luar kondisi bawaan tertentu, padahal Zandor menampilkannya sebagai kartu
/// Tugas di atas composer.
pub fn run_env(def: &AgentDef) -> Vec<(String, String)> {
    match def.id {
        "claude" => vec![("CLAUDE_CODE_ENABLE_TODO_TOOLS".into(), "true".into())],
        _ => vec![],
    }
}

/// Siapkan folder akun: buat foldernya, tautkan folder bersama (skill dsb.), salin berkas bersama yang belum ada.
/// Gagal menautkan tidak fatal (agent tetap jalan, hanya tanpa skill/aturan global).
pub fn prepare_account(def: &AgentDef, dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("gagal membuat folder akun: {e}"))?;
    let Some(src_home) = default_home(def) else { return Ok(()) };
    let dir = &cli_home(def, dir);
    for rel in def.shared {
        let src = src_home.join(rel);
        let dst = dir.join(rel);
        if !src.exists() || dst.symlink_metadata().is_ok() {
            continue;
        }
        if let Some(parent) = dst.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if src.is_dir() {
            let _ = link_dir(&src, &dst);
        } else {
            let _ = std::fs::copy(&src, &dst);
        }
    }
    Ok(())
}

#[cfg(windows)]
fn link_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    // Junction tidak butuh hak admin/Developer Mode (beda dengan symlink).
    use std::os::windows::process::CommandExt;
    let st = std::process::Command::new("cmd")
        .arg("/C")
        .arg("mklink")
        .arg("/J")
        .arg(dst)
        .arg(src)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(0x0800_0000)
        .status()?;
    if st.success() { Ok(()) } else { Err(std::io::Error::other("mklink gagal")) }
}

#[cfg(not(windows))]
fn link_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(src, dst)
}

fn is_link(m: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        m.file_type().is_symlink() || m.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
    }
    #[cfg(not(windows))]
    {
        m.file_type().is_symlink()
    }
}

/// Hapus folder akun. Tautan dilepas dulu agar isi home bawaan (skill dsb.) tidak pernah ikut terhapus.
pub fn remove_account_dir(def: &AgentDef, dir: &Path) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    // Juga di akar folder akun: akun agy lama (sebelum profile_home) menaruh tautan di sana.
    let homes = [cli_home(def, dir), dir.to_path_buf()];
    for p in def.shared.iter().flat_map(|rel| homes.iter().map(move |h| h.join(rel))) {
        if p.symlink_metadata().is_ok_and(|m| is_link(&m)) {
            std::fs::remove_dir(&p).or_else(|_| std::fs::remove_file(&p)).map_err(|e| format!("gagal melepas tautan {}: {e}", p.display()))?;
        }
    }
    std::fs::remove_dir_all(dir).map_err(|e| format!("gagal menghapus folder akun: {e}"))
}

/// Sudah masuk? `dir` None = home bawaan. None = tidak bisa diketahui dari berkas (mis. agy).
pub fn signed_in(def: &AgentDef, dir: Option<&Path>) -> Option<bool> {
    if def.signed_in_files.is_empty() {
        return None;
    }
    let base = match dir {
        Some(d) => cli_home(def, d),
        None => default_home(def)?,
    };
    Some(def.signed_in_files.iter().any(|f| base.join(f).is_file()))
}

/// Identitas akun untuk tampilan ("email · paket"), dibaca dari berkas yang ditulis CLI sendiri. Hanya email dan nama
/// paket yang diambil; token tidak disimpan atau dipakai. `dir` None = home bawaan. None = belum masuk / tak dikenali.
pub fn account_identity(def: &AgentDef, dir: Option<&Path>) -> Option<String> {
    let base = match dir {
        Some(d) => cli_home(def, d),
        None => default_home(def)?,
    };
    let read = |p: PathBuf| -> Option<serde_json::Value> { serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok() };
    let s = |v: &serde_json::Value, k: &str| v.get(k).and_then(|x| x.as_str()).filter(|x| !x.is_empty()).map(str::to_string);
    let (email, plan) = match def.id {
        "claude" => {
            // Dengan CLAUDE_CONFIG_DIR berkasnya di dalam folder itu; login sistem memakai ~/.claude.json.
            let p = if dir.is_some() { base.join(".claude.json") } else { home()?.join(".claude.json") };
            let o = read(p)?.get("oauthAccount")?.clone();
            let plan = s(&o, "organizationType").map(|t| t.trim_start_matches("claude_").to_string());
            (s(&o, "emailAddress")?, plan)
        }
        "codex" => {
            use base64::Engine;
            let tok = read(base.join("auth.json"))?.get("tokens")?.get("id_token")?.as_str()?.to_string();
            let payload = tok.split('.').nth(1)?;
            let raw = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload.trim_end_matches('=')).ok()?;
            let c: serde_json::Value = serde_json::from_slice(&raw).ok()?;
            let plan = c.get("https://api.openai.com/auth").and_then(|a| s(a, "chatgpt_plan_type"));
            (s(&c, "email")?, plan)
        }
        // Login berkas agy (akun terpisah) mencatat emailnya sendiri; login sistem lewat keyring memakai google_accounts.json.
        _ => (read(base.join("antigravity-cli/antigravity-oauth-token")).and_then(|v| s(&v, "id_token_email")).or_else(|| s(&read(base.join("google_accounts.json"))?, "active"))?, None),
    };
    Some(match plan {
        Some(p) => format!("{email} · {p}"),
        None => email,
    })
}

/// Variabel lingkungan untuk akun aktif `cfg` (kosong = login sistem). Menyiapkan foldernya bila perlu.
pub fn active_env(def: &AgentDef, cfg: &AgentConfig, acp_root: &Path) -> Result<Vec<(String, String)>, String> {
    let Some(acc) = cfg.active() else { return Ok(vec![]) };
    let dir = account_dir(acp_root, def, &acc.id).ok_or("id akun tidak sah")?;
    prepare_account(def, &dir)?;
    Ok(account_env(def, &dir))
}

/// Perintah login CLI untuk akun `account` (None = login sistem).
pub fn login_launch(def: &AgentDef, account: Option<&str>, acp_root: &Path) -> Result<Launch, String> {
    let program = find_cli(def).ok_or_else(|| format!("CLI `{}` tidak ditemukan", def.cli))?;
    let env_set = match account {
        None => vec![],
        Some(id) => {
            let dir = account_dir(acp_root, def, id).ok_or("id akun tidak sah")?;
            prepare_account(def, &dir)?;
            account_env(def, &dir)
        }
    };
    Ok(Launch { program, args: def.login_args.iter().map(|s| s.to_string()).collect(), env_remove: def.strip_env.iter().map(|s| s.to_string()).collect(), env_set })
}

/// Galat agent yang berarti kuota/batas pemakaian langganan habis (bukan galat jaringan atau login).
/// Heuristik atas teks galat CLI; sengaja ketat agar tidak menawarkan ganti akun tanpa alasan.
pub fn is_limit_error(msg: &str) -> bool {
    let m = msg.to_lowercase();
    ["usage limit", "rate limit", "rate_limit", "ratelimit", "limit reached", "reached your limit", "hit your limit", "limit exceeded", "quota", "resource_exhausted", "resource exhausted", "too many requests", "429", "credit balance", "out of credits", "weekly limit", "5-hour limit"]
        .iter()
        .any(|k| m.contains(k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn galat_limit_dikenali() {
        assert!(is_limit_error("Claude AI usage limit reached|1764590400"));
        assert!(is_limit_error("You've hit your usage limit. Upgrade to Pro"));
        assert!(is_limit_error("429 Too Many Requests"));
        assert!(is_limit_error("RESOURCE_EXHAUSTED: Quota exceeded"));
        assert!(!is_limit_error("proses agent berhenti: koneksi terputus"));
        assert!(!is_limit_error("Perlu login: jalankan claude auth login"));
    }

    #[test]
    fn akun_terpisah_env_dan_hapus_aman() {
        let root = std::env::temp_dir().join(format!("zandor-acp-acc-{}", std::process::id()));
        let def = &AGENTS[0];
        assert!(account_dir(&root, def, "../x").is_none());
        let dir = account_dir(&root, def, "kerja").unwrap();
        let mut cfg = AgentConfig { accounts: vec![AgentAccount { id: "kerja".into(), label: "Kerja".into() }], ..Default::default() };
        assert!(active_env(def, &cfg, &root).unwrap().is_empty());
        cfg.active_account = Some("kerja".into());
        let env = active_env(def, &cfg, &root).unwrap();
        assert_eq!(env[0], ("CLAUDE_CONFIG_DIR".to_string(), dir.display().to_string()));
        assert!(dir.is_dir());
        assert_eq!(signed_in(def, Some(&dir)), Some(false));
        std::fs::write(dir.join(".credentials.json"), "{}").unwrap();
        assert_eq!(signed_in(def, Some(&dir)), Some(true));
        // Akun yang dihapus dari daftar jatuh ke login sistem.
        cfg.accounts.clear();
        assert!(active_env(def, &cfg, &root).unwrap().is_empty());
        remove_account_dir(def, &dir).unwrap();
        assert!(!dir.exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn hapus_akun_tidak_menyentuh_target_tautan() {
        let root = std::env::temp_dir().join(format!("zandor-acp-link-{}", std::process::id()));
        let target = root.join("target-skills");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("a.md"), "x").unwrap();
        let dir = root.join("acc");
        std::fs::create_dir_all(&dir).unwrap();
        if link_dir(&target, &dir.join("skills")).is_ok() {
            remove_account_dir(&AGENTS[0], &dir).unwrap();
            assert!(target.join("a.md").is_file());
            assert!(!dir.exists());
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn id_provider_unik_dan_terdeteksi() {
        for a in &AGENTS {
            assert!(a.provider_id.starts_with("acp-"));
            assert!(is_acp_provider(a.provider_id));
            assert_eq!(by_id(a.id).unwrap().provider_id, a.provider_id);
        }
        assert!(!is_acp_provider("anthropic"));
        assert!(!is_acp_provider("opencode"));
    }

    #[test]
    fn konfigurasi_bawaan_mati_dan_bertahan() {
        let dir = std::env::temp_dir().join(format!("zandor-acp-cfg-{}", std::process::id()));
        let p = dir.join("agents.json");
        let mut c = AgentsConfig::load(&p);
        assert!(!c.get("claude").enabled);
        c.agents.insert("claude".into(), AgentConfig { enabled: true, ..Default::default() });
        c.save(&p).unwrap();
        assert!(AgentsConfig::load(&p).get("claude").enabled);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn perintah_kustom_tidak_ada() {
        let cfg = AgentConfig { enabled: true, command: Some("zandor-tidak-ada-xyz".into()), ..Default::default() };
        assert_eq!(resolve(&AGENTS[0], &cfg, Path::new(".")), Err(Missing::Command("zandor-tidak-ada-xyz".into())));
    }

    #[test]
    fn adaptor_terpasang_dikenali() {
        let tools = std::env::temp_dir().join(format!("zandor-acp-tools-{}", std::process::id()));
        let def = &AGENTS[1];
        assert!(adapter_script(&tools, def).is_none());
        let (pkg, _, script) = def.adapter.unwrap();
        let p = adapter_dir(&tools, def).unwrap().join("node_modules").join(pkg).join(script);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "").unwrap();
        assert_eq!(adapter_script(&tools, def), Some(p));
        let _ = std::fs::remove_dir_all(tools);
    }
}
