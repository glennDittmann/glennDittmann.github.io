import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";

const VITE_PLUS_EXECUTE_COMMAND = "vpx";

const ARGS = [
  "@modelcontextprotocol/inspector@2.18.0",
  "--cli",
  "./target/debug/mcp-server",
  "--method",
  "resources/read",
  "--uri",
  "profile://about",
];

const OPTIONS = {
  encoding: "utf8" as BufferEncoding,
  timeout: 30_000,
};

let mcpSmokeTestResult = spawnSync(VITE_PLUS_EXECUTE_COMMAND, ARGS, OPTIONS);

if (mcpSmokeTestResult.error) {
  throw new Error(`MCP about profile smoke test failed with: ${mcpSmokeTestResult.error}`);
}

assert(mcpSmokeTestResult.status === 0, mcpSmokeTestResult.stderr);

const profilesAboutContent = JSON.parse(mcpSmokeTestResult.stdout);

console.log("MCP server profiles about smoke test ran succesfully !");
