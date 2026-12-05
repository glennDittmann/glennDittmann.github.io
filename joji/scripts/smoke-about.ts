import { readFileSync } from "node:fs";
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

let profilesAboutResourceResult = spawnSync(VITE_PLUS_EXECUTE_COMMAND, ARGS, OPTIONS);

if (profilesAboutResourceResult.error) {
  throw new Error(`MCP about profile smoke test failed with: ${profilesAboutResourceResult.error}`);
}

assert(profilesAboutResourceResult.status === 0, profilesAboutResourceResult.stderr);

const profilesAboutContents = JSON.parse(profilesAboutResourceResult.stdout);

assert.equal(profilesAboutContents.contents.length, 1);

const profilesAboutContent = profilesAboutContents.contents[0];

const expectedProfilesAboutText = readFileSync(
  new URL("../mcp-server/resources/about.md", import.meta.url),
  "utf8" as BufferEncoding,
);

assert.equal(profilesAboutContent.uri, "profile://about");
assert.equal(profilesAboutContent.mimeType, "text/markdown");
assert.equal(profilesAboutContent.text, expectedProfilesAboutText);

console.log("MCP server profiles about smoke test ran succesfully !");
