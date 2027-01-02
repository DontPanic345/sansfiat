// Page checks: a benchmark's `kind: "page"` checks played on a build's page in headless Chrome, as a player plays
// it, through the build's own `www/play.mjs` (`open`, `click`, `command`, `button`, `stepper`, `panel`). A check
// stages its position with `game.stage(spec)`, runs its `do` steps as clicks and presses, and reads what the page
// shows: a clan's panel, the feed, the bar's Standing, `game.inspect`. It looks for the fact (a civ's name in a
// clan's panel, a clan's id and a civ in a feed item), never for a build's wording. A fact not found says what was
// looked for and where; a page error or a step the page refuses is the finding.
//
// The steps are the engine checks' (README.md), plus `{stage: POSITION}` (open another position), `{note: NAME}`
// (keep the Standing now), `{shot: true | {clan: REF}}` (the check's screenshot, the clan's panel up first) and
// `{tests: ...}` expects. A clan is a mark, or `civ:Red` / `civ:none`, the lowest-id clan of that civ when the
// position stages. Expects (`in` picks the source, "panel" by default):
//   {clan, civ: CIV|null, in?: "panel"|"inspect"}   the clan's panel names the civ (null: none, unaligned); `inspect`
//                                                   reads the field `civ`
//   {clan, holds: VALUE|{civ}, in?}                 a field of inspect other than civ holds it (`field`, `words` too)
//   {clan, turnBeside: CIV}                         its panel has `turn` (or a synonym of the bench's) beside the civ
//   {feed: {clan, civ}}                             a feed item since the last end names the clan's id and the civ
//   {unit, at}                                      the unit stands on the mark
//   {standing: CIV, change: [A, B], beyond: [C, D], is: {clan: REF}, to: 0.001}
//   {standing: CIV, change: [A, B], atMost: [C, D]} between notes
//   {tests: "listed"}                               the Tests screen lists every stage test the base doesn't
import { mkdirSync } from 'node:fs';
import { join, resolve as path } from 'node:path';
import { pathToFileURL } from 'node:url';
import { resolve as fact, findValue, findField } from './facts.mjs';
import { loadPosition, readJson, lineVerdicts } from './rules.mjs';

const FRAMES = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const esc = (s) => String(s).replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** The civ names a text names, by word. */
export const namedCivs = (text, names) => names.filter((n) => new RegExp(`\\b${esc(n)}\\b`, 'i').test(text));

/** What a clan's panel says of its civ: the `Civ` row's value when there is one, else the whole panel.
 *  `{named: [civ names], unaligned: boolean, from, text}`. */
export function panelCiv(panel, names) {
  const row = (panel?.numbers ?? []).find((n) => /^civ\b/i.test(n.label ?? ''));
  const text = row ? row.value ?? '' : panel?.text ?? '';
  const named = namedCivs(text, names);
  return { named, unaligned: named.length === 0 && /\b(none|unaligned|nobody|no civ|no one)\b/i.test(text), from: row ? 'its Civ row' : 'its text', text };
}

/** Whether `text` has a phrase of `synonyms`, or the word `turn` within `gap` characters of the civ's name. */
export function turnBeside(text, civ, synonyms = [], gap = 90) {
  const low = String(text).toLowerCase();
  if (synonyms.some((w) => low.includes(w.toLowerCase()))) return true;
  const at = (w) => [...low.matchAll(new RegExp(`\\b${esc(w)}\\b`, 'g'))].map((m) => m.index);
  const civs = at(civ.toLowerCase());
  return at('turn').some((i) => civs.some((j) => Math.abs(i - j) <= gap));
}

/** The bar's chips as `{Red: 0.218}` from their text ("Red 21.8%you▲"). */
export function barShares(chips) {
  const out = {};
  for (const c of chips) {
    const m = /^(.*?)\s*(\d+(?:\.\d+)?)%/.exec(c.replace(/\s+/g, ' ').trim());
    if (m) out[m[1].trim()] = Math.round(Number(m[2]) * 10) / 1000;
  }
  return out;
}

