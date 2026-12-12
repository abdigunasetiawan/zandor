//! Adapter engine opencode v2 → bentuk data v1 yang dipakai UI Zandor (ADR engine v2).
//!
//! opencode v2 memakai model data baru: satu pesan asisten per langkah dengan `content[]` (reasoning/text/tool),
//! event `session.*` per potongan, izin `permission.asked {action, resources}`, dan pertanyaan sebagai formulir
//! (`form.created`). UI Zandor dibangun di atas bentuk v1 (`{info, parts}`, `message.part.updated`, dst.), jadi
//! modul ini menerjemahkan v2 ke JSON berbentuk v1 lalu memakai parser yang sudah ada di `types.rs`. Semua fungsi di
//! sini murni (tanpa jaringan) agar mudah diuji dengan rekaman engine asli.
#![allow(dead_code)]
use super::types::*;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{LazyLock, Mutex};

/// Kunci metadata sesi untuk induk sesi buatan Zandor (orkestrator). `parentID` milik engine tidak dipakai karena di
/// v2 sesi anak dipaksa berada di lokasi induk dan membangunkan induk setiap kali selesai.
pub const PARENT_META: &str = "zandorParent";

fn sv<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
fn nonempty(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_string())
}

/// Buka bungkus `{"data": ...}` respons v2.
pub fn data(v: Value) -> Value {
    match v {
        Value::Object(mut o) if o.contains_key("data") => o.remove("data").unwrap_or(Value::Null),
        v => v,
    }
}

// ---------------------------------------------------------------- registri bersama (lintas klien & langganan)

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FormField {
    pub key: String,
    pub kind: String,
}

#[derive(Default)]
struct Registry {
    /// id sesi → kunci path folder lokasinya.
    session_dir: HashMap<String, String>,
    /// id izin → id sesi (balasan izin v2 butuh id sesi).
    perms: HashMap<String, String>,
    /// id formulir → (id sesi, kolom).
    forms: HashMap<String, (String, Vec<FormField>)>,
    /// hash blok konteks Zandor terakhir per sesi.
    ctx: HashMap<String, u64>,
    /// pemicu skill creator yang menunggu disuntik pada giliran berikutnya.
    hints: HashMap<String, &'static str>,
}

static REG: LazyLock<Mutex<Registry>> = LazyLock::new(Default::default);

fn reg() -> std::sync::MutexGuard<'static, Registry> {
    REG.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn remember_session(id: &str, dir: &str) {
    if !id.is_empty() && !dir.is_empty() {
        reg().session_dir.insert(id.to_string(), super::projects::path_key(dir));
    }
}
pub fn session_dir_key(id: &str) -> Option<String> {
    reg().session_dir.get(id).cloned()
}
pub fn permission_session(id: &str) -> Option<String> {
    reg().perms.get(id).cloned()
}
pub fn form_info(id: &str) -> Option<(String, Vec<FormField>)> {
    reg().forms.get(id).cloned()
}
pub fn ctx_hash(session: &str) -> Option<u64> {
    reg().ctx.get(session).copied()
}
pub fn set_ctx_hash(session: &str, h: u64) {
    reg().ctx.insert(session.to_string(), h);
}
pub fn take_hint(session: &str) -> Option<&'static str> {
    reg().hints.remove(session)
}

/// Pemicu skill creator "banyak tool call" (dulu hook `tool.execute.after` plugin v1).
fn tool_count_trigger(dir: &str, session: &str) {
    use super::acp::zandor;
    let paths = zandor::Paths::new(super::services::app_data_dir());
    if !zandor::Memory::new(&paths, dir, session).skill_creator_on() {
        return;
    }
    zandor::add_candidate(&paths, dir, session, "tool-count", None, Some(zandor::TOOL_COUNT_THRESHOLD));
    reg().hints.insert(session.to_string(), "tool-count");
}

// ---------------------------------------------------------------- sesi

