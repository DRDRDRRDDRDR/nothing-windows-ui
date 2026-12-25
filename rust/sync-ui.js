// Copies the UI from the project root into ui/, which Tauri embeds. Runs before each build.
// The build stamp (__UI_BUILD_STAMP__) is filled from tauri.conf.json, so the version the
// page carries always matches the crate version, and build.rs only verifies the pair.
const fs = require("fs");
const path = require("path");

const root = path.join(__dirname, "..");
const ui = path.join(__dirname, "ui");

const version = JSON.parse(
  fs.readFileSync(path.join(__dirname, "src-tauri", "tauri.conf.json"), "utf8")
).version;

fs.rmSync(ui, { recursive: true, force: true });
fs.mkdirSync(ui);

let index = fs.readFileSync(path.join(root, "ui.html"), "utf8");
index = index.split("__UI_BUILD_STAMP__").join(version);
fs.writeFileSync(path.join(ui, "index.html"), index);

fs.copyFileSync(path.join(root, "i18n.json"), path.join(ui, "i18n.json"));
fs.cpSync(path.join(root, "fonts"), path.join(ui, "fonts"), { recursive: true });
