// Finds a fact in a build's own words, by value: the fact is a value, a field or words, never a
// sentence a build might word its own way. A fact spec is
//   {value?, field?, words?, in: "inspect" | "state" | "panel" | "feed" | "bar" | "text"}
// and resolves to {met, looked, found}: `looked` says in words what was searched and where, `found`
// what turned up (the paths, or what the field held), so a fact not found says what it looked for.
//   field + value   only that field is read, and it must hold the value
//   field           only that field is read; it must be there and not null
//   words           only those words are looked for, case-folded, each present, in a text source
//   value           any field of a JSON source holds it, or a text source contains it
// A source is JSON (an object) or text (a string): `in` picks which of the check's sources is read.

const same = (a, b) => (typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) < 1e-9 : a === b);

function* walk(json, path = '') {
  yield [path, json];
  if (json && typeof json === 'object') {
    for (const [k, v] of Object.entries(json)) yield* walk(v, Array.isArray(json) ? `${path}[${k}]` : path ? `${path}.${k}` : k);
  }
}

/** Every path in `json` whose value is `value`. */
export function findValue(json, value) {
  const out = [];
  for (const [path, v] of walk(json)) if (v !== null && typeof v === 'object' ? false : same(v, value)) out.push(path);
  return out;
}

/** Every `{path, value}` of a key named `field` in `json`. */
export function findField(json, field) {
  const out = [];
  for (const [path, v] of walk(json)) {
    const key = path.split('.').pop().replace(/\[\d+\]$/, '');
    if (path && key === field) out.push({ path, value: v });
  }
  return out;
}

/** The words not in `text` (case-folded); empty when every one is. */
export function missingWords(text, words) {
  const low = String(text ?? '').toLowerCase();
  return words.filter((w) => !low.includes(String(w).toLowerCase()));
}

/** Whether every word is in `text`. */
export const findWords = (text, words) => missingWords(text, words).length === 0;

const show = (v) => (v !== null && typeof v === 'object' ? JSON.stringify(v).slice(0, 80) : JSON.stringify(v));

/** Resolves `fact` against `sources` (`{inspect, state, panel, feed, bar, text}`, whichever the check has).
 *  `what` names the subject in `looked` ("the clan on tile 57"). */
export function resolve(fact, sources, what = 'the source') {
  const where = fact.in ?? 'inspect';
  const src = sources[where];
  const subject = `${what}'s ${where}`;
  const isText = typeof src === 'string';
  if (src === undefined || src === null) {
    return { met: false, looked: `${describe(fact)} in ${subject}`, found: `no ${where} to read` };
  }
  const looked = `${describe(fact)} in ${subject}`;
  if (fact.words) {
    if (!isText) return { met: false, looked, found: `${where} is not text` };
    const missing = missingWords(src, fact.words);
    return { met: missing.length === 0, looked, found: missing.length ? `missing ${show(missing)}` : 'all words present' };
  }
  if (fact.field !== undefined) {
    if (isText) return { met: false, looked, found: `${where} is text, not fields` };
    const hits = findField(src, fact.field);
    if (hits.length === 0) return { met: false, looked, found: `no field ${fact.field}` };
    if (!('value' in fact)) {
      const set = hits.filter((h) => h.value !== null && h.value !== undefined);
      return { met: set.length > 0, looked, found: hits.map((h) => `${h.path} = ${show(h.value)}`).join(', ') };
    }
    const ok = hits.filter((h) => same(h.value, fact.value));
    return { met: ok.length > 0, looked, found: hits.map((h) => `${h.path} = ${show(h.value)}`).join(', ') };
  }
  if ('value' in fact) {
    if (isText) {
      const has = src.toLowerCase().includes(String(fact.value).toLowerCase());
      return { met: has, looked, found: has ? 'the text has it' : 'the text lacks it' };
    }
    const paths = findValue(src, fact.value);
    return { met: paths.length > 0, looked, found: paths.length ? paths.slice(0, 6).join(', ') : 'no field holds it' };
  }
  return { met: false, looked, found: 'the fact names no value, field or words' };
}

function describe(fact) {
  if (fact.words) return `the words ${show(fact.words)}`;
  if (fact.field !== undefined && 'value' in fact) return `field ${fact.field} = ${show(fact.value)}`;
  if (fact.field !== undefined) return `field ${fact.field}`;
  return `the value ${show(fact.value)} in any field`;
}
