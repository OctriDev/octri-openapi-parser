import { execFileSync } from "node:child_process";

function node(...args) {
  execFileSync(process.execPath, args, { stdio: "inherit" });
}
function cargo(...args) {
  execFileSync("cargo", args, { stdio: "inherit" });
}
function npm(...args) {
  const cli = process.env.npm_execpath;
  if (!cli) throw new Error("Run with npm run check:native");
  node(cli, ...args);
}
node("scripts/verify-schemas.mjs");
cargo("fmt", "--all", "--", "--check");
cargo(
  "clippy",
  "--workspace",
  "--all-targets",
  "--locked",
  "--",
  "-D",
  "warnings",
);
cargo("test", "--workspace", "--locked");
npm("run", "build:node");
npm("run", "test:node");
for (const check of [
  "test:swagger",
  "test:validation-contract",
  "test:concurrency",
  "format:check",
])
  npm("run", check);
