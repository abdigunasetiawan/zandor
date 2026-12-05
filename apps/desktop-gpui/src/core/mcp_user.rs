//! Server MCP milik pengguna ("Plugins" di baki composer), disimpan di `<app_data>/mcp-servers.json`.
//! Server yang aktif digabung ke konfigurasi engine (bagian `mcp`) dan ke daftar server MCP agent ACP. Engine membaca
//! konfigurasinya saat mulai, jadi perubahan berlaku setelah engine dimulai ulang.
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub const FILE: &str = "mcp-servers.json";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct McpServer {
    pub name: String,
    /// Server lokal: perintah + argumen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<String>,
    /// Server jarak jauh (HTTP).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default = "yes")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}

#[derive(Default, Serialize, Deserialize)]
struct FileShape {
    #[serde(default)]
    servers: Vec<McpServer>,
}

pub fn path(data: &Path) -> PathBuf {
    data.join(FILE)
}

/// Nama valid: huruf/angka/`-`/`_`, bukan `zandor` (dipakai server bawaan), dan punya perintah atau URL.
pub fn valid(s: &McpServer) -> bool {
    !s.name.is_empty()
        && !s.name.eq_ignore_ascii_case(super::acp::zandor::MCP_NAME)
        && s.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && (!s.command.is_empty() || s.url.as_deref().is_some_and(|u| u.starts_with("http://") || u.starts_with("https://")))
}

pub fn parse(text: &str) -> Vec<McpServer> {
    serde_json::from_str::<FileShape>(text).map(|f| f.servers).unwrap_or_default()
}

pub fn load(data: &Path) -> Vec<McpServer> {
    std::fs::read_to_string(path(data)).map(|t| parse(&t)).unwrap_or_default()
}

pub fn save(data: &Path, servers: &[McpServer]) -> Result<(), String> {
    let text = serde_json::to_string_pretty(&FileShape { servers: servers.to_vec() }).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
    std::fs::write(path(data), text).map_err(|e| e.to_string())
}

/// Pastikan berkas ada (untuk dibuka di Dokumen); berisi daftar kosong bila baru.
pub fn ensure_file(data: &Path) -> Result<PathBuf, String> {
    let p = path(data);
    if !p.exists() {
        save(data, &[])?;
    }
    Ok(p)
}

/// Bagian `mcp` konfigurasi engine untuk server aktif yang valid.
pub fn engine_section(servers: &[McpServer]) -> Map<String, Value> {
    let mut m = Map::new();
    for s in servers.iter().filter(|s| s.enabled && valid(s)) {
        let v = match &s.url {
            Some(u) if s.command.is_empty() => json!({ "type": "remote", "url": u, "enabled": true }),
            _ => json!({ "type": "local", "command": s.command, "enabled": true }),
        };
        m.insert(s.name.clone(), v);
    }
    m
}

/// Server untuk `session/new` ACP (format ACP: stdio `command`+`args`, atau `http`).
pub fn acp_servers(servers: &[McpServer]) -> Vec<Value> {
    servers
        .iter()
        .filter(|s| s.enabled && valid(s))
        .map(|s| match (&s.url, s.command.split_first()) {
            (_, Some((cmd, args))) => json!({ "name": s.name, "command": cmd, "args": args, "env": [] }),
            (Some(u), None) => json!({ "type": "http", "name": s.name, "url": u, "headers": [] }),
            (None, None) => Value::Null,
        })
        .filter(|v| !v.is_null())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn urai_dan_bagian_engine() {
        let t = r#"{"servers":[
            {"name":"fs","command":["npx","-y","@mcp/fs","."]},
            {"name":"web","url":"https://x.example/mcp","enabled":false},
            {"name":"zandor","command":["a"]},
            {"name":"bad name","command":["a"]}
        ]}"#;
        let v = parse(t);
        assert_eq!(v.len(), 4);
        assert!(v[0].enabled);
        let m = engine_section(&v);
        assert_eq!(m.len(), 1);
        assert_eq!(m["fs"]["type"], "local");
        let a = acp_servers(&v);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0]["command"], "npx");
        assert_eq!(parse("rusak").len(), 0);
    }
    #[test]
    fn simpan_dan_muat() {
        let d = std::env::temp_dir().join(format!("zmcp-{}", std::process::id()));
        let s = vec![McpServer { name: "web".into(), url: Some("https://a/b".into()), enabled: true, ..Default::default() }];
        save(&d, &s).unwrap();
        assert_eq!(load(&d), s);
        let _ = std::fs::remove_dir_all(&d);
    }
}