/// Sesi v2 (`Session.Info`) → `SessionInfo` Zandor.
pub fn session_info(v: &Value) -> super::engine::SessionInfo {
    let t = v.get("time").cloned().unwrap_or(Value::Null);
    let directory = v.pointer("/location/directory").and_then(Value::as_str).unwrap_or("").to_string();
    let id = sv(v, "id").to_string();
    remember_session(&id, &directory);
    let parent = v
        .pointer(&format!("/metadata/{PARENT_META}"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| v.get("parentID").and_then(Value::as_str).filter(|s| !s.is_empty()))
        .map(String::from);
    super::engine::SessionInfo {
        id,
        title: sv(v, "title").to_string(),
        directory,
        created: t.get("created").and_then(Value::as_f64).unwrap_or(0.),
        updated: t.get("updated").and_then(Value::as_f64).unwrap_or(0.),
        parent_id: parent,
    }
}

// ---------------------------------------------------------------- tool

/// Nama tool v2 → nama v1 yang dikenali UI. Tool MCP Zandor (`zandor_<nama>`) kembali ke nama plugin v1.
pub fn tool_name(name: &str) -> String {
    match name {
        "shell" => return "bash".into(),
        "subagent" => return "task".into(),
        _ => {}
    }
    if let Some(rest) = name.strip_prefix("zandor_")
        && (rest == "todowrite" || super::acp::zandor::TOOL_NAMES.contains(&rest))
    {
        return rest.to_string();
    }
    name.to_string()
}

/// Isian tool v2 → bentuk v1 (`path` → `filePath`, `agent` → `subagent_type`, `id` skill → `name`).
pub fn tool_input(name: &str, input: &Value) -> Value {
    let mut o = input.as_object().cloned().unwrap_or_default();
    let rename = |o: &mut Map<String, Value>, from: &str, to: &str| {
        if !o.contains_key(to)
            && let Some(v) = o.remove(from)
        {
            o.insert(to.into(), v);
        }
    };
    match name {
        "read" | "write" | "edit" => rename(&mut o, "path", "filePath"),
        "subagent" => rename(&mut o, "agent", "subagent_type"),
        "skill" => rename(&mut o, "id", "name"),
        _ => {}
    }
    Value::Object(o)
}

fn content_text(v: Option<&Value>) -> Option<String> {
    let a = v?.as_array()?;
    let t: Vec<&str> = a.iter().filter(|c| sv(c, "type") == "text").map(|c| sv(c, "text")).collect();
    (!t.is_empty()).then(|| t.join("\n"))
}

fn tool_state(name: &str, item: &Value) -> Value {
    let st = item.get("state").cloned().unwrap_or(Value::Null);
    let status = match sv(&st, "status") {
        "running" => "running",
        "completed" => "completed",
        "error" => "error",
        _ => "pending",
    };
    let mut o = Map::new();
    o.insert("status".into(), json!(status));
    o.insert("input".into(), tool_input(name, st.get("input").unwrap_or(&Value::Null)));
    if let Some(t) = content_text(st.get("content")) {
        o.insert("output".into(), json!(t));
    }
    if let Some(e) = st.pointer("/error/message").and_then(Value::as_str).or_else(|| st.get("error").and_then(Value::as_str)) {
        o.insert("error".into(), json!(e));
    }
    let mut meta = st.get("metadata").and_then(Value::as_object).cloned().unwrap_or_default();
    // Tautan sesi anak sub-agent (v1: `metadata.sessionId`).
    if let Some(s) = meta.get("sessionID").cloned() {
        meta.entry("sessionId").or_insert(s);
    }
    // v1 `write` memberi `metadata.exists`; v2 tidak, tetapi keluarannya membedakan berkas baru ("Created file …")
    // dari menimpa ("Wrote file …"). Rewind di folder tanpa git butuh tanda ini untuk menghapus berkas baru.
    if name == "write" && !meta.contains_key("exists") {
        match o.get("output").and_then(Value::as_str) {
            Some(t) if t.starts_with("Created file") => drop(meta.insert("exists".into(), json!(false))),
            Some(t) if t.starts_with("Wrote file") => drop(meta.insert("exists".into(), json!(true))),
            _ => {}
        }
    }
    if name == "shell"
        && let Some(d) = st.pointer("/input/description").and_then(Value::as_str)
    {
        o.insert("title".into(), json!(d));
    }
    o.insert("metadata".into(), Value::Object(meta));
    let t = item.get("time").cloned().unwrap_or(Value::Null);
    if let Some(start) = t.get("ran").or_else(|| t.get("created")).and_then(Value::as_f64) {
        let mut time = json!({ "start": start });
        if let Some(end) = t.get("completed").and_then(Value::as_f64) {
            time["end"] = json!(end);
        }
        o.insert("time".into(), time);
    }
    Value::Object(o)
}

// ---------------------------------------------------------------- pesan

pub fn part_id(message: &str, idx: usize) -> String {
    format!("{message}_p{idx:04}")
}

/// Satu isi pesan v2 (`content[i]`) → part v1.
pub fn part_v1(session: &str, message: &str, idx: usize, item: &Value) -> Option<Value> {
    let id = part_id(message, idx);
    let base = json!({ "id": id, "messageID": message, "sessionID": session });
    let mut p = base.as_object().cloned()?;
    match sv(item, "type") {
        "text" => {
            p.insert("type".into(), json!("text"));
            p.insert("text".into(), json!(sv(item, "text")));
        }
        "reasoning" => {
            p.insert("type".into(), json!("reasoning"));
            p.insert("text".into(), json!(sv(item, "text")));
        }
        "tool" => {
            let name = sv(item, "name");
            p.insert("type".into(), json!("tool"));
            p.insert("tool".into(), json!(tool_name(name)));
            p.insert("callID".into(), json!(sv(item, "id")));
            p.insert("state".into(), tool_state(name, item));
        }
        _ => return None,
    }
    Some(Value::Object(p))
}

fn step_finish(session: &str, m: &Value) -> Option<Value> {
    let finish = m.get("finish").and_then(Value::as_str)?;
    Some(json!({
        "id": part_id(sv(m, "id"), 9999), "messageID": sv(m, "id"), "sessionID": session, "type": "step-finish",
        "reason": finish, "cost": m.get("cost").and_then(Value::as_f64).unwrap_or(0.),
        "tokens": m.get("tokens").cloned().unwrap_or(json!({})),
    }))
}

/// Info pesan v1 dari pesan v2. `parent` = pesan pengguna pembuka giliran (untuk asisten).
pub fn info_v1(session: &str, m: &Value, parent: Option<&str>) -> Option<Value> {
    let ty = sv(m, "type");
    let role = match ty {
        "user" | "compaction" => "user",
        "assistant" => "assistant",
        _ => return None,
    };
    let t = m.get("time").cloned().unwrap_or(Value::Null);
    let mut o = json!({ "id": sv(m, "id"), "sessionID": session, "role": role, "time": { "created": t.get("created").cloned().unwrap_or(json!(0)) } });
    if role == "assistant" {
        if let Some(c) = t.get("completed") {
            o["time"]["completed"] = c.clone();
        }
        if let Some(p) = parent {
            o["parentID"] = json!(p);
        }
        if let Some(a) = m.get("agent") {
            o["agent"] = a.clone();
        }
        if let Some(model) = m.get("model") {
            o["providerID"] = json!(sv(model, "providerID"));
            o["modelID"] = json!(sv(model, "id"));
            if let Some(v) = nonempty(sv(model, "variant")) {
                o["variant"] = json!(v);
            }
        }
        for k in ["finish", "cost", "tokens"] {
            if let Some(v) = m.get(k) {
                o[k] = v.clone();
            }
        }
        if let Some(e) = m.get("error").filter(|e| !e.is_null()) {
            let name = error_name(e.get("type").and_then(Value::as_str).unwrap_or("UnknownError"));
            let msg = e.get("message").and_then(Value::as_str).or_else(|| e.as_str()).unwrap_or(name);
            o["error"] = json!({ "name": name, "data": { "message": msg } });
            if t.get("completed").is_none() {
                o["time"]["completed"] = t.get("created").cloned().unwrap_or(json!(0));
            }
        }
    }
    Some(o)
}

/// Nama galat v2 → nama v1 yang dikenali UI. Pembatalan (tolak izin, tombol berhenti) di v2 bertipe `aborted`;
/// UI v1 menampilkannya sebagai "Dibatalkan" dan tidak menandainya sebagai galat yang perlu perhatian.
fn error_name(v2: &str) -> &str {
    match v2 {
        "aborted" => "MessageAbortedError",
        other => other,
    }
}

fn guess_mime(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "md" => "text/plain",
        _ => "application/octet-stream",
    }
}

