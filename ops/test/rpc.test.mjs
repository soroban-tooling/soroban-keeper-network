import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { Keypair } from "@stellar/stellar-sdk";
import { NETWORK_NAMES } from "@soroban-keeper-network/sdk";
import { buildRegistryClient, buildRpcServer, resolveNetwork } from "../src/rpc.mjs";

const CONTRACT_ID = "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD2KM";
const CANARY = fileURLToPath(new URL("../canary/index.mjs", import.meta.url));
const CONTRACT_MONITOR = fileURLToPath(new URL("../contract-monitor/index.mjs", import.meta.url));

test("resolveNetwork defaults to testnet when NETWORK is undefined", () => {
  assert.equal(resolveNetwork(undefined), "testnet");
});

test("resolveNetwork accepts valid network presets", () => {
  for (const name of ["testnet", "futurenet", "mainnet"]) {
    assert.equal(resolveNetwork(name), name);
  }
});

test("resolveNetwork throws an error listing valid networks on unknown names", () => {
  for (const bad of ["mainet", "prod", "Testnet"]) {
    assert.throws(
      () => resolveNetwork(bad),
      (error) => {
        assert.ok(error instanceof Error);
        assert.match(error.message, /Unknown network/);
        for (const valid of NETWORK_NAMES) {
          assert.ok(error.message.includes(valid), `message names ${valid}`);
        }
        return true;
      },
    );
  }
});

test("builders reject unknown networks instead of falling back to testnet", () => {
  assert.throws(() => buildRpcServer({ network: "mainet" }), /Unknown network/);
  assert.throws(
    () => buildRegistryClient({ contractId: CONTRACT_ID, network: "mainet" }),
    /Unknown network/,
  );
});

test("canary entrypoint exits non-zero on an invalid NETWORK value", () => {
  const result = spawnSync(process.execPath, [CANARY], {
    env: {
      ...process.env,
      NETWORK: "mainet",
      CANARY_SECRET_KEY: Keypair.random().secret(),
      REGISTRY_CONTRACT_ID: CONTRACT_ID,
    },
    encoding: "utf8",
    timeout: 10_000,
  });
  assert.notEqual(result.status, 0);
  assert.match(`${result.stdout}${result.stderr}`, /Unknown network/);
  for (const valid of NETWORK_NAMES) {
    assert.ok(`${result.stdout}${result.stderr}`.includes(valid), `output names ${valid}`);
  }
});

test("contract-monitor entrypoint exits non-zero on an invalid NETWORK value", () => {
  const result = spawnSync(process.execPath, [CONTRACT_MONITOR], {
    env: {
      ...process.env,
      NETWORK: "mainet",
      REGISTRY_CONTRACT_ID: CONTRACT_ID,
    },
    encoding: "utf8",
    timeout: 10_000,
  });
  assert.notEqual(result.status, 0);
  assert.match(`${result.stdout}${result.stderr}`, /Unknown network/);
  for (const valid of NETWORK_NAMES) {
    assert.ok(`${result.stdout}${result.stderr}`.includes(valid), `output names ${valid}`);
  }
});
