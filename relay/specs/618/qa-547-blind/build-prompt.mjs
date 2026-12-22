import fs from "node:fs";
import { sessionPrompt } from "/home/user/sansfiat/relay/prompt.mjs";
import { readMeta, designPaths } from "/home/user/sansfiat/relay/steps.mjs";
const [tree, out, branch] = process.argv.slice(2);
const issue = JSON.parse(fs.readFileSync("piece.json"));
const steps = [597, 599, 600, 601, 602, 603].map((n) => ({ number: n, state: "closed", meta: readMeta(JSON.parse(fs.readFileSync(`step-${n}.json`)).body) }));
const piece = { number: 547, title: issue.title, body: issue.body, labels: ["kind:piece"], milestone: issue.milestone, steps };
const rd = (root, f) => (fs.existsSync(`${root}/${f}`) ? fs.readFileSync(`${root}/${f}`, "utf8") : null);
const repo = "/home/user/sansfiat";
const prompts = Object.fromEntries(["qa", "players/player", "players/judge", "session"].map((n) => [n, rd(repo, n.includes("/") ? `relay/${n}.md` : `relay/prompts/${n}.md`)]));
const files = {
  prompts, brief: null,
  spec: rd(tree, "relay/specs/547/spec.md"),
  design: Object.fromEntries(designPaths(piece.body).map((f) => [f, rd(tree, f)])),
  designFiles: fs.readdirSync(`${tree}/docs/design`).map((f) => `docs/design/${f}`),
  started: new Date().toISOString(), cap: 120, usage: null, ideas: null,
};
const step = { number: 604, state: "open", meta: { id: "qa", model: "opus", effort: "medium", branch } };
fs.writeFileSync(out, sessionPrompt(piece, step, files));
