//! Port ToolStep.tsx (ToolCard, DiffBlock, OutputPre, FilePath, Changes, Status, Body) dan AssistantMessage.tsx
//! (ProcessBlock, Tally, baris model). Logika data di core/tool_view.rs.
use super::*;
use crate::core::tool_view::{self as tv, DiffRow, RowKind, ToolKind, ToolView};

/// Batas baris yang dirender per blok (MAX_ROWS).
const MAX_ROWS: usize = 300;

fn mix(c: gpui::Hsla, a: f32) -> gpui::Hsla {
    gpui::Hsla { a: c.a * a, ..c }
}

/// .fold__pre: blok monospasi, tinggi maks 16rem dengan gulir.
fn pre(t: &Theme, id: SharedString) -> gpui::Stateful<gpui::Div> {
    div().id(id).max_h(t.rem(16.)).overflow_y_scroll().my(t.space(1)).code(t).text_color(t.colors.fg)
}

/// DiffBlock: baris bernomor (tambah/hapus/konteks/hunk).
pub(crate) fn diff_block(t: &Theme, i: &I18n, id: impl Into<SharedString>, rows: &[DiffRow]) -> AnyElement {
    let inner_r = t.inner_radius(rem::RADIUS_MD, rem::SPACE[1]);
    let mut col = div().flex().flex_col().rounded(inner_r).bg(t.colors.bg);
    let line = |kind: RowKind, no: Option<u32>, text: String| {
        let (fg, bg) = match kind {
            RowKind::Add => (t.colors.success, Some(mix(t.colors.success, 0.12))),
            RowKind::Del => (t.colors.danger, Some(mix(t.colors.danger, 0.12))),
            RowKind::Hunk => (t.colors.fg_subtle, Some(t.colors.hover)),
            RowKind::Ctx => (t.colors.fg_muted, None),
        };
        div()
            .flex()
            .gap(t.space(2))
            .text_color(fg)
            .when_some(bg, |d, b| d.bg(b))
            .child(div().flex_none().w(t.rem(2.4)).pl(t.space(1)).text_color(t.colors.fg_subtle).text_right().child(no.map(|n| n.to_string()).unwrap_or_default()))
            .child(div().flex_1().min_w_0().child(text))
    };
    for r in rows.iter().take(MAX_ROWS) {
        let no = if r.kind == RowKind::Del { r.old_no } else { r.new_no.or(r.old_no) };
        col = col.child(line(r.kind, no, r.text.clone()));
    }
    if rows.len() > MAX_ROWS {
        col = col.child(line(RowKind::Hunk, None, i.tp("tool.more", &[("n", &(rows.len() - MAX_ROWS).to_string())])));
    }
    pre(t, id.into()).child(col).into_any_element()
}

/// OutputPre: teks apa adanya, dipotong per baris.
fn output_pre(t: &Theme, i: &I18n, id: SharedString, text: &str) -> AnyElement {
    let norm = text.replace("\r\n", "\n");
    let lines: Vec<&str> = norm.split('\n').collect();
    let mut body = lines.iter().take(MAX_ROWS).copied().collect::<Vec<_>>().join("\n");
    if lines.len() > MAX_ROWS {
        body.push('\n');
        body.push_str(&i.tp("tool.more", &[("n", &(lines.len() - MAX_ROWS).to_string())]));
    }
    let inner_r = t.inner_radius(rem::RADIUS_MD, rem::SPACE[1]);
    pre(t, id).p(t.space(2)).rounded(inner_r).bg(t.colors.bg).child(body).into_any_element()
}

fn file_path(t: &Theme, p: &tv::SplitPath) -> gpui::Div {
    div()
        .flex()
        .min_w_0()
        .font_family(t.font_code.clone())
        .when(!p.dir.is_empty(), |d| d.child(div().flex_none().text_color(t.colors.fg_subtle).child(p.dir.clone())))
        .child(div().truncate().child(p.name.clone()))
}

fn changes(t: &Theme, adds: Option<u32>, dels: Option<u32>) -> Option<gpui::Div> {
    if adds.is_none() && dels.is_none() {
        return None;
    }
    Some(
        div()
            .flex()
            .gap(t.space(1))
            .ml(t.space(1))
            .font_family(t.font_code.clone())
            .when(adds.unwrap_or(0) > 0, |d| d.child(div().text_color(t.colors.success).child(format!("+{}", adds.unwrap_or(0)))))
            .when(dels.unwrap_or(0) > 0, |d| d.child(div().text_color(t.colors.danger).child(format!("−{}", dels.unwrap_or(0))))),
    )
}

pub(super) fn fmt_secs(i: &I18n, s: u64) -> String {
    if s >= 60 { i.tp("time.minsec", &[("m", &(s / 60).to_string()), ("s", &(s % 60).to_string())]) } else { i.tp("time.sec", &[("s", &s.to_string())]) }
}

/// useFinished: jam selesai + durasi.
fn finished(i: &I18n, st: &ToolState) -> Option<(String, String)> {
    let (start, end) = st.time?;
    let end = end?;
    if start <= 0. {
        return None;
    }
    let ms = (end - start).max(0.);
    let s = (ms / 1000.).round() as u64;
    let dur = if ms < 1000. { i.tp("time.ms", &[("ms", &(ms as u64).to_string())]) } else { fmt_secs(i, s) };
    use chrono::TimeZone;
    let at = chrono::Local.timestamp_millis_opt(end as i64).single().map(|d| d.format("%H:%M:%S").to_string()).unwrap_or_default();
    Some((i.tp("tool.finished", &[("at", &at), ("dur", &dur)]), i.tp("tool.finishedTitle", &[("at", &at), ("dur", &dur)])))
}

fn label(t: &Theme, s: String) -> gpui::Div {
    div().small(t).text_color(t.colors.fg_subtle).child(s)
}

fn obj_str(o: &Obj, k: &str) -> String {
    o.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string()
}

fn body(t: &Theme, i: &I18n, pid: &str, tool: &str, st: &ToolState, v: &ToolView) -> AnyElement {
    let out = if st.status == ToolStatus::Error { String::new() } else { st.output.clone().unwrap_or_default() };
    let input = &st.input;
    let err = st.error.clone().unwrap_or_default();
    let id = |k: &str| SharedString::from(format!("tb-{pid}-{k}"));
    let json = || serde_json::to_string_pretty(&serde_json::Value::Object(input.clone())).unwrap_or_default();
    let mut col = div().flex().flex_col().gap(t.space(1)).p(t.space(2)).text_color(t.colors.fg_muted);
    if v.kind == ToolKind::Write && st.metadata.as_ref().and_then(|m| m.get("exists")).and_then(|x| x.as_bool()) == Some(false) {
        col = col.child(label(t, i.t("tool.newFile")));
    }
    match v.kind {
        ToolKind::Edit => {
            col = col.child(match &v.diff {
                Some(d) => diff_block(t, i, id("d"), &tv::parse_diff(d)),
                None => output_pre(t, i, id("o"), &json()),
            })
        }
        ToolKind::Write => {
            let c = obj_str(input, "content");
            if !c.is_empty() {
                col = col.child(diff_block(t, i, id("d"), &tv::content_rows(&c)));
            }
        }
        ToolKind::Read => {
            let (lines, note) = tv::read_lines(&out);
            if !lines.is_empty() {
                col = col.child(diff_block(t, i, id("d"), &tv::as_rows(&lines)));
                if !note.is_empty() {
                    col = col.child(label(t, note));
                }
            } else if !out.is_empty() {
                col = col.child(output_pre(t, i, id("o"), &out));
            }
        }
        ToolKind::Shell => {
            let meta_out = st.metadata.as_ref().map(|m| obj_str(m, "output")).unwrap_or_default();
            let output = if meta_out.is_empty() { out.clone() } else { meta_out };
            col = col.child(label(t, i.t("tool.command"))).child(
                pre(t, id("c"))
                    .p(t.space(2))
                    .rounded(t.inner_radius(rem::RADIUS_MD, rem::SPACE[1]))
                    .bg(t.colors.bg)
                    .child(div().flex().child(div().flex_none().text_color(t.colors.fg_subtle).child("$ ")).child(div().flex_1().min_w_0().child(v.command.clone().unwrap_or_else(|| v.target.clone())))),
            );
            col = if output.trim().is_empty() {
                col.child(label(t, i.t("tool.noOutput")))
            } else {
                col.child(output_pre(t, i, id("o"), output.strip_suffix('\n').unwrap_or(&output)))
            };
        }
        ToolKind::Search => {
            let groups = tv::grep_groups(&out);
            if tool == "grep" && !groups.is_empty() {
                for (gi, g) in groups.iter().enumerate() {
                    col = col.child(div().flex().flex_col().gap(t.space(1)).child(file_path(t, &tv::split_path(&g.file))).child(diff_block(t, i, id(&format!("g{gi}")), &tv::as_rows(&g.lines))));
                }
            } else if !out.is_empty() {
                for l in out.split('\n').filter(|l| !l.trim().is_empty()).take(MAX_ROWS) {
                    col = col.child(file_path(t, &tv::split_path(l)));
                }
            }
        }
        ToolKind::Task => {
            let result = tv::task_result(&out);
            if let Some(a) = &v.agent {
                col = col.child(label(t, i.tp("tool.agent", &[("name", a)])));
            }
            let prompt = obj_str(input, "prompt");
            if !prompt.is_empty() {
                col = col.child(label(t, i.t("tool.task"))).child(output_pre(t, i, id("p"), &prompt));
            }
            if !result.is_empty() {
                col = col.child(label(t, i.t("tool.result"))).child(output_pre(t, i, id("r"), &result));
            }
            if let Some(c) = &v.child_session {
                col = col.child(label(t, i.tp("tool.child", &[("id", c)])));
            }
        }
        ToolKind::Plan if v.todos.is_some() => {
            for x in v.todos.iter().flatten() {
                let done = x.status == "completed" || x.status == "cancelled";
                col = col.child(div().when(done, |d| d.text_color(t.colors.fg_muted).line_through()).child(x.content.clone()));
            }
        }
        ToolKind::Web => {
            col = col.child(label(t, v.target.clone()));
            if !out.is_empty() {
                col = col.child(output_pre(t, i, id("o"), &out));
            }
        }
        _ => {
            col = col.child(label(t, i.t("chat.input"))).child(output_pre(t, i, id("i"), &json()));
            if !out.is_empty() {
                col = col.child(label(t, i.t("chat.output"))).child(output_pre(t, i, id("o"), &out));
            }
        }
    }
    if !err.is_empty() {
        col = col.child(div().small(t).text_color(t.colors.danger).child(err));
    }
    col.into_any_element()
}

