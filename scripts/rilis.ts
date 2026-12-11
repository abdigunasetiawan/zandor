// Rilis Zandor (GPUI) ke GitHub Releases, saluran beta (ADR-084).
//
//   bun scripts/rilis.ts --keygen                  buat pasangan kunci penanda tangan (sekali saja)
//   bun scripts/rilis.ts 0.1.0 --notes "Catatan"   build, buat installer, tanda tangani, unggah rilis v0.1.0
//     (catatan = ringkasan; poin perubahan disusun otomatis dari commit sejak rilis sebelumnya, --notes-raw = apa adanya)
//   bun scripts/rilis.ts 0.1.0 --dry-run           sama, tanpa mengunggah (hasil di dist/rilis/)
//   Bawaan (keputusan pemilik 2026-12-10): build INSIDER (fitur `insider`, model gratis opencode tetap ada) dirilis
//   sebagai rilis utama/Latest — tombol unduh README dan updater publik menerimanya; manifes juga ditaruh di tag
//   `insider` agar build insider lama tetap menerima pembaruan.
//   tambahan --publik: build publik (model gratis opencode disembunyikan) sebagai rilis utama/Latest.
//   tambahan --insider: hanya prerelease insider (bukan Latest; manifes di tag `insider`).
//   tambahan --fast: profil release (lebih cepat dibangun) alih-alih dist (fat LTO); hanya untuk uji.
//
// Kunci privat disimpan di %USERPROFILE%\.zandor\update-signing-key.pem (TIDAK di repo). Cadangkan berkas itu:
// tanpa kunci yang sama, Zandor yang sudah terpasang tidak akan menerima pembaruan berikutnya.
// Butuh: Rust (cargo), NSIS (makensis), dan GitHub CLI (gh) yang sudah login.
import { createHash, createPrivateKey, createPublicKey, generateKeyPairSync, sign } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync, copyFileSync, cpSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";

const ROOT = resolve(import.meta.dir, "..");
const APP = join(ROOT, "apps", "desktop-gpui");
const KEY_DIR = join(homedir(), ".zandor");
const KEY_FILE = join(KEY_DIR, "update-signing-key.pem");
const PUB_FILE = join(APP, "src", "core", "update_key.pub");
const REPO = "abdigunasetiawan/zandor";
const OUT = join(ROOT, "dist", "rilis");

const args = process.argv.slice(2);
const flag = (n: string) => args.includes(n);
const opt = (n: string) => {
  const i = args.indexOf(n);
  return i >= 0 ? args[i + 1] : undefined;
};

function die(msg: string): never {
  console.error(`✗ ${msg}`);
  process.exit(1);
}

function run(cmd: string[], opts: { cwd?: string; env?: Record<string, string>; quiet?: boolean; allowFail?: boolean } = {}): string {
  const p = Bun.spawnSync(cmd, {
    cwd: opts.cwd ?? ROOT,
    env: { ...process.env, ...opts.env },
    stdout: opts.quiet ? "pipe" : "inherit",
    stderr: opts.quiet ? "pipe" : "inherit",
  });
  if (p.exitCode !== 0) {
    if (opts.allowFail) return "";
    die(`${cmd.join(" ")} gagal (kode ${p.exitCode})${opts.quiet ? `\n${p.stderr.toString()}` : ""}`);
  }
  return opts.quiet ? p.stdout.toString().trim() : "";
}

function keygen() {
  if (existsSync(KEY_FILE) && !flag("--force")) {
    die(`kunci sudah ada di ${KEY_FILE}. Mengganti kunci memutus pembaruan untuk instalasi yang ada; pakai --force bila memang perlu.`);
  }
  const { privateKey, publicKey } = generateKeyPairSync("ed25519");
  mkdirSync(KEY_DIR, { recursive: true });
  writeFileSync(KEY_FILE, privateKey.export({ type: "pkcs8", format: "pem" }), { mode: 0o600 });
  const raw = (publicKey.export({ type: "spki", format: "der" }) as Buffer).subarray(-32);
  writeFileSync(PUB_FILE, `${raw.toString("hex")}\n`);
  console.log(`✓ kunci privat: ${KEY_FILE}  (CADANGKAN, jangan di-commit)`);
  console.log(`✓ kunci publik: ${PUB_FILE}  (di-commit; tertanam di aplikasi)`);
}

