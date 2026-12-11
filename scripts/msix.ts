// Paket MSIX Zandor untuk Microsoft Store.
//
//   bun scripts/msix.ts 0.1.0                 build profil dist + susun paket dist/msix/Zandor-X.Y.Z.0.msix
//   bun scripts/msix.ts 0.1.0 --skip-build    pakai exe dist yang sudah ada (mis. sesudah rilis.ts)
//   bun scripts/msix.ts 0.1.0 --test-sign     tambah tanda tangan sertifikat uji lokal agar paket bisa dipasang
//                                              di mesin ini sebelum diunggah (BUKAN untuk diunggah ke Store)
//
// Identitas paket diambil dari Partner Center → aplikasi → Product identity, disimpan di
// %USERPROFILE%\.zandor\msix.json:
//   { "identity": "12345Nama.Zandor", "publisher": "CN=XXXXXXXX-...", "publisherName": "Nama Anda" }
//
// Paket yang diunggah ke Store TIDAK perlu ditandatangani: Microsoft menandatanganinya saat sertifikasi.
// Pembaruan otomatis Zandor nonaktif di paket Store (core::update::is_store_package); Store yang memperbarui.
// Butuh: Rust (cargo) dan Windows SDK (makeappx.exe; signtool.exe untuk --test-sign).
import {
  copyFileSync,
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";

const ROOT = resolve(import.meta.dir, "..");
const APP = join(ROOT, "apps", "desktop-gpui");
const TEMPLATE = join(APP, "installer", "msix");
const OUT = join(ROOT, "dist", "msix");
const CONFIG = join(homedir(), ".zandor", "msix.json");
const RES = APP; // binaries/ dan resources/ (diisi prepare-engine)

const args = process.argv.slice(2);
const flag = (n: string) => args.includes(n);

function die(msg: string): never {
  console.error(`✗ ${msg}`);
  process.exit(1);
}

function run(cmd: string[], env: Record<string, string> = {}, cwd = ROOT) {
  const p = Bun.spawnSync(cmd, { cwd, env: { ...process.env, ...env }, stdout: "inherit", stderr: "inherit" });
  if (p.exitCode !== 0) die(`${cmd[0]} gagal (kode ${p.exitCode})`);
}

/** Alat Windows SDK versi terbaru (x64). */
function sdkTool(name: string): string {
  const base = "C:/Program Files (x86)/Windows Kits/10/bin";
  const versions = existsSync(base)
    ? readdirSync(base)
        .filter((v) => /^10\./.test(v))
        .sort()
        .reverse()
    : [];
  for (const v of versions) {
    const p = join(base, v, "x64", name);
    if (existsSync(p)) return p;
  }
  die(`${name} tidak ditemukan; pasang Windows SDK.`);
}

const xml = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

function main() {
  const version = args.find((a) => !a.startsWith("--"));
  if (!version || !/^\d+\.\d+\.\d+$/.test(version))
    die("pakai: bun scripts/msix.ts X.Y.Z [--skip-build] [--test-sign]");
  if (!existsSync(CONFIG)) die(`identitas paket belum ada: ${CONFIG} (lihat komentar di awal skrip ini)`);
  const cfg = JSON.parse(readFileSync(CONFIG, "utf8")) as {
    identity?: string;
    publisher?: string;
    publisherName?: string;
  };
  if (!cfg.identity || !cfg.publisher || !cfg.publisherName)
    die(`${CONFIG} wajib berisi identity, publisher, publisherName`);

  const exe = join(APP, "target", "dist", "zandor-gpui.exe");
  if (!flag("--skip-build")) {
    console.log(`• build ${version} (profil dist)`);
    run(
      ["cargo", "build", "--profile", "dist", "--offline"],
      { ZANDOR_RELEASE_VERSION: version, CARGO_INCREMENTAL: "0" },
      APP,
    );
  }
  if (!existsSync(exe)) die(`exe tidak ada: ${exe} (jalankan tanpa --skip-build)`);

  console.log("• menyusun isi paket");
  const stage = join(OUT, "stage");
  rmSync(stage, { recursive: true, force: true });
  mkdirSync(join(stage, "resources"), { recursive: true });
  const files: [string, string][] = [
    [exe, join(stage, "Zandor.exe")],
    [join(RES, "binaries", "opencode-x86_64-pc-windows-msvc.exe"), join(stage, "opencode.exe")],
  ];
  for (const [from, to] of files) {
    if (!existsSync(from)) die(`berkas tidak ada: ${from} (jalankan bun run prepare:engine)`);
    copyFileSync(from, to);
  }
  // opencode v2: plugin Zandor berupa folder (server.js + package.json), tanpa dependensi npm.
  const plugin = join(RES, "resources", "zandor-plugin");
  if (!existsSync(join(plugin, "server.js"))) die(`plugin tidak ada: ${plugin} (bun scripts/prepare-engine.ts --plugin)`);
  cpSync(plugin, join(stage, "resources", "zandor-plugin"), { recursive: true });
  cpSync(join(TEMPLATE, "Assets"), join(stage, "Assets"), { recursive: true });

  const manifest = readFileSync(join(TEMPLATE, "AppxManifest.xml"), "utf8")
    .replaceAll("{{IDENTITY}}", xml(cfg.identity))
    .replaceAll("{{PUBLISHER}}", xml(cfg.publisher))
    .replaceAll("{{PUBLISHER_NAME}}", xml(cfg.publisherName))
    .replaceAll("{{VERSION}}", `${version}.0`);
  writeFileSync(join(stage, "AppxManifest.xml"), manifest);

  const msix = join(OUT, `Zandor-${version}.0.msix`);
  console.log("• membuat paket");
  run([sdkTool("makeappx.exe"), "pack", "/o", "/d", stage, "/p", msix]);

  if (flag("--test-sign")) {
    // Sertifikat uji: subjek wajib sama dengan Publisher. Buat sekali di PowerShell (lihat docs) lalu set
    // ZANDOR_MSIX_TEST_PFX (+ ZANDOR_MSIX_TEST_PFX_PASSWORD). Paket bertanda uji ini jangan diunggah.
    const pfx = process.env.ZANDOR_MSIX_TEST_PFX;
    if (!pfx || !existsSync(pfx)) die("set ZANDOR_MSIX_TEST_PFX ke berkas .pfx sertifikat uji");
    const pw = process.env.ZANDOR_MSIX_TEST_PFX_PASSWORD;
    run([sdkTool("signtool.exe"), "sign", "/fd", "SHA256", "/f", pfx, ...(pw ? ["/p", pw] : []), msix]);
  }

  console.log(`✓ ${msix} (${(statSync(msix).size / 1048576).toFixed(1)} MB)`);
  console.log("  Unggah berkas ini di Partner Center → Submission → Packages.");
}

main();
