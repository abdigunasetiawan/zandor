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
    /// Id agent di ACP Registry yang punya biner resmi per platform (dipasang Zandor bila CLI pengguna tidak ada).
    pub registry_id: Option<&'static str>,
    /// Metode `authenticate` ACP untuk login lewat biner registry (bukan lewat CLI).
    pub acp_login: Option<&'static str>,
    /// Awalan paket npm platform yang membawa CLI resmi di dalam adaptor (mis. `@openai/codex-`) dan nama programnya.
    pub bundled_cli: Option<(&'static str, &'static str)>,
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
        registry_id: None,
        acp_login: None,
        bundled_cli: Some(("@anthropic-ai/claude-agent-sdk-", "claude")),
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
        registry_id: None,
        acp_login: None,
        bundled_cli: Some(("@openai/codex-", "codex")),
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
        // Kedua: penanda login biner ACP resmi (ditulis Zandor setelah `authenticate` berhasil, lihat `mark_acp_login`).
        signed_in_files: &["antigravity-cli/antigravity-oauth-token", ACP_SETTINGS],
        // agy menyimpan login Google di SATU entri keyring OS untuk semua profil, kecuali ia mengira berjalan lewat
        // SSH; dengan ini login tiap akun disimpan sebagai berkas di GEMINI_HOME-nya (pola yang sama dengan T3 Code).
        account_env: &[("AGY_ACP_FORCE_FILE_STORAGE", "1"), ("SSH_CONNECTION", "127.0.0.1 0 127.0.0.1 0"), ("AGY_CLI_DISABLE_AUTO_UPDATE", "true")],
        profile_home: true,
        // Server ACP resmi Google (`agy_acp_server`): tidak butuh CLI agy; login Google lewat `authenticate`.
        registry_id: Some("antigravity-acp"),
        acp_login: Some("oauth-personal"),
        bundled_cli: None,
    },
];

/// Pengaturan server ACP Antigravity (relatif ke home `.gemini`); `auth.type` di sini membuat server memakai login
/// tersimpan tanpa panggilan `authenticate`.
pub const ACP_SETTINGS: &str = "antigravity-acp/settings.json";

/// Semua agent: tiga agent bawaan lalu agent katalog yang terpasang (P3).
pub fn all() -> Vec<&'static AgentDef> {
    AGENTS.iter().chain(super::catalog::agents()).collect()
}

pub fn by_id(id: &str) -> Option<&'static AgentDef> {
    AGENTS.iter().find(|a| a.id == id).or_else(|| super::catalog::agents().into_iter().find(|a| a.id == id))
}

pub fn by_provider(provider_id: &str) -> Option<&'static AgentDef> {
    AGENTS.iter().find(|a| a.provider_id == provider_id).or_else(|| super::catalog::agents().into_iter().find(|a| a.provider_id == provider_id))
}