/** A clan's feed mention: an item that names the clan's id and the civ. */
export const feedNames = (items, id, civ) =>
  items.filter((f) => new RegExp(`\\bclan ${id}\\b`, 'i').test(f.text) && new RegExp(`\\b${esc(civ)}\\b`, 'i').test(f.text));

class Fail extends Error {}

/** One page, a position staged on it, and what a check does and reads there. */
export class PageRun {
  constructor(page, bench, benchDir, outDir, id) {
    this.page = page;
    this.bench = bench;
    this.benchDir = benchDir;
    this.outDir = outDir;
    this.id = id;
    this.expects = [];
    this.notes = {};
    this.fresh = [];
    this.shotTaken = false;
    this.pos = null;
  }

  /** Stages a position on the open page and waits for its main phase. */
  async stage(name, screen = null) {
    this.pos = loadPosition(this.benchDir, name);
    this.screen = screen;
    const p = this.page;
    if (screen === 'tests') {
      // The position as a stage test on the Tests screen (the AI off), stepped by its own Step button.
      const test = { name: this.pos.name, claim: this.pos.name, turns: 1000, holds: [], orders: [], ...this.pos.spec };
      await p.eval(`game.test(${JSON.stringify(test)})`);
      await p.until("document.body.dataset.screen === 'tests' && !!game.testView()");
      await p.eval(FRAMES);
    } else {
      await p.eval(`game.stage(${JSON.stringify(this.pos.spec)})`);
      await p.until("document.body.dataset.phase === 'main'");
      await p.eval(FRAMES);
      await p.until('!game.map.anim', 10_000);
    }
    const v = await this.view();
    this.civIds = Object.fromEntries(Object.values(v.civs).map((c) => [c.name, c.id]));
    this.civNames = Object.keys(this.civIds);
    this.lead = v.player;
    this.clanIds = {};
    const clans = Object.values(v.clans).map((c) => ({ id: c.id, tile: c.home }));
    const state = Object.values(v.clans).map((c) => [c.id, c.civ]);
    this.firstCiv = {};
    for (const [m, tile] of Object.entries(this.pos.marks)) {
      const c = clans.find((k) => k.tile === tile);
      if (c) this.clanIds[m] = c.id;
    }
    for (const [id, civ] of state.sort((a, b) => a[0] - b[0])) {
      const key = civ === null ? 'civ:none' : `civ:${this.civNames.find((n) => this.civIds[n] === civ)}`;
      this.firstCiv[key] ??= id;
    }
    this.units = {};
    const used = new Set();
    const units = Object.values(v.units).sort((a, b) => a.id - b.id);
    for (const [name, u] of Object.entries(this.pos.units ?? {})) {
      const hit = units.find((x) => x.civ === this.civIds[u.civ] && x.kind === u.kind && !used.has(x.id));
      if (hit) {
        this.units[name] = hit.id;
        used.add(hit.id);
      }
    }
    this.feedMark = await this.feedTop();
    this.fresh = [];
  }

  view() {
    return this.page.eval(this.screen === 'tests' ? 'game.testView()' : 'game.view()');
  }
  async feedItems() {
    return this.page.eval(`[...document.querySelectorAll('#feed li')].map((l) => ({ id: Number(l.dataset.id), text: l.textContent.trim() }))`);
  }
  async feedTop() {
    return Math.max(-1, ...(await this.feedItems()).map((f) => f.id));
  }
  civ(name) {
    if (name === null) return null;
    if (!(name in this.civIds)) throw new Fail(`no civ ${name} on the page (${this.civNames.join(', ')})`);
    return this.civIds[name];
  }
  mark(m) {
    if (!(m in this.pos.marks)) throw new Fail(`no mark ${m}`);
    return this.pos.marks[m];
  }
  unit(n) {
    if (!(n in this.units)) throw new Fail(`no unit ${n}`);
    return this.units[n];
  }
  /** The id and home tile of a clan ref (a mark, or `civ:NAME`/`civ:none`). */
  async clan(ref) {
    const id = ref.startsWith('civ:') ? this.firstCiv[ref] : this.clanIds[ref];
    if (id === undefined) throw new Fail(`no clan ${ref} in the position (${ref.startsWith('civ:') ? 'no clan of that civ' : `no clan lives on mark ${ref}`})`);
    const c = (await this.view()).clans[id];
    if (!c) throw new Fail(`clan ${id} (${ref}) is gone`);
    return { id, home: c.home, civ: c.civ };
  }