/// Ringkasan satu baris: baris baru/tab/spasi beruntun dipadatkan jadi satu spasi. `truncate()` hanya mencegah
/// pembungkusan otomatis, bukan karakter baris baru di dalam teks (mis. `python -c "…` berbaris-baris), jadi tanpa ini
/// baris langkah proses jadi lebih tinggi dari yang lain. Isi lengkapnya tetap ada di badan langkah saat dibuka.
fn single_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Status buka/tutup yang bertahan walau bawaannya berubah (mis. giliran selesai): `+kunci` dipaksa buka, `-kunci` dipaksa
/// tutup, selain itu mengikuti bawaan.
fn is_open(expanded: &HashSet<String>, key: &str, default: bool) -> bool {
    if expanded.contains(&format!("+{key}")) {
        true
    } else if expanded.contains(&format!("-{key}")) {
        false
    } else {
        default
    }
}

fn toggle_open(me: &WeakEntity<ChatPanel>, key: String, now_open: bool) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let me = me.clone();
    move |_, _, cx| {
        let key = key.clone();
        me.update(cx, |s, cx| {
            s.expanded.remove(&format!("+{key}"));
            s.expanded.remove(&format!("-{key}"));
            s.expanded.insert(format!("{}{key}", if now_open { "-" } else { "+" }));
            cx.notify();
        })
        .ok();
    }
}

/// Baris langkah ringkas (ikon · label · target · meta · status), tinggi seragam. `fail` mewarnai ikon dengan warna bahaya.
fn step_line(t: &Theme, id: String, ic: &'static str, fail: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(id))
        .flex()
        .w_full()
        .min_w_0()
        .items_center()
        .gap(t.space(2))
        .h(t.rem(rem::CONTROL_SM))
        .px(t.space(1))
        .rounded(t.rem(rem::RADIUS_SM))
        .text_color(t.colors.fg_muted)
        .cursor_pointer()
        .hover(|s| s.bg(t.colors.hover).text_color(t.colors.fg))
        .child(div().flex_none().child(icon(ic).size(IconSize::Sm).color(if fail { t.colors.danger } else { t.colors.fg_muted })))
}

/// Isi langkah yang dibuka: menjorok sejajar teks label, tinggi terbatas dengan gulir (di dalam `body`).
fn step_detail(t: &Theme, el: AnyElement) -> gpui::Div {
    div().ml(t.space(5)).mt(t.space(1)).mb(t.space(2)).rounded(t.rem(rem::RADIUS_MD)).border_1().border_color(t.colors.border).bg(t.colors.surface).child(el)
}

/// Satu langkah tool sebagai baris (gaya t3code). Klik membuka rincian (diff, perintah + keluaran, hasil pencarian).
#[allow(clippy::too_many_arguments)]
fn tool_row(t: &Theme, i: &I18n, me: &WeakEntity<ChatPanel>, p: &MessagePart, tool: &str, st: &ToolState, expanded: &HashSet<String>, dir: &str, live: bool) -> AnyElement {
    let v = tv::describe_tool(tool, st);
    let open = expanded.contains(&p.id);
    let fail = tv::step_failure(p);
    let step = tv::step_of_in(p, dir);
    let label = step.as_ref().map(|s| i.tp(s.key, &[("tool", tool)])).unwrap_or_else(|| tool.to_string());
    let target: AnyElement = match step.as_ref().and_then(|s| s.path.clone()) {
        Some(sp) => file_path(t, &sp).into_any_element(),
        None => div().truncate().child(single_line(&step.map(|s| s.detail).unwrap_or_else(|| v.target.clone()))).into_any_element(),
    };
    let mut meta = div().flex().flex_none().items_center().gap(t.space(2)).small(t).text_color(t.colors.fg_subtle);
    if let Some((f, to, total)) = v.range {
        meta = meta.child(match total {
            Some(tt) => i.tp("tool.linesOf", &[("from", &f.to_string()), ("to", &to.to_string()), ("total", &tt.to_string())]),
            None => i.tp("tool.lines", &[("from", &f.to_string()), ("to", &to.to_string())]),
        });
    }
    if let Some(c) = changes(t, v.adds, v.dels) {
        meta = meta.child(c);
    }
    match (v.kind, v.count) {
        (ToolKind::Search, Some(c)) => meta = meta.child(i.tp("tool.matches", &[("n", &c.to_string())])),
        (ToolKind::Plan, Some(c)) => meta = meta.child(i.tp("tool.items", &[("n", &c.to_string())])),
        _ => {}
    }
    if let Some(a) = &v.agent {
        meta = meta.child(a.clone());
    }
    let running = matches!(st.status, ToolStatus::Pending | ToolStatus::Running);
    let pid = p.id.clone();
    let me2 = me.clone();
    let group = SharedString::from(format!("step-{}", p.id));
    let mut row = step_line(t, format!("ts-{}", p.id), tv::kind_icon(v.kind), fail.is_some())
        .group(group.clone())
        .on_click(move |_, _, cx| {
            let pid = pid.clone();
            me2.update(cx, |s, cx| {
                if !s.expanded.remove(&pid) {
                    s.expanded.insert(pid);
                }
                cx.notify();
            })
            .ok();
        })
        .when_some(finished(i, st), |d, (_, title)| d.tooltip(crate::ui::tooltip::text_tooltip(title.into())))
        .child(div().flex_none().text_color(t.colors.fg).child(if running && live { shimmer(t, &format!("tsh-{}", p.id), label) } else { label.into_any_element() }))
        .child(div().flex_1().min_w_0().small(t).overflow_hidden().child(target))
        .child(meta);
    if let Some(reason) = &fail {
        row = row.child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(t.space(1))
                .max_w(t.rem(16.))
                .small(t)
                .text_color(t.colors.danger)
                .child(icon("close").size(IconSize::Sm).color(t.colors.danger))
                .child(div().truncate().child(if reason.is_empty() { i.t("chat.tool.error") } else { reason.clone() })),
        );
    }
    // Aksi berkas (buka / lihat diff) muncul saat baris di-hover.
    let file = if matches!(v.kind, ToolKind::Read | ToolKind::Edit | ToolKind::Write) { v.path.as_ref().map(|x| x.full.clone()).unwrap_or_default() } else { String::new() };
    // Path dari agent ACP bisa relatif/berbentuk `/C:/...` (transkrip lama): normalkan sebelum dibuka.
    let file = if file.is_empty() { file } else { crate::core::acp::convert::absolute_path(&file, "") };
    let mut acts = div().flex().flex_none().items_center().opacity(0.).group_hover(group, |s| s.opacity(1.));
    let mut has_acts = false;
    if !file.is_empty() {
        let name = file.rsplit(['\\', '/']).next().unwrap_or(&file).to_string();
        let f = file.clone();
        has_acts = true;
        acts = acts.child(
            icon_button(SharedString::from(format!("to-{}", p.id)), "external_link", i.tp("doc.open", &[("name", &name)]))
                .size(ControlSize::Sm)
                .variant(ButtonVariant::Ghost)
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    if std::path::Path::new(&f).is_file() {
                        crate::shell::docs_panel::DocsState::global(cx).update(cx, |d, cx| d.open_file(f.clone(), cx));
                    } else {
                        let title = cx.global::<I18n>().t("doc.outside");
                        crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Warning, ..crate::ui::ToastInput::new(title) }, cx);
                    }
                }),
        );
    }
    if !file.is_empty() && v.kind == ToolKind::Edit && st.status == ToolStatus::Completed {
        if let Some(d) = v.diff.clone().filter(|d| !d.is_empty()) {
            let f = file.clone();
            has_acts = true;
            acts = acts.child(icon_button(SharedString::from(format!("tdiff-{}", p.id)), "diff", i.t("diff.open")).size(ControlSize::Sm).variant(ButtonVariant::Ghost).on_click(move |_, _, cx| {
                cx.stop_propagation();
                if std::path::Path::new(&f).is_file() {
                    crate::shell::docs_panel::DocsState::global(cx).update(cx, |s, cx| s.open_diff(f.clone(), d.clone(), cx));
                } else {
                    let title = cx.global::<I18n>().t("doc.outside");
                    crate::ui::Toasts::show(crate::ui::ToastInput { tone: crate::ui::ToastTone::Warning, ..crate::ui::ToastInput::new(title) }, cx);
                }
            }));
        }
    }
    if has_acts {
        row = row.child(acts);
    }
    div().flex().flex_col().min_w_0().child(row).when(open, |d| d.child(step_detail(t, body(t, i, &p.id, tool, st, &v)))).into_any_element()
}