/// Pesan v2 → `{info, parts}` v1. `None` untuk jenis yang tidak ditampilkan (idle, synthetic, sistem, dst.).
pub fn message_v1(session: &str, m: &Value, parent: Option<&str>) -> Option<Value> {
    let info = info_v1(session, m, parent)?;
    let id = sv(m, "id");
    let mut parts = Vec::new();
    match sv(m, "type") {
        "user" => {
            parts.push(json!({ "id": part_id(id, 0), "messageID": id, "sessionID": session, "type": "text", "text": sv(m, "text") }));
            for (i, f) in m.get("files").and_then(Value::as_array).into_iter().flatten().enumerate() {
                let name = f.get("name").and_then(Value::as_str).unwrap_or("");
                let uri = sv(f, "uri");
                let mime = uri.strip_prefix("data:").and_then(|r| r.split([';', ',']).next()).filter(|s| !s.is_empty()).unwrap_or_else(|| guess_mime(if name.is_empty() { uri } else { name }));
                parts.push(json!({ "id": part_id(id, i + 1), "messageID": id, "sessionID": session, "type": "file", "mime": mime, "url": uri, "filename": name }));
            }
        }
        // Penanda ringkasan (v1: pesan pengguna berisi part `compaction`) — membuka giliran baru; ringkasannya
        // tampil sebagai jawaban terpisah lewat `compaction_summary`.
        "compaction" => parts.push(json!({ "id": part_id(id, 0), "messageID": id, "sessionID": session, "type": "compaction", "auto": sv(m, "reason") == "auto" })),
        _ => {
            for (i, c) in m.get("content").and_then(Value::as_array).into_iter().flatten().enumerate() {
                if let Some(p) = part_v1(session, id, i, c) {
                    parts.push(p);
                }
            }
            if let Some(f) = step_finish(session, m) {
                parts.push(f);
            }
        }
    }
    Some(json!({ "info": info, "parts": parts }))
}

/// Akhiran id jawaban ringkasan buatan Zandor (bukan pesan engine; lihat `engine_id`).
pub const SUMMARY_SUFFIX: &str = "_ringkasan";

/// Id pesan engine dari id UI (jawaban ringkasan → pesan compaction-nya).
pub fn engine_id(id: &str) -> &str {
    id.strip_suffix(SUMMARY_SUFFIX).unwrap_or(id)
}

/// Jawaban ringkasan (v1: pesan asisten `summary: true`) dari pesan compaction v2 yang sudah selesai.
fn compaction_summary(session: &str, m: &Value) -> Option<Value> {
    let text = m.get("summary").or_else(|| m.get("text")).and_then(Value::as_str).filter(|t| !t.is_empty())?;
    let cid = sv(m, "id");
    let id = format!("{cid}{SUMMARY_SUFFIX}");
    let created = m.pointer("/time/created").cloned().unwrap_or(json!(0));
    let mut info = json!({ "id": id, "sessionID": session, "role": "assistant", "parentID": cid, "time": { "created": created, "completed": created } });
    if let Some(model) = m.get("model") {
        info["providerID"] = json!(sv(model, "providerID"));
        info["modelID"] = json!(sv(model, "id"));
    }
    let parts = vec![json!({ "id": part_id(&id, 0), "messageID": id, "sessionID": session, "type": "text", "text": text })];
    Some(json!({ "info": info, "parts": parts }))
}

/// Daftar pesan v2 (urutan bebas) → `ChatMessage` v1 terurut menaik, dengan `parentID` asisten = pesan pengguna
/// sebelumnya.
pub fn messages_v1(session: &str, list: &[Value]) -> Vec<ChatMessage> {
    let mut sorted: Vec<&Value> = list.iter().collect();
    sorted.sort_by(|a, b| super::types::msg_cmp(sv(a, "id"), sv(b, "id")));
    let mut last_user: Option<String> = None;
    let mut out = Vec::new();
    // Catatan lampiran (`<zandor-attachments>`: DOCX, ZIP, dll.) dikirim sebagai pesan synthetic tersendiri sebelum
    // prompt; tempelkan ke pesan pengguna berikutnya agar kartunya tampil bersama lampiran lain.
    let mut notes: Vec<String> = Vec::new();
    for m in sorted {
        if sv(m, "type") == "synthetic" {
            let text = sv(m, "text");
            if text.starts_with("<zandor-attachments>") {
                notes.push(text.to_string());
            }
        }
        if sv(m, "type") == "user" {
            last_user = Some(sv(m, "id").to_string());
        }
        if let Some(v) = message_v1(session, m, last_user.as_deref())
            && let Some(mut cm) = to_message(&v)
        {
            if sv(m, "type") == "user" {
                for (k, text) in notes.drain(..).enumerate() {
                    cm.parts.push(super::types::MessagePart {
                        id: format!("{}_note{k}", cm.info.id),
                        message_id: cm.info.id.clone(),
                        session_id: session.to_string(),
                        kind: super::types::PartKind::Text { text, synthetic: true },
                    });
                }
            }
            out.push(cm);
        }
        if sv(m, "type") == "compaction" {
            last_user = Some(sv(m, "id").to_string());
            if let Some(cm) = compaction_summary(session, m).as_ref().and_then(to_message) {
                out.push(cm);
            }
        }
    }
    out
}

/// Daftar tugas terbaru dari pemanggilan tool `zandor_todowrite` terakhir di transkrip.
pub fn todos_from(list: &[ChatMessage]) -> Vec<Todo> {
    for m in list.iter().rev() {
        for p in m.parts.iter().rev() {
            if let PartKind::Tool { tool, state, .. } = &p.kind
                && let Some(t) = todo_call(if tool == "tool" { state.title.as_deref().unwrap_or(tool) } else { tool }, &state.input)
            {
                return t;
            }
        }
    }
    Vec::new()
}

// ---------------------------------------------------------------- izin & formulir

pub fn permission_action(a: &str) -> &str {
    match a {
        "shell" => "bash",
        "write" | "patch" => "edit",
        "subagent" => "task",
        other => other,
    }
}

/// Permintaan izin v2 → bentuk v1 (`permission`, `patterns`, `always`, `tool`).
pub fn permission_v1(p: &Value) -> Value {
    let id = sv(p, "id");
    let sid = sv(p, "sessionID");
    if !id.is_empty() && !sid.is_empty() {
        reg().perms.insert(id.to_string(), sid.to_string());
    }
    let mut o = json!({
        "id": id, "sessionID": sid, "permission": permission_action(sv(p, "action")),
        "patterns": p.get("resources").cloned().unwrap_or(json!([])),
        "always": p.get("save").cloned().unwrap_or(json!([])),
        "metadata": p.get("metadata").cloned().unwrap_or(json!({})),
    });
    if let Some(src) = p.get("source").filter(|s| sv(s, "type") == "tool") {
        o["tool"] = json!({ "messageID": sv(src, "messageID"), "callID": sv(src, "id") });
    }
    o
}