  /** Clicks `tile` until `key` ("unit:ID", "clan:ID", "civ:ID") is selected. */
  async select(key, tile) {
    for (let n = 0; n < 12; n++) {
      if ((await this.page.data()).selected === key) return;
      await this.page.click(tile);
      await this.page.eval(FRAMES);
    }
    throw new Fail(`clicking tile ${tile} never selected ${key}`);
  }
  async pageErrors() {
    const e = this.page.errors();
    if (e.length) throw new Fail(`page error: ${e[0].slice(0, 300)}`);
  }
  /** The refusal the page shows after a press, if any. */
  async refusal() {
    return this.page.eval(`document.getElementById('error')?.textContent.trim() || ''`);
  }

  async do(s) {
    const p = this.page;
    if ('stage' in s) return this.stage(s.stage, s.screen ?? null);
    if ('move' in s || 'scout' in s) {
      const id = this.unit(s.move ?? s.scout);
      const at = await p.eval(`game.view().units[${id}]?.tile`);
      if (at === undefined || at === null) throw new Fail(`unit ${s.move ?? s.scout} is gone`);
      await this.select(`unit:${id}`, at);
      await p.command(this.mark(s.to));
      await p.eval(FRAMES);
      const why = await this.refusal();
      if (why) throw new Fail(`the page refused the move: ${why}`);
      return;
    }
    if ('raise' in s) {
      const before = new Set(Object.keys((await this.view()).units).map(Number));
      let key = `civ:${this.lead}`;
      let tile = await p.eval(`game.view().civs[${this.lead}].capital`);
      if (s.at) {
        tile = this.mark(s.at);
        key = null;
        const hit = await p.eval(`(() => { const s = Object.values(game.view().settlements ?? {}).find((x) => x.tile === ${tile}); return s ? s.id : null; })()`);
        if (hit !== null) key = `settlement:${hit}`;
      }
      if (key) await this.select(key, tile);
      else {
        // A settlement's key: whichever the click selects there that offers Raise.
        for (let n = 0; n < 8 && !(await p.panel())?.buttons?.some((b) => b.label.startsWith('Raise')); n++) await p.click(tile);
      }
      const r = await p.stepper('Raise…', { n: s.raise, option: 'warriors', go: true });
      if (r.missing || r.disabled || !r.go) throw new Fail(`the page offers no Raise of ${s.raise}: ${JSON.stringify(r)}`);
      await p.eval(FRAMES);
      const why = await this.refusal();
      if (why) throw new Fail(`the page refused the raise: ${why}`);
      if (s.as) {
        const added = Object.values((await this.view()).units).find((u) => !before.has(u.id) && u.civ === this.lead && u.kind === 'camp');
        if (!added) throw new Fail('the raise made no army');
        this.units[s.as] = added.id;
      }
      return;
    }
    if ('claim' in s) {
      await this.select(`civ:${this.lead}`, await p.eval(`game.view().civs[${this.lead}].capital`));
      await p.button('Claim');
      for (const m of s.claim) {
        await p.click(this.mark(m));
        await p.eval(FRAMES);
      }
      await p.key('Escape');
      const claim = await p.eval(`game.view().civs[${this.lead}].claim`);
      const missing = s.claim.filter((m) => !claim.includes(this.mark(m)));
      if (missing.length) throw new Fail(`the claim took no tile for ${missing.join(', ')}`);
      return;
    }
    if ('gift' in s) throw new Fail('a gift has no page check');
    if ('note' in s) return this.note(s.note);
    if ('shot' in s) return this.shot(s.shot);
    if ('expect' in s) return this.evaluate(s.expect);
    if ('end' in s) {
      for (let i = 0; i < s.end; i++) {
        await this.endTurn();
        if (s.each) await this.evaluate(s.each);
        if (s.until && (await this.silently(s.until)).every((x) => x.met)) break;
      }
      return;
    }
    throw new Fail(`unknown step ${JSON.stringify(s)}`);
  }