/// Langkah "Berpikir": baris sendiri dengan pratinjau satu baris (gaya t3code); label + isi lengkap saat dibuka.
fn think_row(t: &Theme, i: &I18n, me: &WeakEntity<ChatPanel>, p: &MessagePart, text: &str, expanded: &HashSet<String>) -> AnyElement {
    let key = format!("think:{}", p.id);
    let open = is_open(expanded, &key, false);
    let preview = single_line(text.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or(""));
    let closed_label = !open && !preview.is_empty();
    let row = step_line(t, format!("rs-{}", p.id), "brain", false)
        .on_click(toggle_open(me, key, open))
        .when(!closed_label, |d| d.child(div().flex_none().text_color(t.colors.fg).child(i.t("chat.thinking"))))
        .when(closed_label, |d| d.child(div().flex_1().min_w_0().truncate().text_color(t.colors.fg_subtle).child(preview)))
        .child(div().flex_none().child(icon(if open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm).color(t.colors.fg_subtle)));
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(row)
        .when(open, |d| d.child(div().ml(t.space(5)).mt(t.space(1)).mb(t.space(2)).pl(t.space(3)).border_l_2().border_color(t.colors.border).small(t).text_color(t.colors.fg_muted).child(text.to_string())))
        .into_any_element()
}

/// Satu langkah proses (berpikir atau tool) sebagai baris.
fn step_el(t: &Theme, i: &I18n, me: &WeakEntity<ChatPanel>, p: &MessagePart, expanded: &HashSet<String>, dir: &str, live: bool) -> Option<AnyElement> {
    match &p.kind {
        PartKind::Reasoning { text } if !text.is_empty() => Some(think_row(t, i, me, p, text, expanded)),
        PartKind::Tool { tool, state, .. } => Some(tool_row(t, i, me, p, tool, state, expanded, dir, live)),
        _ => None,
    }
}

