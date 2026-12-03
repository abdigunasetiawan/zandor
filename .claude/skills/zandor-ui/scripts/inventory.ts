// Inventaris desain sistem Zandor (GPUI): cari apa yang SUDAH ada sebelum membuat UI baru.
//
// Pemakaian (dari akar repo):
//   bun .claude/skills/zandor-ui/scripts/inventory.ts             → ringkasan semua
//   bun .claude/skills/zandor-ui/scripts/inventory.ts tombol menu → hanya yang cocok dengan kata kunci (huruf bebas)
//
// Sumber: apps/desktop-gpui/src/theme.rs (token warna, TypeStyle, rem::*), src/ui/*.rs (komponen publik),
// src/shell/*.rs (halaman/panel), assets/icons (ikon), assets/i18n/{id,en}.json (kunci i18n).
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dir, "..", "..", "..", "..");
const app = join(root, "apps", "desktop-gpui");
const terms = process.argv.slice(2).map((t) => t.toLowerCase());
const match = (s: string) => terms.length === 0 || terms.some((t) => s.toLowerCase().includes(t));
const read = (p: string) => (existsSync(p) ? readFileSync(p, "utf8") : "");
const list = (dir: string, ext: RegExp) => (existsSync(dir) ? readdirSync(dir).filter((n) => ext.test(n)) : []);

function section(title: string, items: string[]) {
  const hits = items.filter(match);
  if (hits.length === 0) return;
  console.log(`\n## ${title} (${hits.length})`);
  for (const h of hits.slice(0, 200)) console.log(`  ${h}`);
}

// Token: field Colors, konstanta TypeStyle, konstanta rem::*, fungsi Theme publik.
const theme = read(join(app, "src", "theme.rs"));
const colorStruct = theme.match(/pub struct Colors \{([\s\S]*?)\n\}/)?.[1] ?? "";
section("Token warna (t.colors.*)", [...colorStruct.matchAll(/pub (\w+):/g)].map((m) => m[1]));
section("Tipografi (TypeStyle)", [...theme.matchAll(/pub const (\w+): TypeStyle = ts\(([^)]*)\)/g)].map((m) => `${m[1]}  (${m[2]})`));
section("Ukuran rem::*", [...theme.matchAll(/pub const (\w+): f32 = ([^;]+);/g)].map((m) => `${m[1]} = ${m[2]}`));
section("Helper Theme (t.*)", [...theme.matchAll(/pub fn (\w+)\(&self/g)].map((m) => m[1]));

// Komponen publik per berkas src/ui.
const uiDir = join(app, "src", "ui");
const comps = list(uiDir, /\.rs$/).flatMap((f) =>
  [...read(join(uiDir, f)).matchAll(/^pub (fn|struct|enum) (\w+)/gm)].map((m) => `${m[2]}  [${m[1]} · ui/${f}]`),
);
section("Komponen crate::ui", comps);

section("Halaman/panel src/shell", list(join(app, "src", "shell"), /\.rs$/).map((f) => `shell/${f}`));
section("Ikon assets/icons", list(join(app, "assets", "icons"), /\.svg$/).map((f) => f.replace(/\.svg$/, "")));

// Kunci i18n beserta teks ID agar bisa dicari dengan kata Indonesia.
const flat = (o: unknown, p = ""): [string, string][] =>
  o && typeof o === "object"
    ? Object.entries(o as Record<string, unknown>).flatMap(([k, v]) => flat(v, p ? `${p}.${k}` : k))
    : [[p, String(o)]];
const id = read(join(app, "assets", "i18n", "id.json"));
if (id && terms.length > 0) {
  try {
    section("Kunci i18n (id.json)", flat(JSON.parse(id)).map(([k, v]) => `${k} = ${v.slice(0, 80)}`));
  } catch {
    console.log("\n(id.json tidak bisa diparse)");
  }
}

if (terms.length === 0) console.log("\nTip: beri kata kunci untuk menyaring, mis. `tombol select menu`.");
console.log("\nLihat juga: halaman Design System (src/shell/design_system_page.rs) dan docs/redesign/rencana.md.");
