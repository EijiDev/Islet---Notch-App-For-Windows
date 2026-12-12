// Builds a signed release and the files to upload to its GitHub release:
//
//   release/Islet-setup.exe   the installer (the landing page links to this name)
//   release/latest.json       what installed copies read to find the update
//
// Usage: bump "version" in src-tauri/tauri.conf.json (and package.json,
// src-tauri/Cargo.toml), then `npm run release -- "What changed"`.
// Create a GitHub release tagged v<version>, upload both files, publish.
//
// The updater key lives outside the repo; override its path with
// TAURI_SIGNING_PRIVATE_KEY if it moves. Without that key, installed
// copies will refuse the update.

import { execSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const REPO = "EijiDev/Islet---Notch-App-For-Windows";
const ASSET = "Islet-setup.exe";

const conf = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const version = conf.version;
const notes = process.argv[2] ?? "";
const key = process.env.TAURI_SIGNING_PRIVATE_KEY ?? join(homedir(), ".tauri", "islet-updater.key");
if (!process.env.TAURI_SIGNING_PRIVATE_KEY && !existsSync(key)) {
  console.error(`Updater key not found at ${key}`);
  process.exit(1);
}

console.log(`Building Islet ${version}…`);
execSync("npx tauri build --ignore-version-mismatches", {
  stdio: "inherit",
  env: {
    ...process.env,
    TAURI_SIGNING_PRIVATE_KEY: key,
    TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? "",
  },
});

const dir = "src-tauri/target/release/bundle/nsis";
const exe = readdirSync(dir).find((f) => f.endsWith(`_${version}_x64-setup.exe`));
if (!exe || !existsSync(join(dir, `${exe}.sig`))) {
  console.error(`No signed installer for ${version} in ${dir}`);
  process.exit(1);
}

mkdirSync("release", { recursive: true });
copyFileSync(join(dir, exe), join("release", ASSET));
const manifest = {
  version,
  notes,
  pub_date: new Date().toISOString(),
  platforms: {
    "windows-x86_64": {
      signature: readFileSync(join(dir, `${exe}.sig`), "utf8").trim(),
      url: `https://github.com/${REPO}/releases/download/v${version}/${ASSET}`,
    },
  },
};
writeFileSync(join("release", "latest.json"), JSON.stringify(manifest, null, 2) + "\n");

console.log(`
Ready in release/:
  ${ASSET}
  latest.json

Upload both to a GitHub release tagged v${version} and mark it Latest.`);
