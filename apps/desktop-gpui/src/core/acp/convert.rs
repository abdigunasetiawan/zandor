//! Konversi ACP → bentuk pesan Zandor (JSON berbentuk pesan engine opencode, dibaca lagi oleh `types::to_message`/
//! `to_part`). Dengan begitu transkrip agent ACP tampil memakai komponen chat yang sama (langkah tool, diff, rencana).
//! Semua fungsi murni; input dari agent dianggap tidak tepercaya.
use crate::core::types::{ChatMessage, PartKind, PermissionRequest, Role, ToolRef};
use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// ID menaik seperti opencode (`msg_`/`prt_` + 12 heksa waktu·4096+urut + 14 acak), supaya pesan ACP terurut benar
/// bila digabung dengan pesan engine (ChatState mengurutkan menurut id).
pub fn ascending(prefix: &str) -> String {
    static LAST: Mutex<(u64, u64)> = Mutex::new((0, 0));
    static RND: AtomicU64 = AtomicU64::new(0x9e37_79b9_7f4a_7c15);
    let now = crate::core::projects::now_ms() as u64;
    let n = {
        let mut g = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if now > g.0 {
            *g = (now, 0);
        } else {
            g.1 += 1;
        }
        g.0 * 0x1000 + (g.1 & 0xfff)
    };
    const B62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let mut x = RND.fetch_add(0x9e37_79b9_7f4a_7c15, Ordering::Relaxed) ^ n.rotate_left(17);
    let mut tail = String::with_capacity(14);
    for _ in 0..14 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        tail.push(B62[(x % 62) as usize] as char);
    }
    format!("{prefix}_{:012x}{tail}", n & 0xffff_ffff_ffff)
}

fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(String::from).filter(|x| !x.is_empty())
}

/// Info pesan berbentuk engine.
pub fn message_info(id: &str, sid: &str, role: Role, created: f64, parent: Option<&str>, provider: Option<&str>, model: Option<&str>) -> Value {
    let mut v = json!({ "id": id, "sessionID": sid, "role": if role == Role::User { "user" } else { "assistant" }, "time": { "created": created } });
    if let Some(p) = parent {
        v["parentID"] = json!(p);
    }
    if let Some(p) = provider {
        v["providerID"] = json!(p);
    }
    if let Some(m) = model {
        v["modelID"] = json!(m);
    }
    v
}

pub fn text_part(id: &str, mid: &str, sid: &str, kind: &str, text: &str, synthetic: bool) -> Value {
    let mut p = json!({ "id": id, "messageID": mid, "sessionID": sid, "type": kind, "text": text });
    if synthetic {
        p["synthetic"] = json!(true);
    }
    p
}

/// Token dari `usage` balasan `session/prompt` (ACP: inputTokens, outputTokens, cachedReadTokens, cachedWriteTokens,
/// thoughtTokens, totalTokens; juga mengenali alias umum seperti cachedInputTokens / cacheReadInputTokens).
/// `input` tetap memuat semua token masuk termasuk cache agar ukuran konteks (`context_policy`/composer) tidak berubah.
/// Objek `cache.{read,write}` hanya disertakan apabila salah satu field cache benar-benar ADA pada `usage`, sehingga
/// pemanggil dapat membedakan "agent melaporkan cache = 0" vs "agent tidak melaporkan rincian cache".
pub fn tokens_from_usage(u: &Value) -> Option<Value> {
    let opt = |keys: &[&str]| -> Option<f64> {
        keys.iter().find_map(|k| u.get(*k).and_then(Value::as_f64).filter(|x| x.is_finite() && *x >= 0.))
    };
    let cr_opt = opt(&["cachedReadTokens", "cachedInputTokens", "cacheReadInputTokens", "cached_read_tokens", "cached_input_tokens", "cache_read_input_tokens"]);
    let cw_opt = opt(&["cachedWriteTokens", "cacheWriteInputTokens", "cacheCreationInputTokens", "cached_write_tokens", "cache_write_input_tokens", "cache_creation_input_tokens"]);
    let has_cache = cr_opt.is_some() || cw_opt.is_some();
    let cache_read = cr_opt.unwrap_or(0.);
    let cache_write = cw_opt.unwrap_or(0.);
    let input = opt(&["inputTokens", "input_tokens"]).unwrap_or(0.) + cache_read + cache_write;
    let output = opt(&["outputTokens", "output_tokens"]).unwrap_or(0.);
    let reasoning = opt(&["thoughtTokens", "reasoningOutputTokens", "thought_tokens", "reasoning_output_tokens"]).unwrap_or(0.);
    if input == 0. && output == 0. {
        return None;
    }
    let total = opt(&["totalTokens", "total_tokens"]).unwrap_or(input + output + reasoning);
    let mut out = json!({
        "input": input,
        "output": output,
        "reasoning": reasoning,
        "total": total,
    });
    if has_cache {
        out["cache"] = json!({ "read": cache_read, "write": cache_write });
    }
    Some(out)
}

/// Nama tool Zandor untuk `kind` ACP (read, edit, delete, move, search, execute, think, fetch, switch_mode, other).
/// Nama dasar tool Zandor dari nama/judul tool MCP agent: `mcp__zandor__job_start` (Claude), `mcp_zandor_job_start`
/// (Antigravity), `zandor.job_start` / `zandor/job_start` (Codex), atau nama polos.
pub fn zandor_tool(name: &str) -> Option<&'static str> {
    // Judul bisa berupa "Tool: zandor/job_start" atau "Run mcp_zandor_job_start": coba tiap kata.
    name.split(|c: char| c.is_whitespace() || c == '(' || c == ')').filter(|w| !w.is_empty()).find_map(|w| {
        let w = w.trim_end_matches(':');
        // Nama polos berawalan khas `zandor_` (mis. judul Antigravity "MCP Tool zandor_suggest_project") juga dikenali;
        // nama generik seperti `job_start` tanpa awalan server tetap ditolak (bisa milik server lain).
        if let Some(t) = super::zandor::TOOL_NAMES.iter().find(|t| t.starts_with("zandor_") && **t == w) {
            return Some(*t);
        }
        let base = ["mcp__zandor__", "mcp_zandor_", "zandor__", "zandor/", "zandor.", "zandor:"].iter().find_map(|p| w.strip_prefix(p))?;
        super::zandor::TOOL_NAMES.iter().find(|t| **t == base).copied()
    })
}