/// Kalimat ringkasan kelompok ala t3code: "Menjalankan 2 perintah, membaca 3 berkas, dan 1 aksi lain".
fn group_sentence(i: &I18n, counts: &[(&'static str, usize)]) -> String {
    let bits: Vec<String> = counts.iter().map(|(k, n)| i.tp(&format!("work.ph.{k}{}", if *n == 1 { ".one" } else { "" }), &[("n", &n.to_string())])).collect();
    let and = i.t("work.and");
    let s = match bits.len() {
        0 => String::new(),
        1 => bits[0].clone(),
        2 => format!("{} {and} {}", bits[0], bits[1]),
        n => format!("{}, {and} {}", bits[..n - 1].join(", "), bits[n - 1]),
    };
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Gambar yang dilihat agent (berkas gambar yang dibaca, screenshot Browser) sebagai kisi pratinjau. Klik membuka galeri
/// berisi semua gambar giliran (`all`). Hanya berkas yang benar-benar ada di disk yang ditampilkan.
fn image_grid(t: &Theme, i: &I18n, me: &WeakEntity<ChatPanel>, paths: &[String], all: &[String], cols: usize, h: f32, key: &str) -> Option<AnyElement> {
    let shown: Vec<&String> = paths.iter().filter(|p| all.contains(p)).collect();
    if shown.is_empty() {
        return None;
    }
    let cols = cols.min(shown.len()).max(1);
    let mut grid = div().grid().grid_cols(cols as u16).gap(t.space(2)).w_full().min_w_0().my(t.space(1)).when(shown.len() == 1, |d| d.max_w(t.rem(22.)));
    for (n, p) in shown.iter().enumerate() {
        let idx = all.iter().position(|x| x == *p).unwrap_or(0);
        let (me, list) = (me.clone(), all.to_vec());
        let name = crate::core::attachments::base_name_of(p).to_string();
        grid = grid.child(
            div()
                .id(SharedString::from(format!("img-{key}-{n}")))
                .h(t.rem(h))
                .w_full()
                .min_w_0()
                .overflow_hidden()
                .rounded(t.rem(rem::RADIUS_MD))
                .border_1()
                .border_color(t.colors.border)
                .bg(t.colors.surface)
                .cursor_pointer()
                .hover(|s| s.border_color(t.colors.fg_subtle))
                .tooltip(crate::ui::tooltip::text_tooltip(i.tp("chat.gallery.open", &[("name", &name)]).into()))
                .on_click(move |_, _, cx| {
                    let list = list.clone();
                    me.update(cx, |s, cx| s.open_gallery(list, idx, cx)).ok();
                })
                .child(gpui::img(crate::ui::thumb::source(p.as_str(), crate::ui::thumb::LARGE)).size_full().rounded(t.rem(rem::RADIUS_MD)).object_fit(gpui::ObjectFit::Cover)),
        );
    }
    Some(grid.into_any_element())
}

/// Kelompok tool berurutan. Lebih dari satu langkah → kepala kalimat ringkasan ("Menjalankan 2 perintah dan membaca 3
/// berkas") yang bisa dilipat; satu langkah cukup barisnya sendiri. Gambar yang dilihat di kelompok ini selalu tampil
/// di bawahnya, walau kelompok terlipat.
#[allow(clippy::too_many_arguments)]
fn work_group(t: &Theme, i: &I18n, me: &WeakEntity<ChatPanel>, parts: &[&MessagePart], default_open: bool, expanded: &HashSet<String>, dir: &str, live: bool, imgs: &[String]) -> AnyElement {
    let rows: Vec<AnyElement> = parts.iter().filter_map(|p| step_el(t, i, me, p, expanded, dir, live)).collect();
    let gid = parts.first().map(|p| p.id.clone()).unwrap_or_default();
    let pics = image_grid(t, i, me, &tv::turn_images(parts, dir), imgs, 2, 9., &gid);
    let steps = tv::count_steps(parts);
    if steps <= 1 {
        return div().flex().flex_col().children(rows).children(pics).into_any_element();
    }
    let key = format!("grp:{gid}");
    let open = is_open(expanded, &key, default_open);
    let failed = tv::count_failed(parts);
    let counts = tv::phrase_counts(parts);
    let sentence = if counts.is_empty() { i.tp("work.steps", &[("n", &steps.to_string())]) } else { group_sentence(i, &counts) };
    let head = step_line(t, format!("wg-{gid}"), tv::group_icon(parts), failed > 0)
        .on_click(toggle_open(me, key, open))
        .child(div().flex_1().min_w_0().truncate().child(sentence))
        .when(failed > 0, |d| d.child(div().flex_none().small(t).text_color(t.colors.danger).child(i.tp("work.failed", &[("n", &failed.to_string())]))))
        .child(div().flex_none().child(icon(if open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm).color(t.colors.fg_subtle)));
    div().flex().flex_col().min_w_0().child(head).when(open, |d| d.child(div().flex().flex_col().pl(t.space(5)).children(rows).children(pics))).into_any_element()
}

fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.)
}

/// Konteks giliran asisten yang dihitung dari transkrip (bukan dari pesan itu sendiri).
#[derive(Default)]
pub(super) struct TurnCtx {
    /// Pesan tak selesai padahal engine idle (aplikasi/engine mati di tengah giliran).
    pub interrupted: bool,
    /// Giliran terputus ini yang terakhir dan sesi idle → tombol Lanjutkan.
    pub can_resume: bool,
    /// Catatan lanjutan (`<zandor-resume>`) dari pesan pengguna sebelum giliran ini, bila giliran ini hasil Lanjutkan.
    pub resume_note: Option<String>,
    pub sid: String,
    /// Nama tampilan model dari daftar model (None = dari id model, huruf awal kata dibesarkan).
    pub model_name: Option<String>,
    /// Kapan baris info + aksi di bawah jawaban tampil (`chatReplyFooter`).
    pub footer: ReplyFooter,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum ReplyFooter {
    Always,
    #[default]
    Hover,
    Never,
}

impl ReplyFooter {
    /// `menu_open`: menu aksi pesan sedang terbuka, jadi baris tidak boleh hilang saat kursor pindah ke menu.
    pub fn from_setting(v: &str, menu_open: bool) -> Self {
        match v {
            "never" => Self::Never,
            "always" => Self::Always,
            _ if menu_open => Self::Always,
            _ => Self::Hover,
        }
    }
}

/// Toggle buka/tutup untuk kunci `expanded` (dipakai lipatan proses dan catatan lanjutan).
pub(super) fn toggle_key(me: &WeakEntity<ChatPanel>, key: String) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let me = me.clone();
    move |_, _, cx| {
        let key = key.clone();
        me.update(cx, |s, cx| {
            if !s.expanded.remove(&key) {
                s.expanded.insert(key);
            }
            cx.notify();
        })
        .ok();
    }
}

/// Langkah pertama di detail proses giliran hasil Lanjutkan: isi reprompt yang dikirim ke model (dapat dibuka).
fn resume_step(t: &Theme, i: &I18n, me: &WeakEntity<ChatPanel>, note: &str, turn_id: &str, expanded: &HashSet<String>) -> AnyElement {
    let key = format!("resume:{turn_id}");
    let open = expanded.contains(&key);
    let body = note.strip_prefix(crate::core::resume::TAG).unwrap_or(note).trim_end().trim_end_matches("</zandor-resume>").trim().to_string();
    div()
        .flex()
        .flex_col()
        .gap(t.space(1))
        .child(
            div()
                .id(SharedString::from(format!("rsm-{turn_id}")))
                .flex()
                .items_center()
                .gap(t.space(2))
                .py(t.space(1))
                .text_color(t.colors.fg_muted)
                .cursor_pointer()
                .hover(|s| s.text_color(t.colors.fg))
                .on_click(toggle_key(me, key))
                .child(icon("refresh").size(IconSize::Sm))
                .child(div().flex_none().text_color(t.colors.fg).child(i.t("chat.resume.step")))
                .child(div().min_w_0().truncate().small(t).text_color(t.colors.fg_subtle).child(i.t("chat.resume.stepHint")))
                .child(div().flex_none().child(icon(if open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm))),
        )
        .when(open, |d| d.child(div().p(t.space(2)).rounded(t.rem(rem::RADIUS_MD)).bg(t.colors.surface).font_family(t.font_code.clone()).code(t).child(body)))
        .into_any_element()
}

/// Baris "proses terputus" di bawah giliran asisten + tombol Lanjutkan (hanya pada giliran terakhir saat sesi idle).
fn interrupted_notice(_t: &Theme, i: &I18n, me: &WeakEntity<ChatPanel>, ctx: &TurnCtx, turn_id: &str) -> AnyElement {
    let mut b = crate::ui::banner(crate::ui::BannerTone::Neutral, i.t("chat.interrupted.title"))
        .icon("octagon_x")
        .description(i.t(if ctx.can_resume { "chat.interrupted.desc" } else { "chat.interrupted.descOld" }));
    if ctx.can_resume {
        let (me, sid) = (me.clone(), ctx.sid.clone());
        b = b.action(
            crate::ui::button(SharedString::from(format!("resume-{turn_id}")))
                .size(ControlSize::Sm)
                .variant(ButtonVariant::Outline)
                .leading_icon("play")
                .label(i.t("chat.resume"))
                .tooltip_text(i.t("chat.resume.hint"))
                .on_click(move |_, _, cx| {
                    let visible = cx.global::<I18n>().t("chat.resume.prompt");
                    let r = me.update(cx, |s, cx| s.chat.update(cx, |c, cx| c.resume(&sid, visible, cx)));
                    if let Ok(Err(e)) = r {
                        fail(cx, e);
                    }
                }),
        );
    }
    b.into_any_element()
}

/// Proses giliran (gaya t3code). Kepala "Bekerja selama {t}" (berkilau) selagi bekerja, dengan garis tipis pemisah dan
/// linimasa narasi + baris berpikir + kelompok langkah sesuai urutan (kelompok yang sudah lewat terlipat, yang berjalan
/// terbuka). Setelah selesai: semuanya terlipat ke kepala "Bekerja {t} ⌄" yang bisa dibuka; gambar yang dilihat agent
/// tetap tampil di bawah kepala walau terlipat.
#[allow(clippy::too_many_arguments)]
fn process_timeline(t: &Theme, i: &I18n, me: &WeakEntity<ChatPanel>, process: &[&MessagePart], working_now: bool, info: &MessageInfo, turn_id: &str, expanded: &HashSet<String>, dir: &str, ctx: &TurnCtx) -> Option<AnyElement> {
    let live = working_now && !ctx.interrupted;
    if process.is_empty() && ctx.resume_note.is_none() && !live {
        return None;
    }
    let segs = tv::segments(process);
    let last = segs.len().saturating_sub(1);
    let imgs: Vec<String> = tv::turn_images(process, dir).into_iter().filter(|p| std::path::Path::new(p).is_file()).collect();
    let mut col = div().flex().flex_col().gap(t.space(1)).w_full().min_w_0();
    let head = div()
        .id(SharedString::from(format!("wsum-{turn_id}")))
        .flex()
        .w_full()
        .min_w_0()
        .items_center()
        .gap(t.space(2))
        .py(t.space(1))
        .text_color(t.colors.fg_muted);
    if live {
        col = col.child(
            head.child(shimmer(t, &format!("wsh-{turn_id}"), i.tp("work.for", &[("time", &fmt_secs(i, tv::elapsed_seconds(now_ms() - info.created)))]))),
        );
    } else {
        let key = format!("proc:{turn_id}");
        let open = is_open(expanded, &key, false);
        // Giliran terputus tak pernah punya `completed`: hentikan durasi di aktivitas terakhir, bukan "sekarang".
        let end = info.completed.unwrap_or_else(|| crate::core::resume::last_activity(process).unwrap_or(info.created).max(info.created));
        let time = fmt_secs(i, tv::elapsed_seconds(end - info.created));
        let errored = info.error.as_ref().is_some_and(|e| e.name != "MessageAbortedError");
        let label = if ctx.interrupted { "work.head.stopped" } else if errored { "work.head.failed" } else if tv::only_thinking(process) { "work.head.thought" } else { "work.head.done" };
        let failed = tv::count_failed(process);
        col = col.child(
            head.cursor_pointer()
                .hover(|s| s.text_color(t.colors.fg))
                .on_click(toggle_open(me, key, open))
                .child(div().flex_none().child(i.tp(label, &[("time", &time)])))
                .when(failed > 0, |d| d.child(div().flex_none().text_color(t.colors.danger).child(i.tp("work.failed", &[("n", &failed.to_string())]))))
                .child(div().flex_none().child(icon(if open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm).color(t.colors.fg_subtle))),
        );
        if !open {
            // Gambar yang dilihat agent (screenshot pengujian dll.) hanya tampil di dalam proses yang dibuka.
            return Some(col.into_any_element());
        }
    }
    if segs.is_empty() && ctx.resume_note.is_none() {
        return Some(col.into_any_element());
    }
    let mut body = div().flex().flex_col().gap(t.space(1)).w_full().min_w_0().pt(t.space(2)).border_t_1().border_color(t.colors.border).when(!live, |d| d.mb(t.space(2)));
    if let Some(note) = &ctx.resume_note {
        body = body.child(resume_step(t, i, me, note, turn_id, expanded));
    }
    for (n, seg) in segs.iter().enumerate() {
        let el = match seg {
            tv::Segment::Text(p) => part_el(t, i, p, true),
            tv::Segment::Think(p) => step_el(t, i, me, p, expanded, dir, live),
            tv::Segment::Work(parts) => Some(work_group(t, i, me, parts, live && n == last, expanded, dir, live, &imgs)),
        };
        body = body.children(el);
    }
    Some(col.child(body).into_any_element())
}

/// Teks berkilau ala t3code: sorotan terang menyapu teks dari kiri ke kanan (warna per huruf lewat `StyledText`,
/// karena GPUI belum punya gradien pada teks). Tanpa animasi bila pengguna memilih gerak dikurangi.
pub(super) fn shimmer(t: &Theme, id: &str, text: String) -> AnyElement {
    use gpui::{Animation, AnimationExt};
    if crate::theme::reduced_motion() {
        return div().text_color(t.colors.fg_muted).child(text).into_any_element();
    }
    let (a, b) = (t.colors.fg_subtle, t.colors.fg);
    let spans: Vec<std::ops::Range<usize>> = text.char_indices().map(|(i, c)| i..i + c.len_utf8()).collect();
    let n = spans.len().max(1) as f32;
    div()
        .text_color(a)
        .with_animation(SharedString::from(id.to_string()), Animation::new(std::time::Duration::from_millis(2000)).repeat(), move |d, k| {
            // pusat sorotan bergerak dari sebelum huruf pertama sampai sesudah huruf terakhir
            const W: f32 = 0.22;
            let center = -W + k * (1. + 2. * W);
            let hl: Vec<(std::ops::Range<usize>, gpui::HighlightStyle)> = spans
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let x = (i as f32 + 0.5) / n;
                    let w = (1. - ((x - center).abs() / W)).clamp(0., 1.);
                    let w = w * w * (3. - 2. * w);
                    let c = gpui::Hsla { h: b.h, s: a.s + (b.s - a.s) * w, l: a.l + (b.l - a.l) * w, a: a.a + (b.a - a.a) * w };
                    (r.clone(), gpui::HighlightStyle { color: Some(c), ..Default::default() })
                })
                .collect();
            d.child(gpui::StyledText::new(text.clone()).with_highlights(hl))
        })
        .into_any_element()
}

