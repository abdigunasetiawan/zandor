# ADR-086 — Mode Orkestrator: agent utama mendelegasikan ke agent anak lintas engine

Tanggal: 30-11-2026 · Status: diterima (rancangan; implementasi F1–F3) · Menambah: ADR-077 (kontrol agent), ADR-083
(ACP), ADR-085 (alat Zandor untuk ACP), ADR-072 (job)

## Konteks

Sesi Zandor saat ini berjalan satu per satu: satu sesi = satu agent. Pemilik ingin mode **Orkestrator** per project. Di
mode ini satu sesi menjadi **agent utama** (titik kirim perintah) yang mendelegasikan tugas ke **agent anak** sesuai peran.
Agent anak bisa berasal dari engine OpenCode atau dari agent ACP (Claude Code, Codex, Antigravity), dan semuanya harus bisa
berkolaborasi.

Pola dari aplikasi lain:

- **t3code** memakai `delegate_task` asinkron. Anak menerima brief tanpa riwayat induk dan boleh memakai provider lain.
  Worktree bersifat opsional. Saat anak selesai, induk dibangunkan otomatis, dan pertanyaan anak diteruskan ke pengguna.
- **OpenCode** memakai tool `task` sinkron, dengan sesi anak ber-`parentID`.
- **Claude Code Agent Teams** memakai papan tugas bersama dan pesan antar-teammate.

Riset Anthropic: pola orchestrator–worker adalah yang paling umum. Brief harus spesifik (tujuan, batas, dan format
keluaran), dan biaya token sekitar 15× chat biasa.

## Keputusan (dipilih pemilik, 30-11-2026)

1. **Hub-and-spoke.** Hanya agent utama yang mendelegasikan. Anak melapor balik ke induk, dan anak tidak saling bicara.
   Kedalaman maksimal 1, jadi anak **tidak boleh** mendelegasikan lagi.
2. **Asinkron + bangun otomatis.** `agent_delegate` langsung kembali dengan `taskId`, sehingga induk bisa menjalankan
   beberapa anak paralel lalu mengakhiri giliran. Saat anak selesai (idle/galat), Zandor mengirim hasilnya ke sesi induk
   sebagai giliran baru. Bila induk sedang sibuk, hasil diantrekan lalu digabung dalam satu giliran saat induk idle.
3. **Mode per project, bisa diubah.** Pilihannya `single` (bawaan) atau `orchestrator`, disetel di dialog/pengaturan
   project. Di project orkestrator, sesi baru dari tombol "Sesi baru" menjadi sesi utama. Sesi biasa tetap bisa dibuat
   lewat menu.
4. **Roster tetap + bebas.** Per project ada daftar peran: nama, deskripsi, engine/model, varian, instruksi, mode izin,
   dan isolasi bawaan. Agent utama memilih peran dari roster. Bila `allowAnyModel` aktif (bawaan), induk boleh menyebut
   model lain secara langsung.
5. **Isolasi per tugas.** Bawaannya `shared` (folder project). `worktree` membuat worktree git di
   `<project>/../.zandor-worktrees/<project>-<taskId>` dengan branch `zandor/agent/<taskId>`. Pilihan ini hanya tersedia
   bila project adalah repo git; bila bukan, pemanggil mendapat galat jujur. Hasil worktree digabung lewat aksi
   `agent_merge` (induk) atau tombol di UI.
6. **Izin dan pertanyaan anak diteruskan ke pengguna.** Kartunya tampil di sesi induk dengan label nama peran. Mode izin
   tiap anak mengikuti peran di roster (override per sesi). Bila peran tidak menyetelnya, mode global yang dipakai.
7. **Satu implementasi untuk semua engine.** Alat dibuat sekali di Rust dan dijalankan lewat saluran kontrol
   `<app_data>/control` (ADR-077). Alat yang sama diiklankan oleh plugin OpenCode (`packages/plugin/src/orchestrator.ts`)
   dan server MCP ACP (`core/acp/mcp.rs`). Aksi orkestrator **tidak** bergantung pada setelan `agentControl`, sama seperti
   `question`. Gerbangnya adalah mode project + peran sesi.

## Kontrak data

Berkas `<app_data>/orchestrator/projects/<projectId>.json`:

```json
{ "mode": "orchestrator", "maxParallel": 4, "allowAnyModel": true,
  "roster": [ { "id": "coder", "name": "Coder", "description": "Menulis & mengubah kode", "providerId": "acp-claude",
               "modelId": "…", "variant": null, "instructions": "…", "permissionMode": "auto-edit",
               "isolation": "shared", "enabled": true } ] }
```

