//! Reducer state chat satu sesi — port 1:1 packages/core/src/chat/reducer.ts.
#![allow(dead_code)]
use super::types::*;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct ChatState {
    pub session_id: String,
    pub loaded: bool,
    pub messages: Vec<ChatMessage>,
    /// Jumlah pesan sebenarnya; hanya diisi pada salinan `render_view` (di sana `messages` kosong).
    pub n_messages: usize,
    /// Naik tiap `apply`/`load` (semua perubahan `messages` lewat dua jalur ini): kunci cache turn tampilan.
    pub rev: u64,
    pub status: SessionRunStatus,
    pub revert: Option<String>,
    pub permissions: Vec<PermissionRequest>,
    pub questions: Vec<QuestionRequest>,
    pub todos: Vec<Todo>,
    pub error: Option<String>,
    pending: HashMap<String, String>,
}

impl ChatState {
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            loaded: false,
            messages: vec![],
            n_messages: 0,
            rev: 0,
            status: SessionRunStatus::Idle,
            revert: None,
            permissions: vec![],
            questions: vec![],
            todos: vec![],
            error: None,
            pending: HashMap::new(),
        }
    }

    /// Salinan ringan untuk render: semua field kecuali `messages` (dikosongkan; jumlahnya di `n_messages`), plus giliran
    /// tampilan yang sudah digabung. Menghindari dua kali clone seluruh riwayat pesan di tiap frame.
    pub fn render_view(&self) -> ChatState {
        let slim = ChatState {
            session_id: self.session_id.clone(),
            loaded: self.loaded,
            messages: vec![],
            n_messages: self.messages.len(),
            rev: self.rev,
            status: self.status.clone(),
            revert: self.revert.clone(),
            permissions: self.permissions.clone(),
            questions: self.questions.clone(),
            todos: self.todos.clone(),
            error: self.error.clone(),
            pending: HashMap::new(),
        };
        slim
    }

    /// Lepas riwayat pesan dari memori (sesi lama tidak dilihat). Status, izin, pertanyaan, dan todo tetap; `loaded`
    /// kembali false sehingga pembukaan berikutnya memuat ulang riwayat penuh dari engine.
    pub fn unload(&mut self) {
        self.rev += 1;
        self.loaded = false;
        self.messages = Vec::new();
        self.n_messages = 0;
        self.pending = HashMap::new();
    }

    /// Giliran tampilan (asisten berurutan digabung) dari pesan yang terlihat.
    pub fn turns(&self) -> Vec<Turn> {
        merge_assistant_turns(self.visible())
    }

    pub fn busy(&self) -> bool {
        !matches!(self.status, SessionRunStatus::Idle)
    }

    /// Ganti riwayat penuh (muat awal / sinkron ulang). `live` = status jalan menurut engine (`GET /session/status`);
    /// bila ada, itu yang dipakai. Tebakan dari pesan terakhir hanya cadangan bila engine tak menjawab, karena
    /// pesan asisten tanpa `completed` tertinggal selamanya bila engine dimatikan di tengah giliran.
    pub fn load(
        &mut self,
        mut messages: Vec<ChatMessage>,
        permissions: Vec<PermissionRequest>,
        revert: Option<String>,
        questions: Option<Vec<QuestionRequest>>,
        todos: Option<Vec<Todo>>,
        live: Option<SessionRunStatus>,
    ) {
        self.rev += 1;
        messages.sort_by(|a, b| super::types::msg_cmp(&a.info.id, &b.info.id));
        let running = messages.last().is_some_and(|m| m.info.role == Role::Assistant && m.info.completed.is_none());
        self.loaded = true;
        self.revert = revert;
        self.messages = messages;
        self.permissions = permissions;
        if let Some(q) = questions {
            self.questions = q;
        }
        if let Some(t) = todos {
            self.todos = t;
        }
        self.pending.clear();
        match live {
            Some(s) => self.status = s,
            None if running && self.status == SessionRunStatus::Idle => self.status = SessionRunStatus::Busy,
            None => {}
        }
    }

    fn upsert_message(&mut self, next: ChatMessage) {
        if let Some(m) = self.messages.iter_mut().find(|m| m.info.id == next.info.id) {
            *m = next;
        } else {
            self.messages.push(next);
            self.messages.sort_by(|a, b| super::types::msg_cmp(&a.info.id, &b.info.id));
        }
    }

    /// Terapkan event; kembalikan true bila state berubah.
    pub fn apply(&mut self, ev: &EngineEvent) -> bool {
        self.rev += 1;
        let sid = self.session_id.clone();
        match ev {
            EngineEvent::MessageUpdated(info) => {
                if info.session_id != sid {
                    return false;
                }
                let parts = self.messages.iter().find(|m| m.info.id == info.id).map(|m| m.parts.clone()).unwrap_or_default();
                self.upsert_message(ChatMessage { info: info.clone(), parts });
            }
            EngineEvent::MessageRemoved { session_id, message_id } => {
                if *session_id != sid {
                    return false;
                }
                self.messages.retain(|m| m.info.id != *message_id);
            }
            EngineEvent::MessagesTruncated { session_id, from } => {
                if *session_id != sid {
                    return false;
                }
                self.messages.retain(|m| super::types::msg_cmp(&m.info.id, from).is_lt());
            }
            EngineEvent::PartUpdated(part) => {
                if part.session_id != sid {
                    return false;
                }
                let mut incoming = part.clone();
                if let Some(buf) = self.pending.remove(&part.id) {
                    if let PartKind::Text { text, .. } | PartKind::Reasoning { text } = &mut incoming.kind {
                        if !text.ends_with(&buf) {
                            text.push_str(&buf);
                        }
                    }
                }
                if let Some(t) = todos_from_part(&incoming) {
                    self.todos = t;
                }
                let base = self.messages.iter().find(|m| m.info.id == part.message_id).cloned().unwrap_or_else(|| ChatMessage {
                    info: MessageInfo {
                        id: part.message_id.clone(),
                        session_id: part.session_id.clone(),
                        role: Role::Assistant,
                        created: 0.,
                        completed: None,
                        parent_id: None,
                        agent: None,
                        provider_id: None,
                        variant: None,
                        model_id: None,
                        finish: None,
                        error: None,
                        tokens: None,
                        cost: None,
                    },
                    parts: vec![],
                });
                let mut parts = base.parts;
                if let Some(p) = parts.iter_mut().find(|p| p.id == incoming.id) {
                    *p = incoming;
                } else {
                    parts.push(incoming);
                    parts.sort_by(|a, b| a.id.cmp(&b.id));
                }
                self.upsert_message(ChatMessage { info: base.info, parts });
            }
            EngineEvent::PartRemoved { session_id, message_id, part_id } => {
                if *session_id != sid {
                    return false;
                }
                if let Some(m) = self.messages.iter_mut().find(|m| m.info.id == *message_id) {
                    m.parts.retain(|p| p.id != *part_id);
                }
            }
            EngineEvent::PartDelta { session_id, message_id, part_id, field, delta } => {
                if *session_id != sid || field != "text" {
                    return false;
                }
                let part = self
                    .messages
                    .iter_mut()
                    .rev() // delta hampir selalu untuk pesan/part paling akhir
                    .find(|m| m.info.id == *message_id)
                    .and_then(|m| m.parts.iter_mut().rev().find(|p| p.id == *part_id));
                match part {
                    None => self.pending.entry(part_id.clone()).or_default().push_str(delta),
                    Some(p) => match &mut p.kind {
                        PartKind::Text { text, .. } | PartKind::Reasoning { text } => text.push_str(delta),
                        _ => return false,
                    },
                }
            }
            EngineEvent::SessionStatus { session_id, status } => {
                if *session_id != sid || self.status == *status {
                    return false;
                }
                self.status = status.clone();
            }
            EngineEvent::SessionUpdated { session_id, revert, .. } => {
                if *session_id != sid || *revert == self.revert {
                    return false;
                }
                self.revert = revert.clone();
            }
            EngineEvent::SessionError { session_id, error } => {
                if session_id.as_ref().is_some_and(|s| *s != sid) {
                    return false;
                }
                self.error = Some(error.message.clone());
            }
            EngineEvent::PermissionAsked(r) => {
                if r.session_id != sid || self.permissions.iter().any(|p| p.id == r.id) {
                    return false;
                }
                self.permissions.push(r.clone());
            }
            EngineEvent::QuestionAsked(q) => {
                if q.session_id != sid || self.questions.iter().any(|x| x.id == q.id) {
                    return false;
                }
                self.questions.push(q.clone());
            }
            EngineEvent::QuestionClosed { session_id, request_id, .. } => {
                if *session_id != sid || !self.questions.iter().any(|q| q.id == *request_id) {
                    return false;
                }
                self.questions.retain(|q| q.id != *request_id);
            }
            // Dimuat ulang oleh ChatStore; status lokal tidak berubah di sini.
            EngineEvent::SessionReload { .. } => return false,
            EngineEvent::TodoUpdated { session_id, todos } => {
                if *session_id != sid {
                    return false;
                }
                self.todos = todos.clone();
            }
            EngineEvent::PermissionReplied { session_id, request_id, .. } => {
                if *session_id != sid || !self.permissions.iter().any(|p| p.id == *request_id) {
                    return false;
                }
                self.permissions.retain(|p| p.id != *request_id);
            }
        }
        true
    }

    /// Pesan terlihat (yang sejak revert disembunyikan).
    pub fn visible(&self) -> impl Iterator<Item = &ChatMessage> {
        let cut = self.revert.clone();
        self.messages.iter().filter(move |m| cut.as_ref().is_none_or(|c| m.info.id < *c))
    }
}

