#!/usr/bin/env node
"use strict";

// Fails if any Node example under examples/ lacks a `test` script, so a new
// example cannot be added without a command CI can run. Rust examples under
// rust-sdk/examples/ are reported but not enforced; see docs/CI.md.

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

const rustDir = path.join(root, "rust-sdk", "examples");
if (fs.existsSync(rustDir)) {
  for (const entry of fs.readdirSync(rustDir, { withFileTypes: true })) {
    if (entry.isDirectory()) {
      console.log(`note rust-sdk/examples/${entry.name}: Rust example, not covered by this check`);
    }
  }
}

if (missing.length > 0) {
  for (const m of missing) console.error(`::error::${m}`);
  process.exit(1);
}
