# Teks Store listing Microsoft Store

Salin ke Partner Center → Store listings. Batas karakter Store: deskripsi ≤ 10.000, deskripsi singkat ≤ 1.000 (tampil
di atas), fitur ≤ 200 per butir (maks. 20), kata kunci ≤ 7 butir.

---

## Bahasa Indonesia (id-ID)

**Nama produk:** Zandor

**Deskripsi singkat**

Satu aplikasi desktop untuk bekerja dan ngoding bersama AI apa pun. Pakai kunci API sendiri, model lokal, atau akun
penyedia, lalu jalankan banyak proyek dan agen sekaligus dalam satu jendela.

**Deskripsi**

Zandor adalah *agentic harness* desktop native untuk vibecoder dan pekerja pengetahuan yang memakai banyak AI sekaligus.
Anda tidak terkunci pada satu penyedia: bawa kunci API sendiri (BYOK), gunakan model lokal, atau masuk dengan akun
penyedia. Satu jendela menangani banyak proyek dan sesi secara paralel.

Dibangun dengan Rust agar ringan dan cepat, Zandor menggabungkan chat, dokumen, terminal, berkas, dan browser dalam lima
panel yang bisa dibuka-tutup sesuai kebutuhan.

Mode Orkestrator memungkinkan satu sesi utama membagi tugas ke agen anak (Perencana, Pembuat kode, Peninjau, Penguji),
bahkan di git worktree terpisah. Agen browser bisa membaca dan mengoperasikan halaman web dengan konfirmasi untuk
tindakan berisiko.

Privasi diutamakan: tanpa telemetri, data tersimpan di perangkat Anda, dan rahasia dienkripsi dengan Windows DPAPI.

**Fitur produk**

- Banyak penyedia AI dan model lokal; bawa kunci API sendiri
- Banyak proyek dan sesi berjalan paralel dalam satu jendela
- Mode Orkestrator multi-agen: Perencana, Pembuat kode, Peninjau, Penguji
- Agen ACP kelas satu, termasuk Claude Code dan Codex
- Lima panel: Sidebar, Chat, Dokumen, Alat (terminal, berkas), Browser
- Agen browser dengan konfirmasi untuk tindakan berisiko
- Pantau biaya, token, kuota, dan aktivitas per model dan proyek
- Tema terang/gelap, puluhan preset tema, gaya Solid/Glass
- Ramah keyboard dengan palet perintah
- Tanpa telemetri; rahasia dienkripsi dengan Windows DPAPI

**Kata kunci:** AI, agen AI, coding, asisten pemrograman, LLM, chat AI, developer tools

**Catatan rilis (0.1.5):** Rilis pertama di Microsoft Store.

---

## English (en-US)

**Product name:** Zandor

**Short description**

One desktop app to work and code with any AI. Bring your own API keys, use local models, or sign in with a provider
account, then run many projects and agents at once in a single window.

**Description**

Zandor is a native desktop agentic harness for vibecoders and knowledge workers who use many AIs at once. It does not
lock you into a single vendor: bring your own API keys (BYOK), use local models, or sign in with a provider account.
One window handles many projects and sessions in parallel.

Built with Rust to stay fast and lightweight, Zandor brings chat, documents, terminal, files, and a browser together in
five panels you can open and close as needed.

Orchestrator mode lets a main session delegate tasks to child agents (Planner, Coder, Reviewer, Tester), optionally in
separate git worktrees. The browser agent can read and operate web pages, asking for confirmation before risky actions.

Privacy first: no telemetry, your data stays on your device, and secrets are encrypted with Windows DPAPI.

**Product features**

- Many AI providers and local models; bring your own API keys
- Many projects and sessions running in parallel in one window
- Multi-agent Orchestrator mode: Planner, Coder, Reviewer, Tester
- First-class ACP agents, including Claude Code and Codex
- Five panels: Sidebar, Chat, Documents, Tools (terminal, files), Browser
- Browser agent with confirmation for risky actions
- Track cost, tokens, quotas, and activity per model and project
- Light/dark themes, dozens of theme presets, Solid/Glass styles
- Keyboard-first with a command palette
- No telemetry; secrets encrypted with Windows DPAPI

**Search terms:** AI, AI agent, coding, coding assistant, LLM, AI chat, developer tools

**What's new (0.1.5):** First release on the Microsoft Store.

---

## Isian lain

- **Privacy policy URL:** https://github.com/abdigunasetiawan/zandor/blob/main/PRIVACY.md
- **Website:** https://github.com/abdigunasetiawan/zandor
- **Support contact:** https://github.com/abdigunasetiawan/zandor/issues
- **Kategori:** Developer tools
- **Screenshot:** `.github/assets/screenshots/*.png` (min. 1366×768; unggah 3–5, mis. semua-panel, beranda,
  jelaskan-project, render-markdown, pertanyaan-agent)
- **Catatan untuk penguji (Submission options → Notes for certification):**
  Zandor is a desktop app that runs a bundled local AI engine (opencode.exe) and user terminals, so it requires
  runFullTrust. No account is needed to open the app; to chat with an AI, add any provider API key in Settings →
  Providers, or use a free model if offered.
