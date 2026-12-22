#!/usr/bin/env node
"use strict";

// Fails if any Node example under examples/ lacks a `test` script, or if any Rust
// example crate (examples/ or rust-sdk/examples/) is not a member of the root Cargo
// workspace, so a new example cannot be added without a command CI can run.
// See docs/CI.md.

const fs = require("node:fs");
const path = require("node:path");

const root = path.resolve(__dirname, "..");
const missing = [];

function checkExampleDir(relPath, absPath) {
  const pkgPath = path.join(absPath, "package.json");
  if (!fs.existsSync(pkgPath)) {
    const subdirs = fs
      .readdirSync(absPath, { withFileTypes: true })
      .filter((e) => e.isDirectory() && !e.name.startsWith(".") && e.name !== "node_modules");
    const nestedWithPkg = subdirs.filter((sub) =>
      fs.existsSync(path.join(absPath, sub.name, "package.json")),
    );
    if (nestedWithPkg.length > 0) {
      for (const sub of nestedWithPkg) {
        checkExampleDir(`${relPath}/${sub.name}`, path.join(absPath, sub.name));
      }
      return;
    }
    missing.push(`${relPath}: no package.json`);
    return;
  }
  const pkg = JSON.parse(fs.readFileSync(pkgPath, "utf8"));
  const test = pkg.scripts && pkg.scripts.test;
  if (!test || /no test specified/.test(test)) {
    missing.push(`${relPath}: package.json has no "test" script`);
  } else {
    console.log(`ok  ${relPath}: npm test -> ${test}`);
  }
}

for (const entry of fs.readdirSync(path.join(root, "examples"), { withFileTypes: true })) {
  if (!entry.isDirectory()) continue;
  checkExampleDir(`examples/${entry.name}`, path.join(root, "examples", entry.name));
}

// Rust example crates must be root workspace members: that is what lets CI run
// them with `cargo test --locked` (scripts/test-examples.sh discovers them from
// `cargo metadata`). A crate outside the workspace would be silently skipped.
const rootManifest = fs.readFileSync(path.join(root, "Cargo.toml"), "utf8");
const members = new Set(
  [...rootManifest.matchAll(/^\s*"([^"]+)",?\s*$/gm)].map((m) => m[1]),
);

function findCargoManifests(absDir, out) {
  for (const entry of fs.readdirSync(absDir, { withFileTypes: true })) {
    if (entry.name === "node_modules" || entry.name === "target" || entry.name.startsWith(".")) {
      continue;
    }
    const abs = path.join(absDir, entry.name);
    if (entry.isDirectory()) {
      findCargoManifests(abs, out);
    } else if (entry.name === "Cargo.toml") {
      out.push(path.dirname(abs));
    }
  }
  return out;
}

for (const base of ["examples", path.join("rust-sdk", "examples")]) {
  const absBase = path.join(root, base);
  if (!fs.existsSync(absBase)) continue;
  for (const crateDir of findCargoManifests(absBase, [])) {
    const rel = path.relative(root, crateDir).split(path.sep).join("/");
    if (members.has(rel)) {
      console.log(`ok  ${rel}: workspace member (tested by scripts/test-examples.sh rust)`);
    } else {
      missing.push(`${rel}: Rust example is not a member of the root Cargo workspace`);
    }
  }
}

if (missing.length > 0) {
  for (const m of missing) console.error(`::error::${m}`);
  process.exit(1);
}