fn todos_from_part(p: &MessagePart) -> Option<Vec<Todo>> {
    let PartKind::Tool { tool, state, .. } = &p.kind else { return None };
    if state.input.is_empty() {
        return None;
    }
    // Nama tool ACP generik ("tool"): pakai judulnya (mis. "write_todos").
    let name = if tool == "tool" { state.title.as_deref().unwrap_or(tool) } else { tool };
    todo_call(name, &state.input).filter(|t| !t.is_empty())
}

/// Teks gabungan pesan (part teks non-sintetis).
pub fn message_text(m: &ChatMessage) -> String {
    m.parts
        .iter()
        .filter_map(|p| match &p.kind {
            PartKind::Text { text, synthetic: false } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn part(id: &str, text: &str) -> MessagePart {
        MessagePart {
            id: id.into(),
            message_id: "m1".into(),
            session_id: "s".into(),
            kind: PartKind::Text { text: text.into(), synthetic: false },
        }
    }
    #[test]
    fn delta_sebelum_part_ditahan() {
        let mut s = ChatState::new("s");
        assert!(s.apply(&EngineEvent::PartDelta {
            session_id: "s".into(),
            message_id: "m1".into(),
            part_id: "p1".into(),
            field: "text".into(),
            delta: "lo".into()
        }));
        s.apply(&EngineEvent::PartUpdated(part("p1", "hal")));
        assert_eq!(message_text(&s.messages[0]), "hallo");
        s.apply(&EngineEvent::PartDelta {
            session_id: "s".into(),
            message_id: "m1".into(),
            part_id: "p1".into(),
            field: "text".into(),
            delta: "!".into(),
        });
        assert_eq!(message_text(&s.messages[0]), "hallo!");
    }
    #[test]
    fn sesi_lain_diabaikan() {
        let mut s = ChatState::new("x");
        assert!(!s.apply(&EngineEvent::PartUpdated(part("p1", "a"))));
    }
}

/// Satu giliran tampilan (port turns.ts TurnMessage): pesan asisten berurutan digabung.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub message: ChatMessage,
    pub source_ids: Vec<String>,
    /// Jumlah token semua pesan yang digabung (tiap langkah = satu panggilan model). `message.info.tokens` tetap milik
    /// pesan terakhir (ukuran konteks saat ini).
    pub usage: Option<TokenUsage>,
}

/// Jumlahkan dua pemakaian token; cache dianggap dilaporkan bila salah satunya melaporkan.
pub fn add_usage(a: Option<TokenUsage>, b: Option<&TokenUsage>) -> Option<TokenUsage> {
    match (a, b) {
        (a, None) => a,
        (None, Some(b)) => Some(b.clone()),
        (Some(a), Some(b)) => Some(TokenUsage {
            input: a.input + b.input,
            output: a.output + b.output,
            reasoning: a.reasoning + b.reasoning,
            cache_read: a.cache_read + b.cache_read,
            cache_write: a.cache_write + b.cache_write,
            total: a.total + b.total,
            cache_reported: a.cache_reported || b.cache_reported,
            context: b.context.or(a.context),
            per_turn: a.per_turn || b.per_turn,
        }),
    }
}

/// Port mergeAssistantTurns: identitas/model/status mengikuti pesan TERAKHIR, waktu mulai dari yang pertama.
pub fn merge_assistant_turns<'a>(messages: impl IntoIterator<Item = &'a ChatMessage>) -> Vec<Turn> {
    let mut out: Vec<Turn> = vec![];
    for m in messages {
        match out.last_mut() {
            Some(prev) if m.info.role == Role::Assistant && prev.message.info.role == Role::Assistant => {
                let mut info = m.info.clone();
                info.created = prev.message.info.created;
                info.error = m.info.error.clone().or_else(|| prev.message.info.error.clone());
                info.tokens = m.info.tokens.clone();
                let cost = prev.message.info.cost.unwrap_or(0.) + m.info.cost.unwrap_or(0.);
                info.cost = (cost > 0.).then_some(cost);
                prev.message.info = info;
                prev.message.parts.extend(m.parts.iter().cloned());
                prev.source_ids.push(m.info.id.clone());
                prev.usage = add_usage(prev.usage.take(), m.info.tokens.as_ref());
            }
            _ => out.push(Turn { message: m.clone(), source_ids: vec![m.info.id.clone()], usage: m.info.tokens.clone() }),
        }
    }
    out
}

