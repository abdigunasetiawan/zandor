//! Model data chat — port 1:1 packages/core/src/chat/types.ts.
//! Normalisasi defensif atas JSON engine (input tak tepercaya): data tak dikenal tidak merusak tampilan.
#![allow(dead_code)]
use serde_json::{Map, Value};

pub type Obj = Map<String, Value>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TokenUsage {
    pub input: f64,
    pub output: f64,
    pub reasoning: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub total: f64,
    /// `true` bila objek token sumber memuat rincian cache (`cache.{read,write}` atau `cache_read`/`cache_write`),
    /// termasuk saat nilainya `0`. `false` bila sumber atau transkrip lama tidak melaporkannya.
    pub cache_reported: bool,
    /// Isi jendela konteks pada permintaan model terakhir, bila sumber melaporkannya terpisah (agent ACP:
    /// `usage_update.used`). `None` = pakai `input`. Untuk agent ACP `input` adalah JUMLAH semua panggilan model dalam
    /// satu giliran, jadi tidak boleh dibaca sebagai isi konteks.
    pub context: Option<f64>,
    /// `input` adalah total per giliran (agent ACP), bukan isi konteks satu permintaan.
    pub per_turn: bool,
}

impl TokenUsage {
    /// Token isi konteks terakhir yang bisa dipercaya.
    pub fn context_tokens(&self) -> Option<f64> {
        match self.context {
            Some(c) if c > 0. => Some(c),
            _ if self.per_turn => None,
            _ if self.input > 0. => Some(self.input),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MessageError {
    pub name: String,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MessageInfo {
    pub id: String,
    pub session_id: String,
    pub role: Role,
    pub created: f64,
    pub completed: Option<f64>,
    pub parent_id: Option<String>,
    pub agent: Option<String>,
    pub provider_id: Option<String>,
    /// Varian model (tingkat penalaran) yang diminta pesan pengguna; None = bawaan/tidak tercatat.
    pub variant: Option<String>,
    pub model_id: Option<String>,
    pub finish: Option<String>,
    pub error: Option<MessageError>,
    pub tokens: Option<TokenUsage>,
    pub cost: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolStatus {
    Pending,
    Running,
    Completed,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolState {
    pub status: ToolStatus,
    pub input: Obj,
    pub output: Option<String>,
    pub error: Option<String>,
    pub title: Option<String>,
    pub metadata: Option<Obj>,
    pub time: Option<(f64, Option<f64>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PartKind {
    Text { text: String, synthetic: bool },
    Reasoning { text: String },
    Tool { tool: String, call_id: String, state: ToolState },
    StepFinish { reason: String, cost: f64, tokens: TokenUsage },
    File { mime: String, filename: Option<String>, url: String },
    /// Penanda ringkasan percakapan (compaction); `auto` = dipicu otomatis karena konteks hampir penuh.
    Compaction { auto: bool },
    Other { raw_type: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct MessagePart {
    pub id: String,
    pub message_id: String,
    pub session_id: String,
    pub kind: PartKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatMessage {
    pub info: MessageInfo,
    pub parts: Vec<MessagePart>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolRef {
    pub message_id: String,
    pub call_id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PermissionRequest {
    pub id: String,
    pub session_id: String,
    pub permission: String,
    pub patterns: Vec<String>,
    pub metadata: Obj,
    pub always: Vec<String>,
    pub tool: Option<ToolRef>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionReply {
    Once,
    Always,
    Reject,
}
impl PermissionReply {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Always => "always",
            Self::Reject => "reject",
        }
    }
    fn parse(v: &Value) -> Option<Self> {
        match v.as_str()? {
            "once" => Some(Self::Once),
            "always" => Some(Self::Always),
            "reject" => Some(Self::Reject),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuestionOption {
    pub label: String,
    pub description: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct QuestionItem {
    pub question: String,
    pub header: String,
    pub options: Vec<QuestionOption>,
    pub multiple: bool,
    pub custom: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct QuestionRequest {
    pub id: String,
    pub session_id: String,
    pub questions: Vec<QuestionItem>,
    pub tool: Option<ToolRef>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TodoStatus {
    Pending,
    InProgress,
    Completed,
    Cancelled,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    High,
    Medium,
    Low,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Todo {
    pub content: String,
    pub status: TodoStatus,
    pub priority: Priority,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SessionRunStatus {
    Idle,
    Busy,
    Retry { attempt: f64, message: String },
}

#[derive(Clone, Debug, PartialEq)]
pub enum EngineEvent {
    MessageUpdated(MessageInfo),
    MessageRemoved { session_id: String, message_id: String },
    /// Pesan `from` dan semua sesudahnya dibuang (engine v2: `session.revert.committed`, mis. prompt baru setelah
    /// rewind). v1 mengirim `message.removed` per pesan; v2 hanya batasnya.
    MessagesTruncated { session_id: String, from: String },
    PartUpdated(MessagePart),
    PartRemoved { session_id: String, message_id: String, part_id: String },
    PartDelta { session_id: String, message_id: String, part_id: String, field: String, delta: String },
    SessionStatus { session_id: String, status: SessionRunStatus },
    /// `session.updated`: revert + metadata sesi. `title` datang dari engine (judul otomatis dibuat async setelah
    /// pesan pertama), jadi sidebar harus ikut diperbarui tanpa memuat ulang daftar.
    SessionUpdated { session_id: String, revert: Option<String>, title: Option<String>, updated: Option<f64> },
    SessionError { session_id: Option<String>, error: MessageError },
    PermissionAsked(PermissionRequest),
    PermissionReplied { session_id: String, request_id: String, reply: PermissionReply },
    QuestionAsked(QuestionRequest),
    QuestionClosed { session_id: String, request_id: String, answered: bool },
    TodoUpdated { session_id: String, todos: Vec<Todo> },
    /// Riwayat sesi berubah di engine tanpa event per pesan (engine v2: compaction selesai); muat ulang.
    SessionReload { session_id: String },
}

impl EngineEvent {
    /// Nama varian (murah; pengganti `format!("{:?}")` yang ikut mencetak seluruh payload).
    pub fn name(&self) -> &'static str {
        use EngineEvent::*;
        match self {
            MessageUpdated(_) => "MessageUpdated",
            MessageRemoved { .. } => "MessageRemoved",
            MessagesTruncated { .. } => "MessagesTruncated",
            PartUpdated(_) => "PartUpdated",
            PartRemoved { .. } => "PartRemoved",
            PartDelta { .. } => "PartDelta",
            SessionStatus { .. } => "SessionStatus",
            SessionUpdated { .. } => "SessionUpdated",
            SessionError { .. } => "SessionError",
            PermissionAsked(_) => "PermissionAsked",
            PermissionReplied { .. } => "PermissionReplied",
            QuestionAsked(_) => "QuestionAsked",
            QuestionClosed { .. } => "QuestionClosed",
            TodoUpdated { .. } => "TodoUpdated",
            SessionReload { .. } => "SessionReload",
        }
    }

    /// Sesi yang dituju event (bila ada).
    pub fn session_id(&self) -> Option<&str> {
        use EngineEvent::*;
        Some(match self {
            MessageUpdated(i) => &i.session_id,
            MessageRemoved { session_id, .. }
            | MessagesTruncated { session_id, .. }
            | PartRemoved { session_id, .. }
            | PartDelta { session_id, .. }
            | SessionStatus { session_id, .. }
            | SessionUpdated { session_id, .. }
            | PermissionReplied { session_id, .. }
            | QuestionClosed { session_id, .. }
            | TodoUpdated { session_id, .. }
            | SessionReload { session_id } => session_id,
            PartUpdated(p) => &p.session_id,
            PermissionAsked(r) => &r.session_id,
            QuestionAsked(q) => &q.session_id,
            SessionError { session_id, .. } => return session_id.as_deref(),
        })
    }
}

// ---------- normalisasi ----------

fn s(o: &Obj, k: &str) -> Option<String> {
    o.get(k).and_then(Value::as_str).map(String::from)
}
fn ne(o: &Obj, k: &str) -> Option<String> {
    s(o, k).filter(|x| !x.is_empty())
}
fn n(o: &Obj, k: &str, d: f64) -> f64 {
    o.get(k).and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(d)
}
fn obj<'a>(o: &'a Obj, k: &str) -> Option<&'a Obj> {
    o.get(k).and_then(Value::as_object)
}

/// Status jalan sesi dari objek `{ type: "busy" | "retry" | "idle", ... }` (event `session.status` dan
/// `GET /session/status`).
pub fn parse_run_status(st: &Obj) -> SessionRunStatus {
    match st.get("type").and_then(Value::as_str) {
        Some("busy") => SessionRunStatus::Busy,
        Some("retry") => SessionRunStatus::Retry { attempt: n(st, "attempt", 0.), message: s(st, "message").unwrap_or_default() },
        _ => SessionRunStatus::Idle,
    }
}
fn strs(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default()
}
fn tool_ref(o: &Obj) -> Option<ToolRef> {
    let t = obj(o, "tool")?;
    Some(ToolRef { message_id: ne(t, "messageID")?, call_id: ne(t, "callID")? })
}

fn usage(v: Option<&Obj>) -> TokenUsage {
    let e = Obj::new();
    let o = v.unwrap_or(&e);
    let (input, output, reasoning) = (n(o, "input", 0.), n(o, "output", 0.), n(o, "reasoning", 0.));
    let has_num = |m: &Obj, k: &str| m.get(k).and_then(Value::as_f64).is_some_and(f64::is_finite);
    let cache = obj(o, "cache");
    let cache_reported = cache.is_some_and(|c| has_num(c, "read") || has_num(c, "write"))
        || has_num(o, "cache_read")
        || has_num(o, "cache_write");
    let cache_read = cache.map(|c| n(c, "read", 0.)).unwrap_or_else(|| n(o, "cache_read", 0.));
    let cache_write = cache.map(|c| n(c, "write", 0.)).unwrap_or_else(|| n(o, "cache_write", 0.));
    let default_total = input + output + reasoning + cache_read + cache_write;
    TokenUsage {
        input,
        output,
        reasoning,
        cache_read,
        cache_write,
        total: n(o, "total", default_total),
        cache_reported,
        context: o.get("context").and_then(Value::as_f64).filter(|v| v.is_finite() && *v > 0.),
        per_turn: o.get("perTurn").and_then(Value::as_bool).unwrap_or(false),
    }
}

pub fn to_message_error(v: Option<&Value>) -> Option<MessageError> {
    let o = v?.as_object()?;
    let e = Obj::new();
    let data = obj(o, "data").unwrap_or(&e);
    let name = s(o, "name").unwrap_or_else(|| "UnknownError".into());
    let message = s(data, "message").or_else(|| s(o, "message")).unwrap_or_else(|| name.clone());
    Some(MessageError { name, message })
}

pub fn to_message_info(raw: Option<&Value>) -> Option<MessageInfo> {
    let o = raw?.as_object()?;
    let id = ne(o, "id")?;
    let session_id = ne(o, "sessionID")?;
    let role = match o.get("role")?.as_str()? {
        "user" => Role::User,
        "assistant" => Role::Assistant,
        _ => return None,
    };
    let e = Obj::new();
    let t = obj(o, "time").unwrap_or(&e);
    let model = obj(o, "model").unwrap_or(&e);
    Some(MessageInfo {
        id,
        session_id,
        role,
        created: n(t, "created", 0.),
        completed: t.get("completed").and_then(Value::as_f64),
        parent_id: ne(o, "parentID"),
        agent: ne(o, "agent").or_else(|| ne(o, "mode")),
        provider_id: ne(o, "providerID").or_else(|| ne(model, "providerID")),
        variant: ne(o, "variant").or_else(|| ne(model, "variant")),
        model_id: ne(o, "modelID").or_else(|| ne(model, "modelID")),
        finish: ne(o, "finish"),
        error: to_message_error(o.get("error")),
        tokens: obj(o, "tokens").map(|t| usage(Some(t))),
        cost: o.get("cost").and_then(Value::as_f64),
    })
}

fn to_tool_state(raw: Option<&Value>) -> ToolState {
    let e = Obj::new();
    let o = raw.and_then(Value::as_object).unwrap_or(&e);
    let status = match o.get("status").and_then(Value::as_str) {
        Some("running") => ToolStatus::Running,
        Some("completed") => ToolStatus::Completed,
        Some("error") => ToolStatus::Error,
        _ => ToolStatus::Pending,
    };
    ToolState {
        status,
        input: obj(o, "input").cloned().unwrap_or_default(),
        output: s(o, "output"),
        error: s(o, "error"),
        title: s(o, "title"),
        metadata: obj(o, "metadata").cloned(),
        time: obj(o, "time").map(|t| (n(t, "start", 0.), t.get("end").and_then(Value::as_f64))),
    }
}

pub fn to_part(raw: Option<&Value>) -> Option<MessagePart> {
    let o = raw?.as_object()?;
    let id = ne(o, "id")?;
    let message_id = ne(o, "messageID")?;
    let session_id = ne(o, "sessionID")?;
    let ty = ne(o, "type")?;
    let kind = match ty.as_str() {
        "text" => PartKind::Text {
            text: s(o, "text").unwrap_or_default(),
            synthetic: o.get("synthetic").and_then(Value::as_bool) == Some(true),
        },
        "reasoning" => PartKind::Reasoning { text: s(o, "text").unwrap_or_default() },
        "tool" => PartKind::Tool {
            tool: s(o, "tool").unwrap_or_else(|| "?".into()),
            call_id: s(o, "callID").unwrap_or_else(|| id.clone()),
            state: to_tool_state(o.get("state")),
        },
        "step-finish" => PartKind::StepFinish {
            reason: s(o, "reason").unwrap_or_default(),
            cost: n(o, "cost", 0.),
            tokens: usage(obj(o, "tokens")),
        },
        "file" => PartKind::File {
            mime: s(o, "mime").unwrap_or_else(|| "application/octet-stream".into()),
            url: s(o, "url").unwrap_or_default(),
            filename: ne(o, "filename"),
        },
        "compaction" => PartKind::Compaction { auto: o.get("auto").and_then(Value::as_bool).unwrap_or(false) },
        _ => PartKind::Other { raw_type: ty },
    };
    Some(MessagePart { id, message_id, session_id, kind })
}

pub fn to_message(raw: &Value) -> Option<ChatMessage> {
    let o = raw.as_object()?;
    let info = to_message_info(o.get("info"))?;
    let mut parts: Vec<MessagePart> = o
        .get("parts")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|p| to_part(Some(p))).collect())
        .unwrap_or_default();
    parts.sort_by(|a, b| a.id.cmp(&b.id));
    Some(ChatMessage { info, parts })
}

pub fn to_permission(raw: &Value) -> Option<PermissionRequest> {
    let o = raw.as_object()?;
    Some(PermissionRequest {
        id: ne(o, "id")?,
        session_id: ne(o, "sessionID")?,
        permission: s(o, "permission").unwrap_or_else(|| "unknown".into()),
        patterns: strs(o.get("patterns")),
        metadata: obj(o, "metadata").cloned().unwrap_or_default(),
        always: strs(o.get("always")),
        tool: tool_ref(o),
    })
}

pub fn to_question(raw: &Value) -> Option<QuestionRequest> {
    let o = raw.as_object()?;
    let id = ne(o, "id")?;
    let session_id = ne(o, "sessionID")?;
    // Model kadang mengirim `questions` sebagai string JSON. Tetap dibaca bila bisa.
    let list: Value = match o.get("questions") {
        Some(Value::String(txt)) => serde_json::from_str(txt).unwrap_or(Value::Array(vec![])),
        Some(v) => v.clone(),
        None => Value::Array(vec![]),
    };
    let mut questions = Vec::new();
    for q in list.as_array().into_iter().flatten() {
        let Some(q) = q.as_object() else { continue };
        let Some(text) = ne(q, "question") else { continue };
        let options = q
            .get("options")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|o| {
                        let o = o.as_object()?;
                        Some(QuestionOption { label: ne(o, "label")?, description: s(o, "description").unwrap_or_default() })
                    })
                    .collect()
            })
            .unwrap_or_default();
        questions.push(QuestionItem {
            question: text,
            header: s(q, "header").unwrap_or_default().chars().take(60).collect(),
            options,
            multiple: q.get("multiple").and_then(Value::as_bool) == Some(true),
            custom: q.get("custom").and_then(Value::as_bool) != Some(false),
        });
    }
    // Permintaan rusak tetap dikembalikan: engine menunggu jawabannya, pengguna harus bisa melewatinya.
    if questions.is_empty() {
        questions.push(QuestionItem { question: String::new(), header: String::new(), options: vec![], multiple: false, custom: true });
    }
    Some(QuestionRequest { id, session_id, questions, tool: tool_ref(o) })
}

/// Daftar tugas dari pemanggilan tool todo apa pun: `todowrite` (opencode/Claude), `write_todos` (Gemini),
/// `update_plan` (Codex), `todo_write`, tool MCP `zandor_todowrite`, dll. `name` = nama/judul tool. Array diambil dari
/// `todos`, atau `plan`/`steps`/`tasks`/`items` bila namanya memang tool todo. `None` = bukan tool todo.
pub fn todo_call(name: &str, input: &Obj) -> Option<Vec<Todo>> {
    let n = name.to_ascii_lowercase();
    let named = n.contains("todo") || n.contains("update_plan") || n.contains("update_steps") || n.contains("taskcreate") || n.contains("taskupdate");
    let keys: &[&str] = if named { &["todos", "plan", "steps", "tasks", "items"] } else { &["todos"] };
    let raw = keys.iter().find_map(|k| input.get(*k).filter(|v| v.is_array()))?;
    // `todos: []` sah (daftar dikosongkan) hanya untuk tool yang memang bernama todo.
    let t = to_todos(Some(raw));
    (named || !t.is_empty()).then_some(t)
}

pub fn to_todos(raw: Option<&Value>) -> Vec<Todo> {
    let mut out = Vec::new();
    for t in raw.and_then(Value::as_array).into_iter().flatten() {
        let Some(t) = t.as_object() else { continue };
        // `content` (opencode/ACP plan), `description` (Gemini `write_todos`), `step` (Codex `update_plan`), dll.
        let Some(content) = ["content", "description", "step", "title", "text", "task"].iter().find_map(|k| ne(t, k)) else { continue };
        let status = match t.get("status").and_then(Value::as_str).map(|s| s.to_ascii_lowercase().replace(['-', ' '], "_")).as_deref() {
            Some("in_progress" | "inprogress" | "active" | "running" | "doing") => TodoStatus::InProgress,
            Some("completed" | "complete" | "done" | "finished") => TodoStatus::Completed,
            Some("cancelled" | "canceled" | "skipped") => TodoStatus::Cancelled,
            _ => TodoStatus::Pending,
        };
        let priority = match t.get("priority").and_then(Value::as_str) {
            Some("high") => Priority::High,
            Some("low") => Priority::Low,
            _ => Priority::Medium,
        };
        out.push(Todo { content: content.chars().take(500).collect(), status, priority });
        if out.len() == 100 {
            break;
        }
    }
    out
}

/// Event SSE mentah → EngineEvent. Tidak relevan/tidak dikenal → None.
/// Kunci urut id pesan. Id biasa urut sebagai teks, tetapi salinan fork engine v2 memberi akhiran urutan tanpa
/// nol di depan (`msg_…FZ_5`, `…_21`, `…_100`), jadi akhiran `_<angka>` dibandingkan sebagai angka.
/// Jawaban ringkasan buatan adapter v2 (`<id compaction>_ringkasan`) diurutkan tepat sesudah pesan compaction-nya.
fn id_key(id: &str) -> (&str, u64, bool) {
    let (base, summary) = match id.strip_suffix("_ringkasan") {
        Some(b) => (b, true),
        None => (id, false),
    };
    match base.rsplit_once('_') {
        Some((p, s)) if p.len() > 4 && !s.is_empty() && s.len() <= 18 && s.bytes().all(|b| b.is_ascii_digit()) => (p, s.parse().unwrap_or(0), summary),
        _ => (base, 0, summary),
    }
}

/// Urutan dua id pesan (lihat `id_key`). Pakai ini, bukan `str::cmp`, untuk mengurutkan/membandingkan id pesan.
pub fn msg_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    id_key(a).cmp(&id_key(b))
}

pub fn to_engine_event(raw: &Value) -> Option<EngineEvent> {
    let o = raw.as_object()?;
    let ty = o.get("type")?.as_str()?;
    let e = Obj::new();
    let p = obj(o, "properties").unwrap_or(&e);
    use EngineEvent::*;
    Some(match ty {
        "message.updated" => MessageUpdated(to_message_info(p.get("info"))?),
        "message.removed" => MessageRemoved { session_id: ne(p, "sessionID")?, message_id: ne(p, "messageID")? },
        "zandor.messages.truncated" => MessagesTruncated { session_id: ne(p, "sessionID")?, from: ne(p, "messageID")? },
        "message.part.updated" => PartUpdated(to_part(p.get("part"))?),
        "message.part.removed" => PartRemoved {
            session_id: ne(p, "sessionID")?,
            message_id: ne(p, "messageID")?,
            part_id: ne(p, "partID")?,
        },
        "message.part.delta" => PartDelta {
            session_id: ne(p, "sessionID")?,
            message_id: ne(p, "messageID")?,
            part_id: ne(p, "partID")?,
            field: ne(p, "field")?,
            delta: s(p, "delta")?,
        },
        "session.status" => {
            let session_id = ne(p, "sessionID")?;
            let status = parse_run_status(obj(p, "status").unwrap_or(&e));
            SessionStatus { session_id, status }
        }
        "session.updated" => {
            let info = obj(p, "info")?;
            let session_id = ne(p, "sessionID").or_else(|| ne(info, "id"))?;
            let revert = obj(info, "revert").and_then(|r| s(r, "messageID"));
            let title = s(info, "title").filter(|t| !t.is_empty());
            let updated = obj(info, "time").and_then(|t| t.get("updated")).and_then(Value::as_f64);
            SessionUpdated { session_id, revert, title, updated }
        }
        "session.idle" => SessionStatus { session_id: ne(p, "sessionID")?, status: SessionRunStatus::Idle },
        "session.error" => SessionError {
            session_id: ne(p, "sessionID"),
            error: to_message_error(p.get("error"))
                .unwrap_or(MessageError { name: "UnknownError".into(), message: "galat tidak diketahui".into() }),
        },
        "permission.asked" => PermissionAsked(to_permission(&Value::Object(p.clone()))?),
        "permission.replied" => PermissionReplied {
            session_id: ne(p, "sessionID")?,
            request_id: ne(p, "requestID")?,
            reply: PermissionReply::parse(p.get("reply")?)?,
        },
        "question.asked" => QuestionAsked(to_question(&Value::Object(p.clone()))?),
        "question.replied" | "question.rejected" => QuestionClosed {
            session_id: ne(p, "sessionID")?,
            request_id: ne(p, "requestID")?,
            answered: ty == "question.replied",
        },
        "zandor.session.reload" => SessionReload { session_id: ne(p, "sessionID")? },
        "todo.updated" => TodoUpdated { session_id: ne(p, "sessionID")?, todos: to_todos(p.get("todos")) },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn todo_dari_berbagai_agent() {
        let o = |v: Value| v.as_object().unwrap().clone();
        // Gemini `write_todos`: kunci `description`, status `in_progress`.
        let g = todo_call("write_todos", &o(serde_json::json!({"todos":[{"description":"A","status":"in_progress"},{"description":"B","status":"pending"}]}))).unwrap();
        assert_eq!((g[0].content.as_str(), g[0].status), ("A", TodoStatus::InProgress));
        // Codex `update_plan`: kunci `plan` + `step`.
        let c = todo_call("update_plan", &o(serde_json::json!({"plan":[{"step":"X","status":"completed"}]}))).unwrap();
        assert_eq!(c[0].status, TodoStatus::Completed);
        // Judul ACP manusiawi tetap dikenali; tool lain dengan `plan` bukan todo.
        assert!(todo_call("Update TODOs", &o(serde_json::json!({"todos":[]}))).is_some());
        assert!(todo_call("bash", &o(serde_json::json!({"plan":[{"step":"x"}]}))).is_none());
        assert!(todo_call("bash", &o(serde_json::json!({"command":"ls"}))).is_none());
    }

    use super::*;
    use serde_json::json;

    #[test]
    fn delta_dan_status() {
        let d = to_engine_event(&json!({"type":"message.part.delta","properties":{"sessionID":"s","messageID":"m","partID":"p","field":"text","delta":"hai"}}));
        assert!(matches!(d, Some(EngineEvent::PartDelta { ref delta, .. }) if delta == "hai"));
        let st = to_engine_event(&json!({"type":"session.idle","properties":{"sessionID":"s"}}));
        assert_eq!(st, Some(EngineEvent::SessionStatus { session_id: "s".into(), status: SessionRunStatus::Idle }));
        assert_eq!(to_engine_event(&json!({"type":"x"})), None);
    }

    #[test]
    fn session_updated_membawa_judul_dan_waktu() {
        let e = to_engine_event(&json!({"type":"session.updated","properties":{"sessionID":"s","info":{"id":"s","title":"Sapaan pembuka","time":{"created":1.0,"updated":42.0},"revert":{"messageID":"m"}}}}));
        assert_eq!(e, Some(EngineEvent::SessionUpdated { session_id: "s".into(), revert: Some("m".into()), title: Some("Sapaan pembuka".into()), updated: Some(42.0) }));
        // judul kosong diperlakukan sebagai tidak ada (tidak menimpa judul yang sudah ada)
        let e = to_engine_event(&json!({"type":"session.updated","properties":{"info":{"id":"s","title":""}}}));
        assert_eq!(e, Some(EngineEvent::SessionUpdated { session_id: "s".into(), revert: None, title: None, updated: None }));
    }

    #[test]
    fn pertanyaan_string_json_dan_rusak() {
        let q = to_question(&json!({"id":"q","sessionID":"s","questions":"[{\"question\":\"A?\",\"options\":[{\"label\":\"Ya\"}]}]"})).unwrap();
        assert_eq!(q.questions[0].options[0].label, "Ya");
        assert!(q.questions[0].custom);
        let r = to_question(&json!({"id":"q","sessionID":"s","questions":"rusak"})).unwrap();
        assert_eq!(r.questions.len(), 1);
    }

    #[test]
    fn pesan_part_terurut() {
        let m = to_message(&json!({"info":{"id":"m","sessionID":"s","role":"assistant","time":{"created":1}},
            "parts":[{"id":"b","messageID":"m","sessionID":"s","type":"text","text":"2"},
                     {"id":"a","messageID":"m","sessionID":"s","type":"weird"}]})).unwrap();
        assert_eq!(m.parts[0].id, "a");
        assert!(matches!(m.parts[0].kind, PartKind::Other { .. }));
    }

    #[test]
    fn parsing_cache_token_engine_dan_step_finish() {
        let m = to_message(&json!({
            "info": {
                "id": "m1",
                "sessionID": "s1",
                "role": "assistant",
                "providerID": "anthropic",
                "modelID": "claude-sonnet-4-5",
                "time": { "created": 1000.0, "completed": 2000.0 },
                "cost": 0.0123,
                "tokens": {
                    "input": 120.0,
                    "output": 45.0,
                    "reasoning": 10.0,
                    "cache": { "read": 5000.0, "write": 300.0 }
                }
            },
            "parts": [
                {
                    "id": "p1",
                    "messageID": "m1",
                    "sessionID": "s1",
                    "type": "step-finish",
                    "reason": "stop",
                    "cost": 0.0123,
                    "tokens": {
                        "input": 120.0,
                        "output": 45.0,
                        "reasoning": 10.0,
                        "cache": { "read": 5000.0, "write": 300.0 }
                    }
                }
            ]
        }))
        .unwrap();
        let tk = m.info.tokens.as_ref().unwrap();
        assert_eq!(tk.input, 120.0);
        assert_eq!(tk.output, 45.0);
        assert_eq!(tk.reasoning, 10.0);
        assert_eq!(tk.cache_read, 5000.0);
        assert_eq!(tk.cache_write, 300.0);
        assert_eq!(tk.total, 5475.0);
        assert!(tk.cache_reported);
        assert!(matches!(&m.parts[0].kind, PartKind::StepFinish { tokens, .. } if tokens.cache_read == 5000.0 && tokens.cache_write == 300.0 && tokens.cache_reported));

        // Transkrip tanpa objek `cache` (mis. transkrip ACP lama / agent tanpa info cache) -> cache_reported = false
        let m_no_cache = to_message(&json!({
            "info": {
                "id": "m2",
                "sessionID": "s1",
                "role": "assistant",
                "providerID": "acp-antigravity",
                "modelID": "gemini-4-argon",
                "time": { "created": 1000.0, "completed": 2000.0 },
                "tokens": { "input": 50000.0, "output": 400.0, "reasoning": 0.0, "total": 50400.0 }
            },
            "parts": []
        }))
        .unwrap();
        let tk2 = m_no_cache.info.tokens.as_ref().unwrap();
        assert!(!tk2.cache_reported);
        assert_eq!(tk2.cache_read, 0.0);
        assert_eq!(tk2.cache_write, 0.0);
    }
}