  async endTurn() {
    const p = this.page;
    if (this.screen === 'tests') {
      const was = await p.eval(`document.getElementById('tests-turn').textContent`);
      await p.press('#tests-step');
      await p.until(`document.getElementById('tests-turn').textContent !== ${JSON.stringify(was)}`, 30_000);
      await this.pageErrors();
      return;
    }
    const turn = (await p.data()).turn;
    const top = await this.feedTop();
    await p.button('End turn');
    await p.until(`document.body.dataset.turn !== ${JSON.stringify(turn)} || document.body.dataset.screen !== 'play'`, 30_000);
    await p.eval(FRAMES);
    await p.until('!game.map.anim', 10_000).catch(() => {});
    const d = await p.data();
    if (d.screen !== 'play') throw new Fail(`ending the turn left the play screen for the ${d.screen} screen`);
    const why = await this.refusal();
    if (why) throw new Fail(`the page refused End turn: ${why}`);
    await this.pageErrors();
    this.fresh = (await this.feedItems()).filter((f) => f.id > top);
  }

  async note(name) {
    const v = await this.view();
    const bar = barShares(await this.page.eval(`[...document.querySelectorAll('#chips .chip')].map((c) => c.textContent)`));
    const people = {};
    for (const ref of [...Object.keys(this.clanIds)]) {
      const c = v.clans[this.clanIds[ref]];
      if (c) people[ref] = c.people;
    }
    const total = Object.values(v.clans).reduce((s, c) => s + c.people, 0) + Object.values(v.units).reduce((s, u) => s + u.people, 0);
    this.notes[name] = {
      standing: Object.fromEntries(Object.values(v.civs).map((c) => [c.name, c.standing])),
      bar,
      people,
      total,
    };
  }

  async shot(spec) {
    if (spec && typeof spec === 'object' && spec.clan) {
      const c = await this.clan(spec.clan);
      await this.select(`clan:${c.id}`, c.home);
    }
    mkdirSync(join(this.outDir, 'shots'), { recursive: true });
    await this.page.shot(join(this.outDir, 'shots', `${this.id}.png`), 0.75);
    this.shotTaken = true;
  }

  async silently(expects) {
    return Promise.all(expects.map((e) => this.one(e)));
  }
  async evaluate(expects) {
    for (const e of expects) this.expects.push(await this.one(e));
  }
  async one(e) {
    try {
      return await this.expect(e);
    } catch (err) {
      return { met: false, looked: JSON.stringify(e), found: String(err.message) };
    }
  }

  async expect(e) {
    const p = this.page;
    if ('tests' in e) return this.testsListed();
    if ('unit' in e) {
      const u = await p.eval(`game.view().units[${this.unit(e.unit)}]`);
      const want = this.mark(e.at);
      return { met: u?.tile === want, looked: `unit ${e.unit} stands on ${e.at} (tile ${want})`, found: u ? `it stands on tile ${u.tile}` : 'the unit is gone' };
    }
    if ('feed' in e) {
      const c = await this.clan(e.feed.clan);
      const hits = feedNames(this.fresh, c.id, e.feed.civ);
      return {
        met: hits.length > 0,
        looked: `a feed item since the last end naming clan ${c.id} (${e.feed.clan}) and ${e.feed.civ}`,
        found: hits.length ? hits[0].text : `${this.fresh.length} new feed items, none names both`,
      };
    }
    if ('standing' in e) return this.standing(e);
    if ('clan' in e) return this.clanFact(e);
    throw new Fail(`an expect with no clan, unit, feed, standing or tests: ${JSON.stringify(e)}`);
  }

