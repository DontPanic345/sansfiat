// Proves a move: every line of relay.mjs at REF (default main) is in the crew's modules now, and
// every line in them was in it, ignoring imports, `export `, blank lines and leading space.
//   node relay/specs/555/moved.mjs [REF]
// Prints the lines missing and the lines added, a count each; exits 1 when either holds code.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const RELAY = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const ref = process.argv[2] ?? "main";
const NOT_CREW = new Set(["token.mjs", "usage.mjs", "usage-hook.mjs"]);
const norm = (text) => {
    const out = [];
    let inImport = false;
    for (const raw of text.split("\n")) {
        const line = raw.trim();
        if (inImport) { if (/from ".*";$/.test(line)) inImport = false; continue; }
        if (/^import /.test(line)) { if (!/from ".*";$|^import ".*";$/.test(line)) inImport = true; continue; }
        if (/^export \{.*\} from /.test(line)) continue;
        if (!line) continue;
        out.push(line.replace(/^export /, ""));
    }
    return out;
};
const count = (lines) => lines.reduce((m, l) => m.set(l, (m.get(l) ?? 0) + 1), new Map());
const old = count(norm(execFileSync("git", ["show", `${ref}:relay/relay.mjs`], { cwd: RELAY, encoding: "utf8" })));
const files = fs.readdirSync(RELAY).filter((f) => f.endsWith(".mjs") && !f.endsWith(".test.mjs") && !NOT_CREW.has(f));
const now = count(files.flatMap((f) => norm(fs.readFileSync(path.join(RELAY, f), "utf8"))));
const diff = (a, b) => [...a].flatMap(([l, n]) => Array(Math.max(0, n - (b.get(l) ?? 0))).fill(l));
const missing = diff(old, now);
const added = diff(now, old);
const code = (l) => !l.startsWith("//");
console.log(`files: ${files.join(", ")}`);
console.log(`missing ${missing.length} (${missing.filter(code).length} code)`);
for (const l of missing) console.log(`- ${l}`);
console.log(`added ${added.length} (${added.filter(code).length} code)`);
for (const l of added) console.log(`+ ${l}`);
process.exit(missing.some(code) || added.some(code) ? 1 : 0);
