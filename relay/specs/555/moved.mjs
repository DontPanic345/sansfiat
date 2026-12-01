// The proof that #555 moved code and changed none of it.
//
//   git show origin/main:relay/relay.mjs > /tmp/old-relay.mjs
//   node relay/specs/555/moved.mjs /tmp/old-relay.mjs relay/relay.mjs relay/<module>.mjs …
//
// Pass the new relay.mjs and every module split from it, and no other file. Four checks:
//
// 1. Moved: each top-level statement of the old file (its code, without the comments between
//    statements) is in exactly one new file, byte for byte. `export ` at a line's start is
//    ignored on both sides, so a statement may gain or lose it. The old imports are exempt.
// 2. Nothing new: what is left of the new files once those statements, their imports, comments
//    and blank lines are taken out is empty.
// 3. Names: each name the old file declared or imported at top level that a new file uses is declared or
//    imported in that file. ESM only finds a missing import when the line runs, so this is
//    what catches one in code the tests don't reach. It reads text, not a parse tree: it skips
//    comments, strings, template text, `.name` and `{ name:` keys, so a name a local of the
//    same name shadows in that file is missed.
//
// 4. No cycles: the new files' imports of each other form no loop.
//
// Exits 1 on any problem.
import fs from "node:fs";
import path from "node:path";

const [oldFile, ...newFiles] = process.argv.slice(2);
if (!oldFile || !newFiles.length) {
    console.error("usage: node moved.mjs OLD_RELAY_MJS NEW_FILE…");
    process.exit(2);
}