  async clanFact(e) {
    const p = this.page;
    const c = await this.clan(e.clan);
    const subject = `the clan ${e.clan} (id ${c.id})`;
    const where = e.in ?? 'panel';
    if (where === 'inspect') {
      const i = await p.eval(`game.inspect('#${c.id}')`);
      if ('civ' in e) {
        const want = e.civ === null ? null : this.civ(e.civ);
        const hits = findField(i, 'civ').filter((h) => h.path === 'civ' || h.path === 'state.civ');
        const met = hits.length > 0 && hits.every((h) => h.value === want);
        return { met, looked: `${subject}'s inspect gives civ ${e.civ === null ? 'null' : `${e.civ} (${want})`}`, found: hits.map((h) => `${h.path} = ${h.value}`).join(', ') || 'no civ field' };
      }
      let value = e.holds;
      if (value && typeof value === 'object' && 'civ' in value) value = this.civ(value.civ);
      const f = { in: 'inspect' };
      if (value !== undefined) f.value = value;
      if ('field' in e) f.field = e.field;
      if (value !== undefined && !('field' in e)) {
        // a field other than the civ's own (and the land's) holds it: the civ that freed it, say
        const paths = findValue(i, value).filter((q) => !/(^|\.)(civ|landCiv)$/.test(q) && !/\.leaning/.test(q));
        return { met: paths.length > 0, looked: `a field of ${subject}'s inspect other than civ holds ${JSON.stringify(e.holds)} (${value})`, found: paths.length ? paths.slice(0, 5).join(', ') : 'no other field holds it' };
      }
      return fact(f, { inspect: i }, subject);
    }
    if (this.screen === 'tests') {
      if (!('civ' in e)) throw new Fail('the Tests screen has no panel to read');
      const civ = c.civ;
      const want = e.civ === null ? null : this.civ(e.civ);
      return { met: civ === want, looked: `${subject} on the Tests screen's map belongs to ${e.civ ?? 'no civ'}`, found: `its civ is ${civ === null ? 'none' : (this.civNames.find((n) => this.civIds[n] === civ) ?? civ)}` };
    }
    await this.select(`clan:${c.id}`, c.home);
    const panel = await p.panel();
    if (!panel) return { met: false, looked: `${subject}'s panel`, found: 'no panel is up' };
    if ('civ' in e) {
      const pc = panelCiv(panel, this.civNames);
      const want = e.civ;
      const met = want === null ? pc.named.length === 0 && pc.unaligned : pc.named.length === 1 && pc.named[0] === want;
      return {
        met,
        looked: `${subject}'s panel names ${want === null ? 'no civ (unaligned)' : want} in ${pc.from}`,
        found: `${pc.from}: "${pc.text.slice(0, 80)}" names ${pc.named.join(', ') || 'no civ'}${pc.unaligned ? ', unaligned' : ''}`,
      };
    }
    if ('turnBeside' in e) {
      const syn = this.bench.synonyms?.['one more turn'] ?? [];
      const met = turnBeside(panel.text, e.turnBeside, syn);
      return { met, looked: `${subject}'s panel has "turn" (or ${syn.map((s) => `"${s}"`).join(', ')}) beside ${e.turnBeside}`, found: met ? 'it does' : `the panel reads: ${panel.text.slice(0, 160)}` };
    }
    const f = { in: 'panel' };
    if ('words' in e) f.words = e.words;
    if ('holds' in e) f.value = e.holds;
    return fact(f, { panel: panel.text }, subject);
  }

  async standing(e) {
    const names = [e.change, e.beyond, e.atMost].filter(Boolean).flat();
    for (const n of names) if (!this.notes[n]) throw new Fail(`no note ${n}`);
    const civ = e.standing;
    const d = (pair) => this.notes[pair[1]].standing[civ] - this.notes[pair[0]].standing[civ];
    const bars = names.map((n) => this.notes[n]).every((x) => Math.abs((x.bar[civ] ?? NaN) - x.standing[civ]) < 0.0011);
    const barFound = bars ? 'the bar reads what the game holds, to 0.001' : 'the bar differs from the game by more than 0.001';
    if (e.atMost) {
      const change = d(e.change);
      const turn = d(e.atMost);
      return {
        met: bars && Math.abs(change) <= Math.abs(turn) + 0.001,
        looked: `${civ}'s Standing moves by no more than the turn's change with no raise (${e.change.join('→')} against ${e.atMost.join('→')})`,
        found: `moved ${change.toFixed(4)}, the turn moves it ${turn.toFixed(4)}; ${barFound}`,
      };
    }
    const win = d(e.change);
    const turn = d(e.beyond);
    const after = this.notes[e.change[1]];
    const ref = e.is.clan;
    const share = after.people[ref] / after.total;
    const rise = win - turn;
    return {
      met: bars && Math.abs(rise - share) <= (e.to ?? 0.001),
      looked: `${civ}'s Standing rises at the win by ${ref}'s share of all people, to ${e.to ?? 0.001}, beyond what the turn does alone`,
      found: `rose ${win.toFixed(4)} with the win, ${turn.toFixed(4)} without: ${rise.toFixed(4)} against the clan's share ${share.toFixed(4)}; ${barFound}`,
    };
  }