fn tool_name(kind: &str, raw: &Value) -> &'static str {
    match kind {
        "read" => "read",
        "edit" | "delete" | "move" => "edit",
        "execute" => "bash",
        "search" => {
            if raw.get("pattern").is_some() && raw.get("path").is_none() && raw.get("glob").is_none() && s(raw, "pattern").is_some_and(|p| p.contains('*')) {
                "glob"
            } else {
                "grep"
            }
        }
        "fetch" => {
            if raw.get("url").is_none() && raw.get("query").is_some() {
                "websearch"
            } else {
                "webfetch"
            }
        }
        "think" => "task",
        _ => "tool",
    }
}

fn status_of(st: &str) -> Option<&'static str> {
    Some(match st {
        "pending" => "pending",
        "in_progress" => "running",
        "completed" => "completed",
        "failed" => "error",
        _ => return None,
    })
}

/// Teks dari blok konten ACP (`{type:"content", content:{type:"text", text}}` atau blok teks langsung).
fn content_text(c: &Value) -> Option<String> {
    let inner = if c.get("type").and_then(Value::as_str) == Some("content") { c.get("content")? } else { c };
    match inner.get("type").and_then(Value::as_str)? {
        "text" => s(inner, "text"),
        "resource" => inner.get("resource").and_then(|r| s(r, "text")),
        "resource_link" => s(inner, "uri"),
        _ => None,
    }
}

/// Diff unified sederhana (LCS baris, konteks 3). Berkas sangat besar → satu hunk ganti-semua.
pub fn unified_diff(path: &str, old: &str, new: &str) -> (String, u32, u32) {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    // ops: (' ' | '-' | '+', baris)
    let mut ops: Vec<(char, &str)> = vec![];
    if a.len().saturating_mul(b.len()) > 4_000_000 {
        ops.extend(a.iter().map(|l| ('-', *l)));
        ops.extend(b.iter().map(|l| ('+', *l)));
    } else {
        let (n, m) = (a.len(), b.len());
        let mut dp = vec![0u32; (n + 1) * (m + 1)];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                dp[i * (m + 1) + j] = if a[i] == b[j] { dp[(i + 1) * (m + 1) + j + 1] + 1 } else { dp[(i + 1) * (m + 1) + j].max(dp[i * (m + 1) + j + 1]) };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < n || j < m {
            if i < n && j < m && a[i] == b[j] {
                ops.push((' ', a[i]));
                i += 1;
                j += 1;
            } else if j < m && (i == n || dp[i * (m + 1) + j + 1] > dp[(i + 1) * (m + 1) + j]) {
                ops.push(('+', b[j]));
                j += 1;
            } else {
                ops.push(('-', a[i]));
                i += 1;
            }
        }
    }
    let adds = ops.iter().filter(|o| o.0 == '+').count() as u32;
    let dels = ops.iter().filter(|o| o.0 == '-').count() as u32;
    let mut out = format!("Index: {path}\n===================================================================\n--- {path}\n+++ {path}\n");
    const CTX: usize = 3;
    let changed: Vec<usize> = ops.iter().enumerate().filter(|(_, o)| o.0 != ' ').map(|(k, _)| k).collect();
    let mut k = 0;
    while k < changed.len() {
        let start = changed[k].saturating_sub(CTX);
        let mut end = changed[k];
        while k < changed.len() && changed[k] <= end + 2 * CTX {
            end = changed[k];
            k += 1;
        }
        let end = (end + CTX + 1).min(ops.len());
        let old_before = ops[..start].iter().filter(|o| o.0 != '+').count();
        let new_before = ops[..start].iter().filter(|o| o.0 != '-').count();
        let seg = &ops[start..end];
        let ol = seg.iter().filter(|o| o.0 != '+').count();
        let nl = seg.iter().filter(|o| o.0 != '-').count();
        let os = if ol == 0 { old_before } else { old_before + 1 };
        let ns = if nl == 0 { new_before } else { new_before + 1 };
        out.push_str(&format!("@@ -{os},{ol} +{ns},{nl} @@\n"));
        for (c, l) in seg {
            out.push(*c);
            out.push_str(l);
            out.push('\n');
        }
    }
    (out, adds, dels)
}

/// Path berkas dari agent bisa berupa URI `file:///`, `~/...`, atau relatif terhadap folder kerja sesi. Engine (dan
/// tombol "Buka di panel Dokumen") butuh path absolut; tanpa ini berkas tampak "di luar project" padahal ada.
pub fn absolute_path(p: &str, base: &str) -> String {
    let t = p.trim();
    let t = match crate::core::attachments::path_from_file_url(t) {
        Some(x) => x,
        None => t.to_string(),
    };
    // Antigravity menulis path Windows bergaya URI tanpa skema: `/C:/Users/...`.
    let b = t.as_bytes();
    let t = if cfg!(windows) && b.len() >= 4 && (b[0] == b'/' || b[0] == b'\\') && b[1].is_ascii_alphabetic() && b[2] == b':' && (b[3] == b'/' || b[3] == b'\\') { t[1..].to_string() } else { t };
    let path = std::path::Path::new(&t);
    if path.is_absolute() || t.is_empty() {
        return if cfg!(windows) { t.replace('/', "\\") } else { t };
    }
    let expanded = t.strip_prefix("~/").or_else(|| t.strip_prefix("~\\")).and_then(|rest| std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(|h| std::path::PathBuf::from(h).join(rest)));
    let full = match expanded {
        Some(x) => x,
        None if !base.is_empty() => std::path::Path::new(base).join(&t),
        None => return t,
    };
    let s = full.to_string_lossy().to_string();
    if cfg!(windows) { s.replace('/', "\\") } else { s }
}