/** Folder DLL runtime Visual C++ x64 terbaru dari Visual Studio (VC\Redist\MSVC\<versi>\x64\Microsoft.VC14x.CRT).
 *  Zandor.exe (dan whisper C++) ditautkan dinamis ke MSVCP140/VCRUNTIME140(_1); tanpa DLL ini aplikasi gagal dibuka di
 *  PC yang belum memasang Visual C++ Redistributable. DLL dipasang app-local di samping Zandor.exe (diizinkan lisensi
 *  redist Microsoft). Bisa ditimpa dengan env ZANDOR_VCRT. */
function vcRuntimeDir(): string | undefined {
  if (process.env.ZANDOR_VCRT) return process.env.ZANDOR_VCRT;
  const found: { ver: number[]; dir: string }[] = [];
  for (const base of ["C:/Program Files/Microsoft Visual Studio", "C:/Program Files (x86)/Microsoft Visual Studio"]) {
    const ls = (d: string) => { try { return readdirSync(d); } catch { return []; } };
    for (const year of ls(base)) for (const edition of ls(join(base, year))) {
      const redist = join(base, year, edition, "VC", "Redist", "MSVC");
      for (const ver of ls(redist)) {
        if (!/^\d+\.\d+\.\d+$/.test(ver)) continue;
        for (const crt of ls(join(redist, ver, "x64")).filter((n) => /^Microsoft\.VC\d+\.CRT$/.test(n))) {
          const dir = join(redist, ver, "x64", crt);
          if (existsSync(join(dir, "vcruntime140_1.dll"))) found.push({ ver: ver.split(".").map(Number), dir });
        }
      }
    }
  }
  found.sort((a, b) => b.ver[0] - a.ver[0] || b.ver[1] - a.ver[1] || b.ver[2] - a.ver[2]);
  return found[0]?.dir;
}

/** Berkas terpasang dari folder stage → jalur relatif folder instalasi (sama dengan tata letak installer NSIS). */
function stageFiles(stage: string): { path: string; file: string }[] {
  const out: { path: string; file: string }[] = [];
  for (const rel of readdirSync(stage, { recursive: true }) as string[]) {
    const file = join(stage, rel);
    if (!statSync(file).isFile()) continue;
    const parts = rel.split(/[\\/]/);
    // DLL runtime Visual C++ dipasang di akar folder instalasi.
    const path = parts[0] === "vcrt" ? parts.slice(1).join("/") : parts.join("/");
    out.push({ path, file });
  }
  return out.sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
}

/** Pesan bertanda tangan daftar berkas delta — harus sama persis dengan `files_message` di core/update.rs. */
const filesMessage = (version: string, files: { path: string; sha256: string; size: number }[]) =>
  `zandor-files\n${version}\n` +
  [...files]
    .sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0))
    .map((f) => `${f.path}\n${f.sha256.toLowerCase()}\n${f.size}\n`)
    .join("");

/** Manifes rilis sebelumnya di saluran yang sama (untuk memakai ulang aset berkas yang tidak berubah). */
function previousManifest(insider: boolean): any | undefined {
  const tag = insider ? "insider" : undefined;
  const args = ["gh", "release", "download", ...(tag ? [tag] : []), "--repo", REPO, "--pattern", "latest.json", "--output", "-"];
  const text = run(args, { quiet: true, allowFail: true });
  try {
    return text ? JSON.parse(text) : undefined;
  } catch {
    return undefined;
  }
}

/** Catatan rilis versi-versi sebelumnya (terbaru dulu, maks. 10) untuk popup riwayat update. */
function releaseHistory(currentTag: string, insider: boolean): { version: string; date: string; notes: string }[] {
  const list = run(["gh", "release", "list", "--repo", REPO, "--limit", "30", "--json", "tagName,publishedAt,isPrerelease"], { quiet: true, allowFail: true });
  let rows: { tagName: string; publishedAt: string; isPrerelease: boolean }[] = [];
  try {
    rows = list ? JSON.parse(list) : [];
  } catch {
    rows = [];
  }
  return rows
    .filter((r) => r.tagName !== currentTag && r.tagName !== "insider" && /^v\d+\.\d+\.\d+/.test(r.tagName) && (insider || !r.isPrerelease))
    .sort((a, b) => b.publishedAt.localeCompare(a.publishedAt))
    .slice(0, 10)
    .map((r) => ({
      version: r.tagName.replace(/^v/, ""),
      date: r.publishedAt,
      notes: run(["gh", "release", "view", r.tagName, "--repo", REPO, "--json", "body", "-q", ".body"], { quiet: true, allowFail: true }),
    }));
}