/// Agent mendukung akun terpisah (folder home sendiri). Agent katalog belum: home-nya tidak diketahui Zandor.
pub fn supports_accounts(def: &AgentDef) -> bool {
    !def.home_env.is_empty()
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
    /// Adaptor npm belum dipasang. `npm` = bisa dipasang (npm ada atau Zandor bisa memasang Node.js sendiri).
    Adapter { npm: bool },
    /// Program agent resmi belum dipasang; Zandor bisa memasangnya dari ACP Registry.
    Agent,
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

/// Biner CLI resmi agent milik pengguna (PATH lalu lokasi pemasangan bawaan).
pub fn find_cli(def: &AgentDef) -> Option<PathBuf> {
    if def.cli.is_empty() {
        return None;
    }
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

/// Cari berkas `name` di bawah `dir` sampai kedalaman `depth`.
fn find_file(dir: &Path, name: &str, depth: usize) -> Option<PathBuf> {
    let p = dir.join(name);
    if p.is_file() {
        return Some(p);
    }
    if depth == 0 {
        return None;
    }
    std::fs::read_dir(dir).ok()?.flatten().filter(|e| e.path().is_dir()).find_map(|e| find_file(&e.path(), name, depth - 1))
}

/// CLI resmi yang ikut terpasang di dalam adaptor (paket platform npm, mis. `@openai/codex-win32-x64/.../codex.exe`).
pub fn bundled_cli(def: &AgentDef, tools: &Path) -> Option<PathBuf> {
    let (prefix, bin) = def.bundled_cli?;
    let (scope, stem) = prefix.split_once('/')?;
    let base = adapter_dir(tools, def)?.join("node_modules").join(scope);
    let name = if cfg!(windows) { format!("{bin}.exe") } else { bin.to_string() };
    std::fs::read_dir(&base).ok()?.flatten().filter(|e| e.file_name().to_str().is_some_and(|n| n.starts_with(stem) && n.len() > stem.len())).find_map(|e| find_file(&e.path(), &name, 4))
}

/// `node` untuk adaptor: milik pengguna, lalu Node.js portabel milik Zandor.
pub fn find_node(tools: &Path) -> Option<PathBuf> {
    which("node").or_else(|| super::install::zandor_node(tools))
}

/// Cara login agent: CLI pengguna → CLI bawaan adaptor → biner registry (login lewat ACP `authenticate`).
pub enum LoginVia {
    Cli(PathBuf),
    Acp { program: PathBuf, args: Vec<String>, method: &'static str },
}

pub fn login_via(def: &AgentDef, tools: &Path) -> Option<LoginVia> {
    if let Some(p) = find_cli(def).or_else(|| bundled_cli(def, tools)) {
        return Some(LoginVia::Cli(p));
    }
    let method = def.acp_login?;
    let (program, args) = super::install::installed_binary(def.id, tools)?;
    Some(LoginVia::Acp { program, args, method })
}

/// Program yang dipakai untuk login (untuk tampilan "bisa masuk"). None = belum ada yang terpasang.
pub fn login_program(def: &AgentDef, tools: &Path) -> Option<PathBuf> {
    match login_via(def, tools)? {
        LoginVia::Cli(p) => Some(p),
        LoginVia::Acp { program, .. } => Some(program),
    }
}

/// Zandor bisa memasang program agent ini sendiri (biner registry atau adaptor + Node.js portabel).
pub fn installable(def: &AgentDef) -> bool {
    match def.adapter {
        Some(_) => which("npm").is_some() || super::install::node_installable(),
        None => def.registry_id.is_some() && super::install::platform().is_some(),
    }
}

/// Tentukan cara menjalankan agent. `tools` = folder program milik Zandor.
/// Urutan: perintah kustom → CLI/adaptor milik pengguna → program yang dipasang Zandor.
pub fn resolve(def: &AgentDef, cfg: &AgentConfig, tools: &Path) -> Result<Launch, Missing> {
    let env_remove: Vec<String> = def.strip_env.iter().map(|s| s.to_string()).collect();
    if let Some(cmd) = cfg.command.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
        let program = which(cmd).ok_or_else(|| Missing::Command(cmd.to_string()))?;
        return Ok(Launch { program, args: cfg.args.clone(), env_remove, env_set: vec![] });
    }
    match def.adapter {
        None => {
            if let Some(program) = find_cli(def) {
                return Ok(Launch { program, args: def.native_args.iter().map(|s| s.to_string()).collect(), env_remove, env_set: vec![] });
            }
            if let Some((program, args, env_set)) = super::install::installed_launch(def.id, tools) {
                return Ok(Launch { program, args, env_remove, env_set });
            }
            Err(if installable(def) { Missing::Agent } else { Missing::Cli })
        }
        Some((pkg, ..)) => {
            // Adaptor membawa CLI resminya sendiri (paket platform npm), jadi CLI pengguna tidak wajib; login
            // tersimpan CLI pengguna (mis. `~/.claude`) tetap terbaca karena foldernya sama.
            let Some(script) = adapter_script(tools, def) else {
                // Adaptor global yang dipasang pengguna sendiri (`npm i -g ...`).
                let bin = pkg.rsplit('/').next().unwrap_or(pkg);
                if let Some(program) = which(bin) {
                    return Ok(Launch { program, args: vec![], env_remove, env_set: vec![] });
                }
                return Err(Missing::Adapter { npm: installable(def) });
            };
            let node = find_node(tools).ok_or(Missing::Node)?;
            Ok(Launch { program: node, args: vec![script.display().to_string()], env_remove, env_set: vec![] })
        }
    }
}

/// Perintah npm: milik pengguna, atau npm di dalam Node.js portabel Zandor (dipasang bila perlu).
pub(crate) fn npm_launch(tools: &Path, key: &str) -> Result<Launch, String> {
    if let Some(npm) = which("npm") {
        return Ok(Launch { program: npm, ..Default::default() });
    }
    let node = super::install::ensure_node(tools, key)?;
    let cli = super::install::zandor_npm_cli(tools).ok_or("npm tidak ditemukan di Node.js milik Zandor")?;
    // npm memanggil `node` lewat PATH untuk skrip pemasangan paket: folder Node.js Zandor didahulukan.
    let dir = node.parent().map(|d| d.display().to_string()).unwrap_or_default();
    let path = std::env::var("PATH").unwrap_or_default();
    let sep = if cfg!(windows) { ";" } else { ":" };
    Ok(Launch { program: node, args: vec![cli.display().to_string()], env_remove: vec![], env_set: vec![("PATH".into(), format!("{dir}{sep}{path}"))] })
}

/// Pasang program agent ke folder milik Zandor. Memblokir; panggil dari latar.
/// - Agent biner registry (Antigravity): unduh arsip resmi + verifikasi sha256.
/// - Agent adaptor npm (Claude, Codex): pasang adaptor (versi dikunci); Node.js portabel dipasang bila tidak ada.
pub fn install(def: &AgentDef, tools: &Path) -> Result<(), String> {
    let r = match (def.adapter, def.registry_id) {
        // Agent katalog: pasang ulang/perbarui dari entri registry terakhir.
        (None, Some(reg)) if super::catalog::is_catalog(def.id) => {
            let entry = super::catalog::cached(tools).into_iter().find(|e| e.reg_id == reg).ok_or_else(|| format!("{} tidak ada lagi di ACP Registry", def.name));
            entry.and_then(|e| super::catalog::install(&e, tools).map(|_| ()))
        }
        (None, Some(reg)) => super::install::install_binary(def.id, reg, tools).map(|_| ()),
        (Some(_), _) => install_adapter(def, tools),
        (None, None) => Err("agent ini tidak bisa dipasang otomatis".into()),
    };
    super::install::done(def.id);
    r
}

/// Pasang adaptor npm ke folder milik Zandor (versi dikunci). Memblokir; panggil dari latar.
pub fn install_adapter(def: &AgentDef, tools: &Path) -> Result<(), String> {
    let (pkg, ver, _) = def.adapter.ok_or("agent ini tidak memakai adaptor")?;
    let dir = adapter_dir(tools, def).ok_or("folder adaptor tidak diketahui")?;
    if adapter_script(tools, def).is_some() {
        // Adaptor sudah ada; yang kurang hanya Node.js.
        if find_node(tools).is_none() {
            super::install::ensure_node(tools, def.id)?;
        }
        return Ok(());
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut launch = npm_launch(tools, def.id)?;
    launch.args.extend(["install".into(), "--no-audit".into(), "--no-fund".into(), "--omit=dev".into(), "--prefix".into(), dir.display().to_string(), format!("{pkg}@{ver}")]);
    super::install::note(def.id, &format!("Memasang adaptor {} lewat npm…", def.name));
    let mut cmd = super::rpc::command(&launch);
    cmd.current_dir(&dir);
    let out = cmd.output().map_err(|e| format!("gagal menjalankan npm: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let last: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).rev().take(4).collect();
        return Err(format!("npm gagal: {}", last.into_iter().rev().collect::<Vec<_>>().join(" | ")));
    }
    if adapter_script(tools, def).is_none() {
        return Err("npm selesai, tetapi berkas adaptor tidak ditemukan".into());
    }
    // npm tanpa PATH Node.js: adaptor terpasang tetapi belum bisa jalan.
    if find_node(tools).is_none() {
        super::install::ensure_node(tools, def.id)?;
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
        "antigravity" => (read(base.join("antigravity-cli/antigravity-oauth-token")).and_then(|v| s(&v, "id_token_email")).or_else(|| s(&read(base.join("google_accounts.json"))?, "active"))?, None),
        _ => return None,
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

/// Rencana login: perintah yang dijalankan, metode `authenticate` ACP (bila login lewat biner registry), dan folder
/// home `.gemini`/CLI yang ditandai setelah login ACP berhasil.
pub struct LoginPlan {
    pub launch: Launch,
    pub acp_method: Option<&'static str>,
    pub home: Option<PathBuf>,
}

/// Perintah login untuk akun `account` (None = login sistem).
pub fn login_launch(def: &AgentDef, account: Option<&str>, acp_root: &Path, tools: &Path) -> Result<LoginPlan, String> {
    let via = login_via(def, tools).ok_or_else(|| format!("Program {} belum terpasang. Pasang dulu dari Pengaturan.", def.name))?;
    if account.is_some() && !supports_accounts(def) {
        return Err(format!("{} belum mendukung akun terpisah", def.name));
    }
    let (env_set, dir) = match account {
        None => (vec![], None),
        Some(id) => {
            let dir = account_dir(acp_root, def, id).ok_or("id akun tidak sah")?;
            prepare_account(def, &dir)?;
            (account_env(def, &dir), Some(dir))
        }
    };
    let env_remove = def.strip_env.iter().map(|s| s.to_string()).collect();
    Ok(match via {
        LoginVia::Cli(program) => LoginPlan { launch: Launch { program, args: def.login_args.iter().map(|s| s.to_string()).collect(), env_remove, env_set }, acp_method: None, home: None },
        LoginVia::Acp { program, args, method } => {
            // Penanda login hanya untuk server ACP yang memakainya (Antigravity); agent katalog menyimpan loginnya sendiri.
            let home = match &dir {
                _ if !def.signed_in_files.contains(&ACP_SETTINGS) => None,
                Some(d) => Some(cli_home(def, d)),
                None => default_home(def),
            };
            LoginPlan { launch: Launch { program, args, env_remove, env_set }, acp_method: Some(method), home }
        }
    })
}

/// Tandai login biner ACP berhasil: `auth.type` di pengaturan server, agar proses berikutnya memakai login tersimpan.
/// Pengaturan lain di berkas itu dipertahankan. Hanya ditulis SETELAH login sukses: dengan `auth.type` tetapi tanpa
/// kredensial, server membuka alur login browser sendiri saat sesi dibuat.
pub fn mark_acp_login(home: &Path, method: &str) -> Result<(), String> {
    let p = home.join(ACP_SETTINGS);
    let mut v: serde_json::Value = std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str(&t).ok()).filter(|v: &serde_json::Value| v.is_object()).unwrap_or_else(|| serde_json::json!({}));
    if !v.get("auth").is_some_and(|a| a.is_object()) {
        v["auth"] = serde_json::json!({});
    }
    v["auth"]["type"] = serde_json::json!(method);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, serde_json::to_string_pretty(&v).unwrap_or_default()).map_err(|e| e.to_string())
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
    fn cli_bawaan_adaptor_ditemukan() {
        let tools = std::env::temp_dir().join(format!("zandor-acp-bundled-{}", std::process::id()));
        let def = by_id("codex").unwrap();
        assert!(bundled_cli(def, &tools).is_none());
        let exe = if cfg!(windows) { "codex.exe" } else { "codex" };
        let nm = adapter_dir(&tools, def).unwrap().join("node_modules").join("@openai");
        // Paket peluncur `codex` (tanpa akhiran platform) tidak dihitung.
        std::fs::create_dir_all(nm.join("codex").join("bin")).unwrap();
        std::fs::write(nm.join("codex").join("bin").join(exe), "").unwrap();
        assert!(bundled_cli(def, &tools).is_none());
        let p = nm.join("codex-win32-x64").join("vendor").join("x86_64-pc-windows-msvc").join("bin").join(exe);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "").unwrap();
        assert_eq!(bundled_cli(def, &tools), Some(p));
        assert!(bundled_cli(by_id("antigravity").unwrap(), &tools).is_none());
        let _ = std::fs::remove_dir_all(tools);
    }

    #[test]
    fn tanda_login_acp_mempertahankan_pengaturan_lain() {
        let home = std::env::temp_dir().join(format!("zandor-acp-mark-{}", std::process::id()));
        let p = home.join(ACP_SETTINGS);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, r#"{"telemetry":{"enabled":false},"auth":{"type":"gemini-api-key","x":1}}"#).unwrap();
        mark_acp_login(&home, "oauth-personal").unwrap();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        assert_eq!(v["auth"]["type"], "oauth-personal");
        assert_eq!(v["auth"]["x"], 1);
        assert_eq!(v["telemetry"]["enabled"], false);
        // Berkas rusak/tidak ada: dibuat baru.
        std::fs::write(&p, "rusak").unwrap();
        mark_acp_login(&home, "oauth-personal").unwrap();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        assert_eq!(v["auth"]["type"], "oauth-personal");
        // Folder akun Antigravity: home CLI = `<akun>/.gemini`; penanda ini membuat akun dianggap sudah masuk.
        let acc = home.join("akun");
        assert_eq!(signed_in(by_id("antigravity").unwrap(), Some(&acc)), Some(false));
        mark_acp_login(&cli_home(by_id("antigravity").unwrap(), &acc), "oauth-personal").unwrap();
        assert_eq!(signed_in(by_id("antigravity").unwrap(), Some(&acc)), Some(true));
        let _ = std::fs::remove_dir_all(home);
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