/// Jadikan path di part tool absolut (input `filePath` dan daftar `metadata.files`).
pub fn resolve_paths(part: &mut Value, base: &str) {
    if let Some(p) = part.pointer("/state/input/filePath").and_then(Value::as_str).map(String::from) {
        part["state"]["input"]["filePath"] = json!(absolute_path(&p, base));
    }
    if let Some(files) = part.pointer_mut("/state/metadata/files").and_then(Value::as_array_mut) {
        for f in files {
            if let Some(p) = f.get("filePath").and_then(Value::as_str).map(String::from) {
                f["filePath"] = json!(absolute_path(&p, base));
            }
        }
    }
}

/// Gabungkan `tool_call` / `tool_call_update` ACP ke part tool berbentuk engine. `part` = part lama (atau baru kosong).
pub fn merge_tool(part: &mut Value, upd: &Value, now: f64) {
    let mut state = part.get("state").cloned().unwrap_or_else(|| json!({ "status": "pending", "input": {}, "time": { "start": now } }));
    let mut meta: Map<String, Value> = state.get("metadata").and_then(Value::as_object).cloned().unwrap_or_default();
    if let Some(k) = s(upd, "kind") {
        meta.insert("acpKind".into(), json!(k));
    }
    let kind = meta.get("acpKind").and_then(Value::as_str).unwrap_or("other").to_string();
    if let Some(raw) = upd.get("rawInput").filter(|r| !r.is_null()) {
        meta.insert("rawInput".into(), raw.clone());
    }
    let raw = meta.get("rawInput").cloned().unwrap_or(Value::Null);
    if let Some(t) = s(upd, "title") {
        state["title"] = json!(t);
    }
    let title = state.get("title").and_then(Value::as_str).unwrap_or("").to_string();

    // ---- input ----
    // Input lama dipertahankan: pembaruan berikutnya (mis. hanya status) tidak membawa konten/diff lagi, dan tanpa ini
    // `filePath` dari diff hilang sehingga kartu tool tidak bisa dibuka setelah selesai.
    let mut input: Map<String, Value> = state.get("input").and_then(Value::as_object).cloned().unwrap_or_default();
    input.extend(raw.as_object().cloned().unwrap_or_default());
    let loc = upd.get("locations").and_then(Value::as_array).and_then(|l| l.first()).and_then(|l| s(l, "path"));
    if let Some(l) = &loc {
        meta.insert("location".into(), json!(l));
    }
    // Nama kunci path berbeda per agent: Claude `file_path`, Codex `path`, Antigravity `TargetFile`/`AbsolutePath`.
    let path = meta.get("location").and_then(Value::as_str).map(String::from).or_else(|| ["file_path", "filePath", "path", "abs_path", "TargetFile", "AbsolutePath", "target_file", "absolute_path"].iter().find_map(|k| s(&raw, k)));
    if let Some(p) = &path {
        input.insert("filePath".into(), json!(p));
    }
    let mut tool = tool_name(&kind, &raw);
    match tool {
        "bash" => {
            let cmd = match raw.get("command") {
                Some(Value::String(c)) => c.clone(),
                Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" "),
                _ => title.clone(),
            };
            input.insert("command".into(), json!(cmd));
            if !title.is_empty() && title != cmd {
                input.insert("description".into(), json!(title));
            }
        }
        "grep" | "glob" => {
            let pat = s(&raw, "pattern").or_else(|| s(&raw, "query")).unwrap_or_else(|| title.clone());
            input.insert("pattern".into(), json!(pat));
        }
        "webfetch" => {
            input.insert("url".into(), json!(s(&raw, "url").unwrap_or_else(|| title.clone())));
        }
        "websearch" => {
            input.insert("query".into(), json!(s(&raw, "query").unwrap_or_else(|| title.clone())));
        }
        "task" => {
            input.insert("description".into(), json!(s(&raw, "description").unwrap_or_else(|| title.clone())));
        }
        _ => {}
    }

    // ---- konten: teks keluaran, diff ----
    if let Some(content) = upd.get("content").and_then(Value::as_array) {
        let mut texts = vec![];
        let mut files = vec![];
        for c in content {
            match c.get("type").and_then(Value::as_str) {
                Some("diff") => {
                    let p = s(c, "path").unwrap_or_default();
                    let old = c.get("oldText").and_then(Value::as_str);
                    let new = c.get("newText").and_then(Value::as_str).unwrap_or("");
                    let (diff, adds, dels) = unified_diff(&p, old.unwrap_or(""), new);
                    files.push(json!({ "filePath": p, "type": if old.is_none() { "add" } else { "update" }, "diff": diff, "additions": adds, "deletions": dels, "newText": new }));
                }
                Some("terminal") => {}
                _ => texts.extend(content_text(c)),
            }
        }
        if !texts.is_empty() {
            state["output"] = json!(texts.join("\n"));
        }
        if files.len() == 1 {
            let f = &files[0];
            input.insert("filePath".into(), f["filePath"].clone());
            if f["type"] == "add" {
                tool = "write";
                input.insert("content".into(), f["newText"].clone());
                meta.insert("exists".into(), json!(false));
            } else {
                meta.insert("diff".into(), f["diff"].clone());
                meta.insert("filediff".into(), json!({ "patch": f["diff"], "additions": f["additions"], "deletions": f["deletions"] }));
            }
        } else if files.len() > 1 {
            tool = "apply_patch";
            meta.insert("files".into(), json!(files.iter().map(|f| json!({ "filePath": f["filePath"], "type": f["type"], "diff": f["diff"], "additions": f["additions"], "deletions": f["deletions"] })).collect::<Vec<_>>()));
        }
    }
    // Keluaran terminal yang dialirkan agent (codex-acp: _meta.terminal_output_delta) bila client tidak memegang terminal.
    if let Some(d) = upd.pointer("/_meta/terminal_output_delta/data").and_then(Value::as_str) {
        let prev = state.get("output").and_then(Value::as_str).unwrap_or("").to_string();
        state["output"] = json!(format!("{prev}{d}"));
    }
    let exit = upd.pointer("/_meta/terminal_exit/exit_code").or_else(|| upd.pointer("/rawOutput/exit_code")).and_then(Value::as_i64);
    if let Some(e) = exit {
        meta.insert("exit".into(), json!(e));
    }
    match upd.get("rawOutput") {
        Some(Value::String(o)) if state.get("output").is_none() => state["output"] = json!(o),
        Some(o @ Value::Object(_)) if state.get("output").is_none() => {
            if let Some(t) = s(o, "output").or_else(|| s(o, "stdout")).or_else(|| s(o, "content")) {
                state["output"] = json!(t);
            }
        }
        _ => {}
    }

    // ---- status ----
    if let Some(st) = s(upd, "status").and_then(|x| status_of(&x)) {
        state["status"] = json!(st);
        if matches!(st, "completed" | "error") {
            state["time"]["end"] = json!(now);
        }
        if st == "error" {
            let why = state.get("output").and_then(Value::as_str).map(String::from).filter(|o| !o.trim().is_empty()).unwrap_or_else(|| if title.is_empty() { "gagal".into() } else { title.clone() });
            state["error"] = json!(why);
        }
    }
    // Part yang sudah bernama "write"/"apply_patch" tetap begitu walau pembaruan berikutnya tanpa konten.
    let prev_tool = part.get("tool").and_then(Value::as_str).unwrap_or("");
    if matches!(prev_tool, "write" | "apply_patch") && tool == "edit" {
        tool = if prev_tool == "write" { "write" } else { "apply_patch" };
    }
    // Tool Zandor (server MCP): nama dasar seperti di OpenCode (`zandor_app`, `job_start`, ...). Dicek apa pun
    // `kind`-nya: Antigravity melabeli tool MCP sebagai `execute`, yang tanpa ini terbaca sebagai bash.
    let named = s(upd, "name").or_else(|| part.get("tool").and_then(Value::as_str).filter(|t| *t != "tool").map(String::from));
    // Untuk kind lain judul hanya dipercaya berpola "MCP Tool …": judul perintah bash yang kebetulan memuat
    // `zandor_browser` tidak boleh ikut lolos izin otomatis.
    let title_ok = tool == "tool" || title.trim_start().starts_with("MCP Tool ");
    // Antigravity menulis "MCP Tool <nama>" tanpa nama server; nama polos seperti `skill_load` dikenali bila cocok
    // dengan daftar tool Zandor (server MCP lain jarang memakai nama yang sama persis).
    let antigravity = title.trim_start().strip_prefix("MCP Tool ").map(str::trim).and_then(|n| super::zandor::TOOL_NAMES.iter().find(|t| **t == n).copied());
    let zandor = named.as_deref().and_then(zandor_tool).or(antigravity).or_else(|| title_ok.then(|| zandor_tool(&title)).flatten());
    if let Some(z) = zandor {
        part["tool"] = json!(z);
    } else if tool == "tool" {
        if let Some(n) = named {
            part["tool"] = json!(n);
        } else {
            part["tool"] = json!("tool");
        }
    } else {
        part["tool"] = json!(tool);
    }
    state["input"] = Value::Object(input);
    state["metadata"] = Value::Object(meta);
    part["state"] = state;
}

