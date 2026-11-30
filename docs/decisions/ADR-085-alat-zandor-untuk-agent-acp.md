# ADR-085 — Alat dan konteks Zandor untuk agent ACP (server MCP Zandor)

Tanggal: 29-11-2026 · Status: diterima (teruji unit + langsung dengan Antigravity) · Menambah: ADR-083 (ACP), ADR-072
(job), ADR-077 (kontrol agent), ADR-023/081 (memori, skill)

## Konteks

Model dari engine OpenCode mengenal Zandor lewat plugin `packages/plugin`: hook system prompt (kebijakan skill, daftar
tugas, lingkup Chat, memori, sematan, skill creator) dan tool (`zandor_app`, `zandor_browser`, `zandor_image`,
`zandor_suggest_project`, `job_*`, `memory_*`, `skill_propose`). Agent ACP (Claude Code, Codex, Antigravity) tidak
memuat plugin opencode, sehingga:

- mereka tidak tahu sedang berjalan di Zandor: membuka situs dengan `Start-Process` (browser sistem), tidak memakai panel
  Browser/Dokumen/Jobs, memori, atau skill;
- hasil kerja kerap disimpan di folder internal agent (`~/.gemini/.../brain`, `~/.claude/plans`);
- path berkas di kartu tool tidak absolut (Antigravity menulis `/C:/Users/...`, agent lain kadang relatif), sehingga
  tombol **Buka di panel Dokumen** menolak dengan pesan "di luar project".

## Keputusan

1. **Server MCP Zandor di exe yang sama.** `zandor-gpui.exe --zandor-mcp --data <app_data> --session <id> --dir <folder>`
   menjalankan server MCP stdio (`core/acp/mcp.rs`) tanpa jendela, diperiksa di `main` sebelum kunci instance tunggal.
   Host ACP mengiklankannya di `mcpServers` pada `session/new`, `session/resume`, dan `session/load`. Sesi uji/judul
   (`refresh_models`, `complete_once`) tidak mendapat alat.
2. **Tool sama dengan plugin**, memakai format berkas yang sama sehingga UI tidak membedakan asal:
   - kontrol aplikasi lewat `<data>/control/requests|responses` (ADR-077); aplikasi tetap memvalidasi tiap aksi;
   - background job di `core/acp/jobs_rt.rs` (port `jobs.ts`): `<data>/jobs/<id>.json|.log`, kontrol UI
     `<data>/jobs/control/<id>.<aksi>`. Status `lost` yang ditimpa instance plugin OpenCode dipulihkan selama job hidup;
     semua job dihentikan saat server ditutup (agent berhenti);
   - memori (`memory_write`, `memory_search`, port pemindaian teks plugin) dan skill (`skill_list`, `skill_load`,
     `skill_propose`; folder skill global `engine/config/opencode/skills` dan project `.opencode/skills`).
3. **Konteks Zandor per giliran** (`core/acp/zandor.rs::context_block`): pengenalan Zandor + aturan berkas (simpan di
   folder kerja, jangan di folder internal agent), daftar alat, petunjuk job, kebijakan skill, daftar tugas (memakai alat
   rencana bawaan agent), lingkup Chat, memori, sematan, daftar skill terpasang, dan petunjuk skill creator. ACP tidak
   punya system prompt, jadi blok dikirim sebagai blok teks pertama `session/prompt`, hanya bila isinya berubah sejak
   terakhir dikirim ke sesi ACP itu (hash; sesi baru selalu menerima). Pemicu skill creator (koreksi, `/reflect`,
   5 tool call) dicatat seperti plugin.
4. **Path absolut di kartu tool:** `convert::absolute_path` menormalkan `file:///`, `/C:/...`, `~/...`, dan path relatif
   (terhadap folder sesi); kunci input Antigravity (`TargetFile`, `AbsolutePath`) ikut dikenali. Tautan berkas lokal di
   Markdown jawaban (`file:///...`, `C:\...`) kini bisa diklik dan dibuka di panel Dokumen.

5. **Paritas lanjutan (29-11-2026):**
   - `zandor_question`: kartu pertanyaan Zandor yang sama dengan tool `question` OpenCode (id `zq-<id kontrol>`,
     jawaban/lewati dikirim balik lewat folder kontrol oleh `EngineApi::reply_question|reject_question`; kartu yang
     tertinggal ditutup saat giliran berakhir; ikut `list_questions`). Tidak bergantung pada izin kontrol aplikasi.
   - Izin: tool Zandor dari agent dikenali (`mcp__zandor__*`, `mcp_zandor_*`, `zandor/…`) dan dinamai seperti di
     OpenCode; `job_start`/`job_restart` dinilai sebagai `bash` (perintahnya), tool lain berizin `zandor` yang
     disetujui otomatis di semua mode (di OpenCode tool plugin tidak pernah meminta izin).
   - Diff sesi: panel Changes/Ikhtisar dan Rewind memakai `AcpHost::file_changes` untuk giliran ACP (OpenCode tidak
     melihat edit agent ACP); diff seluruh sesi menggabungkan keduanya.
   - Perintah garis miring agent (`available_commands_update`, cache `acp/commands.json`) menggantikan daftar perintah
     OpenCode di composer saat model ACP aktif.
   - Lampiran `data:` yang tidak bisa dikirim langsung (agent tanpa dukungan gambar) disimpan ke
     `acp/attachments/<sesi>/` dan dikirim sebagai path.
   - Blok konteks direkam ke `system-prompts/<sesi>.jsonl` (panel Trajectory).
   - Project remote: model ACP ditolak dengan pesan jelas (agent CLI hanya berjalan lokal).
   - Bug: pembaruan tool tanpa konten menghapus `filePath` → input lama kini dipertahankan.

