import fs from "node:fs";
import { sessionPrompt } from "/home/user/sansfiat/relay/prompt.mjs";
import { readMeta, designPaths } from "/home/user/sansfiat/relay/steps.mjs";
const old = "/home/user/qa547";
const new_ = "/home/user/sansfiat";
const issue = JSON.parse(fs.readFileSync("piece.json"));
const steps = [597, 599, 600, 601, 602, 603].map((n) => {
  const s = JSON.parse(fs.readFileSync(`step-${n}.json`));
  return { number: n, state: "closed", meta: readMeta(s.body) };
});
const piece = { number: 547, title: issue.title, body: issue.body, labels: ["kind:piece"], milestone: issue.milestone, steps };
const rd = (root, f) => (fs.existsSync(`${root}/${f}`) ? fs.readFileSync(`${root}/${f}`, "utf8") : null);
const prompts = Object.fromEntries(["qa", "players/player", "players/judge", "session"].map((n) => [n, rd(new_, n.includes("/") ? `relay/${n}.md` : `relay/prompts/${n}.md`)]));
const files = {
  prompts,
  brief: null,
  spec: rd(old, "relay/specs/547/spec.md"),
  design: Object.fromEntries(designPaths(piece.body).map((f) => [f, rd(old, f)])),
  designFiles: fs.readdirSync(`${old}/docs/design`).map((f) => `docs/design/${f}`),
  started: new Date().toISOString(),
  cap: 90,
  usage: null,
  ideas: null,
};
const step = { number: 604, state: "open", meta: { id: "qa", model: "opus", effort: "medium", branch: "relay/547" } };
fs.writeFileSync("qa-547.prompt.md", sessionPrompt(piece, step, files));