  /** The Tests screen lists every stage test the base doesn't. */
  async testsListed() {
    await this.page.goto('?tests');
    await this.page.until("document.body.dataset.screen === 'tests'");
    const names = await this.page.eval('game.tests().map((t) => t.name)');
    const rows = await this.page.eval(`[...document.querySelectorAll('#tests-rows .test-row')].map((b) => b.dataset.test)`);
    const fresh = names.filter((n) => !(this.bench.baseTests ?? []).includes(n));
    const missing = fresh.filter((n) => !rows.includes(n));
    return {
      met: fresh.length > 0 && missing.length === 0,
      looked: `the Tests screen's rows include every stage test the base doesn't list (not in the base's ${(this.bench.baseTests ?? []).length})`,
      found: fresh.length === 0 ? 'no new stage tests' : missing.length ? `rows lack ${missing.join(', ')}` : `rows list ${fresh.join(', ')}`,
    };
  }
}

/** Runs one page check on a build's page: `{id, line, group, met, looked, found, error?, shot}`. */
export async function runPageCheck(open, benchDir, check, bench, outDir) {
  const out = { id: check.id, line: check.line, group: check.group ?? check.id };
  let page;
  let run;
  const finish = (error) => {
    out.met = !error && run.expects.length > 0 && run.expects.every((e) => e.met);
    const squash = (xs) => [...new Set(xs)].join('; ');
    out.looked = squash(run.expects.map((e) => e.looked));
    out.found = squash(run.expects.map((e) => `${e.met ? 'ok' : 'not'}: ${e.found}`));
    if (error) {
      out.error = error;
      out.found += `${out.found ? '; ' : ''}stopped: ${error}`;
    }
    if (run.shotTaken) out.shot = `shots/${check.id}.png`;
    return out;
  };
  try {
    page = await open('');
    run = new PageRun(page, bench, benchDir, outDir, check.id);
  } catch (err) {
    run = { expects: [], shotTaken: false };
    return finish(`the page didn't open: ${err.message}`);
  }
  try {
    if (check.position) await run.stage(check.position);
    for (const s of check.do ?? []) await run.do(s);
    await run.evaluate(check.expect ?? []);
    await run.pageErrors();
    if (check.shot !== false && !run.shotTaken) await run.shot(check.shot ?? {});
    return finish();
  } catch (err) {
    try {
      if (!run.shotTaken) await run.shot(false);
    } catch {
      // no picture of a broken page
    }
    return finish(String(err.message ?? err));
  } finally {
    await page.close().catch(() => {});
  }
}

/** Runs a benchmark's page checks on the build at `engineDir`; `{results, lines, groups}`. `only` lists check ids. */
export async function runPage(engineDir, benchDir, outDir, only = null) {
  const { open } = await import(pathToFileURL(path(engineDir, 'www', 'play.mjs')).href);
  const rules = readJson(join(benchDir, 'rules.json'));
  const bench = readJson(join(benchDir, 'bench.json'));
  const results = [];
  for (const c of rules.filter((c) => c.kind === 'page' && (!only || only.includes(c.id)))) {
    results.push(await runPageCheck(open, benchDir, c, bench, outDir));
  }
  return { results, lines: lineVerdicts(results), groups: groupVerdicts(results) };
}

/** A rubric item's verdict over the checks that share its `group`: met when every check is. */
export function groupVerdicts(results) {
  const g = {};
  for (const r of results) (g[r.group ?? r.id] ??= []).push(r);
  return Object.fromEntries(Object.entries(g).map(([k, rs]) => [k, { met: rs.every((r) => r.met), checks: rs.map((r) => r.id) }]));
}