/// Izin ACP (`session/request_permission`) → izin Zandor. `permission` mengikuti nama engine agar mode izin
/// otomatis (auto-edit = `edit`, auto-safe memeriksa perintah) berlaku sama.
pub fn permission_request(id: &str, zsid: &str, params: &Value, tool: Option<ToolRef>) -> PermissionRequest {
    let tc = params.get("toolCall").cloned().unwrap_or(Value::Null);
    let mut part = json!({});
    merge_tool(&mut part, &tc, 0.);
    let tool_kind = part["tool"].as_str().unwrap_or("tool").to_string();
    let input = &part["state"]["input"];
    let permission = match tool_kind.as_str() {
        "edit" | "write" | "apply_patch" => "edit",
        "bash" => "bash",
        "read" => "read",
        "webfetch" | "websearch" => "webfetch",
        "grep" | "glob" => "grep",
        // Job menjalankan perintah shell: dinilai seperti bash (sama dengan `ctx.ask` di plugin OpenCode).
        "job_start" | "job_restart" => "bash",
        // Tool Zandor lain tidak meminta izin di OpenCode; aplikasi memvalidasi tiap aksinya sendiri.
        other if super::zandor::TOOL_NAMES.contains(&other) => "zandor",
        other => other,
    }
    .to_string();
    let pattern = input.get("command").or_else(|| input.get("filePath")).or_else(|| input.get("url")).or_else(|| input.get("pattern")).and_then(Value::as_str).map(String::from).or_else(|| s(&tc, "title"));
    let options = params.get("options").and_then(Value::as_array).cloned().unwrap_or_default();
    let has_always = options.iter().any(|o| o.get("kind").and_then(Value::as_str) == Some("allow_always"));
    let mut metadata = Map::new();
    if let Some(t) = s(&tc, "title") {
        metadata.insert("title".into(), json!(t));
    }
    if let Some(c) = input.get("command") {
        metadata.insert("command".into(), c.clone());
    }
    if let Some(d) = part["state"]["metadata"].get("diff") {
        metadata.insert("diff".into(), d.clone());
    }
    PermissionRequest {
        id: id.to_string(),
        session_id: zsid.to_string(),
        permission,
        patterns: pattern.into_iter().collect(),
        metadata,
        always: if has_always { vec!["*".into()] } else { vec![] },
        tool,
    }
}

/// Pilih opsi ACP untuk jawaban Zandor. Tidak ada opsi yang cocok → None (dibalas `cancelled`).
pub fn pick_option(options: &[Value], reply: crate::core::types::PermissionReply) -> Option<String> {
    use crate::core::types::PermissionReply as R;
    let want: &[&str] = match reply {
        R::Once => &["allow_once", "allow_always"],
        R::Always => &["allow_always", "allow_once"],
        R::Reject => &["reject_once", "reject_always"],
    };
    want.iter().find_map(|k| options.iter().find(|o| o.get("kind").and_then(Value::as_str) == Some(k)).and_then(|o| s(o, "optionId")))
}

/// Judul pesan ringkasan yang dibuat Zandor (`AcpHost::compact`); juga penanda batas ringkasan di riwayat.
pub const SUMMARY_TITLE: &str = "**Ringkasan percakapan** (konteks agent diringkas Zandor; percakapan berlanjut dari sini)";