#[cfg(test)]
mod turn_tests {
    use super::*;
    fn msg(id: &str, role: Role, created: f64, completed: Option<f64>) -> ChatMessage {
        ChatMessage {
            info: MessageInfo { id: id.into(), session_id: "s".into(), role, created, completed, parent_id: None, agent: None, provider_id: None, variant: None, model_id: Some(id.into()), finish: None, error: None, tokens: None, cost: Some(1.) },
            parts: vec![MessagePart { id: format!("p{id}"), message_id: id.into(), session_id: "s".into(), kind: PartKind::Text { text: id.into(), synthetic: false } }],
        }
    }
    #[test]
    fn merge() {
        let ms = [msg("u1", Role::User, 1., None), msg("a1", Role::Assistant, 2., Some(3.)), msg("a2", Role::Assistant, 4., Some(5.)), msg("u2", Role::User, 6., None), msg("a3", Role::Assistant, 7., None)];
        let t = merge_assistant_turns(ms.iter());
        assert_eq!(t.len(), 4);
        assert_eq!(t[1].source_ids, vec!["a1".to_string(), "a2".to_string()]);
        assert_eq!((t[1].message.info.created, t[1].message.info.completed), (2., Some(5.)));
        assert_eq!(t[1].message.info.model_id.as_deref(), Some("a2"));
        assert_eq!(t[1].message.parts.len(), 2);
        assert_eq!(t[1].message.info.cost, Some(2.));
        assert_eq!(t[3].message.info.completed, None);
    }
    #[test]
    fn token_giliran_dijumlah() {
        let tk = |i: f64, o: f64, cr: f64| TokenUsage { input: i, output: o, cache_read: cr, total: i + o + cr, cache_reported: true, ..Default::default() };
        let mut a1 = msg("a1", Role::Assistant, 2., Some(3.));
        a1.info.tokens = Some(tk(100., 10., 0.));
        let mut a2 = msg("a2", Role::Assistant, 4., Some(5.));
        a2.info.tokens = Some(tk(20., 5., 100.));
        let t = merge_assistant_turns([msg("u1", Role::User, 1., None), a1, a2].iter());
        let u = t[1].usage.clone().unwrap();
        assert_eq!((u.input, u.output, u.cache_read, u.total), (120., 15., 100., 235.));
        // tokens pesan tetap milik langkah terakhir (ukuran konteks)
        assert_eq!(t[1].message.info.tokens.as_ref().unwrap().input, 20.);
        assert!(t[0].usage.is_none());
    }
    #[test]
    fn status_engine_mengalahkan_pesan_yatim() {
        // engine dimatikan di tengah giliran: pesan asisten terakhir tak punya `completed`, tapi engine bilang idle
        let ms = vec![msg("m1", Role::User, 1., None), msg("m2", Role::Assistant, 2., None)];
        let mut s = ChatState::new("s");
        s.load(ms.clone(), vec![], None, None, None, Some(SessionRunStatus::Idle));
        assert!(!s.busy());
        // engine tak menjawab: jatuh ke tebakan lama
        let mut s = ChatState::new("s");
        s.load(ms.clone(), vec![], None, None, None, None);
        assert!(s.busy());
        // engine bilang sedang jalan
        let mut s = ChatState::new("s");
        s.load(ms, vec![], None, None, None, Some(SessionRunStatus::Busy));
        assert!(s.busy());
    }
}