## Akibat

- Agent ACP meminta izin untuk tool MCP sesuai sistem izinnya sendiri (kartu izin Zandor), termasuk `job_start`.
- Exe aplikasi menjadi juga server MCP; proses server ikut mati bersama agent (stdin tertutup).
- `ZANDOR_ACP_NO_MCP` mematikan alat (uji); `ZANDOR_MCP_EXE` menunjuk exe aplikasi saat uji dari biner tes.

## Lanjutan: batasan yang ditutup (29-11-2026, mengikuti pola t3code)

t3code (`provider-acp`, `orchestration-v2`) memperlakukan ACP sebagai provider tanpa pemotongan percakapan: rollback
membuka sesi agent baru dan mengulang riwayat yang dipertahankan dalam anggaran token, berkas dipulihkan dari checkpoint
milik aplikasi, dan compaction ditolak bila agent tidak mengiklankan `compact`. Zandor sudah memakai pola rollback itu
(`truncate` + riwayat ulang); yang ditambahkan:

6. **Unrevert ACP.** `AcpHost::revert` memindahkan pesan yang dipotong ke simpanan `reverted` (persisten di
   `acp/sessions/<id>.json`) bersama id sesi agent lama dan `synced_at`; rewind mencatat isi berkas sebelum dipulihkan
   (`EngineApi::stash_redo_files`, berkas biner dilewati). `unrevert` menulis berkas kembali, memunculkan pesan, dan
   memakai lagi sesi agent lama (agent masih memuat seluruh percakapan, jadi tanpa riwayat ulang). Revert berulang
   menumpuk; prompt baru atau hapus pesan membuang simpanan. `get_revert` memakai penanda ACP bila engine tidak punya.
   `/undo` pada giliran agent ACP lewat jalur rewind (patch transkrip) agar berkas ikut pulih.
7. **Compact untuk agent tanpa `/compact`** (tidak ditolak seperti t3code): `AcpHost::compact` meminta model menulis
   ringkasan di sesi sekali pakai (tanpa alat), menyimpannya sebagai pesan asisten `summary`, mengganti sesi agent, dan
   mencatat `compact_at`; sesi agent baru hanya diberi riwayat sejak ringkasan. Dukungan dibaca dari
   `available_commands` (cache `acp/commands.json`). Auto compact tetap dilewati untuk model ACP.
8. **Pencarian memori setara FTS5 tanpa SQLite:** `memory_search` memberi peringkat BM25 (k1 1,2, b 0,75, rumus
   `bm25()` FTS5, kata digabung OR, tokenisasi gaya `unicode61`) dan cuplikan `[kata]` seperti `snippet()`. Berkas
   Markdown tetap sumber kebenaran; tidak menambah dependensi `rusqlite` atau berbagi `index.sqlite` dengan plugin.

Teruji: `cargo test --offline` penuh (367 lulus); live Antigravity: compact Zandor → ringkasan akurat, sesi agent baru,
konteks tersambung (agent menjawab nama berkas dari giliran pertama).

9. **Serah terima konteks antar model/engine yang sadar jendela (pola `handoffBudget`/`selectHistory` t3code):**
   - Pemilik konteks asli: engine OpenCode (semua provider engine berbagi sesi, riwayat asli ikut) atau satu agent ACP
     (ganti model di agent yang sama tetap di sesi agent yang sama). Pindah pemilik → riwayat dioper sebagai teks.
   - Anggaran (`context_policy::handoff_budget`): jendela model tujuan − konteks yang sudah dipegang tujuan − pesan
     saat ini (+ blok konteks Zandor) − cadangan kerja (¼ jendela, min 16k, maks ½ jendela); batas 1k–40k token;
     jendela tak dikenal = 128k. Batas model dibaca dari daftar model (engine + agent ACP) lewat registri global.
   - Pemilihan (`convert::history_text`): mulai dari ringkasan terakhir (compaction OpenCode atau ringkasan Zandor),
     prioritas ringkasan, pesan pengguna terakhir, jawaban terakhir, dan permintaan pertama, lalu dari yang terbaru;
     urutan asli dipertahankan dan jumlah pesan yang dilewati disebut ke model.
   - Saat ganti model lintas pemilik, riwayat sejak ringkasan diukur terhadap anggaran model tujuan. Tidak muat +
     auto compact aktif → diringkas dulu dengan model lama (`summarize_for_handoff`; agent ACP diringkas Zandor walau
     punya `/compact`, karena ringkasan bawaan agent tidak terlihat di transkrip) lalu dioper; auto compact mati →
     peringatan bahwa pesan tertua dilewati. Ganti model di pemilik yang sama tetap memakai cek konteks asli lama.
- Belum: auto compact untuk model ACP; uji langsung Claude Code/Codex; uji visual unrevert di jendela.