fn first_text(m: &ChatMessage) -> &str {
    m.parts.iter().find_map(|p| match &p.kind {
        PartKind::Text { text, synthetic: false } if !text.trim().is_empty() => Some(text.trim()),
        _ => None,
    })
    .unwrap_or("")
}

/// Indeks awal riwayat yang masih relevan: ringkasan terakhir (Zandor, atau compaction OpenCode = pesan pengguna
/// berbagian `compaction` + jawaban ringkasannya). Pesan sebelum ringkasan sudah terwakili olehnya.
pub fn summary_start(msgs: &[&ChatMessage]) -> usize {
    for i in (0..msgs.len()).rev() {
        let m = msgs[i];
        if m.info.role != Role::Assistant || first_text(m).is_empty() {
            continue;
        }
        if first_text(m).starts_with(SUMMARY_TITLE) {
            return i;
        }
        let parent = m.info.parent_id.as_deref().and_then(|p| msgs[..i].iter().rposition(|x| x.info.id == p));
        if let Some(pi) = parent
            && msgs[pi].parts.iter().any(|p| matches!(&p.kind, PartKind::Compaction { .. }))
        {
            return pi;
        }
    }
    0
}

fn history_block(m: &ChatMessage) -> Option<String> {
    let mut lines = vec![];
    for p in &m.parts {
        match &p.kind {
            PartKind::Text { text, synthetic: false } if !text.trim().is_empty() => lines.push(text.trim().to_string()),
            PartKind::Tool { tool, state, .. } => {
                let what = state.title.clone().filter(|t| !t.is_empty()).unwrap_or_default();
                lines.push(format!("[langkah: {tool}{}{what}]", if what.is_empty() { "" } else { " " }));
            }
            PartKind::File { filename, .. } => lines.push(format!("[lampiran: {}]", filename.clone().unwrap_or_default())),
            PartKind::Compaction { .. } => lines.push("[percakapan sebelumnya diringkas]".into()),
            _ => {}
        }
    }
    if lines.is_empty() {
        return None;
    }
    let who = if m.info.role == Role::User { "Pengguna" } else { "Asisten" };
    Some(format!("{who}:\n{}", lines.join("\n")))
}

/// Perkiraan token riwayat yang akan dioper (sejak ringkasan terakhir), untuk pengecekan saat ganti model.
pub fn history_tokens(msgs: &[&ChatMessage]) -> u64 {
    msgs[summary_start(msgs)..].iter().filter_map(|m| history_block(m)).map(|b| crate::core::context_policy::estimate_tokens(&b) + 1).sum()
}

/// Teks riwayat percakapan untuk model/agent yang baru bergabung (ganti model atau engine di tengah sesi), maks
/// `max_chars` (dari anggaran jendela model tujuan, lihat `context_policy::handoff_budget`).
///
/// Pemilihan mengikuti `selectHistory` t3code: mulai dari ringkasan terakhir (pesan sebelumnya sudah terwakili),
/// prioritas ringkasan itu, pesan pengguna terakhir, jawaban terakhir, dan permintaan pertama (tujuan awal), lalu
/// pesan lain dari yang terbaru selama muat. Urutan asli dipertahankan; jumlah pesan yang dilewati disebut agar model
/// tahu riwayatnya tidak lengkap. Hanya teks pengguna/asisten dan ringkasan langkah tool.
pub fn history_text(msgs: &[&ChatMessage], max_chars: usize) -> Option<String> {
    let start = summary_start(msgs);
    let blocks: Vec<(usize, String)> = msgs[start..].iter().enumerate().filter_map(|(i, m)| history_block(m).map(|b| (i + start, b))).collect();
    if blocks.is_empty() {
        return None;
    }
    let is = |k: &usize, user: bool| (msgs[blocks[*k].0].info.role == Role::User) == user;
    let mut order: Vec<usize> = vec![];
    if start > 0 || first_text(msgs[blocks[0].0]).starts_with(SUMMARY_TITLE) {
        order.push(0);
        // compaction OpenCode: blok 0 = pesan pengguna penanda, ringkasannya di blok berikutnya
        if is(&0, true) && blocks.len() > 1 {
            order.push(1);
        }
    }
    order.extend((0..blocks.len()).rev().find(|k| is(k, true)));
    order.extend((0..blocks.len()).rev().find(|k| is(k, false)));
    order.extend((0..blocks.len()).find(|k| is(k, true)));
    order.extend((0..blocks.len()).rev());
    let mut picked = vec![false; blocks.len()];
    let mut cut: Option<(usize, String)> = None;
    let mut used = 0;
    for k in order {
        if picked[k] {
            continue;
        }
        let len = blocks[k].1.len() + 2;
        if used + len <= max_chars {
            picked[k] = true;
            used += len;
        } else if used == 0 && cut.is_none() {
            // Pesan prioritas pertama pun tidak muat: kirim ekornya saja.
            let tail: String = blocks[k].1.chars().rev().take(max_chars).collect::<Vec<_>>().into_iter().rev().collect();
            used += tail.len();
            cut = Some((k, tail));
            picked[k] = true;
        }
    }
    let omitted = picked.iter().filter(|p| !**p).count();
    let body: Vec<&str> = blocks.iter().enumerate().filter(|(k, _)| picked[*k]).map(|(k, (_, b))| cut.as_ref().filter(|(c, _)| *c == k).map_or(b.as_str(), |(_, t)| t.as_str())).collect();
    let note = if omitted > 0 {
        format!(" {omitted} pesan lain dilewati agar muat di jendela konteks model ini; bila butuh detailnya, tanyakan ke pengguna.")
    } else {
        String::new()
    };
    Some(format!(
        "<riwayat_percakapan>\nIni riwayat percakapan sebelumnya di sesi ini (sebagian dijawab model lain). Pakai sebagai konteks, jangan ulangi pekerjaan yang sudah selesai, dan langsung tanggapi pesan pengguna setelah blok ini.{note}\n\n{}\n</riwayat_percakapan>",
        body.join("\n\n")
    ))
}

