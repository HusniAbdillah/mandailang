// Compiles crates/wasm and places the result where Vite bundles it.

import { spawnSync } from "node:child_process";
import { copyFileSync, statSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const target = fileURLToPath(new URL("../src/engine/mandailang.wasm", import.meta.url));

const cargo = spawnSync(
  "cargo",
  ["build", "--package", "mandailang-wasm", "--lib", "--profile", "wasm", "--target", "wasm32-unknown-unknown"],
  { cwd: root, stdio: "inherit" },
);
if (cargo.error) {
  console.error("Could not start cargo. Install Rust from https://rustup.rs, then run:");
  console.error("  rustup target add wasm32-unknown-unknown");
}
if (cargo.status !== 0) process.exit(1);

copyFileSync(`${root}target/wasm32-unknown-unknown/wasm/mandailang_wasm.wasm`, target);
console.log(`mandailang.wasm: ${(statSync(target).size / 1024).toFixed(0)} KB`);
