//! Saran prompt dinamis — port packages/core/src/suggestions.ts: murni, dihitung dari konteks nyata (project, perubahan
//! git, berkas yang sedang dibuka, berkas di akar project). Tidak ada model yang dipanggil dan tidak ada saran "pengisi".

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SuggestionContext {
    pub has_project: bool,
    /// Nama berkas/folder di akar project, bila sudah dibaca.
    pub root_files: Option<Vec<String>>,
    /// Path berkas yang berubah menurut git (kosong bila bukan repo / bersih).
    pub changed: Vec<String>,
    pub staged: usize,
    /// Berkas yang sedang dibuka di Panel 3: (path, jenis "code" | "markdown" | lainnya).
    pub active_doc: Option<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    pub id: &'static str,
    pub params: Vec<(&'static str, String)>,
}

fn is_code(path: &str) -> bool {
    let re = crate::core::re::re(r"(?i)\.(?:[cm]?[jt]sx?|py|rs|go|java|kt|cs|cpp|c|h|rb|php|swift|dart|vue|svelte)$");
    re.is_match(path)
}

/// Maks `max` saran, berurutan menurut relevansi (yang paling spesifik dulu).
pub fn suggest_prompts(ctx: &SuggestionContext, max: usize) -> Vec<Suggestion> {
    let mut out: Vec<Suggestion> = vec![];
    let mut add = |id: &'static str, params: Vec<(&'static str, String)>| {
        if !out.iter().any(|s| s.id == id) {
            out.push(Suggestion { id, params });
        }
    };
    if !ctx.has_project {
        for id in ["plan-week", "summarize-text", "explain-concept", "write-email", "brainstorm", "learn-plan", "translate", "proofread", "make-table", "compare-options", "meeting-notes", "decide"] {
            add(id, vec![]);
        }
        out.truncate(max);
        return out;
    }
    if !ctx.changed.is_empty() {
        add("review-changes", vec![("n", ctx.changed.len().to_string())]);
        if ctx.staged > 0 || ctx.changed.len() <= 20 {
            add("commit-message", vec![]);
        }
    }
    if let Some((path, kind)) = &ctx.active_doc {
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path).to_string();
        if kind == "code" || kind == "markdown" {
            add("explain-file", vec![("name", name.clone()), ("path", path.clone())]);
        }
        let test_re = crate::core::re::re(r"(?i)\.(?:test|spec)\.");
        if kind == "code" && is_code(path) && !test_re.is_match(path) {
            add("write-tests", vec![("name", name.clone()), ("path", path.clone())]);
            add("refactor-file", vec![("name", name), ("path", path.clone())]);
        }
    }
    if let Some(root) = &ctx.root_files {
        let has = |pat: &'static str| {
            let re = crate::core::re::re(pat);
            root.iter().any(|f| re.is_match(f))
        };
        let visible = root.iter().filter(|f| !f.starts_with('.')).count();
        if visible == 0 {
            // Folder kosong: saran memulai, bukan menelaah kode yang belum ada.
            for id in ["start-project", "start-website", "start-script", "plan-project"] {
                add(id, vec![]);
            }
        } else {
            if !has(r"(?i)^readme(?:\.[a-z]+)?$") {
                add("write-readme", vec![]);
            }
            let manifest = has(r"(?i)^(?:package\.json|cargo\.toml|pyproject\.toml|requirements\.txt|go\.mod|pom\.xml|build\.gradle(?:\.kts)?|composer\.json|gemfile)$");
            if manifest {
                add("run-tests", vec![]);
                add("fix-build", vec![]);
                add("update-deps", vec![]);
            }
            if has(r"(?i)^package\.json$") {
                add("run-dev", vec![]);
            }
            if has(r"(?i)^cargo\.toml$") {
                add("rust-clippy", vec![]);
            }
            if has(r"(?i)^(?:pyproject\.toml|requirements\.txt|setup\.py)$") {
                add("python-types", vec![]);
            }
            if has(r"(?i)^index\.html?$") {
                add("web-mobile", vec![]);
                add("web-a11y", vec![]);
            }
            if has(r"(?i)^(?:dockerfile|docker-compose\.ya?ml|compose\.ya?ml)$") {
                add("docker-review", vec![]);
            }
            if has(r"(?i)^\.github$") {
                add("ci-review", vec![]);
            }
            if has(r"(?i)^\.env(?:\..+)?$") || manifest {
                add("security-review", vec![]);
            }
            let docs = root.iter().filter(|f| crate::core::re::re(r"(?i)\.(?:md|txt|docx?|pdf)$").is_match(f)).count();
            if !manifest && docs > 0 {
                add("summarize-docs", vec![]);
            }
            add("explain-project", vec![]);
            add("find-todos", vec![]);
            add("find-bugs", vec![]);
            if manifest {
                add("perf-review", vec![]);
            }
            add("next-steps", vec![]);
        }
    } else {
        add("explain-project", vec![]);
        add("find-todos", vec![]);
    }
    out.truncate(max);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ids(v: &[Suggestion]) -> Vec<&str> {
        v.iter().map(|s| s.id).collect()
    }
    #[test]
    fn tanpa_project() {
        assert_eq!(ids(&suggest_prompts(&SuggestionContext::default(), 4)), vec!["plan-week", "summarize-text", "explain-concept", "write-email"]);
    }
    #[test]
    fn dengan_project() {
        let ctx = SuggestionContext {
            has_project: true,
            root_files: Some(vec!["Cargo.toml".into(), "src".into()]),
            changed: vec!["a.rs".into(), "b.rs".into()],
            staged: 0,
            active_doc: Some(("src/main.rs".into(), "code".into())),
        };
        let v = suggest_prompts(&ctx, 4);
        assert_eq!(ids(&v), vec!["review-changes", "commit-message", "explain-file", "write-tests"]);
        assert_eq!(v[0].params, vec![("n", "2".to_string())]);
        let ctx2 = SuggestionContext { has_project: true, root_files: Some(vec!["README.md".into(), "package.json".into()]), ..Default::default() };
        assert_eq!(ids(&suggest_prompts(&ctx2, 4)), vec!["run-tests", "fix-build", "update-deps", "run-dev"]);
        let kosong = SuggestionContext { has_project: true, root_files: Some(vec![".git".into()]), ..Default::default() };
        assert_eq!(suggest_prompts(&kosong, 20)[0].id, "start-project");
    }
}