- `providerId`/`modelId` kosong berarti mewarisi model sesi induk.
- `permissionMode` diambil dari `composer::PERMISSION_MODES` atau `null`.
- Preset bawaan (bisa diubah): **Planner**, **Coder**, **Reviewer**, **Tester**.

Berkas `<app_data>/orchestrator/tasks.json` berisi registri tugas yang tetap ada setelah aplikasi dimulai ulang:

```json
{ "id": "dt-…", "parentSessionId": "…", "childSessionId": "…", "projectId": "…", "roleId": "coder", "title": "…",
  "brief": "…", "providerId": "…", "modelId": "…", "variant": null, "isolation": "shared",
  "worktree": { "path": "…", "branch": "…", "base": "…" } | null,
  "status": "pending|running|waiting|done|failed|cancelled", "result": "…", "error": null,
  "createdAt": 0, "finishedAt": null, "delivered": false, "merged": false }
```

## Alat agent (nama sama di plugin & MCP)

| Alat | Argumen | Hasil |
|---|---|---|
| `agent_roster` | — | mode, peran aktif (id, nama, deskripsi, model), batas paralel, tugas berjalan |
| `agent_delegate` | `title`, `brief`, `role?`, `model?` (`provider/model`), `variant?`, `isolation?` | `{taskId, childSessionId, status}` (langsung, tidak menunggu) |
| `agent_status` | `taskId?` | satu/semua tugas milik sesi pemanggil + `result` bila selesai |
| `agent_send` | `taskId`, `message` | pesan lanjutan ke anak (anak harus idle; bila sibuk diantrekan) |
| `agent_cancel` | `taskId` | hentikan anak (`cancel` sesi), status `cancelled` |
| `agent_merge` | `taskId` | gabungkan branch worktree ke branch kerja project (tolak bila konflik, laporkan berkasnya) |

Brief untuk anak disusun Zandor dengan urutan berikut: instruksi peran + `## Tugas` (brief) + aturan tetap. Aturan
tetapnya: kerjakan hanya lingkup ini, jangan mendelegasikan, simpan berkas di folder kerja, dan akhiri dengan
`## Hasil` (ringkasan, berkas diubah, yang belum selesai). Hasil yang dikirim ke induk adalah teks jawaban asisten
terakhir anak, dipotong maksimal 6.000 karakter dengan catatan bahwa versi lengkapnya ada di sesi anak.

Pesan bangun ke induk berbentuk:
`<agent-result task="dt-…" role="Coder" status="done">…</agent-result>`. Satu pesan bisa berisi beberapa blok. UI
menampilkannya sebagai kartu, bukan gelembung pengguna biasa.

Blok konteks (`<zandor-system>` ACP dan system transform plugin) untuk **sesi utama** project orkestrator memuat roster,
aturan delegasi (delegasikan hanya bila tugas bisa dipecah; brief harus memuat tujuan, batas, dan format keluaran; jangan
memanggil `agent_status` berulang karena hasil datang sendiri), dan daftar tugas berjalan. **Sesi anak** mendapat catatan
"Anda agent anak; jangan mendelegasikan".

## Fase

- **F1 (inti, tanpa UI):** `core/orchestrator.rs` (konfigurasi, registri, brief, pengiriman hasil), aksi kontrol, alat
  plugin + MCP, model & mode izin per sesi di `ChatStore`, sesi anak (`parentID`), blok konteks, dan tes unit.
- **F2 (UI):** mode di dialog/pengaturan project, editor roster, sesi anak bersarang di Sidebar, kartu agent + kartu
  `agent-result` di chat induk, serta kartu izin/pertanyaan anak berlabel di sesi induk. Semua teks i18n ID+EN.
- **F3 (worktree):** isolasi `worktree`, `agent_merge`, dan pembersihan worktree.

## Konsekuensi

- Biaya token naik. Instruksi agent utama menekankan untuk mendelegasikan hanya bila tugasnya layak dipecah.
- Model per sesi menjadi konsep baru di `ChatStore`. Sesi tanpa override tetap memakai model global seperti sekarang.
- Agent anak di folder `shared` bisa saling menimpa berkas. Ini didokumentasikan, dan brief menyarankan `worktree` untuk
  pekerjaan paralel yang mengedit kode.
- Belum ada: papan tugas bersama, pesan antar-anak, dan anggaran biaya. Ketiganya bisa ditambahkan nanti tanpa mengubah
  kontrak alat.