/// Formulir v2 → pertanyaan v1. Kolom `external`/tersembunyi dilewati.
pub fn form_v1(f: &Value) -> Value {
    let id = sv(f, "id");
    let sid = sv(f, "sessionID");
    let mut fields = Vec::new();
    let mut questions = Vec::new();
    for x in f.get("fields").and_then(Value::as_array).into_iter().flatten() {
        let kind = sv(x, "type");
        if kind == "external" || x.get("hidden").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        fields.push(FormField { key: sv(x, "key").to_string(), kind: kind.to_string() });
        let title = sv(x, "title");
        let desc = sv(x, "description");
        let mut options: Vec<Value> = x
            .get("options")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|o| json!({ "label": o.get("label").or_else(|| o.get("value")).cloned().unwrap_or(json!("")), "description": sv(o, "description") }))
            .collect();
        if kind == "boolean" && options.is_empty() {
            options = vec![json!({ "label": "Ya", "description": "" }), json!({ "label": "Tidak", "description": "" })];
        }
        questions.push(json!({
            "question": if desc.is_empty() { title } else { desc },
            "header": if desc.is_empty() { "" } else { title },
            "options": options,
            "multiple": kind == "multiselect",
            "custom": kind != "boolean" && x.get("custom").and_then(Value::as_bool) != Some(false),
        }));
    }
    if !id.is_empty() {
        reg().forms.insert(id.to_string(), (sid.to_string(), fields));
    }
    let mut o = json!({ "id": id, "sessionID": sid, "questions": questions });
    if let Some(t) = f.pointer("/metadata/tool") {
        o["tool"] = json!({ "messageID": sv(t, "messageID"), "callID": sv(t, "id") });
    }
    o
}

/// Jawaban UI (per pertanyaan, daftar label) → `answer` formulir v2.
pub fn form_answer(fields: &[FormField], answers: &[Vec<String>]) -> Value {
    let mut o = Map::new();
    for (f, a) in fields.iter().zip(answers) {
        let first = a.first().cloned().unwrap_or_default();
        let v = match f.kind.as_str() {
            "multiselect" => json!(a),
            "boolean" => json!(matches!(first.to_lowercase().as_str(), "ya" | "yes" | "true" | "y" | "1")),
            "number" | "integer" => match first.trim().parse::<f64>() {
                Ok(n) => json!(n),
                Err(_) => continue,
            },
            _ => {
                if a.is_empty() {
                    continue;
                }
                json!(a.join(", "))
            }
        };
        o.insert(f.key.clone(), v);
    }
    Value::Object(o)
}

// ---------------------------------------------------------------- event

fn ev(ty: &str, props: Value) -> Value {
    json!({ "type": ty, "properties": props })
}

#[derive(Default)]
struct Mirror {
    session: String,
    /// Pesan v2 yang dibangun ulang dari event (bentuk sama dengan `GET /message`).
    msg: Value,
    /// slot (`r0`, `t0`, `c<callID>`) → indeks di `content`.
    slots: HashMap<String, usize>,
    parent: Option<String>,
}

impl Mirror {
    fn content(&mut self) -> &mut Vec<Value> {
        if !self.msg.get("content").is_some_and(Value::is_array) {
            self.msg["content"] = json!([]);
        }
        self.msg["content"].as_array_mut().expect("array")
    }
    fn slot(&mut self, key: String, init: Value) -> usize {
        if let Some(i) = self.slots.get(&key) {
            return *i;
        }
        let c = self.content();
        c.push(init);
        let i = c.len() - 1;
        self.slots.insert(key, i);
        i
    }
}

/// Penerjemah event v2 → event v1 untuk satu langganan direktori.
pub struct EventConv {
    dir: String,
    raw_dir: String,
    tool_calls: HashMap<String, u32>,
    mine: HashSet<String>,
    msgs: HashMap<String, Mirror>,
    order: VecDeque<String>,
    last_user: HashMap<String, String>,
    /// Catatan `<zandor-attachments>` (event `session.synthetic`) yang menunggu pesan pengguna berikutnya per sesi.
    notes: HashMap<String, Vec<String>>,
}

const MAX_MIRRORS: usize = 64;

impl EventConv {
    pub fn new(dir: &str) -> Self {
        Self { dir: super::projects::path_key(dir), raw_dir: dir.to_string(), tool_calls: HashMap::new(), mine: HashSet::new(), msgs: HashMap::new(), order: VecDeque::new(), last_user: HashMap::new(), notes: HashMap::new() }
    }

    fn accept(&mut self, e: &Value, sid: &str) -> bool {
        if let Some(loc) = e.pointer("/location/directory").and_then(Value::as_str) {
            if super::projects::path_key(loc) != self.dir {
                return false;
            }
            if !sid.is_empty() && self.mine.insert(sid.to_string()) {
                remember_session(sid, loc);
            }
            return !sid.is_empty();
        }
        if sid.is_empty() {
            return false;
        }
        if self.mine.contains(sid) {
            return true;
        }
        if session_dir_key(sid).as_deref() == Some(self.dir.as_str()) {
            self.mine.insert(sid.to_string());
            return true;
        }
        false
    }

    fn mirror(&mut self, sid: &str, mid: &str, created: f64) -> &mut Mirror {
        if !self.msgs.contains_key(mid) {
            self.order.push_back(mid.to_string());
            while self.order.len() > MAX_MIRRORS {
                if let Some(old) = self.order.pop_front() {
                    self.msgs.remove(&old);
                }
            }
            let parent = self.last_user.get(sid).cloned();
            self.msgs.insert(
                mid.to_string(),
                Mirror { session: sid.to_string(), msg: json!({ "id": mid, "type": "assistant", "time": { "created": created }, "content": [] }), slots: HashMap::new(), parent },
            );
        }
        self.msgs.get_mut(mid).expect("mirror")
    }

    fn info_event(&self, mid: &str) -> Option<Value> {
        let m = self.msgs.get(mid)?;
        Some(ev("message.updated", json!({ "info": info_v1(&m.session, &m.msg, m.parent.as_deref())? })))
    }

    fn part_event(&self, mid: &str, idx: usize) -> Option<Value> {
        let m = self.msgs.get(mid)?;
        let item = m.msg.get("content")?.get(idx)?;
        Some(ev("message.part.updated", json!({ "part": part_v1(&m.session, mid, idx, item)? })))
    }