/** Tag rilis sebelumnya (vX.Y.Z, bukan -insider) yang merupakan leluhur `head`. */
function previousTag(currentTag: string, head: string): string | undefined {
  const tags = (run(["git", "tag", "--list", "v*", "--sort=-v:refname"], { quiet: true, allowFail: true }) || "")
    .split("\n").map((t) => t.trim()).filter((t) => /^v\d+\.\d+\.\d+$/.test(t) && t !== currentTag);
  return tags.find((t) => Bun.spawnSync(["git", "merge-base", "--is-ancestor", t, head], { cwd: ROOT }).exitCode === 0);
}

/**
 * Catatan rilis otomatis dari SEMUA commit sejak rilis sebelumnya (semua sesi agent wajib commit Conventional
 * Commits), dikelompokkan jadi poin: Fitur baru (feat), Perbaikan (fix), Lebih cepat (perf). Commit internal
 * (scope rilis/repo/ci, chore/docs/ci/test/refactor) dan pasangan Revert dibuang. `intro` = ringkasan opsional di atas.
 */
export function autoNotes(subjects: string[], intro = ""): string {
  const reverted = new Set(subjects.map((s) => /^Revert "(.+)"$/.exec(s)?.[1]).filter(Boolean) as string[]);
  const groups: Record<string, string[]> = { feat: [], fix: [], perf: [] };
  for (const s of subjects) {
    if (s.startsWith("Revert ") || reverted.has(s)) continue;
    const m = /^(feat|fix|perf)(?:\(([^)]+)\))?!?:\s*(.+)$/.exec(s);
    if (!m || ["rilis", "repo", "ci"].includes(m[2] ?? "")) continue;
    const text = m[3].trim().replace(/\.$/, "");
    const line = text.charAt(0).toUpperCase() + text.slice(1);
    if (!groups[m[1]].includes(line)) groups[m[1]].push(line);
  }
  const titles: [string, string][] = [["feat", "Fitur baru"], ["fix", "Perbaikan"], ["perf", "Lebih cepat"]];
  const body = titles
    .filter(([k]) => groups[k].length)
    .map(([k, t]) => `### ${t}\n${groups[k].map((l) => `- ${l}`).join("\n")}`)
    .join("\n\n");
  return [intro.trim(), body].filter(Boolean).join("\n\n");
}

function notesSince(currentTag: string, head: string, intro: string): string {
  const prev = previousTag(currentTag, head);
  const range = prev ? `${prev}..${head}` : head;
  const subjects = (run(["git", "log", range, "--no-merges", "--format=%s"], { quiet: true, allowFail: true }) || "")
    .split("\n").map((l) => l.trim()).filter(Boolean);
  return autoNotes(subjects, intro) || intro;
}

const signedMessage = (version: string, sha256: string, size: number) => `zandor-update\n${version}\n${sha256.toLowerCase()}\n${size}`;

