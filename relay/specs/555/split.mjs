// Splits relay/relay.mjs into the modules layout.json names, for #555's build.
//
//   node relay/specs/555/split.mjs [RELAY_DIR]     # default: the relay/ beside this spec
//
// Reads RELAY_DIR/relay.mjs and RELAY_DIR/relay.test.mjs and rewrites them in place: each
// top-level statement, with the comment lines right above it, goes to its module in its old
// order; each module imports what it uses from node, the old imports and the other modules;
// a name another module imports is exported; relay.mjs keeps its head comment and the entry
// point. The test's one import from relay.mjs becomes one import per module. Run it once, on
// a relay.mjs that is still whole.
//
// It reads text, not a parse tree. A statement that binds a name of its own (a local, a
// parameter) isn't searched for that name, so the import isn't made for it; it prints each
// such statement, for a hand to check it uses only its own.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const DIR = path.resolve(process.argv[2] ?? path.join(HERE, "../.."));
const layout = JSON.parse(fs.readFileSync(path.join(HERE, "layout.json"), "utf8"));
const HEADS = JSON.parse(fs.readFileSync(path.join(HERE, "heads.json"), "utf8"));

const src = fs.readFileSync(path.join(DIR, "relay.mjs"), "utf8");
if (!/^if \(process\.argv\[1\]/m.test(src) || !/^const runSession/m.test(src)) {
    console.error("relay.mjs isn't whole: run this on the file as it is on main");
    process.exit(2);
}

const TOP = /^(export |const |let |var |async |function |class |import |if \()/;
const lines = src.split("\n");

// The head comment: the lines before the first import.
const firstImport = lines.findIndex((l) => l.startsWith("import "));
const head = lines.slice(0, firstImport).join("\n").trimEnd();

// The statements, each with its name, its code and its leading comment.
const stmts = [];
for (let i = 0; i < lines.length; i++) {
    if (!TOP.test(lines[i])) continue;
    let end = i + 1;
    while (end < lines.length && !TOP.test(lines[end])) end++;
    let last = end;
    while (last > i + 1 && (/^\s*$/.test(lines[last - 1]) || /^\/\//.test(lines[last - 1]))) last--;
    let first = i;
    while (first > 0 && /^\/\//.test(lines[first - 1]) && !/^\/\/ ----/.test(lines[first - 1])) first--;
    const m = lines[i].match(/^(?:export )?(?:const|let|var|async function|function|class)\s+(\w+)/);
    stmts.push({
        name: lines[i].startsWith("import ") ? null : lines[i].startsWith("if (") ? "main" : m?.[1],
        import: lines[i].startsWith("import "),
        lead: lines.slice(first, i).join("\n"),
        code: lines.slice(i, last).join("\n"),
    });
}

const home = {};
for (const [mod, names] of Object.entries(layout)) for (const n of names) home[n] = mod;
const unplaced = stmts.filter((s) => !s.import && !home[s.name]);
if (unplaced.length) {
    console.error(`not in layout.json: ${unplaced.map((s) => s.name).join(", ")}`);
    process.exit(2);
}

// Code with its comments gone and its strings blanked, `${…}` kept, for a word search.
const code = (text) => {
    let out = "";
    const stack = [];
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
        } else if (c === "/" && /(^|[(,=:[!&|?{};]|\breturn)\s*$/.test(out.slice(-12))) {
            let cls = false;
            for (i++; i < text.length && text[i] !== "\n"; i++) {
                if (text[i] === "\\") i++;
                else if (text[i] === "[") cls = true;
                else if (text[i] === "]") cls = false;
                else if (text[i] === "/" && !cls) break;
            }
            out += "/r/";
        } else if (c === '"' || c === "'") {
            for (i++; i < text.length && text[i] !== c && text[i] !== "\n"; i++) if (text[i] === "\\") i++;
            out += '""';
        } else if (c === "`") stack.push("`");
        else if (c === "{") stack.push("{"), (out += c);
        else if (c === "}") stack.pop(), (out += c);
        else out += c;
    }
    return out;
};
// Whether `body` uses the name `n`: not as `.n`, and not as a key (`{ n:` or `, n:`).
const uses = (body, n) => {
    for (const m of body.matchAll(new RegExp(`(?<![.\\w$])${n.replace(/\$/g, "\\$")}(?![\\w$])`, "g"))) {
        const key = /^\s*:(?!:)/.test(body.slice(m.index + n.length)) && /[{,]\s*$/.test(body.slice(0, m.index));
        if (!key) return true;
    }
    return false;
};
// Every name a statement binds: declarations, destructuring and parameters.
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

// The old imports, as { from, names: [{ name, as }] , def }.
const oldImports = stmts
    .filter((s) => s.import)
    .map((s) => {
        const m = s.code.match(/^import\s+([\s\S]*?)\s+from\s+"([^"]+)";/);
        const spec = m[1];
        const def = spec.match(/^(\w+)\s*(,|$)/)?.[1] ?? null;
        const names = (spec.match(/\{([\s\S]*)\}/)?.[1].split(",") ?? []).map((b) => b.trim()).filter(Boolean);
        return { from: m[2], def, names };
    });

const mods = Object.keys(layout);
const body = Object.fromEntries(mods.map((mod) => [mod, stmts.filter((s) => home[s.name] === mod)]));
const needs = {};
const suspects = [];
// A statement that binds a name of its own isn't searched for that name: it is a local there.
for (const mod of mods) {
    const each = body[mod].map((s) => {
        const c = code(s.code);
        const own = bound(c);
        own.delete(s.name);
        return { name: s.name, c, own };
    });
    needs[mod] = {};
    for (const [n, from] of Object.entries(home)) {
        if (from === mod || n === "main") continue;
        const users = each.filter((e) => !e.own.has(n) && uses(e.c, n));
        const shadows = each.filter((e) => e.own.has(n) && uses(e.c, n));
        if (users.length) (needs[mod][from] ??= []).push(n);
        else for (const e of shadows) suspects.push(`${mod}.mjs ${e.name}: its own ${n} shadows ${from}.mjs's, so ${n} isn't imported`);
    }
}
const exported = new Set(Object.values(needs).flatMap((m) => Object.values(m).flat()));

for (const mod of mods) {
    const text = code(body[mod].map((s) => s.code).join("\n"));
    const imports = [];
    for (const imp of oldImports) {
        const def = imp.def && uses(text, imp.def) ? imp.def : null;
        const names = imp.names.filter((n) => uses(text, n.split(/\s+as\s+/).at(-1)));
        if (!def && !names.length) continue;
        imports.push(`import ${[def, names.length ? `{ ${names.join(", ")} }` : null].filter(Boolean).join(", ")} from "${imp.from}";`);
    }
    for (const from of mods) {
        const names = needs[mod][from];
        if (names) imports.push(`import { ${names.join(", ")} } from "./${from}.mjs";`);
    }
    const parts = body[mod].map((s) => {
        const c = exported.has(s.name) && !s.code.startsWith("export ") ? `export ${s.code}` : s.code;
        return s.lead ? `${s.lead}\n${c}` : c;
    });
    const top = mod === "relay" ? head : HEADS[mod];
    const out = `${top}\n\n${imports.join("\n")}\n\n${parts.join("\n\n")}\n`;
    fs.writeFileSync(path.join(DIR, `${mod}.mjs`), out);
    console.log(`${mod}.mjs: ${out.split("\n").length} lines`);
}

// The test's import from relay.mjs, one per module.
const testFile = path.join(DIR, "relay.test.mjs");
const test = fs.readFileSync(testFile, "utf8");
const block = test.match(/^import \{([^}]*)\} from "\.\/relay\.mjs";\n/m);
if (block) {
    const names = block[1].split(",").map((n) => n.trim()).filter(Boolean);
    const lost = names.filter((n) => !home[n]);
    if (lost.length) throw new Error(`the test imports what no module holds: ${lost.join(", ")}`);
    const per = mods
        .map((mod) => [mod, names.filter((n) => home[n] === mod)])
        .filter(([, ns]) => ns.length)
        .map(([mod, ns]) => `import {\n${ns.map((n) => `    ${n},`).join("\n")}\n} from "./${mod}.mjs";\n`)
        .join("");
    fs.writeFileSync(testFile, test.replace(block[0], per));
}
for (const s of suspects) console.log(s);