    fn todo_event(sid: &str, item: &Value) -> Option<Value> {
        if sv(item, "name") != "zandor_todowrite" {
            return None;
        }
        let todos = item.pointer("/state/input/todos")?.clone();
        Some(ev("todo.updated", json!({ "sessionID": sid, "todos": todos })))
    }

    /// Satu event v2 mentah → nol atau lebih event v1 mentah (`{type, properties}`).
    pub fn push(&mut self, e: &Value) -> Vec<Value> {
        let ty = sv(e, "type");
        let d = e.get("data").cloned().unwrap_or(Value::Null);
        let sid = d
            .get("sessionID")
            .and_then(Value::as_str)
            .or_else(|| d.pointer("/form/sessionID").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();
        if !self.accept(e, &sid) {
            return vec![];
        }
        let created = e.get("created").and_then(Value::as_f64).unwrap_or_else(|| super::acp::zandor::now_ms() as f64);
        let mid = d.get("assistantMessageID").and_then(Value::as_str).unwrap_or("").to_string();
        let mut out = Vec::new();
        match ty {
            "session.inbox.enqueued" => {
                let item = d.get("item").cloned().unwrap_or(Value::Null);
                if sv(&item, "type") == "user" {
                    let id = sv(&d, "inboxID");
                    let p = item.get("payload").cloned().unwrap_or(Value::Null);
                    let mut m = json!({ "id": id, "type": "user", "time": { "created": created }, "text": sv(&p, "text") });
                    if let Some(f) = p.get("files") {
                        m["files"] = f.clone();
                    }
                    if let Some(v) = message_v1(&sid, &m, None) {
                        out.push(ev("message.updated", json!({ "info": v["info"] })));
                        for p in v["parts"].as_array().into_iter().flatten() {
                            out.push(ev("message.part.updated", json!({ "part": p })));
                        }
                        // Lampiran yang dikirim sebagai catatan synthetic (DOCX, ZIP, …) ikut tampil di pesan ini.
                        for (k, text) in self.notes.remove(&sid).unwrap_or_default().into_iter().enumerate() {
                            out.push(ev("message.part.updated", json!({ "part": { "id": format!("{id}_note{k}"), "messageID": id, "sessionID": sid, "type": "text", "synthetic": true, "text": text } })));
                        }
                    }
                }
            }
            "session.synthetic" => {
                let text = sv(&d, "text");
                if text.starts_with("<zandor-attachments>") {
                    self.notes.entry(sid.clone()).or_default().push(text.to_string());
                }
            }
            "session.inbox.delivered" => {
                if let Some(id) = d.get("inboxID").and_then(Value::as_str) {
                    self.last_user.insert(sid.clone(), id.to_string());
                }
            }
            "session.execution.started" => out.push(ev("session.status", json!({ "sessionID": sid, "status": { "type": "busy" } }))),
            "session.execution.succeeded" | "session.execution.interrupted" => out.push(ev("session.status", json!({ "sessionID": sid, "status": { "type": "idle" } }))),
            "session.execution.failed" => {
                let msg = d.pointer("/error/message").and_then(Value::as_str).unwrap_or("galat engine");
                let name = error_name(d.pointer("/error/type").and_then(Value::as_str).unwrap_or("UnknownError"));
                out.push(ev("session.error", json!({ "sessionID": sid, "error": { "name": name, "data": { "message": msg } } })));
                out.push(ev("session.status", json!({ "sessionID": sid, "status": { "type": "idle" } })));
            }
            "session.status" => {
                let st = d.get("status").cloned().unwrap_or(json!({ "type": "idle" }));
                out.push(ev("session.status", json!({ "sessionID": sid, "status": st })));
            }
            "session.retry.scheduled" => {
                let msg = d.pointer("/error/message").and_then(Value::as_str).unwrap_or("");
                out.push(ev("session.status", json!({ "sessionID": sid, "status": { "type": "retry", "attempt": d.get("attempt").cloned().unwrap_or(json!(1)), "message": msg } })));
            }
            "session.step.started" if !mid.is_empty() => {
                let m = self.mirror(&sid, &mid, created);
                if let Some(a) = d.get("agent") {
                    m.msg["agent"] = a.clone();
                }
                if let Some(model) = d.get("model") {
                    m.msg["model"] = model.clone();
                }
                out.extend(self.info_event(&mid));
            }
            "session.reasoning.started" | "session.text.started" | "session.reasoning.delta" | "session.text.delta" | "session.reasoning.ended" | "session.text.ended" if !mid.is_empty() => {
                let kind = if ty.starts_with("session.reasoning") { "reasoning" } else { "text" };
                let ord = d.get("ordinal").and_then(Value::as_u64).unwrap_or(0);
                let key = format!("{}{ord}", &kind[..1]);
                let m = self.mirror(&sid, &mid, created);
                let fresh = !m.slots.contains_key(&key);
                let idx = m.slot(key, json!({ "type": kind, "text": "" }));
                let item = &mut m.content()[idx];
                if ty.ends_with(".delta") {
                    let delta = sv(&d, "delta").to_string();
                    let cur = sv(item, "text").to_string();
                    item["text"] = json!(cur + &delta);
                    if fresh {
                        out.extend(self.part_event(&mid, idx));
                    } else {
                        out.push(ev("message.part.delta", json!({ "sessionID": sid, "messageID": mid, "partID": part_id(&mid, idx), "field": "text", "delta": delta })));
                    }
                } else {
                    if let Some(t) = d.get("text").and_then(Value::as_str) {
                        item["text"] = json!(t);
                    }
                    out.extend(self.part_event(&mid, idx));
                }
            }
            "session.tool.input.started" | "session.tool.called" | "session.tool.progress" | "session.tool.success" | "session.tool.failed" if !mid.is_empty() => {
                let call = sv(&d, "id").to_string();
                let m = self.mirror(&sid, &mid, created);
                let idx = m.slot(format!("c{call}"), json!({ "type": "tool", "id": call, "name": sv(&d, "name"), "state": { "status": "pending", "input": {} }, "time": { "created": created } }));
                let item = &mut m.content()[idx];
                if let Some(n) = d.get("name").and_then(Value::as_str) {
                    item["name"] = json!(n);
                }
                match ty {
                    "session.tool.called" => {
                        item["state"]["status"] = json!("running");
                        item["state"]["input"] = d.get("input").cloned().unwrap_or(json!({}));
                        item["time"]["ran"] = json!(created);
                    }
                    "session.tool.progress" => {
                        item["state"]["status"] = json!("running");
                        if let Some(meta) = d.get("metadata").and_then(Value::as_object) {
                            let mut cur = item["state"].get("metadata").and_then(Value::as_object).cloned().unwrap_or_default();
                            cur.extend(meta.clone());
                            item["state"]["metadata"] = Value::Object(cur);
                        }
                    }
                    "session.tool.success" => {
                        item["state"]["status"] = json!("completed");
                        item["state"]["content"] = d.get("content").cloned().unwrap_or(json!([]));
                        if let Some(meta) = d.get("metadata") {
                            item["state"]["metadata"] = meta.clone();
                        }
                        item["time"]["completed"] = json!(created);
                    }
                    "session.tool.failed" => {
                        item["state"]["status"] = json!("error");
                        item["state"]["error"] = d.get("error").cloned().unwrap_or(json!({ "message": "gagal" }));
                        item["time"]["completed"] = json!(created);
                    }
                    _ => {}
                }
                let todo = if ty == "session.tool.called" { Self::todo_event(&sid, item) } else { None };
                if ty == "session.tool.called" {
                    let n = self.tool_calls.entry(sid.clone()).or_insert(0);
                    *n += 1;
                    if *n == super::acp::zandor::TOOL_COUNT_THRESHOLD && !cfg!(test) {
                        tool_count_trigger(&self.raw_dir, &sid);
                    }
                }
                out.extend(self.part_event(&mid, idx));
                out.extend(todo);
            }
            "session.step.ended" | "session.step.failed" if !mid.is_empty() => {
                let m = self.mirror(&sid, &mid, created);
                for k in ["finish", "cost", "tokens", "error"] {
                    if let Some(v) = d.get(k) {
                        m.msg[k] = v.clone();
                    }
                }
                if ty == "session.step.failed" && m.msg.get("finish").is_none() {
                    m.msg["finish"] = json!("error");
                }
                m.msg["time"]["completed"] = json!(created);
                let (s, msg) = (m.session.clone(), m.msg.clone());
                out.extend(self.info_event(&mid));
                if let Some(f) = step_finish(&s, &msg) {
                    out.push(ev("message.part.updated", json!({ "part": f })));
                }
            }
            "session.message.content.updated" => {
                let mid = sv(&d, "messageID").to_string();
                if !mid.is_empty() {
                    let m = self.mirror(&sid, &mid, created);
                    m.msg["content"] = d.get("content").cloned().unwrap_or(json!([]));
                    m.slots.clear();
                    let n = m.msg["content"].as_array().map(Vec::len).unwrap_or(0);
                    for i in 0..n {
                        let item = m.msg["content"][i].clone();
                        let key = match sv(&item, "type") {
                            "tool" => format!("c{}", sv(&item, "id")),
                            _ => format!("x{i}"),
                        };
                        m.slots.insert(key, i);
                    }
                    for i in 0..n {
                        out.extend(self.part_event(&mid, i));
                    }
                }
            }
            "session.renamed" => out.push(ev("session.updated", json!({ "sessionID": sid, "info": { "id": sid, "title": sv(&d, "title"), "time": { "updated": created } } }))),
            "session.revert.staged" => {
                let m = d.pointer("/revert/messageID").cloned().unwrap_or(Value::Null);
                out.push(ev("session.updated", json!({ "sessionID": sid, "info": { "id": sid, "revert": { "messageID": m } } })));
            }
            // Ringkasan tersimpan sebagai pesan `compaction` tanpa event per pesan; UI memuat ulang riwayat.
            "session.compaction.ended" => out.push(ev("zandor.session.reload", json!({ "sessionID": sid }))),
            "session.revert.cleared" => out.push(ev("session.updated", json!({ "sessionID": sid, "info": { "id": sid } }))),
            "session.revert.committed" => {
                // Pesan yang di-rewind dibuang permanen (v1: `message.removed` per pesan). Buang dulu, baru tanda revert.
                if let Some(to) = d.get("to").and_then(Value::as_str) {
                    out.push(ev("zandor.messages.truncated", json!({ "sessionID": sid, "messageID": to })));
                }
                out.push(ev("session.updated", json!({ "sessionID": sid, "info": { "id": sid } })));
            }
            "permission.asked" => out.push(ev("permission.asked", permission_v1(&d))),
            "permission.replied" => out.push(ev("permission.replied", json!({ "sessionID": sid, "requestID": sv(&d, "requestID"), "reply": sv(&d, "reply") }))),
            "form.created" => {
                if let Some(f) = d.get("form") {
                    out.push(ev("question.asked", form_v1(f)));
                }
            }
            "form.replied" => out.push(ev("question.replied", json!({ "sessionID": sid, "requestID": sv(&d, "id") }))),
            "form.cancelled" => out.push(ev("question.rejected", json!({ "sessionID": sid, "requestID": sv(&d, "id") }))),
            _ => {}
        }
        out
    }
}

// ---------------------------------------------------------------- harga

/// Tarif v2 (`cost: [{input, output, cache:{read, write}}]`, tingkat pertama) → objek tarif v1.
pub fn cost_v1(cost: Option<&Value>) -> Option<Value> {
    let c = match cost? {
        Value::Array(a) => a.first()?.clone(),
        v @ Value::Object(_) => v.clone(),
        _ => return None,
    };
    let num = |p: &str| c.pointer(p).and_then(Value::as_f64).unwrap_or(0.);
    Some(json!({
        "input": num("/input"), "output": num("/output"),
        "cache_read": c.pointer("/cache/read").or_else(|| c.get("cache_read")).and_then(Value::as_f64).unwrap_or(0.),
        "cache_write": c.pointer("/cache/write").or_else(|| c.get("cache_write")).and_then(Value::as_f64).unwrap_or(0.),
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn catatan_lampiran_menempel_ke_pesan_pengguna() {
        let note = "<zandor-attachments>
keterangan
- a.docx: C:/x/a.docx
</zandor-attachments>";
        let list = vec![
            serde_json::json!({ "id": "msg_1", "type": "synthetic", "text": note, "time": { "created": 1 } }),
            serde_json::json!({ "id": "msg_2", "type": "user", "text": "halo", "time": { "created": 2 } }),
        ];
        let v = messages_v1("s", &list);
        assert_eq!(v.len(), 1);
        let names = v[0].parts.iter().filter_map(|p| match &p.kind {
            crate::core::types::PartKind::Text { text, synthetic: true } => Some(crate::core::attachments::attachments_from_note(text)),
            _ => None,
        }).flatten().map(|a| a.0).collect::<Vec<_>>();
        assert_eq!(names, vec!["a.docx".to_string()]);
    }

    use super::*;

    const DIR: &str = r"C:\w";
    fn loc() -> Value {
        json!({ "directory": DIR })
    }

    #[test]
    fn nama_dan_isian_tool() {
        assert_eq!(tool_name("shell"), "bash");
        assert_eq!(tool_name("subagent"), "task");
        assert_eq!(tool_name("zandor_job_start"), "job_start");
        assert_eq!(tool_name("zandor_zandor_app"), "zandor_app");
        assert_eq!(tool_name("zandor_todowrite"), "todowrite");
        assert_eq!(tool_name("github_search"), "github_search");
        assert_eq!(tool_input("write", &json!({"path": "a.txt", "content": "x"}))["filePath"], "a.txt");
        assert_eq!(tool_input("skill", &json!({"id": "s"}))["name"], "s");
    }

    #[test]
    fn pesan_rekaman_v2_menjadi_v1() {
        let list = vec![
            json!({"id":"msg_3","time":{"created":3},"type":"idle","outcome":"succeeded"}),
            json!({"id":"msg_2","time":{"created":2,"completed":5},"type":"assistant","agent":"build","model":{"id":"m","providerID":"mock"},
                "content":[{"type":"reasoning","text":"pikir"},{"type":"tool","id":"call_1","name":"shell","state":{"status":"completed","input":{"command":"echo hi","description":"Cetak"},"content":[{"type":"text","text":"hi\n"}],"metadata":{"exit":0}},"time":{"created":2,"ran":3,"completed":4}}],
                "finish":"tool-calls","cost":0.5,"tokens":{"input":10,"output":2,"reasoning":0,"cache":{"read":1,"write":0}}}),
            json!({"id":"msg_1","time":{"created":1},"type":"user","text":"halo"}),
        ];
        let msgs = messages_v1("ses", &list);
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0].info.role, Role::User);
        let a = &msgs[1];
        assert_eq!(a.info.parent_id.as_deref(), Some("msg_1"));
        assert_eq!(a.info.provider_id.as_deref(), Some("mock"));
        assert_eq!(a.info.completed, Some(5.));
        assert_eq!(a.parts.len(), 3);
        match &a.parts[1].kind {
            PartKind::Tool { tool, call_id, state } => {
                assert_eq!(tool, "bash");
                assert_eq!(call_id, "call_1");
                assert_eq!(state.status, ToolStatus::Completed);
                assert_eq!(state.output.as_deref(), Some("hi\n"));
                assert_eq!(state.time, Some((3., Some(4.))));
            }
            k => panic!("{k:?}"),
        }
        assert!(matches!(a.parts[2].kind, PartKind::StepFinish { .. }));
    }

    #[test]
    fn galat_tool_dan_galat_pesan() {
        let m = json!({"id":"msg_9","time":{"created":1},"type":"assistant","content":[{"type":"tool","id":"c","name":"write","state":{"status":"error","input":{"path":"x"},"error":{"type":"tool.execution","message":"rusak"}}}],"error":{"type":"provider","message":"kuota habis"}});
        let v = to_message(&message_v1("s", &m, None).unwrap()).unwrap();
        assert_eq!(v.info.error.as_ref().unwrap().message, "kuota habis");
        match &v.parts[0].kind {
            PartKind::Tool { state, .. } => {
                assert_eq!(state.error.as_deref(), Some("rusak"));
                assert_eq!(state.input.get("filePath").and_then(Value::as_str), Some("x"));
            }
            k => panic!("{k:?}"),
        }
        let batal = json!({"id":"msg_8","time":{"created":1},"type":"assistant","content":[],"error":{"type":"aborted","message":"Step interrupted"}});
        let v = to_message(&message_v1("s", &batal, None).unwrap()).unwrap();
        assert_eq!(v.info.error.as_ref().unwrap().name, "MessageAbortedError", "pembatalan v2 tampil sebagai Dibatalkan");
    }

    #[test]
    fn compaction_jadi_batas_giliran_dan_ringkasan() {
        let list = vec![
            json!({"id":"msg_X_91","type":"user","time":{"created":1},"text":"halo"}),
            json!({"id":"msg_X_92","type":"assistant","time":{"created":2,"completed":3},"content":[{"type":"text","text":"hai"}],"finish":"stop"}),
            json!({"id":"msg_X_122","type":"compaction","time":{"created":4},"status":"completed","reason":"manual","summary":"## Ringkasan"}),
            json!({"id":"msg_X_126","type":"assistant","time":{"created":5,"completed":6},"content":[{"type":"text","text":"siap"}],"finish":"stop"}),
        ];
        let v = messages_v1("s", &list);
        let ids: Vec<&str> = v.iter().map(|m| m.info.id.as_str()).collect();
        assert_eq!(ids, vec!["msg_X_91", "msg_X_92", "msg_X_122", "msg_X_122_ringkasan", "msg_X_126"]);
        assert_eq!(v[2].info.role, Role::User, "compaction membuka giliran baru");
        assert_eq!(v[3].info.role, Role::Assistant);
        assert_eq!(crate::core::chat::message_text(&v[3]), "## Ringkasan");
        assert_eq!(v[4].info.parent_id.as_deref(), Some("msg_X_122"));
        assert_eq!(engine_id("msg_X_122_ringkasan"), "msg_X_122");
    }

    #[test]
    fn write_v2_bisa_di_rewind_tanpa_git() {
        let tulis = |id: &str, out: &str| json!({"type":"tool","id":id,"name":"write","state":{"status":"completed","input":{"content":"halo\n","path":"C:\\k\\a.txt"},"content":[{"type":"text","text":out}],"metadata":{"truncated":false}},"time":{"created":1,"ran":2,"completed":3}});
        let m = json!({"id":"msg_5","time":{"created":1},"type":"assistant","content":[tulis("c1", "Created file successfully: a.txt"), tulis("c2", "Wrote file successfully: a.txt")]});
        let v = to_message(&message_v1("s", &m, None).unwrap()).unwrap();
        let ch = crate::core::rewind::changes_from_messages(&[v], "msg_5");
        assert_eq!(ch.len(), 2);
        assert_eq!((ch[0].status.as_str(), ch[0].patch.is_empty()), ("added", false), "berkas baru: patch tambah-semua agar rewind menghapusnya");
        assert_eq!((ch[1].status.as_str(), ch[1].patch.is_empty()), ("modified", true), "menimpa berkas lama: isi lama tidak diketahui");
    }

    #[test]
    fn izin_dan_formulir() {
        let p = to_permission(&permission_v1(&json!({"id":"per_1","sessionID":"s","action":"shell","resources":["echo hi"],"save":["echo *"],"source":{"type":"tool","messageID":"m","id":"c"}}))).unwrap();
        assert_eq!(p.permission, "bash");
        assert_eq!(p.patterns, vec!["echo hi"]);
        assert_eq!(p.always, vec!["echo *"]);
        assert_eq!(p.tool.unwrap().call_id, "c");
        assert_eq!(permission_session("per_1").as_deref(), Some("s"));

        let f = json!({"id":"frm_1","sessionID":"s","title":"Questions","metadata":{"kind":"question","tool":{"messageID":"m","id":"c"}},
            "fields":[{"key":"q0","title":"Warna","description":"Pilih warna?","type":"string","options":[{"value":"Merah","label":"Merah"}],"custom":true},
                      {"key":"q1","title":"Fitur","description":"Fitur apa?","type":"multiselect","options":[{"value":"A","label":"A"},{"value":"B","label":"B"}]}]});
        let q = to_question(&form_v1(&f)).unwrap();
        assert_eq!(q.questions.len(), 2);
        assert_eq!(q.questions[0].question, "Pilih warna?");
        assert!(q.questions[1].multiple);
        let (sid, fields) = form_info("frm_1").unwrap();
        assert_eq!(sid, "s");
        let a = form_answer(&fields, &[vec!["Merah".into()], vec!["A".into(), "B".into()]]);
        assert_eq!(a, json!({"q0": "Merah", "q1": ["A", "B"]}));
    }

    fn e(ty: &str, data: Value, with_loc: bool) -> Value {
        let mut v = json!({"id":"evt","created":100,"type":ty,"data":data});
        if with_loc {
            v["location"] = loc();
        }
        v
    }

    fn conv_all(c: &mut EventConv, evs: &[Value]) -> Vec<EngineEvent> {
        evs.iter().flat_map(|x| c.push(x)).filter_map(|x| to_engine_event(&x)).collect()
    }

    #[test]
    fn event_rekaman_menjadi_event_v1() {
        let mut c = EventConv::new(DIR);
        let s = "ses_ev1";
        let m = "msg_a";
        let evs = vec![
            e("session.inbox.enqueued", json!({"inboxID":"msg_u","sessionID":s,"item":{"type":"user","payload":{"text":"halo"}}}), true),
            e("session.execution.started", json!({"sessionID":s}), false),
            e("session.inbox.delivered", json!({"sessionID":s,"inboxID":"msg_u"}), true),
            e("session.step.started", json!({"sessionID":s,"assistantMessageID":m,"agent":"build","model":{"id":"m","providerID":"mock"}}), true),
            e("session.reasoning.started", json!({"sessionID":s,"assistantMessageID":m,"ordinal":0}), true),
            e("session.reasoning.delta", json!({"sessionID":s,"assistantMessageID":m,"ordinal":0,"delta":"pikir"}), true),
            e("session.tool.input.started", json!({"sessionID":s,"assistantMessageID":m,"id":"call_1","name":"zandor_todowrite"}), true),
            e("session.reasoning.ended", json!({"sessionID":s,"assistantMessageID":m,"ordinal":0,"text":"pikir"}), true),
            e("session.tool.called", json!({"sessionID":s,"assistantMessageID":m,"id":"call_1","input":{"todos":[{"content":"A","status":"in_progress"}]}}), true),
            e("session.tool.success", json!({"sessionID":s,"assistantMessageID":m,"id":"call_1","content":[{"type":"text","text":"ok"}]}), true),
            e("session.step.ended", json!({"sessionID":s,"assistantMessageID":m,"finish":"tool-calls","tokens":{"input":1,"output":1,"reasoning":0,"cache":{"read":0,"write":0}},"cost":0}), true),
            e("session.execution.succeeded", json!({"sessionID":s}), false),
            e("session.renamed", json!({"sessionID":s,"title":"Judul"}), true),
        ];
        let out = conv_all(&mut c, &evs);
        let names: Vec<&str> = out.iter().map(EngineEvent::name).collect();
        assert_eq!(names.first(), Some(&"MessageUpdated"));
        assert!(names.contains(&"PartDelta"));
        assert!(names.contains(&"TodoUpdated"));
        assert!(out.iter().any(|x| matches!(x, EngineEvent::SessionStatus { status: SessionRunStatus::Busy, .. })));
        assert!(matches!(out.iter().rev().nth(1), Some(EngineEvent::SessionStatus { status: SessionRunStatus::Idle, .. })));
        assert!(matches!(out.last(), Some(EngineEvent::SessionUpdated { title: Some(t), .. }) if t == "Judul"));
        // id part dari event sama dengan id part dari daftar pesan (indeks content)
        let tool_part = out.iter().rev().find_map(|x| match x {
            EngineEvent::PartUpdated(p) if matches!(p.kind, PartKind::Tool { .. }) => Some(p.id.clone()),
            _ => None,
        });
        assert_eq!(tool_part.as_deref(), Some(part_id(m, 1).as_str()));
        let asst = out.iter().find_map(|x| match x {
            EngineEvent::MessageUpdated(i) if i.role == Role::Assistant => Some(i.clone()),
            _ => None,
        });
        assert_eq!(asst.unwrap().parent_id.as_deref(), Some("msg_u"));
    }

    #[test]
    fn event_folder_lain_diabaikan() {
        let mut c = EventConv::new(DIR);
        let mut x = e("session.inbox.enqueued", json!({"inboxID":"msg_u","sessionID":"ses_lain","item":{"type":"user","payload":{"text":"x"}}}), false);
        x["location"] = json!({"directory": r"C:\lain"});
        assert!(c.push(&x).is_empty());
        assert!(c.push(&e("session.execution.started", json!({"sessionID":"ses_lain"}), false)).is_empty());
    }

    #[test]
    fn tarif_v2() {
        let c = cost_v1(Some(&json!([{"input": 1.5, "output": 3, "cache": {"read": 0.1, "write": 0.2}}]))).unwrap();
        assert_eq!(c["input"], 1.5);
        assert_eq!(c["cache_write"], 0.2);
        assert!(cost_v1(None).is_none());
    }
}
