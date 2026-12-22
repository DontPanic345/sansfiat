// A page held across shell calls, for a session that plays it as a player does. One command per call.
//
//   node www/play/live.mjs start [QUERY] [--dir D] [--size laptop|wide|phone]   # run in the background
//   node www/play/live.mjs CMD ARGS… [--dir D]                                   # one command; prints what the page shows
//
// `start` opens the page (QUERY defaults to "?size=small&seed=2&run=1"), writes its port to D/port (D defaults to
// /tmp/sansfiat-live) and stays up until `stop`. A Relay session starts it with run_in_background. Commands:
//   look | lead NAME|watch | click T | right T | drag T1 T2 | key NAME | button LABEL | tip T|SELECTOR
//   (a bar's chip is a button by its civ's name: `button NAME` selects that civ, as its chip does)
//   stepper LABEL N [OPTION] [go] | end [N] | shot NAME [SCALE] | save FILE | load FILE | stop
//   inspect T | where T | list KIND | ui [FILTER] | ring | press SELECTOR | select #ID
// A tile T is `q,r` as the panel and tooltip write it, a tile index (the text view's), `@x,y[,SCALE]` in a screenshot's
// pixels (SCALE is that shot's, 0.5 by default), or `#ID`, the tile a unit, clan, civ, market or settlement stands on.
// The queries print only their answer: `inspect T` the thing as JSON (as `sansfiat inspect` prints it; `#ID` the subject,
// else the tile), `where T` its tile and screen point, `list KIND` (units, clans, civs, markets, settlements) a line each,
// and `ui [FILTER]` what can be pressed now, a line each, its selector first; `press SELECTOR` clicks one with the pointer,
// and `ring` counts the drawn ring's
// tiles, `select #ID` clicks its tile until the stack there comes round to it. After each command it prints the turn, the Standing, the panel, the feed
// items new since the last command, an open alert and page errors; each command and its printout is a JSON line in
// D/live.lines.jsonl. `save` writes a file `sansfiat judge FILE` reads. Screenshots are PNGs in D.
import { createServer, request } from 'node:http';
import { appendFileSync, copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { open } from '../play.mjs';

const argv = process.argv.slice(2);
const take = (name) => {
  const i = argv.indexOf(name);
  return i >= 0 ? argv.splice(i, 2)[1] : null;
};
const dir = resolve(take('--dir') ?? '/tmp/sansfiat-live');
const size = take('--size') ?? 'laptop';
const [cmd, ...args] = argv;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

if (fileURLToPath(import.meta.url) !== resolve(process.argv[1])) process.exit(0);
if (cmd === 'start') await serve(args[0] ?? '?size=small&seed=2&run=1');
else if (cmd) await send(cmd, args);
else console.error('usage: live.mjs start [QUERY] | look | lead NAME | click T | … | stop (see the header)');

function send(command, rest) {
  const port = readFileSync(join(dir, 'port'), 'utf8').trim();
  // File names are the client's, so they are made absolute here.
  if (['save', 'load'].includes(command) && rest[0]) rest[0] = resolve(rest[0]);
  return new Promise((done) => {
    const req = request({ host: '127.0.0.1', port, method: 'POST' }, (res) => {
      let body = '';
      res.on('data', (d) => (body += d));
      res.on('end', () => {
        console.log(body);
        done();
      });
    });
    req.on('error', () => {
      console.error(`no live page on port ${port}: start it with "live.mjs start" (--dir ${dir})`);
      process.exitCode = 1;
      done();
    });
    req.end(JSON.stringify({ cmd: command, args: rest }));
  });
}

async function serve(query) {
  mkdirSync(dir, { recursive: true });
  const page = await open(query, { size });
  await page.download(dir);
  const lines = join(dir, 'live.lines.jsonl');
  let shotScale = 0.5;
  let lastFeed = await page.eval(`Math.max(0, ...[...document.querySelectorAll('#feed li')].map((l) => Number(l.dataset.id)))`);

  // A tile as the page writes it, an index, or a screenshot pixel, as an index.
  const tileOf = async (t) => {
    if (/^\d+$/.test(t)) return Number(t);
    if (/^#\d+$/.test(t)) return page.eval(`game.inspect(${JSON.stringify(t)}).at.tile`);
    let m = /^(-?\d+),\s*(-?\d+)$/.exec(t);
    if (m) {
      const i = await page.eval(`game.map.at(${m[1]}, ${m[2]})`);
      if (i == null || i < 0) throw new Error(`no tile (${m[1]}, ${m[2]})`);
      return i;
    }
    m = /^@(\d+),(\d+)(?:,([\d.]+))?$/.exec(t);
    if (m) {
      const s = Number(m[3] ?? shotScale);
      // A screenshot's pixel is the window's; the map reads its canvas's, below the top bar.
      const i = await page.eval(`(() => { const r = game.map.canvas.getBoundingClientRect(); return game.map.tileAt(${m[1] / s} - r.left, ${m[2] / s} - r.top); })()`);
      if (i == null || i < 0) throw new Error(`no tile at pixel ${m[1]},${m[2]}`);
      return i;
    }
    throw new Error(`a tile is q,r, an index or @x,y: "${t}"`);
  };

  // What a player sees.
  const show = async () => {
    const top = await page.eval(`(() => { const t = (id) => document.getElementById(id)?.textContent.trim();
      const s = document.body.dataset.screen;
      return { screen: s, turn: t('turn'), phase: t('phasetext'),
        chips: [...document.querySelectorAll('#chips .chip')].map((c) => c.textContent.replace(/\\s+/g, ' ').trim()),
        pick: document.getElementById('pick').hidden ? null : document.getElementById('pick').innerText.replace(/\\n+/g, ' | '),
        end: s === 'end' ? t('end-head') + ' ' + t('end-line') : null,
        error: t('error'), startError: s === 'start' ? t('start-error') : null,
        alerts: [...document.querySelectorAll('#alerts li')].map((l) => ({ id: l.dataset.id, text: l.textContent.trim() })),
        feed: [...document.querySelectorAll('#feed li')].map((l) => ({ id: Number(l.dataset.id), text: l.textContent.trim() })) }; })()`);
    const out = [];
    if (top.screen === 'start') out.push(`start screen${top.startError ? `: ${top.startError}` : ''}`);
    else {
      out.push(`turn ${top.turn} · ${top.phase}${top.chips.length ? ` · Standing: ${top.chips.join('; ')}` : ''}`);
      if (top.pick) out.push(`pick: ${top.pick}`);
    }
    if (top.end) out.push(`END: ${top.end}`);
    const p = top.screen === 'play' ? await page.panel() : null;
    if (p) {
      out.push(`panel: ${p.name} — ${p.doing ?? ''}`);
      for (const n of p.numbers) out.push(`  ${n.label} ${n.value}`);
      for (const l of p.lists) out.push(`  ${l.label}: ${l.rows.join('; ') || 'none'}`);
      for (const r of p.reasons) out.push(`  because ${r}`);
      if (p.buttons.length) out.push(`  buttons: ${p.buttons.map((b) => `[${b.label}${b.disabled ? ` — greyed${b.title ? `: ${b.title}` : ''}` : ''}${b.pressed === 'true' ? ' — on' : ''}]`).join(' ')}`);
      if (p.refused) out.push(`  refused: ${p.refused}`);
      if (p.hint) out.push(`  hint: ${p.hint}`);
    }
    if (top.error) out.push(`error line: ${top.error}`);
    const fresh = top.feed.filter((f) => f.id > lastFeed).sort((a, b) => a.id - b.id);
    if (fresh.length) lastFeed = Math.max(...fresh.map((f) => f.id));
    if (fresh.length) out.push(`feed (${fresh.length} new): ${fresh.slice(-14).map((f) => f.text).join(' | ')}`);
    for (const a of top.alerts) out.push(`ALERT: ${a.text}`);
    for (const e of page.errors().splice(0)) out.push(`PAGE ERROR: ${e}`);
    return out.join('\n');
  };

  // A target as `Sim.inspect` takes it: `#ID`, `q,r` or an index as they are, a screenshot pixel as its tile.
  const targetOf = async (t) => (t.startsWith('@') ? String(await tileOf(t)) : t);
  const at = (a) => `(${a.q}, ${a.r}) ${a.terrain}`;

  // The queries: they print their answer and not the view, and change nothing.
  const ask = {
    inspect: async ([t]) => JSON.stringify(await page.eval(`game.inspect(${JSON.stringify(await targetOf(t))})`), null, 2),
    where: async ([t]) => {
      const w = await page.eval(`game.where(${JSON.stringify(await targetOf(t))})`);
      return `${w.kind}${w.id != null ? ` ${w.id}` : ''} at tile ${w.tile} ${at(w)}: screen ${w.x},${w.y}${w.onScreen ? '' : ' (off the map: click centres it)'}`;
    },
    ring: async () => page.eval(`(() => { const r = game.map.ring; if (!r) return 'no ring drawn'; return 'the drawn ring: ' + [...r.shares.values()].filter((s) => s < 1).length + ' tiles'; })()`),
    list: async ([kind]) => {
      const rows = await page.eval(`game.list(${JSON.stringify(kind)})`);
      const more = (r) => Object.entries(r).filter(([k]) => k !== 'id' && k !== 'at').map(([k, v]) => `${k} ${typeof v === 'number' ? Math.round(v * 10) / 10 : v}`).join(', ');
      return rows.map((r) => `#${r.id} ${at(r.at)} ${more(r)}`).join('\n') || `no ${kind}`;
    },
    ui: async (words) => {
      const rows = await page.eval(`game.ui(${words.length ? JSON.stringify(words.join(' ')) : ''})`);
      const line = (r) => `${r.selector}  ${r.role} "${r.name}"${r.pressed != null ? (r.pressed ? ' on' : ' off') : ''}${r.checked != null ? (r.checked ? ' checked' : ' unchecked') : ''}${r.value != null ? ` = ${r.value}` : ''}${r.disabled ? ` greyed${r.why ? `: ${r.why}` : ''}` : ''}`;
      return rows.map(line).join('\n') || 'nothing to press';
    },
  };

  const alertIds = () => page.eval(`[...document.querySelectorAll('#alerts li')].map((l) => l.dataset.id)`);

  const run = {
    look: async () => {},
    lead: async ([name]) => {
      if (!name || name === 'watch') {
        await page.button('Watch');
        await page.until("document.body.dataset.phase === 'main'");
      } else {
        await page.button(`Lead ${name}`);
        await page.until("document.body.dataset.phase === 'main'");
      }
      await page.until('!game.map.anim');
      lastFeed = Math.max(0, ...(await page.eval(`[...document.querySelectorAll('#feed li')].map((l) => Number(l.dataset.id))`)));
    },
    click: async ([t]) => page.click(await tileOf(t)),
    press: async (words) => page.press(words.join(' ')),
    select: async ([t]) => {
      const v = await page.eval(`game.inspect(${JSON.stringify(t)})`);
      const kind = { camp: 'unit', scout: 'unit', market: 'festival' }[v.kind] ?? v.kind;
      if (v.id == null) throw new Error('select takes #ID; click selects a tile');
      const key = `${kind}:${v.id}`;
      for (let n = 0; n < 12; n++) {
        if ((await page.data()).selected === key) return;
        await page.click(v.at.tile);
      }
      throw new Error(`clicking tile ${v.at.tile} never came round to ${key}`);
    },
    right: async ([t]) => page.command(await tileOf(t)),
    drag: async ([a, b]) => page.drag(await tileOf(a), await tileOf(b)),
    key: async ([name]) => page.key(name),
    button: async (label) => {
      const t = label.join(' ');
      // A fold's heading (the legend's) is pressed as a button is.
      const fold = await page.eval(`(() => { const s = [...document.querySelectorAll('summary')].find((s) => s.offsetParent && s.textContent.trim().replace(/^[▶▼]\\s*/, '') === ${JSON.stringify(t)}); if (s) s.click(); return !!s; })()`);
      // A bar's chip is named by its civ, and a click on it selects the civ.
      const chip = fold ? false : await page.eval(`(() => { const c = [...document.querySelectorAll('#chips .chip')].find((c) => c.offsetParent && c.querySelector('b')?.textContent === ${JSON.stringify(t)}); if (c) c.click(); return !!c; })()`);
      if (!fold && !chip) await page.button(t);
    },
    stepper: async ([label, n = '1', ...rest]) => {
      const go = rest[rest.length - 1] === 'go';
      if (go) rest.pop();
      const r = await page.stepper(label, { n: Number(n), option: rest.join(' ') || null, go });
      return `stepper ${label}: ${JSON.stringify(r)}`;
    },
    tip: async (words) => {
      const t = words.join(' ');
      // A button's label or a panel number's reads its tooltip, as hovering it does; else a tile or a selector.
      const b = await page.eval(`(() => {
        const b = [...document.querySelectorAll('button')].find((b) => b.offsetParent && b.textContent.trim() === ${JSON.stringify(t)});
        const n = [...document.querySelectorAll('.num')].find((n) => n.firstElementChild?.textContent.trim() === ${JSON.stringify(t)});
        return (b ?? n)?.title ?? null;
      })()`);
      if (b != null) return `tooltip: ${b || 'none'}`;
      const target = /^[@\d-]/.test(t) ? await tileOf(t) : t;
      // The page's tooltip is lines in one box; a ' / ' keeps them apart in print.
      const text = await page.tip(target);
      const lines = await page.eval(`(() => { const t = document.getElementById('tip'); return t && !t.hidden ? t.innerText.split('\\n').filter(Boolean).join(' / ') : null; })()`);
      return `tooltip: ${lines ?? text ?? 'none'}`;
    },
    end: async ([n = '1']) => {
      const before = new Set(await alertIds());
      let done = 0;
      let why = 'done';
      for (; done < Number(n); done++) {
        await page.button('End turn');
        await sleep(30);
        const s = await page.eval(`({ screen: document.body.dataset.screen, error: document.getElementById('error').textContent, open: [...document.querySelectorAll('#alerts li')].map((l) => l.dataset.id) })`);
        if (s.screen !== 'play') {
          why = `the ${s.screen} screen`;
          done++;
          break;
        }
        if (s.error) {
          why = 'refused';
          break;
        }
        if (s.open.some((id) => !before.has(id))) {
          why = 'a new alert';
          done++;
          break;
        }
      }
      return `ended ${done} of ${n}: stopped for ${why === 'done' ? 'no reason: all done' : why}`;
    },
    shot: async ([name, scale = '0.5']) => {
      const file = join(dir, name.endsWith('.png') ? name : `${name}.png`);
      shotScale = Number(scale);
      await page.shot(file, shotScale);
      return `shot: ${file} (${shotScale} scale; @x,y reads this)`;
    },
    save: async ([file]) => {
      const before = new Set(readdirSync(dir));
      await page.eval(`document.getElementById('save').click()`);
      let got = null;
      for (let n = 0; n < 30 && !got; n++) {
        await sleep(100);
        got = readdirSync(dir).find((f) => !before.has(f) && /^sansfiat-.*\.json$/.test(f));
      }
      if (got) copyFileSync(join(dir, got), file);
      else writeFileSync(file, JSON.stringify(await page.eval('game.save()')));
      return `saved ${file}${got ? '' : ' (game.save(): the download did not land)'}`;
    },
    load: async ([file]) => {
      await page.goto('');
      await page.until("document.body.dataset.screen === 'start'");
      await page.file('#start-load', file);
      await page.until("document.body.dataset.screen === 'play'");
      await page.until('!game.map.anim');
      lastFeed = Math.max(0, ...(await page.eval(`[...document.querySelectorAll('#feed li')].map((l) => Number(l.dataset.id))`)));
      return `loaded ${file}`;
    },
  };

  let queue = Promise.resolve();
  const server = createServer((req, res) => {
    let body = '';
    req.on('data', (d) => (body += d));
    req.on('end', () => {
      queue = queue.then(async () => {
        const { cmd: c, args: a } = JSON.parse(body);
        let text;
        let stopping = false;
        try {
          if (c === 'stop') {
            text = 'stopped';
            stopping = true;
          } else if (ask[c]) text = await ask[c](a);
          else if (!run[c]) text = `unknown command "${c}"`;
          else {
            const said = await run[c](a);
            // The view eases after a click or a selection; what prints and the next pixel are read once it rests.
            await sleep(30);
            await page.until('!game.map.anim').catch(() => {});
            text = [said, await show()].filter(Boolean).join('\n');
          }
        } catch (e) {
          text = `FAILED: ${e.message}\n${await show().catch(() => '')}`;
        }
        appendFileSync(lines, `${JSON.stringify({ cmd: c, args: a, out: text })}\n`);
        res.end(text);
        if (stopping) {
          await page.close();
          server.close();
          process.exit(0);
        }
      });
    });
  });
  server.listen(0, '127.0.0.1', () => {
    writeFileSync(join(dir, 'port'), String(server.address().port));
    console.log(`live page up on port ${server.address().port}, dir ${dir}`);
  });
}
