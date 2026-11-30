# Fitur: Mode Orkestrator (Multi-Agent Lintas Engine)

- **Status:** Inti (F1 + F3 worktree) selesai; UI (F2) dibangun dan diuji langsung di Zandor Dev.
- **Keputusan arsitektur:** [`docs/decisions/ADR-086-orkestrator-multi-agent.md`](../decisions/ADR-086-orkestrator-multi-agent.md).
- **Kode inti:**
  - `apps/desktop-gpui/src/core/orchestrator.rs` — tipe data, persistensi atomik, `OrchestratorStore`, brief, bangun induk otomatis, deteksi peran sesi, dan utilitas git worktree (F3).
  - `apps/desktop-gpui/src/core/chat_store.rs` — override model/varian & mode izin per sesi (`session_models`, `session_permission`, `send_as`, `open_fresh`).
  - `apps/desktop-gpui/src/core/acp/host.rs` — override mode izin per `zsid` (`set_session_permission_mode`, `effective_permission_mode`).
  - `apps/desktop-gpui/src/core/engine.rs` & `core/projects.rs` — `SessionInfo.parent_id`, `create_session_with_parent`, `create_child_session`, `adopt_session_silent`.
  - `apps/desktop-gpui/src/shell/agent_control.rs` — 6 aksi kontrol `agent_*` (di luar gerbang `agentControl`).
  - `apps/desktop-gpui/src/core/acp/{mcp.rs,zandor.rs}` & `packages/plugin/src/{orchestrator.ts,index.ts}` — iklan 6 alat dan blok konteks `<zandor-orchestrator>` / `<zandor-orchestrator-child>`.

## Cara kerja

1. **Konfigurasi per project (`<app_data>/orchestrator/projects/<projectId>.json`):**
   Menyimpan `mode` (`"single"` | `"orchestrator"`), `maxParallel` (bawaan 4, batas 1–16), `allowAnyModel` (bawaan `true`), `roster` (preset bawaan: **Planner**, **Coder**, **Reviewer**, **Tester**), serta `path` project (untuk pencocokan di proses terpisah seperti plugin OpenCode & server MCP ACP).
2. **Registri tugas (`<app_data>/orchestrator/tasks.json`):**
   Menyimpan `{ version: 1, tasks: DelegatedTask[], plainSessions: string[] }` secara atomik (tulis `.json.tmp` lalu `rename`).
   - Sesi di project bermode Orkestrator yang bukan anak dan tidak ada di `plainSessions` otomatis menjadi **sesi utama**.
   - Sesi biasa di project orkestrator dapat dibuat UI dengan memanggil `OrchestratorStore::set_plain_session(sid, true, cx)`.
3. **Delegasi asinkron (`agent_delegate`):**
   - Memvalidasi: pemanggil bukan agent anak (kedalaman maksimal 1), bukan sesi biasa, project bermode Orkestrator, `title` (≤ 80 karakter), `brief` (wajib, ≤ 20.000 karakter), batas `maxParallel` (dengan penjaga slot in-flight anti-race), ketersediaan model di gabungan OpenCode + `acp::host().models()`, serta menolak kombinasi project remote + model ACP atau project remote + worktree.
   - Jika `isolation: "worktree"`, membuat worktree git di `<project>/../.zandor-worktrees/<nama>-<taskId>` pada branch `zandor/agent/<taskId>` dari `HEAD` (menolak jujur bila bukan repo git). Bila folder project punya perubahan belum di-commit, hasil berisi `warning` karena perubahan itu tidak ikut ke worktree.
   - Membuat sesi anak di engine dengan `parentID` = induk, judul `"<Peran> · <title>"`, mendaftarkannya ke `ProjectStore` tanpa memindahkan seleksi, menyetel override model/varian & mode izin di `ChatStore` (dan `AcpHost`), lalu mengirim brief tersusun (`instruksi peran` + `## Tugas` + `## Aturan Kerja` penutup `## Hasil`). Langsung kembali dengan `{ taskId, childSessionId, status }`.
4. **Deteksi selesai & bangun induk otomatis:**
   - `OrchestratorStore` mengamati `ChatStore`:
     - Pending izin/pertanyaan pada anak → status `waiting`.
     - Sesi anak sibuk → `running`.
     - Sesi anak beralih sibuk→idle → status `done` (teks asisten terakhir dipotong maks 6.000 karakter dengan catatan) atau `failed` (bila ada galat).
   - Hasil yang belum terkirim dikelompokkan per `parentSessionId`: jika induk sibuk/menunggu izin, hasil ditahan sampai induk idle lalu digabung menjadi satu giliran berisi blok `<agent-result task="…" role="…" title="…" status="…">…</agent-result>` memakai model efektif induk. Flag `delivered` disetel dan disimpan sebelum mengirim untuk mencegah duplikasi.
   - Setelah restart aplikasi, override model/izin anak dipulihkan ke `ChatStore` dan tugas aktif dibuka ulang untuk dievaluasi bila sesinya sudah idle.