function release(version: string) {
  if (!/^\d+\.\d+\.\d+$/.test(version)) die(`versi harus berbentuk X.Y.Z, bukan "${version}"`);
  const dry = flag("--dry-run");
  if (flag("--fast") && !dry) die("--fast hanya untuk --dry-run; rilis resmi memakai profil dist.");
  // --insider: hanya prerelease insider (fitur Cargo `insider`, manifes di rilis bertag tetap `insider`).
  // Tanpa flag: build insider sebagai rilis utama. --publik: build publik sebagai rilis utama.
  if (flag("--publik") && flag("--insider")) die("pilih salah satu: --publik atau --insider");
  const insider = flag("--insider");
  const withInsiderFeature = !flag("--publik");
  const tag = insider ? `v${version}-insider` : `v${version}`;
  // Di GitHub Actions kunci datang dari secret ZANDOR_UPDATE_SIGNING_KEY (isi PEM); di mesin lokal dari berkas.
  const keyPem = process.env.ZANDOR_UPDATE_SIGNING_KEY?.trim();
  if (!keyPem && !existsSync(KEY_FILE)) die(`kunci privat tidak ada (${KEY_FILE}). Jalankan --keygen dulu atau pulihkan cadangannya.`);
  const key = createPrivateKey(keyPem ? `${keyPem}\n` : readFileSync(KEY_FILE));
  const pub = readFileSync(PUB_FILE, "utf8").trim();
  const derived = (createPublicKey(key).export({ type: "spki", format: "der" }) as Buffer).subarray(-32).toString("hex");
  if (derived !== pub) die(`kunci privat tidak cocok dengan ${PUB_FILE}; instalasi yang ada akan menolak rilis ini.`);

  const dirty = run(["git", "status", "--porcelain"], { quiet: true });
  if (dirty && !dry) die("working tree belum bersih; commit dulu supaya rilis bisa dilacak ke satu commit.");
  const head = run(["git", "rev-parse", "HEAD"], { quiet: true });
  if (!dry) {
    if (run(["git", "tag", "--list", tag], { quiet: true })) die(`tag ${tag} sudah ada`);
    if (!run(["git", "branch", "-r", "--contains", head], { quiet: true })) die("commit HEAD belum ada di GitHub; push branch dulu.");
  }

  const makensis = [process.env.MAKENSIS, "C:/Program Files (x86)/NSIS/makensis.exe", "C:/Program Files/NSIS/makensis.exe"].find(
    (p) => p && existsSync(p),
  );
  if (!makensis) die("makensis (NSIS) tidak ditemukan; pasang NSIS atau set MAKENSIS.");

  // Profil `dist` (fat LTO, strip) untuk rilis; --fast memakai profil release (thin LTO) untuk uji installer.
  const profile = flag("--fast") ? "release" : "dist";
  step(`build ${version} (profil ${profile}, build ${withInsiderFeature ? "insider" : "publik"}${insider ? ", prerelease" : ", rilis utama"})`);
  const buildStart = Date.now();
  // CI tidak punya cache registry lokal: unduh dependensi (tetap terkunci oleh Cargo.lock).
  const offline = process.env.CI ? [] : ["--offline"];
  run(["cargo", "build", "--profile", profile, ...offline, ...(withInsiderFeature ? ["--features", "insider"] : [])], { cwd: APP, env: { ZANDOR_RELEASE_VERSION: version, CARGO_INCREMENTAL: "0" } });
  const buildMs = Date.now() - buildStart;
  console.log(`✓ build selesai dalam ${duration(buildMs)}`);

  step("menyusun berkas");
  const stage = join(OUT, "stage");
  rmSync(stage, { recursive: true, force: true });
  mkdirSync(join(stage, "resources"), { recursive: true });
  const appDir = APP; // binaries/ dan resources/ (diisi prepare-engine)
  const files: [string, string][] = [
    [join(APP, "target", profile, "zandor-gpui.exe"), join(stage, "Zandor.exe")],
    [join(appDir, "binaries", "opencode-x86_64-pc-windows-msvc.exe"), join(stage, "opencode.exe")],
  ];
  for (const [from, to] of files) {
    if (!existsSync(from)) die(`berkas tidak ada: ${from} (jalankan bun run prepare:engine untuk engine)`);
    copyFileSync(from, to);
  }
  const vcrt = vcRuntimeDir();
  if (!vcrt) die("DLL runtime Visual C++ (Microsoft.VC14x.CRT x64) tidak ditemukan; pasang VS Build Tools atau set ZANDOR_VCRT.");
  mkdirSync(join(stage, "vcrt"), { recursive: true });
  const dlls = readdirSync(vcrt).filter((n) => n.toLowerCase().endsWith(".dll"));
  for (const n of dlls) copyFileSync(join(vcrt, n), join(stage, "vcrt", n));
  console.log(`✓ runtime Visual C++: ${dlls.length} DLL dari ${vcrt}`);
  // opencode v2: plugin Zandor berupa folder (server.js + package.json), tanpa dependensi npm.
  const plugin = join(appDir, "resources", "zandor-plugin");
  if (!existsSync(join(plugin, "server.js"))) die(`plugin tidak ada: ${plugin} (jalankan bun scripts/prepare-engine.ts --plugin)`);
  cpSync(plugin, join(stage, "resources", "zandor-plugin"), { recursive: true });

  step("membuat installer");
  const installer = join(OUT, `Zandor-Setup-${version}.exe`);
  run([makensis, "/V2", `/DVERSION=${version}`, `/DSTAGE=${stage}`, `/DOUTFILE=${installer}`, join(APP, "installer", "zandor.nsi")]);

  const bytes = readFileSync(installer);
  const sha256 = createHash("sha256").update(bytes).digest("hex");
  const size = statSync(installer).size;
  const signature = sign(null, Buffer.from(signedMessage(version, sha256, size)), key).toString("hex");
  const notesFile = opt("--notes-file");
  // --notes / --notes-file = ringkasan di atas; daftar poin perubahan selalu disusun dari commit sejak rilis
  // sebelumnya (jadi pekerjaan dari sesi lain ikut tercatat). --notes-raw = pakai catatan apa adanya.
  const intro = notesFile ? readFileSync(notesFile, "utf8").trim() : (opt("--notes") ?? "");
  const notes = flag("--notes-raw") ? intro : notesSince(tag, head, intro);
  console.log(`• catatan rilis:\n${notes}\n`);
  // Pembaruan delta: daftar seluruh berkas terpasang (isi asli + aset gzip). Berkas yang sama dengan rilis
  // sebelumnya memakai ulang aset lamanya, jadi hanya berkas yang berubah diunggah (dan diunduh pengguna).
  step("menyusun berkas delta");
  const prev = previousManifest(insider);
  const deltaDir = join(OUT, "delta");
  rmSync(deltaDir, { recursive: true, force: true });
  mkdirSync(deltaDir, { recursive: true });
  const deltaAssets: string[] = [];
  const appFiles = stageFiles(stage).map(({ path, file }) => {
    const data = readFileSync(file);
    const sha = createHash("sha256").update(data).digest("hex");
    const old = prev?.files?.find((f: any) => f.path === path && f.sha256 === sha && f.url && f.gz_size);
    if (old) return { path, sha256: sha, size: data.length, url: old.url, gz_size: old.gz_size };
    const name = `f-${path.replaceAll("/", "__")}.gz`;
    const gz = Bun.gzipSync(data, { level: 9 });
    const out = join(deltaDir, name);
    writeFileSync(out, gz);
    deltaAssets.push(out);
    return { path, sha256: sha, size: data.length, url: `https://github.com/${REPO}/releases/download/${tag}/${name}`, gz_size: gz.length };
  });
  const filesSignature = sign(null, Buffer.from(filesMessage(version, appFiles)), key).toString("hex");
  const changed = deltaAssets.length;
  const deltaBytes = appFiles.filter((f) => f.url.includes(`/download/${tag}/`)).reduce((a, f) => a + f.gz_size, 0);
  console.log(`✓ ${appFiles.length} berkas, ${changed} berubah (${(deltaBytes / 1048576).toFixed(1)} MB terkompresi)`);
  const manifest = {
    version,
    notes,
    pub_date: new Date().toISOString(),
    // Rilis utama mengunggah installer SEKALI dengan nama tetap (dipakai juga tombol README lewat releases/latest);
    // URL tetap unik per versi karena tag ada di jalurnya. Prerelease insider tetap bernama berversi.
    url: `https://github.com/${REPO}/releases/download/${tag}/${insider ? `Zandor-Setup-${version}.exe` : "Zandor-Setup.exe"}`,
    sha256,
    size,
    signature,
    files: appFiles,
    files_signature: filesSignature,
    history: releaseHistory(tag, insider),
  };
  const manifestPath = join(OUT, "latest.json");
  writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);
  console.log(`✓ ${installer} (${(size / 1048576).toFixed(1)} MB, sha256 ${sha256.slice(0, 12)}…)`);
  console.log(`✓ ${manifestPath}`);

  if (dry) {
    step("");
    console.log("• --dry-run: tidak diunggah.");
    return;
  }
  if (insider) {
    // Prerelease tidak pernah menjadi "latest", jadi pengguna publik tidak menerimanya. Manifes insider ditaruh di
    // rilis bertag tetap `insider` (dibuat sekali) agar updater build insider punya alamat yang tidak berubah.
    step(`mengunggah rilis insider ${tag}`);
    run(["gh", "release", "create", tag, installer, ...deltaAssets, "--repo", REPO, "--target", head, "--prerelease",
      "--title", `Zandor ${version} (insider)`, "--notes", notes || `Zandor ${version} (insider).`]);
    if (!run(["gh", "release", "view", "insider", "--repo", REPO, "--json", "tagName"], { quiet: true, allowFail: true })) {
      run(["gh", "release", "create", "insider", "--repo", REPO, "--target", head, "--prerelease",
        "--title", "Zandor insider (manifes pembaruan)", "--notes", "Manifes pembaruan saluran insider. Jangan dihapus."]);
    }
    run(["gh", "release", "upload", "insider", manifestPath, "--repo", REPO, "--clobber"]);
    step("");
    console.log(`✓ https://github.com/${REPO}/releases/tag/${tag}`);
    logRelease({ version: `${version}-insider`, profile, commit: head, buildMs, totalMs: Date.now() - startedAt, sizeMb: size / 1048576 });
    return;
  }
  // Salinan bernama tetap: tombol unduh README memakai releases/latest/download/Zandor-Setup.exe.
  const stable = join(OUT, "Zandor-Setup.exe");
  copyFileSync(installer, stable);
  step(`mengunggah rilis ${tag}`);
  run([
    // Hanya satu salinan installer (±120 MB) yang diunggah: unggahan adalah tahap terlama rilis.
    "gh", "release", "create", tag, stable, manifestPath, ...deltaAssets,
    "--repo", REPO, "--target", head, "--title", `Zandor ${version} (beta)`, "--notes", notes || `Zandor ${version} (beta).`,
  ]);
  if (withInsiderFeature) {
    // Build insider lama membaca manifes dari tag `insider`: perbarui juga agar mereka ikut naik versi.
    if (!run(["gh", "release", "view", "insider", "--repo", REPO, "--json", "tagName"], { quiet: true, allowFail: true })) {
      run(["gh", "release", "create", "insider", "--repo", REPO, "--target", head, "--prerelease",
        "--title", "Zandor insider (manifes pembaruan)", "--notes", "Manifes pembaruan saluran insider. Jangan dihapus."]);
    }
    run(["gh", "release", "upload", "insider", manifestPath, "--repo", REPO, "--clobber"]);
  }
  step("");
  console.log(`✓ https://github.com/${REPO}/releases/tag/${tag}`);
  logRelease({ version: withInsiderFeature ? `${version} (insider)` : version, profile, commit: head, buildMs, totalMs: Date.now() - startedAt, sizeMb: size / 1048576 });
}

