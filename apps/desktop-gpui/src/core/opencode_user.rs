//! Provider dari konfigurasi OpenCode milik pengguna (`~/.config/opencode/opencode.json` dan `opencode.jsonc`).
//!
//! Engine Zandor berjalan terisolasi (XDG_* sendiri), jadi konfigurasi OpenCode CLI pengguna tidak terbaca. Di sini
//! hanya bagian `provider` yang diambil (plugin, MCP, izin, dan lainnya tidak), lalu digabung ke konfigurasi engine
//! dengan provider buatan Zandor tetap menang bila id-nya sama.
//!
//! Isi konfigurasi engine tidak boleh memuat nilai secret: `options.apiKey` berupa teks langsung dipindah ke variabel
//! lingkungan proses engine dan diganti rujukan `{env:...}`.
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// Awalan variabel lingkungan untuk kunci API dari konfigurasi pengguna.
const ENV_PREFIX: &str = "ZANDOR_OCU_KEY_";

#[derive(Debug, Default, PartialEq)]
pub struct UserProviders {
    /// Isi `provider` gabungan (id → definisi), kunci API sudah berupa rujukan env.
    pub section: Map<String, Value>,
    /// Pasangan env (nama, nilai) untuk kunci API yang dipindahkan.
    pub env: Vec<(String, String)>,
}

/// Folder konfigurasi OpenCode pengguna: `$XDG_CONFIG_HOME/opencode` atau `~/.config/opencode`.
pub fn config_dir() -> Option<PathBuf> {
    if let Some(x) = std::env::var_os("XDG_CONFIG_HOME").filter(|x| !x.is_empty()) {
        return Some(PathBuf::from(x).join("opencode"));
    }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(home).join(".config").join("opencode"))
}

/// Hapus komentar `//` dan `/* */` serta koma sebelum `}`/`]` (JSONC), tanpa menyentuh isi string.
pub fn strip_jsonc(text: &str) -> String {
    let b: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut in_str = false;
    while i < b.len() {
        let c = b[i];
        if in_str {
            out.push(c);
            if c == '\\' && i + 1 < b.len() {
                out.push(b[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match c {
            '"' => {
                in_str = true;
                out.push(c);
                i += 1;
            }
            '/' if b.get(i + 1) == Some(&'/') => {
                while i < b.len() && b[i] != '\n' {
                    i += 1;
                }
            }
            '/' if b.get(i + 1) == Some(&'*') => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == '*' && b[i + 1] == '/') {
                    i += 1;
                }
                i += 2;
            }
            ',' => {
                // Koma gantung: lewati bila karakter bermakna berikutnya penutup.
                let mut j = i + 1;
                while j < b.len() && b[j].is_whitespace() {
                    j += 1;
                }
                if !matches!(b.get(j), Some('}') | Some(']')) {
                    out.push(c);
                }
                i += 1;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

/// Baca provider dari `opencode.json` lalu `opencode.jsonc` di `dir` (yang belakangan menimpa id yang sama).
/// Berkas rusak/tidak ada dilewati.
pub fn load(dir: &Path) -> UserProviders {
    let mut section = Map::new();
    for name in ["opencode.json", "opencode.jsonc"] {
        let Ok(text) = std::fs::read_to_string(dir.join(name)) else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&strip_jsonc(&text)) else { continue };
        if let Some(p) = v.get("provider").and_then(Value::as_object) {
            for (k, def) in p {
                if def.is_object() {
                    section.insert(k.clone(), def.clone());
                }
            }
        }
    }
    let mut env = vec![];
    for (n, (_, def)) in section.iter_mut().enumerate() {
        let Some(opts) = def.get_mut("options").and_then(Value::as_object_mut) else { continue };
        let Some(key) = opts.get("apiKey").and_then(Value::as_str).map(str::to_string) else { continue };
        // Rujukan `{env:...}`/`{file:...}` dibiarkan: bukan nilai secret.
        if key.is_empty() || key.starts_with('{') {
            continue;
        }
        let name = format!("{ENV_PREFIX}{n}");
        opts.insert("apiKey".into(), Value::String(format!("{{env:{name}}}")));
        env.push((name, key));
    }
    UserProviders { section, env }
}

/// Gabungkan provider pengguna ke isi `OPENCODE_CONFIG_CONTENT`; provider buatan Zandor menang bila id-nya sama.
pub fn merge_into(content: &str, user: &UserProviders) -> String {
    if user.section.is_empty() {
        return content.to_string();
    }
    let Ok(mut cfg) = serde_json::from_str::<Value>(content) else { return content.to_string() };
    let mut merged = user.section.clone();
    if let Some(own) = cfg.get("provider").and_then(Value::as_object) {
        for (k, v) in own {
            merged.insert(k.clone(), v.clone());
        }
    }
    cfg["provider"] = Value::Object(merged);
    cfg.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jsonc_dibersihkan() {
        let t = "{\n // komentar\n \"a\": \"http://x//y\", /* blok */ \"b\": [1, 2,],\n}";
        let v: Value = serde_json::from_str(&strip_jsonc(t)).unwrap();
        assert_eq!(v["a"], "http://x//y");
        assert_eq!(v["b"], serde_json::json!([1, 2]));
    }

    #[test]
    fn provider_pengguna_digabung_tanpa_secret() {
        let dir = std::env::temp_dir().join(format!("zandor-ocu-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("opencode.json"), r#"{"plugin":["x"],"provider":{"a":{"options":{"apiKey":"rahasia","baseURL":"http://a"},"models":{"m1":{}}},"b":{"options":{"apiKey":"{env:B_KEY}"}}}}"#).unwrap();
        std::fs::write(dir.join("opencode.jsonc"), "{\n // lokal\n \"provider\": { \"c\": { \"models\": { \"m\": {}, }, }, },\n}").unwrap();
        let u = load(&dir);
        assert_eq!(u.section.len(), 3);
        let key = u.section["a"]["options"]["apiKey"].as_str().unwrap();
        assert!(key.starts_with("{env:ZANDOR_OCU_KEY_"), "{key}");
        assert_eq!(u.env.len(), 1);
        assert_eq!(u.env[0].1, "rahasia");
        assert_eq!(u.section["b"]["options"]["apiKey"], "{env:B_KEY}");
        let content = r#"{"provider":{"a":{"name":"punya Zandor"}},"plugins":[]}"#;
        let merged: Value = serde_json::from_str(&merge_into(content, &u)).unwrap();
        assert_eq!(merged["provider"]["a"]["name"], "punya Zandor", "provider Zandor menang");
        assert!(merged["provider"]["c"].is_object());
        assert!(!merge_into(content, &u).contains("rahasia"), "isi konfigurasi tanpa secret");
        assert!(merged.get("plugin").is_none(), "plugin pengguna tidak ikut");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