/// Part teks; `answer` = gaya teks chat (jawaban dan narasi agent).
fn part_el(t: &Theme, i: &I18n, p: &MessagePart, answer: bool) -> Option<AnyElement> {
    match &p.kind {
        PartKind::Text { text, synthetic: false } if !text.is_empty() => Some(if answer { chat_text(div(), t).child(crate::ui::markdown_selectable(text, &msg_theme(t), i)).into_any_element() } else { div().child(crate::ui::markdown_selectable(text, &msg_theme(t), i)).into_any_element() }),
        _ => None,
    }
}

/// Dokumen yang dihasilkan satu giliran Chat. Hasil pemindaian folder disimpan per giliran yang sudah selesai (tidak
/// berubah lagi), supaya render tidak membaca disk tiap frame.
pub(super) fn chat_turn_documents(process: &[&MessagePart], dir: &str, info: &crate::core::types::MessageInfo, turn_id: &str, done: bool) -> Vec<String> {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<std::collections::HashMap<String, Vec<String>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if done {
        if let Some(v) = cache.lock().unwrap().get(turn_id) {
            return v.clone();
        }
    }
    // pemindaian folder hanya setelah selesai; selama berjalan hanya yang ditulis lewat tool `write`
    let (dir, until) = if done { (dir, info.completed.map(|c| c + 3000.)) } else { ("", None) };
    let docs = tv::turn_documents(process, dir, info.created, until);
    if done {
        cache.lock().unwrap().insert(turn_id.to_string(), docs.clone());
    }
    docs
}

/// AssistantMessage (tanpa toolbar aksi; lihat message_toolbar).
#[allow(clippy::too_many_arguments)]
pub(super) fn assistant_msg(t: &Theme, i: &I18n, cx: &App, me: &WeakEntity<ChatPanel>, turn: &crate::core::chat::Turn, expanded: &HashSet<String>, streaming: bool, has_project: bool, dir: &str, provider_name: &str, toolbar: Option<AnyElement>, ctx: &TurnCtx) -> AnyElement {
    crate::ui::markdown::set_base_dir(dir);
    let m = &turn.message;
    let turn_id = turn.source_ids.first().cloned().unwrap_or_else(|| m.info.id.clone());
    let info = &m.info;
    let parts: Vec<&MessagePart> = m.parts.iter().filter(|p| !matches!(p.kind, PartKind::Other { .. } | PartKind::StepFinish { .. })).collect();
    let (process, answer) = tv::split_turn(&parts);
    let done = info.completed.is_some() && !streaming;
    let mut col = div().flex().flex_col().gap(t.space(2)).w_full().min_w_0();
    if let Some(el) = process_timeline(t, i, me, &process, streaming, info, &turn_id, expanded, dir, ctx) {
        col = col.child(el);
    }
    let mut ans = div().flex().flex_col().gap(t.space(2));
    let mut has_answer = false;
    for p in &answer {
        if let PartKind::File { filename, mime, url } = &p.kind {
            // gambar selalu tampil sebagai pratinjau; berkas lain hanya di sesi tanpa project
            let image = mime.starts_with("image/") && crate::shell::widgets::safe_image_uri(url);
            if image || !has_project {
                ans = ans.child(crate::shell::widgets::file_card(t, i, &p.id, filename.as_deref(), mime, url, None));
                has_answer = true;
            }
        } else if let Some(el) = part_el(t, i, p, true) {
            ans = ans.child(el);
            has_answer = true;
        }
    }
    if !has_project {
        for (n, path) in chat_turn_documents(&process, dir, info, &turn_id, done).iter().enumerate() {
            ans = ans.child(crate::shell::widgets::file_card(t, i, &format!("{turn_id}-doc{n}"), None, "", "", Some(path)));
            has_answer = true;
        }
    }
    if has_answer {
        col = col.child(ans);
    }
    if ctx.interrupted {
        col = col.child(interrupted_notice(t, i, me, ctx, &turn_id));
    }
    if let Some(e) = &info.error {
        col = col.child(div().small(t).text_color(t.colors.danger).child(if e.name == "MessageAbortedError" { i.t("chat.aborted") } else { friendly_error(i, &e.message) }));
    }
    if let Some(model) = info.model_id.as_ref().filter(|_| ctx.footer != ReplyFooter::Never) {
        let sep_pair = |el: gpui::Div| {
            div().flex().flex_none().items_center().gap(t.space(1)).child("•").child(el)
        };
        let mut meta = div().flex().flex_wrap().items_center().gap(t.space(1)).min_w_0().small(t).text_color(t.colors.fg_subtle);
        meta = meta.child(crate::shell::widgets::model_logo(t, cx, info.provider_id.as_deref(), Some(model), provider_name, streaming, &format!("ml-{}", info.id)));
        if !provider_name.is_empty() {
            meta = meta.child(div().flex_none().text_color(t.colors.fg_muted).child(crate::core::model_switch::title_case(provider_name)));
        }
        let model_name = ctx.model_name.clone().unwrap_or_else(|| crate::core::model_switch::title_case(model));
        meta = meta.child(sep_pair(div().child(model_name)));
        if done {
            if let Some(c) = info.completed {
                meta = meta.child(sep_pair(div().child(fmt_secs(i, tv::elapsed_seconds(c - info.created)))));
                if let Some(u) = turn.usage.as_ref().filter(|u| u.total > 0.) {
                    meta = meta.child(sep_pair(div().child(token_chip(i, u, info.cost, &info.id))));
                }
                use chrono::TimeZone;
                let when = chrono::Local.timestamp_millis_opt(c as i64).single().map(|d| {
                    use chrono::Datelike;
                    const ID: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];
                    let mon = if i.locale == crate::i18n::Locale::Id { ID[d.month0() as usize].to_string() } else { d.format("%b").to_string() };
                    format!("{} {mon} {}", d.day(), d.format("%H.%M"))
                }).unwrap_or_default();
                meta = meta.child(sep_pair(div().child(when)));
            }
        }
        let row = div().flex().items_center().justify_between().gap(t.space(3)).when(has_answer, |d| d.mt(t.space(2))).child(meta).children(if done { toolbar } else { None });
        // Mode hover: ruang baris tetap dipesan agar isi tidak melompat saat kursor masuk.
        let hide = ctx.footer == ReplyFooter::Hover && done;
        let group = SharedString::from(format!("reply-{turn_id}"));
        col = col.group(group.clone()).child(row.when(hide, |d| d.opacity(0.).group_hover(group, |s| s.opacity(1.))));
    }
    col.into_any_element()
}