const startedAt = Date.now();
let stepName = "";
let stepAt = Date.now();
/** Tandai awal langkah rilis dan cetak durasi langkah sebelumnya (mencari tahap yang lambat). */
function step(name: string) {
  if (stepName) console.log(`  ⏱ ${stepName}: ${duration(Date.now() - stepAt)}`);
  stepName = name;
  stepAt = Date.now();
  if (name) console.log(`• ${name}`);
}
const LOG_FILE = join(ROOT, "scripts", "rilis-log.md");

/** `12m 05s` dari milidetik. */
function duration(ms: number): string {
  const s = Math.round(ms / 1000);
  return `${Math.floor(s / 60)}m ${String(s % 60).padStart(2, "0")}s`;
}

/** Tambah satu baris ke scripts/rilis-log.md (versi, profil, commit, durasi build & total). Commit berkas ini setelah rilis. */
function logRelease(e: { version: string; profile: string; commit: string; buildMs: number; totalMs: number; sizeMb: number }) {
  const header =
    "# Log build rilis Zandor\n\nDitulis otomatis oleh `bun scripts/rilis.ts` setelah rilis terunggah. Commit berkas ini setelah setiap rilis.\n\n" +
    "| Tanggal | Versi | Profil | Commit | Build cargo | Total | Installer |\n|---|---|---|---|---|---|---|\n";
  const date = new Date().toLocaleString("sv-SE", { timeZone: "Asia/Jakarta" }).slice(0, 16);
  const row = `| ${date} | v${e.version} | ${e.profile} | \`${e.commit.slice(0, 7)}\` | ${duration(e.buildMs)} | ${duration(e.totalMs)} | ${e.sizeMb.toFixed(1)} MB |\n`;
  writeFileSync(LOG_FILE, (existsSync(LOG_FILE) ? readFileSync(LOG_FILE, "utf8") : header) + row);
  console.log(`✓ dicatat di ${LOG_FILE} — commit berkas ini.`);
}

if (!import.meta.main) {
  // diimpor (mis. uji autoNotes): jangan menjalankan rilis
} else if (flag("--keygen")) keygen();
else {
  const version = args.find((a) => !a.startsWith("--") && args[args.indexOf(a) - 1] !== "--notes" && args[args.indexOf(a) - 1] !== "--notes-file");
  if (!version) die("pakai: bun scripts/rilis.ts <X.Y.Z> [--notes teks | --notes-file berkas] [--dry-run]  |  --keygen");
  release(version);
}