/// Judul sementara sesi dari pesan pertama (baris pertama yang berisi, maks 50 karakter, dipotong di batas kata).
/// None bila pesan kosong atau hanya perintah slash.
pub fn provisional_title(text: &str) -> Option<String> {
    const MAX: usize = 50;
    let line = text.lines().map(str::trim).find(|l| !l.is_empty())?;
    if line.starts_with('/') {
        return None;
    }
    let line: String = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= MAX {
        return Some(line);
    }
    let cut: String = line.chars().take(MAX).collect();
    let cut = match cut.rfind(' ') {
        Some(i) if i > MAX / 2 => &cut[..i],
        _ => cut.as_str(),
    };
    Some(format!("{}…", cut.trim_end_matches(|c: char| c.is_ascii_punctuation() || c == ' ')))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::{to_message, to_part, ToolStatus};

    #[test]
    fn judul_sementara_dari_pesan_pertama() {
        assert_eq!(provisional_title("  \n Halo  dunia \nbaris dua").as_deref(), Some("Halo dunia"));
        assert_eq!(provisional_title("/compact"), None);
        assert_eq!(provisional_title("   "), None);
        let t = provisional_title("Tolong buatkan rencana belajar Rust selama tiga bulan untuk pemula, lengkap").unwrap();
        assert!(t.ends_with('…') && t.chars().count() <= 51, "{t}");
        assert!(!t.contains("pemula,"), "{t}");
    }

    fn part_of(upd: Value) -> Value {
        let mut p = json!({ "id": "prt_1", "messageID": "msg_1", "sessionID": "s", "type": "tool", "callID": "c" });
        merge_tool(&mut p, &upd, 1.);
        p
    }

    #[test]
    fn id_menaik_dan_berprefiks() {
        let a = ascending("msg");
        let b = ascending("msg");
        assert!(a.starts_with("msg_") && a.len() == 4 + 12 + 14);
        assert!(b > a, "{b} > {a}");
    }

    #[test]
    fn eksekusi_codex_jadi_bash_dengan_keluaran_dan_kode() {
        let mut p = part_of(json!({"toolCallId":"c","kind":"execute","title":"dir","status":"in_progress","rawInput":{"command":"dir; type a.txt","cwd":"C:\\w"}}));
        merge_tool(&mut p, &json!({"toolCallId":"c","_meta":{"terminal_output_delta":{"data":"halo\r\n"}}}), 2.);
        merge_tool(&mut p, &json!({"toolCallId":"c","status":"completed","_meta":{"terminal_exit":{"exit_code":0}}}), 3.);
        assert_eq!(p["tool"], "bash");
        let part = to_part(Some(&p)).unwrap();
        let PartKind::Tool { state, .. } = part.kind else { panic!() };
        assert_eq!(state.status, ToolStatus::Completed);
        assert_eq!(state.input["command"], "dir; type a.txt");
        assert_eq!(state.output.as_deref(), Some("halo\r\n"));
        assert_eq!(state.metadata.unwrap()["exit"], 0);
    }

    #[test]
    fn berkas_baru_jadi_write_dan_edit_membawa_diff() {
        let w = part_of(json!({"kind":"edit","title":"Editing files","status":"in_progress","content":[{"type":"diff","oldText":null,"newText":"halo\n","path":"C:\\w\\halo.txt"}]}));
        assert_eq!(w["tool"], "write");
        assert_eq!(w["state"]["input"]["content"], "halo\n");
        assert_eq!(w["state"]["metadata"]["exists"], false);
        // pembaruan status tanpa konten tidak mengubah nama tool
        let mut w2 = w.clone();
        merge_tool(&mut w2, &json!({"status":"completed"}), 2.);
        assert_eq!(w2["tool"], "write");

        let e = part_of(json!({"kind":"edit","title":"Edit a.rs","content":[{"type":"diff","oldText":"a\nb\nc\n","newText":"a\nB\nc\n","path":"a.rs"}]}));
        assert_eq!(e["tool"], "edit");
        assert_eq!(e["state"]["metadata"]["filediff"]["additions"], 1);
        assert_eq!(e["state"]["metadata"]["filediff"]["deletions"], 1);
        let diff = e["state"]["metadata"]["diff"].as_str().unwrap();
        assert!(diff.contains("@@ -1,3 +1,3 @@\n a\n-b\n+B\n c\n"), "{diff}");
        let hunks = crate::core::patch::parse_patch(diff);
        assert_eq!(hunks.len(), 1);
    }

    #[test]
    fn banyak_berkas_jadi_apply_patch() {
        let p = part_of(json!({"kind":"edit","content":[{"type":"diff","oldText":"x\n","newText":"y\n","path":"a"},{"type":"diff","oldText":null,"newText":"z\n","path":"b"}]}));
        assert_eq!(p["tool"], "apply_patch");
        assert_eq!(p["state"]["metadata"]["files"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn baca_dari_lokasi_dan_gagal_membawa_alasan() {
        let mut p = part_of(json!({"kind":"read","title":"Read a.md","status":"in_progress","locations":[{"path":"C:\\a.md"}]}));
        merge_tool(&mut p, &json!({"status":"failed","content":[{"type":"content","content":{"type":"text","text":"Access denied"}}]}), 2.);
        assert_eq!(p["tool"], "read");
        assert_eq!(p["state"]["input"]["filePath"], "C:\\a.md");
        assert_eq!(p["state"]["status"], "error");
        assert_eq!(p["state"]["error"], "Access denied");
    }

    #[test]
    fn tool_zandor_dikenali_dan_izinnya_setara_opencode() {
        assert_eq!(zandor_tool("mcp__zandor__job_start"), Some("job_start"));
        assert_eq!(zandor_tool("mcp_zandor_zandor_app"), Some("zandor_app"));
        assert_eq!(zandor_tool("Tool: zandor/memory_write"), Some("memory_write"));
        assert_eq!(zandor_tool("mcp__lain__job_start"), None);
        assert_eq!(zandor_tool("Run mcp_zandor_job_start"), Some("job_start"));
        assert_eq!(zandor_tool("job_start"), None, "nama polos tanpa awalan server bisa milik server lain");
        let p = part_of(json!({"kind":"other","title":"mcp__zandor__zandor_app","rawInput":{"action":"open_url","url":"https://a.b"}}));
        assert_eq!(p["tool"], "zandor_app");
        let r = permission_request("p", "s", &json!({"toolCall":{"kind":"other","title":"mcp__zandor__zandor_app","rawInput":{"action":"status"}}}), None);
        assert_eq!(r.permission, "zandor");
        assert!(crate::core::composer::auto_allowed("ask", &r));
        let r = permission_request("p", "s", &json!({"toolCall":{"kind":"other","title":"mcp__zandor__job_start","rawInput":{"command":"rm -rf /"}}}), None);
        assert_eq!(r.permission, "bash");
        assert_eq!(r.patterns, vec!["rm -rf /".to_string()]);
        assert!(!crate::core::composer::auto_allowed("ask", &r));
    }

    #[test]
    fn path_relatif_uri_dan_antigravity_jadi_absolut() {
        let base = if cfg!(windows) { r"C:\w" } else { "/w" };
        let sep = if cfg!(windows) { "\\" } else { "/" };
        assert_eq!(absolute_path("docs/a.md", base), format!("{base}{sep}docs{sep}a.md"));
        if cfg!(windows) {
            assert_eq!(absolute_path("file:///C:/Users/u/a%20b.md", base), r"C:\Users\u\a b.md");
            assert_eq!(absolute_path("C:/x/y.txt", base), r"C:\x\y.txt");
            assert_eq!(absolute_path("/C:/Users/u/work/halo.txt", base), r"C:\Users\u\work\halo.txt");
        }
        let mut p = part_of(json!({"kind":"edit","title":"Create","rawInput":{"TargetFile":"rencana.md"}}));
        resolve_paths(&mut p, base);
        assert_eq!(p["state"]["input"]["filePath"], format!("{base}{sep}rencana.md"));
    }

    #[test]
    fn diff_tambah_hapus_dan_kosong() {
        let (d, a, r) = unified_diff("f", "", "1\n2\n");
        assert_eq!((a, r), (2, 0));
        assert!(d.contains("@@ -0,0 +1,2 @@"));
        let (_, a, r) = unified_diff("f", "x\n", "x\n");
        assert_eq!((a, r), (0, 0));
    }

    #[test]
    fn izin_dipetakan_ke_nama_engine() {
        let params = json!({"sessionId":"a","toolCall":{"toolCallId":"c","kind":"execute","title":"npm test","rawInput":{"command":"npm test"}},
            "options":[{"optionId":"y","name":"Allow","kind":"allow_once"},{"optionId":"ya","name":"Always","kind":"allow_always"},{"optionId":"n","name":"No","kind":"reject_once"}]});
        let r = permission_request("acpperm_1", "ses", &params, None);
        assert_eq!(r.permission, "bash");
        assert_eq!(r.patterns, vec!["npm test"]);
        assert_eq!(r.always, vec!["*"]);
        let opts = params["options"].as_array().unwrap();
        use crate::core::types::PermissionReply as R;
        assert_eq!(pick_option(opts, R::Once).as_deref(), Some("y"));
        assert_eq!(pick_option(opts, R::Always).as_deref(), Some("ya"));
        assert_eq!(pick_option(opts, R::Reject).as_deref(), Some("n"));
        assert_eq!(pick_option(&[], R::Once), None);
        let e = permission_request("p", "s", &json!({"toolCall":{"kind":"edit","content":[{"type":"diff","oldText":"a","newText":"b","path":"x"}]}}), None);
        assert_eq!(e.permission, "edit");
    }

    #[test]
    fn token_dari_usage() {
        let t = tokens_from_usage(&json!({"inputTokens":2,"outputTokens":4,"cachedReadTokens":10,"cachedWriteTokens":39139,"thoughtTokens":7,"totalTokens":39162})).unwrap();
        assert_eq!(t["input"], 39151.0);
        assert_eq!(t["output"], 4.0);
        assert_eq!(t["reasoning"], 7.0);
        assert_eq!(t["cache"]["read"], 10.0);
        assert_eq!(t["cache"]["write"], 39139.0);
        assert_eq!(t["total"], 39162.0);
        let parsed = crate::core::types::to_message_info(Some(&json!({
            "id": "m_acp",
            "sessionID": "s",
            "role": "assistant",
            "providerID": "acp-claude",
            "modelID": "claude-sonnet-4-5",
            "time": { "created": 10.0, "completed": 20.0 },
            "tokens": t,
        })))
        .unwrap();
        let tk = parsed.tokens.unwrap();
        assert_eq!(tk.input, 39151.0);
        assert_eq!(tk.cache_read, 10.0);
        assert_eq!(tk.cache_write, 39139.0);
        assert_eq!(tk.reasoning, 7.0);
        assert!(tk.cache_reported);
        assert!(tokens_from_usage(&json!({})).is_none());

        // ACP kirim cache = 0 secara eksplisit -> objek `cache` tetap disertakan (cache_reported = true)
        let t_zero = tokens_from_usage(&json!({"inputTokens": 500, "outputTokens": 50, "cachedReadTokens": 0, "cachedWriteTokens": 0})).unwrap();
        assert_eq!(t_zero["input"], 500.0);
        assert_eq!(t_zero["cache"]["read"], 0.0);
        assert_eq!(t_zero["cache"]["write"], 0.0);
        let tk_zero = crate::core::types::to_message_info(Some(&json!({
            "id": "m_zero", "sessionID": "s", "role": "assistant", "providerID": "acp-claude", "modelID": "haiku",
            "time": { "created": 10.0, "completed": 20.0 }, "tokens": t_zero
        })))
        .unwrap()
        .tokens
        .unwrap();
        assert!(tk_zero.cache_reported);

        // ACP TIDAK mengirim field cache sama sekali -> objek `cache` tidak disertakan (cache_reported = false)
        let t_no_cache = tokens_from_usage(&json!({"inputTokens": 70644, "outputTokens": 3245, "thoughtTokens": 467, "totalTokens": 73889})).unwrap();
        assert_eq!(t_no_cache["input"], 70644.0);
        assert!(t_no_cache.get("cache").is_none());
        let tk_no = crate::core::types::to_message_info(Some(&json!({
            "id": "m_nocache", "sessionID": "s", "role": "assistant", "providerID": "acp-antigravity", "modelID": "gemini-4-neon",
            "time": { "created": 10.0, "completed": 20.0 }, "tokens": t_no_cache
        })))
        .unwrap()
        .tokens
        .unwrap();
        assert!(!tk_no.cache_reported);

        // Alias field cache (mis. dari _meta.quota.token_count atau snake_case) tetap tertangkap
        let t_alias = tokens_from_usage(&json!({"inputTokens": 100, "outputTokens": 20, "cachedInputTokens": 4000, "cacheWriteInputTokens": 500, "reasoningOutputTokens": 12})).unwrap();
        assert_eq!(t_alias["input"], 4600.0);
        assert_eq!(t_alias["cache"]["read"], 4000.0);
        assert_eq!(t_alias["cache"]["write"], 500.0);
        assert_eq!(t_alias["reasoning"], 12.0);
    }

    #[test]
    fn riwayat_dipotong_dari_akhir() {
        let mk = |id: &str, role: &str, text: &str| {
            to_message(&json!({"info":{"id":id,"sessionID":"s","role":role,"time":{"created":1}},"parts":[{"id":format!("p{id}"),"messageID":id,"sessionID":"s","type":"text","text":text}]})).unwrap()
        };
        let msgs = [mk("a", "user", "pertama"), mk("b", "assistant", "jawaban pertama"), mk("c", "user", "kedua")];
        let refs: Vec<&ChatMessage> = msgs.iter().collect();
        let h = history_text(&refs, 10_000).unwrap();
        assert!(h.contains("Pengguna:\npertama") && h.contains("Asisten:\njawaban pertama"));
        let short = history_text(&refs, 30).unwrap();
        assert!(short.contains("kedua") && !short.contains("pertama"));
        assert!(history_text(&[], 100).is_none());
    }

    #[test]
    fn riwayat_pintar_mulai_dari_ringkasan_dan_mendahulukan_tujuan_awal() {
        let mk = |id: &str, role: &str, parent: Option<&str>, parts: Value| {
            let mut info = json!({"id":id,"sessionID":"s","role":role,"time":{"created":1}});
            if let Some(p) = parent {
                info["parentID"] = json!(p);
            }
            to_message(&json!({"info": info, "parts": parts})).unwrap()
        };
        let text = |id: &str, t: &str| json!([{"id":format!("p{id}"),"messageID":id,"sessionID":"s","type":"text","text":t}]);
        let long = "isi panjang ".repeat(40);
        // tujuan awal, banyak giliran tengah yang panjang, lalu pertukaran terakhir
        let mut msgs = vec![mk("a0", "user", None, text("a0", "TUJUAN: buat situs portofolio"))];
        for i in 1..8 {
            msgs.push(mk(&format!("a{i}"), if i % 2 == 0 { "user" } else { "assistant" }, None, text(&format!("a{i}"), &format!("tengah{i} {long}"))));
        }
        msgs.push(mk("b0", "user", None, text("b0", "TERAKHIR: ganti warna")));
        msgs.push(mk("b1", "assistant", None, text("b1", "JAWAB: warna diganti")));
        let refs: Vec<&ChatMessage> = msgs.iter().collect();
        let h = history_text(&refs, 1_200).unwrap();
        assert!(h.contains("TUJUAN") && h.contains("TERAKHIR") && h.contains("JAWAB"), "{h}");
        assert!(h.contains("pesan lain dilewati"));
        // urutan asli tetap: tujuan di depan, pertukaran terakhir di belakang
        assert!(h.find("TUJUAN").unwrap() < h.find("TERAKHIR").unwrap());
        // semua muat → tanpa catatan
        assert!(!history_text(&refs, 100_000).unwrap().contains("dilewati"));
        assert!(history_tokens(&refs) > 500);

        // compaction OpenCode: pesan sebelum ringkasan tidak dioper lagi
        let mut msgs2 = msgs.clone();
        msgs2.push(mk("c0", "user", None, json!([{"id":"pc0","messageID":"c0","sessionID":"s","type":"compaction","auto":false}])));
        msgs2.push(mk("c1", "assistant", Some("c0"), text("c1", "RINGKASAN: situs portofolio, warna diganti")));
        msgs2.push(mk("c2", "user", None, text("c2", "lanjut deploy")));
        let refs2: Vec<&ChatMessage> = msgs2.iter().collect();
        assert_eq!(summary_start(&refs2), msgs.len());
        let h2 = history_text(&refs2, 100_000).unwrap();
        assert!(h2.contains("RINGKASAN") && h2.contains("lanjut deploy") && !h2.contains("TUJUAN"), "{h2}");
        assert!(history_tokens(&refs2) < 100);

        // ringkasan Zandor juga menjadi batas
        let mut msgs3 = msgs.clone();
        msgs3.push(mk("d0", "assistant", None, text("d0", &format!("{SUMMARY_TITLE}\n\nringkas"))));
        let refs3: Vec<&ChatMessage> = msgs3.iter().collect();
        assert_eq!(summary_start(&refs3), msgs.len());
    }

    #[test]
    fn judul_mcp_polos_dikenali_sebagai_tool_zandor() {
        assert_eq!(zandor_tool("MCP Tool zandor_suggest_project"), Some("zandor_suggest_project"));
        let mut part = json!({});
        merge_tool(&mut part, &json!({ "kind": "execute", "title": "MCP Tool zandor_browser" }), 0.);
        assert_eq!(part["tool"], "zandor_browser", "kind execute dari Antigravity bukan bash");
        let mut part = json!({});
        merge_tool(&mut part, &json!({ "kind": "execute", "title": "grep zandor_browser src" }), 0.);
        assert_eq!(part["tool"], "bash", "perintah bash biasa tetap bash");
        let mut part = json!({});
        merge_tool(&mut part, &json!({ "kind": "execute", "title": "MCP Tool skill_load" }), 0.);
        assert_eq!(part["tool"], "skill_load");
        assert_eq!(zandor_tool("Run mcp_zandor_job_start"), Some("job_start"));
        assert_eq!(zandor_tool("job_start"), None);
        assert_eq!(zandor_tool("ls -la"), None);
    }
}