/// Jumlah token satu jawaban di baris meta ("12,4K token"); rincian input/output/penalaran/cache/biaya di tooltip.
fn token_chip(i: &I18n, u: &crate::core::types::TokenUsage, cost: Option<f64>, key: &str) -> gpui::Stateful<gpui::Div> {
    use crate::shell::usage_page::{fmt_tokens, fmt_usd};
    let mut lines = vec![
        i.tp("chat.tokens.input", &[("n", &fmt_tokens(u.input))]),
        i.tp("chat.tokens.output", &[("n", &fmt_tokens(u.output))]),
    ];
    if u.reasoning > 0. {
        lines.push(i.tp("chat.tokens.reasoning", &[("n", &fmt_tokens(u.reasoning))]));
    }
    if u.cache_reported {
        lines.push(i.tp("chat.tokens.cacheRead", &[("n", &fmt_tokens(u.cache_read))]));
        lines.push(i.tp("chat.tokens.cacheWrite", &[("n", &fmt_tokens(u.cache_write))]));
    } else {
        lines.push(i.t("chat.tokens.noCache"));
    }
    if let Some(c) = cost.filter(|c| *c > 0.) {
        lines.push(i.tp("chat.tokens.cost", &[("n", &fmt_usd(c))]));
    }
    div()
        .id(SharedString::from(format!("tok-{key}")))
        .flex_none()
        .cursor_default()
        .child(i.tp("chat.tokens", &[("n", &fmt_tokens(u.total))]))
        .tooltip(crate::ui::tooltip::text_tooltip(lines.join("
").into()))
}

// ---------------- Penanda ganti model ----------------

/// Pemisah peristiwa sesi di chat: isi di tengah, garis tipis di kiri dan kanan.
pub(super) fn event_divider(t: &Theme, content: impl IntoElement) -> gpui::Div {
    let line = || div().flex_1().min_w(t.space(4)).border_t_1().border_color(t.colors.border);
    div().flex().items_center().gap(t.space(3)).w_full().mb(t.space(3)).child(line()).child(content).child(line())
}

/// Penanda ringkasan percakapan (compaction): ikon arsip + label; diklik membuka/menutup isi ringkasan. `pending` =
/// ringkasan sedang dibuat (label berkilau).
pub(super) fn compaction_row(
    t: &Theme,
    i: &I18n,
    auto: bool,
    size: Option<(f64, Option<(f64, bool)>)>,
    open: Option<bool>,
    pending: bool,
    key: &str,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    use crate::shell::usage_page::fmt_tokens;
    let label = if pending { i.t("chat.compact.running") } else if auto { i.t("chat.compact.auto") } else { i.t("chat.compact.manual") };
    let text: AnyElement = if pending { shimmer(t, &format!("cps-{key}"), label) } else { div().child(label).into_any_element() };
    // Ukuran konteks sebelum → sesudah (sesudah bertanda ≈ bila masih perkiraan dari isi ringkasan).
    let size_el = size.map(|(from, to)| {
        let n = |s: String| div().flex_none().child(s);
        let mut row = div().flex().flex_none().items_center().gap(t.space(1)).child(div().flex_none().child("·")).child(n(fmt_tokens(from)));
        row = match to {
            Some((v, est)) => row
                .child(icon("arrow_right").size(IconSize::Sm).color(t.colors.fg_muted))
                .child(n(i.tp("chat.compact.size", &[("n", &format!("{}{}", if est { "≈" } else { "" }, fmt_tokens(v)))]))),
            None => row.child(n(i.t("chat.compact.tokens").to_string())),
        };
        row
    });
    let mut chip = div()
        .id(SharedString::from(format!("cpr-{key}")))
        .flex()
        .flex_none()
        .items_center()
        .gap(t.space(1))
        .px(t.space(2))
        .rounded(t.rem(rem::RADIUS_FULL))
        .small(t)
        .text_color(t.colors.fg_muted)
        .child(icon("archive").size(IconSize::Sm).color(t.colors.fg_muted))
        .child(text)
        .children(size_el);
    if let Some(o) = open {
        chip = chip
            .cursor_pointer()
            .hover(|d| d.bg(t.colors.hover).text_color(t.colors.fg))
            .tooltip(crate::ui::tooltip::text_tooltip(i.t(if o { "chat.compact.hide" } else { "chat.compact.show" }).into()))
            .child(icon(if o { "chevron_up" } else { "chevron_down" }).size(IconSize::Sm).color(t.colors.fg_muted))
            .on_click(on_click);
    }
    event_divider(t, chip).into_any_element()
}

/// Penanda ganti model/penalaran di atas pesan pengguna: di tengah di antara dua garis, dengan logo model. Hanya
/// bagian yang berubah yang ditulis; pindah engine diberi lencana "riwayat dioper" (+ tooltip).
pub(super) fn model_switch_row(t: &Theme, i: &I18n, cx: &App, sw: &crate::core::model_switch::Switch, name_of: &dyn Fn(&str, &str) -> String, key: &str) -> AnyElement {
    use crate::core::model_switch::Side;
    let logo = |s: &Side, id: &str| crate::shell::widgets::model_logo_sized(t, cx, Some(&s.provider_id), Some(&s.model_id), "", false, id, rem::ICON_SM);
    let arrow = || icon("arrow_right").size(IconSize::Sm).color(t.colors.fg_muted);
    let name = |s: &Side| div().flex_none().text_color(t.colors.fg).child(name_of(&s.provider_id, &s.model_id));
    let var = |s: &Side| div().flex_none().child(s.variant.clone().unwrap_or_default());
    let dot = || div().flex_none().child("·");
    let mut row = div().flex().flex_wrap().items_center().gap(t.space(1)).min_w_0().small(t).text_color(t.colors.fg_muted);
    if sw.model_changed {
        row = row.child(logo(&sw.from, &format!("swf-{key}"))).child(name(&sw.from));
        if sw.variant_changed {
            row = row.child(dot()).child(var(&sw.from));
        }
        row = row.child(arrow()).child(logo(&sw.to, &format!("swt-{key}"))).child(name(&sw.to));
        if sw.variant_changed {
            row = row.child(dot()).child(var(&sw.to));
        }
    } else {
        row = row.child(logo(&sw.to, &format!("swt-{key}"))).child(name(&sw.to)).child(dot()).child(i.t("chat.switch.reasoning")).child(var(&sw.from)).child(arrow()).child(var(&sw.to));
    }
    if sw.handoff {
        row = row.child(
            div()
                .id(SharedString::from(format!("swh-{key}")))
                .flex()
                .flex_none()
                .items_center()
                .gap(t.space(1))
                .px(t.space(2))
                .rounded(t.rem(rem::RADIUS_FULL))
                .bg(t.colors.hover)
                .child(icon("shuffle").size(IconSize::Sm).color(t.colors.fg_muted))
                .child(i.t("chat.switch.handoff"))
                .tooltip(crate::ui::tooltip::text_tooltip(i.t("chat.switch.handoffTip").into())),
        );
    }
    event_divider(t, row.flex_none().max_w(gpui::relative(0.8)).justify_center()).into_any_element()
}

// ---------------- MessageToolbar.tsx + PinnedBar ----------------

/// Nama berkas ekspor `respons-YYYYMMDD-HHMMSS.md` (exportFileName).
pub(super) fn export_file_name(ext: &str) -> String {
    format!("respons-{}.{ext}", chrono::Local::now().format("%Y%m%d-%H%M%S"))
}

/// zandor://chat/{key}/{sessionId}/{messageId} (messageLink, encodeURIComponent).
pub(super) fn message_link(key: &str, sid: &str, mid: &str) -> String {
    const KEEP: &[u8] = b"-_.!~*'()";
    let enc = |s: &str| s.bytes().map(|b| if b.is_ascii_alphanumeric() || KEEP.contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>();
    format!("zandor://chat/{}/{}/{}", enc(key), enc(sid), enc(mid))
}

/// Urai tautan pesan (parseMessageLink): (key, sessionId, messageId); None bila bukan tautan valid.
pub(crate) fn parse_message_link(text: &str) -> Option<(String, String, String)> {
    let rest = text.trim().strip_prefix("zandor://chat/")?;
    let parts: Vec<&str> = rest.split('/').collect();
    if parts.len() != 3 {
        return None;
    }
    let dec = |s: &str| -> Option<String> {
        let b = s.as_bytes();
        let mut out = vec![];
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'%' {
                let h = s.get(i + 1..i + 3)?;
                out.push(u8::from_str_radix(h, 16).ok()?);
                i += 3;
            } else {
                out.push(b[i]);
                i += 1;
            }
        }
        String::from_utf8(out).ok()
    };
    let (k, si, m) = (dec(parts[0])?, dec(parts[1])?, dec(parts[2])?);
    (!k.is_empty() && !si.is_empty() && !m.is_empty()).then_some((k, si, m))
}

fn toast(cx: &mut App, title: String, tone: crate::ui::ToastTone, ms: Option<u64>) {
    crate::ui::Toasts::show(crate::ui::ToastInput { title: title.into(), description: None, tone, timeout_ms: ms, action: None }, cx);
}
pub(super) fn fail(cx: &mut App, e: impl std::fmt::Display) {
    let title = cx.global::<I18n>().tp("sb.error", &[("error", &e.to_string())]);
    toast(cx, title, crate::ui::ToastTone::Danger, None);
}

fn dirs_home() -> std::path::PathBuf {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(std::path::PathBuf::from).unwrap_or_default()
}

impl ChatPanel {
    /// Simpan teks pesan ke berkas memori (catatan project/global, atau sematan konteks sesi).
    fn save_note(&self, scope: &'static str, text: String, sid: String, cx: &mut Context<Self>) {
        use crate::core::mem;
        let i = cx.global::<I18n>().clone();
        if text.trim().is_empty() {
            return fail(cx, i.t("msg.noContent"));
        }
        if !mem::scan_secrets(&text).is_empty() {
            return fail(cx, i.t("msg.noteSecret"));
        }
        let rel = match scope {
            "project" => match self.store.read(cx).selected().and_then(|s| s.2) {
                Some(p) => mem::project_file(&mem::project_key(&p.path)),
                None => return fail(cx, i.t("msg.noProject")),
            },
            "session" => mem::pin_file(&sid),
            _ => mem::FILE_GLOBAL.to_string(),
        };
        let path = crate::core::services::app_data_dir().join("memory").join(&rel);
        let existing = std::fs::read_to_string(&path).unwrap_or_default();
        let stamp = chrono::Utc::now().format("%Y-%m-%d %H:%M").to_string();
        let r = match path.parent() {
            Some(d) => std::fs::create_dir_all(d),
            None => Ok(()),
        }
        .and_then(|_| std::fs::write(&path, mem::append_note(&existing, &stamp, &text)));
        match r {
            Ok(_) => {
                crate::shell::notes_panel::bump_revision(cx);
                let scope_l = i.t(&format!("msg.scope.{scope}"));
                toast(cx, i.tp("msg.noteSaved", &[("scope", &scope_l)]), crate::ui::ToastTone::Success, None);
            }
            Err(e) => fail(cx, e),
        }
    }

    fn toggle_msg_menu(&mut self, mid: &str, which: u8, cx: &mut Context<Self>) {
        self.msg_menu = if self.msg_menu.as_ref().is_some_and(|(a, w)| a == mid && *w == which) { None } else { Some((mid.to_string(), which)) };
        cx.notify();
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn message_toolbar(&self, t: &Theme, i: &I18n, turn: &crate::core::chat::Turn, sid: &str, key: &str, is_last_assistant: bool, cx: &mut Context<Self>) -> AnyElement {
        let m = &turn.message;
        let mid = m.info.id.clone();
        let text = message_text(m);
        let assistant = m.info.role == Role::Assistant;
        let pinned = self.chat.read(cx).pinned_messages.get(sid).is_some_and(|ids| turn.source_ids.iter().any(|x| ids.contains(x)));
        let ib = |id: &str, ic: &'static str, label: String| icon_button(SharedString::from(format!("{id}-{mid}")), ic, label).size(ControlSize::Sm).variant(ButtonVariant::Ghost);
        let mut row = div().flex().flex_none().gap(t.space(1)).text_color(t.colors.fg_muted);
        if assistant {
            let link = message_link(if key.is_empty() { "chat" } else { key }, sid, &mid);
            row = row.child(ib("mlink", "link", i.t("msg.copyLink")).on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(link.clone()));
                let ti = cx.global::<I18n>().t("msg.linkCopied");
                toast(cx, ti, crate::ui::ToastTone::Success, Some(1500));
            }));
        }
        if !text.is_empty() {
            let tx = text.clone();
            row = row.child(ib("mcopy", "copy", i.t("chat.copy")).on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(tx.clone()));
                let ti = cx.global::<I18n>().t("chat.copied");
                toast(cx, ti, crate::ui::ToastTone::Success, Some(1500));
            }));
        }
        let menu_open = |which: u8| self.msg_menu.as_ref().is_some_and(|(id, w)| *id == mid && *w == which);
        let me = cx.entity().downgrade();
        if assistant && !text.is_empty() {
            // Simpan sebagai: Teks (Markdown), Gambar (PNG), SVG. Versi TS merender DOM lewat html-to-image; di sini pesan
            // dirender ulang sebagai HTML bergaya inline di WebView tersembunyi (ui::mermaid::snapshot).
            let tx = text.clone();
            let src = text.clone();
            let html: crate::ui::rich::HtmlFn = std::rc::Rc::new(move |t: &Theme| crate::ui::rich::message_html(t, &src));
            let (h1, h2) = (html.clone(), html);
            let mut entries = vec![crate::ui::entry(i.t("msg.saveText"), move |_, cx| {
                let body = if tx.ends_with('\n') { tx.clone() } else { format!("{tx}\n") };
                let rx = cx.prompt_for_new_path(&dirs_home(), Some(&export_file_name("md")));
                cx.spawn(async move |cx| {
                    let Ok(Ok(Some(dest))) = rx.await else { return };
                    let r = std::fs::write(&dest, body);
                    cx.update(|cx| match r {
                        Ok(_) => {
                            let ti = cx.global::<I18n>().t("msg.saved");
                            toast(cx, ti, crate::ui::ToastTone::Success, Some(2000));
                        }
                        Err(e) => fail(cx, e),
                    });
                })
                .detach();
            })
            .icon("file_text")];
            entries.push(crate::ui::entry(i.t("msg.saveImage"), move |_, cx| crate::ui::rich::snap_with(&h1, crate::ui::mermaid::SnapAction::SavePng(export_file_name("png")), cx)).icon("image"));
            entries.push(crate::ui::entry(i.t("msg.saveSvg"), move |_, cx| crate::ui::rich::snap_with(&h2, crate::ui::mermaid::SnapAction::SaveSvg(export_file_name("svg")), cx)).icon("code"));
            let (mid2, me2) = (mid.clone(), me.clone());
            row = row.child(
                div()
                    .relative()
                    .child(ib("msave", "image_down", i.t("msg.saveAs")).on_click(cx.listener(move |s, _, _, cx| s.toggle_msg_menu(&mid2, 1, cx))))
                    .when(menu_open(1), |d| {
                        d.child(crate::ui::menu_popup(SharedString::from(format!("msave-{mid}")), t, entries, gpui::Anchor::BottomRight, move |_, cx| {
                            me2.update(cx, |s, cx| {
                                s.msg_menu = None;
                                cx.notify();
                            })
                            .ok();
                        }))
                    }),
            );
            let mut notes = vec![];
            let has_project = self.store.read(cx).selected().is_some_and(|s| s.2.is_some());
            for scope in ["project", "global", "session"] {
                if scope == "project" && !has_project {
                    continue;
                }
                let (me, tx, sid) = (me.clone(), text.clone(), sid.to_string());
                notes.push(crate::ui::entry(i.t(&format!("msg.scope.{scope}")), move |_, cx| {
                    me.update(cx, |s, cx| s.save_note(scope, tx.clone(), sid.clone(), cx)).ok();
                }));
            }
            let (mid3, me3) = (mid.clone(), me.clone());
            row = row.child(
                div()
                    .relative()
                    .child(ib("mnote", "bookmark", i.t("msg.saveNote")).on_click(cx.listener(move |s, _, _, cx| s.toggle_msg_menu(&mid3, 2, cx))))
                    .when(menu_open(2), |d| {
                        d.child(crate::ui::menu_popup(SharedString::from(format!("mnote-{mid}")), t, notes, gpui::Anchor::BottomRight, move |_, cx| {
                            me3.update(cx, |s, cx| {
                                s.msg_menu = None;
                                cx.notify();
                            })
                            .ok();
                        }))
                    }),
            );
        }
        if assistant {
            let (sid2, mid2) = (sid.to_string(), mid.clone());
            let mut pin = ib("mpin", "pin", i.t(if pinned { "msg.unpin" } else { "msg.pin" })).on_click(cx.listener(move |s, _, _, cx| s.chat.update(cx, |c, cx| c.toggle_message_pin(&sid2, &mid2, cx))));
            if pinned {
                pin = pin.variant(ButtonVariant::Outline);
            }
            row = row.child(pin);
            let (sid2, mid2, key2) = (sid.to_string(), mid.clone(), key.to_string());
            row = row.child(ib("mfork", "git", i.t("chat.fork")).on_click(cx.listener(move |s, _, _, cx| {
                let task = s.chat.update(cx, |c, cx| c.fork(&sid2, &mid2, cx));
                let key = key2.clone();
                cx.spawn(async move |this, cx| {
                    let r = task.await;
                    this.update(cx, |s, cx| match r {
                        Ok(info) if !key.is_empty() => s.store.update(cx, |p, cx| p.adopt_session(&key, info, cx)),
                        Ok(_) => {}
                        Err(e) => fail(cx, e),
                    })
                    .ok();
                })
                .detach();
            })));
        }
        if m.info.role == Role::User {
            let (sid2, mid2) = (sid.to_string(), mid.clone());
            row = row.child(ib("mrev", "undo", i.t("chat.rewind")).on_click(cx.listener(move |s, _, _, cx| {
                if s.chat.read(cx).sessions.get(&sid2).is_some_and(|x| x.busy()) {
                    let m = cx.global::<I18n>().t("chat.rewind.busy");
                    return fail(cx, m);
                }
                s.open_rewind(sid2.clone(), mid2.clone(), cx);
                cx.notify();
            })));
        }
        if is_last_assistant {
            let sid2 = sid.to_string();
            row = row.child(ib("mregen", "refresh", i.t("chat.regenerate")).on_click(cx.listener(move |s, _, _, cx| {
                if let Err(e) = s.chat.update(cx, |c, cx| c.regenerate(&sid2, cx)) {
                    fail(cx, e);
                }
            })));
        }
        row.into_any_element()
    }

    /// PinnedBar: daftar pesan yang disematkan (dapat dilipat); klik → gulir ke pesan.
    /// Murah: apakah ada pesan tersemat yang tampil (tanpa membangun elemen bar).
    pub(super) fn has_pinned(&self, sid: &str, turns: &[crate::core::chat::Turn], cx: &gpui::App) -> bool {
        self.chat.read(cx).pinned_messages.get(sid).is_some_and(|ids| ids.iter().any(|id| turns.iter().any(|x| x.source_ids.contains(id))))
    }

    pub(super) fn pinned_bar(&self, t: &Theme, i: &I18n, sid: &str, turns: &[crate::core::chat::Turn], cx: &mut Context<Self>) -> Option<AnyElement> {
        let ids = self.chat.read(cx).pinned_messages.get(sid).cloned().unwrap_or_default();
        let pinned: Vec<&crate::core::chat::Turn> = ids.iter().filter_map(|id| turns.iter().find(|x| x.source_ids.contains(id))).collect();
        if pinned.is_empty() {
            return None;
        }
        let open = self.pins_open;
        let mut col = div()
            .flex()
            .flex_col()
            .mb(t.space(2))
            .px(t.space(2))
            .py(t.space(1))
            .border_1()
            .border_color(t.colors.border)
            .rounded(t.rem(rem::RADIUS_LG))
            .bg(t.colors.surface)
            .child(
                div()
                    .id("pins-sum")
                    .flex()
                    .items_center()
                    .gap(t.space(1))
                    .cursor_pointer()
                    .typo(t, crate::theme::LABEL)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.pins_open = !s.pins_open;
                        cx.notify();
                    }))
                    .child(icon(if open { "chevron_down" } else { "chevron_right" }).size(IconSize::Sm))
                    .child(icon("pin").size(IconSize::Sm))
                    .child(i.tp("msg.pinned", &[("n", &pinned.len().to_string())])),
            );
        if open {
            for tr in pinned {
                let m = &tr.message;
                let ex: String = message_text(m).split_whitespace().collect::<Vec<_>>().join(" ").chars().take(90).collect();
                let ex = if ex.is_empty() { i.t("sb.untitled") } else { ex };
                let (go_id, sid2) = (m.info.id.clone(), sid.to_string());
                let unpin: Vec<String> = tr.source_ids.iter().filter(|x| ids.contains(x)).cloned().collect();
                col = col.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(t.space(1))
                        .mt(t.space(1))
                        .child(
                            div()
                                .id(SharedString::from(format!("pin-go-{}", m.info.id)))
                                .flex()
                                .flex_1()
                                .items_baseline()
                                .gap(t.space(2))
                                .min_w_0()
                                .px(t.space(2))
                                .py(t.space(1))
                                .rounded(t.rem(rem::RADIUS_MD))
                                .cursor_pointer()
                                .hover(|s| s.bg(t.colors.hover))
                                .on_click(move |_, _, cx| cx.set_global(MessageFocus(Some(go_id.clone()))))
                                .child(div().flex_none().small(t).text_color(t.colors.fg_subtle).child(i.t(if m.info.role == Role::User { "chat.you" } else { "chat.assistant" })))
                                .child(div().min_w_0().truncate().child(ex)),
                        )
                        .child(
                            icon_button(SharedString::from(format!("pin-un-{}", m.info.id)), "pin", i.t("msg.unpin"))
                                .size(ControlSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    for id in &unpin {
                                        s.chat.update(cx, |c, cx| c.toggle_message_pin(&sid2, id, cx));
                                    }
                                })),
                        ),
                );
            }
        }
        Some(col.into_any_element())
    }
}