5. **Penggabungan & pembersihan worktree (F3):**
   - `agent_merge` / `OrchestratorStore::merge`: commit perubahan worktree (`zandor(agent): <title>`) lalu `git merge --no-ff` ke branch kerja project. Bila konflik, menjalankan `git merge --abort` dan melaporkan daftar berkas konflik.
   - `OrchestratorStore::remove_worktree`: menjalankan `git worktree remove` **tanpa `--force`** (tidak pernah menghapus paksa berkas pengguna yang belum di-commit) dan `git branch -d`.

## Referensi API untuk UI (F2)

### `OrchestratorStore` (`crate::core::orchestrator`)

- `OrchestratorStore::global(cx: &App) -> Entity<OrchestratorStore>`
- `OrchestratorStore::try_global(cx: &App) -> Option<Entity<OrchestratorStore>>`
- `EventEmitter<OrchestratorEvent>` (`OrchestratorEvent::Changed`) + `cx.notify()` pada setiap perubahan.
- `config(&self, project_id: &str) -> OrchestratorConfig`
- `set_config(&mut self, project_id: &str, cfg: OrchestratorConfig, cx: &mut Context<Self>)`
- `set_mode(&mut self, project_id: &str, mode: ProjectMode, cx: &mut Context<Self>)`
- `is_orchestrator(&self, project_id: &str) -> bool`
- `set_plain_session(&mut self, sid: &str, plain: bool, cx: &mut Context<Self>)`
- `is_plain_session(&self, sid: &str) -> bool`
- `is_main_session(&self, project_id: &str, sid: &str) -> bool`
- `tasks_of_parent(&self, parent_sid: &str) -> Vec<DelegatedTask>`
- `tasks_of_project(&self, project_id: &str) -> Vec<DelegatedTask>`
- `task_by_id(&self, task_id: &str) -> Option<DelegatedTask>`
- `task_of_child(&self, child_sid: &str) -> Option<DelegatedTask>`
- `is_child(&self, sid: &str) -> bool`
- `parent_of(&self, sid: &str) -> Option<String>`
- `active_count_of_parent(&self, parent_sid: &str) -> usize`
- `delegate(&mut self, req: DelegateRequest, cx: &mut Context<Self>) -> gpui::Task<Result<DelegateResult, String>>`
- `send_to_child(&mut self, task_id: &str, message: String, cx: &mut Context<Self>) -> Result<SendToChildOutcome, String>`
- `cancel(&mut self, task_id: &str, cx: &mut Context<Self>) -> Result<DelegatedTask, String>`
- `merge(&mut self, task_id: &str, cx: &mut Context<Self>) -> gpui::Task<Result<MergeOutcome, String>>`
- `remove_worktree(&mut self, task_id: &str, cx: &mut Context<Self>) -> gpui::Task<Result<(), String>>`

### `ChatStore` (`crate::core::chat_store`)

- `session_models: HashMap<String, (ModelRef, Option<String>)>`
- `session_permission: HashMap<String, String>`
- `set_session_model(&mut self, sid: &str, model: Option<(ModelRef, Option<String>)>, cx: &mut Context<Self>)`
- `session_model(&self, sid: &str) -> Option<(ModelRef, Option<String>)>`
- `effective_model(&self, sid: &str) -> (Option<ModelRef>, Option<String>)`
- `set_session_permission(&mut self, sid: &str, mode: Option<String>, cx: &mut Context<Self>)`
- `effective_permission_mode(&self, sid: &str) -> &str`
- `send_as(&mut self, id: &str, text: String, model: Option<ModelRef>, variant: Option<String>, synthetic: Vec<String>, cx: &mut Context<Self>)`
- `open_fresh(&mut self, dir: &str, id: &str)`
- `api(&self) -> Option<EngineApi>`, `session_dir(&self, sid: &str) -> Option<String>`, `is_busy(&self, sid: &str) -> bool`

## UI (F2)

- `shell/orchestrator_dialog.rs` — dialog ⋯ project → **Orkestrator…**: mode (segmented), batas paralel, model di luar roster, editor roster (tambah/hapus/pulihkan preset).
- `shell/sidebar.rs` — ikon `bot` pada project orkestrator & sesi utama, menu **Sesi biasa baru**, sesi anak bersarang di bawah induk (lipat; bawaan terbuka bila ada tugas aktif) dengan titik status tugas.
- `shell/orch_dock.rs` (submodul `chat_panel`) — dok **Agent anak** di atas composer sesi utama (buka/hentikan/gabungkan/hapus worktree), banner sesi anak, kartu hasil `<agent-result>` (parser teruji).
- `shell/prompt_dock.rs` — izin/pertanyaan sesi anak aktif tampil di sesi induk berlabel `Peran · judul`, dijawab dengan id sesi anak.
- `shell/model_picker.rs` — di sesi anak, pemilih model membaca/mengubah override sesi (`set_session_model`).
- Uji: `cargo test --offline orch`.
