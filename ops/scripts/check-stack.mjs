// Preflight for the local observability stack.
// The rule file and dashboards are supplied by the monitoring and alerting
// work, so a clone without them gets an actionable error instead of a
// half provisioned Prometheus or Grafana container.

import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const opsDir = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const root = resolve(process.argv[2] ?? opsDir);

function readDotEnv(path) {
  if (!existsSync(path)) {
    return {};
  }
  const values = {};
  for (const line of readFileSync(path, "utf8").split(/\r?\n/)) {
    const trimmed = line.trim();
    if (trimmed === "" || trimmed.startsWith("#")) {
      continue;
    }
    const separator = trimmed.indexOf("=");
    if (separator === -1) {
      continue;
    }
    const key = trimmed.slice(0, separator).trim();
    let value = trimmed.slice(separator + 1).trim();
    if (
      (value.startsWith('"') && value.endsWith('"')) ||
      (value.startsWith("'") && value.endsWith("'"))
    ) {
      value = value.slice(1, -1);
    }
    values[key] = value;
  }
  return values;
}

const required = [
  "docker-compose.yml",
  "prometheus/prometheus.yml",
  "prometheus/alerts.yml",
  "grafana/indexer.json",
  "grafana/keeper-bot-v2.json",
];

const missing = required.filter((relative) => !existsSync(join(root, relative)));

if (missing.length > 0) {
  console.error("Observability stack is incomplete. Missing files:");
  for (const file of missing) {
    console.error(`  ${file}`);
  }
  console.error("The alert rules and dashboards come from the monitoring and alerting work.");
  console.error("See docs/OBSERVABILITY.md before running docker compose up.");
  process.exit(1);
}

const dotEnv = readDotEnv(join(root, ".env"));
const adminPassword = (
  process.env.GRAFANA_ADMIN_PASSWORD ??
  dotEnv.GRAFANA_ADMIN_PASSWORD ??
  ""
).trim();

if (adminPassword === "") {
  console.error("GRAFANA_ADMIN_PASSWORD is required before starting the observability stack.");
  console.error("Set it in the environment or in ops/.env; see ops/.env.example and docs/OBSERVABILITY.md.");
  process.exit(1);
}

console.log("Observability stack prerequisites are present.");