const TOP = /^(export |const |let |var |async |function |class |import |if \()/;
const unexport = (s) => s.replace(/^export /gm, "");

// The old file's top-level statements: each runs from a line starting a statement to the
// line before the next, less the comment and blank lines at its end.
const statements = (text) => {
    const lines = text.split("\n");
    const out = [];
    let cur = null;
    const close = () => {
        if (!cur) return;
        while (cur.length && (/^\s*$/.test(cur.at(-1)) || /^\/\//.test(cur.at(-1)))) cur.pop();
        out.push(cur.join("\n"));
    };
    for (const line of lines) {
        if (TOP.test(line)) {
            close();
            cur = [line];
        } else if (cur) cur.push(line);
    }
    close();
    return out;
};

const old = fs.readFileSync(oldFile, "utf8");
const files = Object.fromEntries(newFiles.map((f) => [f, unexport(fs.readFileSync(f, "utf8"))]));
const problems = [];

// 1. Moved.
const stmts = statements(old).filter((s) => !s.startsWith("import "));
const left = { ...files };
for (const s of stmts) {
    const body = unexport(s);
    const homes = newFiles.filter((f) => files[f].includes(body));
    const head = body.split("\n")[0].slice(0, 90);
    if (homes.length === 0) problems.push(`moved: not found anywhere: ${head}`);
    if (homes.length > 1) problems.push(`moved: in ${homes.length} files (${homes.map((f) => path.basename(f)).join(", ")}): ${head}`);
    for (const f of homes) left[f] = left[f].replace(body, "");
}

// 2. Nothing new.
for (const f of newFiles) {
    const rest = left[f]
        .replace(/^import [\s\S]*?from\s+"[^"]+";\s*$/gm, "")
        .replace(/^import\s+"[^"]+";\s*$/gm, "")
        .split("\n")
        .filter((l) => !/^\s*$/.test(l) && !/^\s*\/\//.test(l));
    for (const l of rest) problems.push(`new code in ${path.basename(f)}: ${l.slice(0, 100)}`);
}

// 3. Names.
const declared = (text) =>
    new Set([...text.matchAll(/^(?:export )?(?:const|let|var|async function|function|class)\s+(\w+)/gm)].map((m) => m[1]));
const imported = (text) => {
    const names = new Set();
    for (const m of text.matchAll(/^import\s+([\s\S]*?)\s+from\s+"[^"]+";/gm)) {
        const spec = m[1];
        const def = spec.match(/^(\w+)/);
        if (def) names.add(def[1]);
        const ns = spec.match(/\*\s+as\s+(\w+)/);
        if (ns) names.add(ns[1]);
        for (const b of spec.match(/\{([\s\S]*)\}/)?.[1].split(",") ?? []) {
            const n = b.trim().split(/\s+as\s+/).at(-1);
            if (n) names.add(n);
        }
    }
    return names;
};
// Code with its comments gone and its strings blanked, `${…}` kept, for a word search.
// Regex literals are left as they are.
const code = (text) => {
    let out = "";
    const stack = []; // "`" inside a template's text, "{" inside a brace of code
    for (let i = 0; i < text.length; i++) {
        const c = text[i];
        if (stack.at(-1) === "`") {
            if (c === "\\") i++;
            else if (c === "`") stack.pop(), (out += "``");
            else if (c === "$" && text[i + 1] === "{") stack.push("{"), i++, (out += "${");
            continue;
        }
        if (c === "/" && text[i + 1] === "/") {
            while (i < text.length && text[i] !== "\n") i++;
            out += "\n";
        } else if (c === '"' || c === "'") {
            for (i++; i < text.length && text[i] !== c && text[i] !== "\n"; i++) if (text[i] === "\\") i++;
            out += '""';
        } else if (c === "/" && /(^|[(,=:[!&|?{};]|\breturn)\s*$/.test(out.slice(-12))) {
            // A regex literal: skipped to its closing slash, past classes and escapes.
            let cls = false;
            for (i++; i < text.length && text[i] !== "\n"; i++) {
                if (text[i] === "\\") i++;
                else if (text[i] === "[") cls = true;
                else if (text[i] === "]") cls = false;
                else if (text[i] === "/" && !cls) break;
            }
            out += "/r/";
        } else if (c === "`") stack.push("`");
        else if (c === "{") stack.push("{"), (out += c);
        else if (c === "}") stack.pop(), (out += c);
        else out += c;
    }
    return out;
};
// Every name a file binds anywhere: declarations, destructuring and arrow parameters. A
// local that shadows a top-level name hides that name from the check in that file.
const bound = (body) => {
    const names = new Set();
    const add = (list) => {
        for (const m of list.matchAll(/(?<![.\w$:])([A-Za-z_$][\w$]*)(?=\s*(?:[,=})\]]|$))/g)) names.add(m[1]);
    };
    for (const m of body.matchAll(/\b(?:const|let|var|function|class)\s+([A-Za-z_$][\w$]*)/g)) names.add(m[1]);
    for (const m of body.matchAll(/\b(?:const|let|var)\s+([{[][^=]*?[}\]])\s*=/g)) add(m[1]);
    for (const m of body.matchAll(/\(([^()]*(?:\([^()]*\)[^()]*)*)\)\s*=>/g)) add(m[1]);
    for (const m of body.matchAll(/(?:async\s+)?function\s*\w*\s*\(([^()]*)\)/g)) add(m[1]);
    for (const m of body.matchAll(/([A-Za-z_$][\w$]*)\s*=>/g)) names.add(m[1]);
    for (const m of body.matchAll(/\bcatch\s*\((\w+)\)/g)) names.add(m[1]);
    for (const m of body.matchAll(/\bfor\s*\(\s*(?:const|let)\s+([{[]?[^;]*?[}\]]?)\s+(?:of|in)\b/g)) add(m[1]);
    return names;
};
// Whether `body` uses the name `n`: not as `.n`, and not as a key (`{ n:` or `, n:`).
const uses = (body, n) => {
    for (const m of body.matchAll(new RegExp(`(?<![.\\w$])${n.replace(/\$/g, "\\$")}(?![\\w$])`, "g"))) {
        const key = /^\s*:(?!:)/.test(body.slice(m.index + n.length)) && /[{,]\s*$/.test(body.slice(0, m.index));
        if (!key) return true;
    }
    return false;
};
const oldNames = new Set([...declared(old), ...imported(old)]);
for (const f of newFiles) {
    const text = files[f];
    const body = code(text.replace(/^import [\s\S]*?from\s+"[^"]+";\s*$/gm, ""));
    const have = new Set([...declared(text), ...imported(text), ...bound(body)]);
    for (const n of oldNames) {
        if (have.has(n)) continue;
        if (uses(body, n)) problems.push(`names: ${path.basename(f)} uses ${n} but neither declares nor imports it`);
    }
}

// 4. No cycles: the new files import each other as a tree, so no module reads another's
// `const` before it is set.
const deps = Object.fromEntries(
    newFiles.map((f) => [
        f,
        [...files[f].matchAll(/^import [\s\S]*?from\s+"(\.\/[^"]+)";/gm)]
            .map((m) => newFiles.find((g) => path.resolve(g) === path.resolve(path.dirname(f), m[1])))
            .filter(Boolean),
    ]),
);
const state = {};
const visit = (f, trail) => {
    if (state[f] === "done") return;
    if (state[f] === "open") return problems.push(`cycle: ${[...trail.slice(trail.indexOf(f)), f].map((g) => path.basename(g)).join(" → ")}`);
    state[f] = "open";
    for (const d of deps[f]) visit(d, [...trail, f]);
    state[f] = "done";
};
for (const f of newFiles) visit(f, []);

for (const p of problems) console.log(p);
console.log(`${stmts.length} statements, ${newFiles.length} files: ${problems.length ? `${problems.length} problems` : "moved byte for byte"}`);
process.exit(problems.length ? 1 : 0);
