import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";

const VITE_PLUS_EXECUTE_COMMAND = "vpx";

const SERVER_PATH = fileURLToPath(new URL("../target/debug/mcp-server", import.meta.url));

const ARGS = [
  "@modelcontextprotocol/inspector@2.18.0",
  "--cli",
  SERVER_PATH,
  "--method",
  "resources/read",
  "--uri",
  "profile://about",
];

const MISSING_RESOURCE_ARGS = [
  "@modelcontextprotocol/inspector@2.18.0",
  "--cli",
  SERVER_PATH,
  "--method",
  "resources/read",
  "--uri",
  "profile://unknown",
];

const OPTIONS = {
  encoding: "utf8" as BufferEncoding,
  timeout: 30_000,
};

// 1. Test that profile://about gets served correctly
const profilesAboutResourceResult = spawnSync(VITE_PLUS_EXECUTE_COMMAND, ARGS, OPTIONS);

if (profilesAboutResourceResult.error) {
  throw new Error(`MCP about profile smoke test failed with: ${profilesAboutResourceResult.error}`);
}

assert(profilesAboutResourceResult.status === 0, profilesAboutResourceResult.stderr);

const profilesAboutContents = JSON.parse(profilesAboutResourceResult.stdout);

assert.equal(profilesAboutContents.contents.length, 1);

const profilesAboutContent = profilesAboutContents.contents[0];

const expectedProfilesAboutText = readFileSync(
  new URL("../mcp-server/resources/about.md", import.meta.url),
  "utf8",
);

assert.equal(profilesAboutContent.uri, "profile://about");
assert.equal(profilesAboutContent.mimeType, "text/markdown");
assert.equal(profilesAboutContent.text, expectedProfilesAboutText);

// 2. Test that a non-existing resoruce produces the expected errro
const profilesAbsentResourcesResult = spawnSync(
  VITE_PLUS_EXECUTE_COMMAND,
  MISSING_RESOURCE_ARGS,
  OPTIONS,
);

if (profilesAbsentResourcesResult.error) {
  throw new Error(
    `MCP about profile smoke test failed with: ${profilesAbsentResourcesResult.error}`,
  );
}

assert.notEqual(profilesAbsentResourcesResult.status, null, "Inspector was terminated.");
assert.notEqual(
  profilesAbsentResourcesResult.status,
  0,
  "Unknown resource unexpectedly succeeded.",
);
assert.match(
  profilesAbsentResourcesResult.stdout + profilesAbsentResourcesResult.stderr,
  /Unknown profile resource/,
);

console.log("MCP server profiles about smoke test ran succesfully !");