#[cfg(test)]
mod toolbar_tests {
    use super::*;
    #[test]
    fn ringkasan_satu_baris() {
        // perintah multi-baris (baris baru, tab, CRLF) harus jadi satu baris
        assert_eq!(single_line("python -c \"\nimport re,io\n\tp=1\r\n\""), "python -c \" import re,io p=1 \"");
        assert_eq!(single_line("  a   b  "), "a b");
        assert_eq!(single_line(""), "");
    }
    #[test]
    fn tautan() {
        assert_eq!(message_link("chat", "ses 1", "msg/2"), "zandor://chat/chat/ses%201/msg%2F2");
        assert_eq!(parse_message_link(" zandor://chat/chat/ses%201/msg%2F2 "), Some(("chat".into(), "ses 1".into(), "msg/2".into())));
        assert_eq!(parse_message_link("zandor://chat/a/b"), None);
        assert_eq!(parse_message_link("zandor://chat/a/b/%ZZ"), None);
        assert!(export_file_name("md").starts_with("respons-"));
    }
}

/// Galat penyedia yang sudah dikenal (teks mentah bahasa Inggris dari engine) diterjemahkan ke kalimat ramah; sisanya
/// ditampilkan apa adanya.
pub fn friendly_error(i: &I18n, msg: &str) -> String {
    let l = msg.to_ascii_lowercase();
    if l.contains("free usage limit reached") {
        return i.t("chat.err.freeLimit");
    }
    msg.to_string()
}
