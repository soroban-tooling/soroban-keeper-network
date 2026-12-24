import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const opsDir = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const script = resolve(opsDir, "scripts", "check-stack.mjs");
const testPassword = "test-only-strong-password";
const required = [
  "docker-compose.yml",
  "prometheus/prometheus.yml",
  "prometheus/alerts.yml",
  "grafana/indexer.json",
  "grafana/keeper-bot-v2.json",
];

function fixture({ password = testPassword } = {}) {
  const root = mkdtempSync(join(tmpdir(), "check-stack-"));
  for (const file of required) {
    const path = join(root, file);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, "{}\n");
  }
  if (password !== null) {
    writeFileSync(join(root, ".env"), `GRAFANA_ADMIN_PASSWORD=${password}\n`);
  }
  return root;
}

function run(root, env = {}) {
  const childEnv = { ...process.env };
  delete childEnv.GRAFANA_ADMIN_PASSWORD;
  Object.assign(childEnv, env);
  return spawnSync(process.execPath, [script, root], {
    encoding: "utf8",
    env: childEnv,
  });
}

test("passes when every required file exists", () => {
  const root = fixture();
  try {
    const result = run(root);
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /prerequisites are present/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("names every missing file and exits non zero", () => {
  const root = fixture();
  try {
    rmSync(join(root, "prometheus/alerts.yml"));
    rmSync(join(root, "grafana/indexer.json"));
    const result = run(root);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /prometheus\/alerts\.yml/);
    assert.match(result.stderr, /grafana\/indexer\.json/);
    assert.match(result.stderr, /docs\/OBSERVABILITY\.md/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("fails when GRAFANA_ADMIN_PASSWORD is missing", () => {
  const root = fixture({ password: null });
  try {
    const result = run(root);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /GRAFANA_ADMIN_PASSWORD/);
    assert.match(result.stderr, /ops\/\.env\.example/);
    assert.match(result.stderr, /docs\/OBSERVABILITY\.md/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("fails when GRAFANA_ADMIN_PASSWORD is empty", () => {
  const root = fixture({ password: "" });
  try {
    const result = run(root);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /GRAFANA_ADMIN_PASSWORD/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("accepts GRAFANA_ADMIN_PASSWORD from the environment", () => {
  const root = fixture({ password: null });
  try {
    const result = run(root, { GRAFANA_ADMIN_PASSWORD: "from-environment" });
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /prerequisites are present/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("compose requires GRAFANA_ADMIN_PASSWORD without a hardcoded fallback", () => {
  const compose = readFileSync(join(opsDir, "docker-compose.yml"), "utf8");
  assert.doesNotMatch(compose, /GRAFANA_ADMIN_PASSWORD:-/);
  assert.match(compose, /GRAFANA_ADMIN_PASSWORD:\?/);
});

test("env example documents a non-default GRAFANA_ADMIN_PASSWORD", () => {
  const example = readFileSync(join(opsDir, ".env.example"), "utf8");
  assert.match(example, /GRAFANA_ADMIN_PASSWORD=.+/);
  assert.doesNotMatch(example, /GRAFANA_ADMIN_PASSWORD=admin\s*$/m);
});
