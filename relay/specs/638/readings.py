"""#638 build-5 readings. python3 -I relay/specs/638/readings.py  (needs engine/target/release/sansfiat).

Reads sweep-base.json.gz and sweep-piece.json.gz beside it, runs the seven retro maps all on the AI,
200 turns past the pick, and prints markdown to stdout (readings.md is this output with the verdicts on top)."""
import collections, gzip, json, os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
BIN = os.path.join(HERE, '..', '..', '..', 'engine', 'target', 'release', 'sansfiat')
MAPS = [('small', 2), ('small', 3), ('small', 6), ('small', 9), ('medium', 8), ('medium', 9), ('large', 8)]
# base.md: Standing at the pick on the base (share, %), by civ rank in id order.
BASE_PICK = {('small', 2): [21.5, 21.2, 8.4], ('small', 3): [13.7, 6.4, 5.4], ('small', 6): [11.5, 9.6, 10.0],
             ('small', 9): [9.9, 6.3, 13.6], ('medium', 8): [5.9, 3.8, 4.2], ('medium', 9): [7.6, 5.1, 5.1],
             ('large', 8): [2.6, 4.3, 2.6]}
# base.md: joins by gift / trade and by land per map (the rough cut after the first join).
BASE_MOTION = {('small', 2): (30, 8, 1, 1), ('small', 3): (54, 3, 0, 0), ('small', 6): (28, 4, 0, 6),
               ('small', 9): (45, 1, 5, 0), ('medium', 8): (19, 0, 0, 0), ('medium', 9): (35, 0, 1, 0),
               ('large', 8): (41, 2, 0, 2)}
M5_REACH = {('small', 2): (89.5, 33.8), ('small', 6): (51.7, 26.7), ('medium', 8): (51.9, 16.3)}


def sh(*a, **k):
    return subprocess.run(list(a), capture_output=True, text=True, **k).stdout


def cli(*a):
    return sh(BIN, *a)


def load(name):
    with gzip.open(os.path.join(HERE, name), 'rt') as f:
        return json.load(f)


def steps(a, b):
    dq, dr = a['q'] - b['q'], a['r'] - b['r']
    return max(abs(dq), abs(dr), abs(dq + dr))


def pct(x):
    return f'{100 * x:.1f}%'


def out(s=''):
    print(s)


def sweep_part():
    base, piece = load('sweep-base.json.gz'), load('sweep-piece.json.gz')
    out('## The led table: 21 games (sweep --judge, 200 turns past the pick)')
    out()
    out('Standing and rank at +200 of the led civ: Reach (the script holding 4 warriors on the capital, then the Reach line),')
    out('AI-led (the planner plays the led civ), idle (no orders), unled (the civ on the AI, no lead). The base has no Reach column.')
    out()
    out('| map | civ | Reach | AI-led | idle | unled | Reach won / freed / freed-from (army) |')
    out('|---|---|---|---|---|---|---|')
    for m in piece['maps']:
        names = {c['id']: i + 1 for i, c in enumerate(m['standing']['civs'])}
        for g in m['led']:
            r, a, i, u = g['reach'], g['auto'], g['idle'], g['unled']
            f = lambda x: f"{pct(x['standing'])} #{x['rank']}"
            mo = r['motion']
            out(f"| {m['size']} {m['seed']} | {names[g['civ']]} ({g['civ']}) | {f(r)} | {f(a)} | {f(i)} | {pct(u[0])} #{u[1]} | {mo['won_by_army']} / {mo['freed']} / {mo['freed_from']} |")
    out()
    tp, tb = piece['total'], base['total']
    led_p, led_b = tp['led'], tb['led']
    out('## Totals, piece beside the base (judge --compare, A = base, B = piece)')
    out()
    out('| total | base | piece |')
    out('|---|---|---|')
    rows = [
        ('doubt: lead changes', tb['doubt']['lead_changes'], tp['doubt']['lead_changes']),
        ('doubt: maps with a lead change', tb['doubt']['maps_with_lead_change'], tp['doubt']['maps_with_lead_change']),
        ('doubt: spread at +200', f"{tb['doubt']['spread_200']:.4f}", f"{tp['doubt']['spread_200']:.4f}"),
        ('doubt: swings', tb['doubt']['swings'], tp['doubt']['swings']),
        ('ends: early (of 7)', tb['end']['early'], tp['end']['early']),
        ('ends: capitals fallen', tb['end']['capitals_fallen'], tp['end']['capitals_fallen']),
        ('ends: mean turns', f"{tb['end']['turns_mean']:.1f}", f"{tp['end']['turns_mean']:.1f}"),
        ('standing: top at +200', f"{tb['standing']['top_200']:.4f}", f"{tp['standing']['top_200']:.4f}"),
        ('standing: aligned at +200', f"{tb['standing']['aligned_200']:.4f}", f"{tp['standing']['aligned_200']:.4f}"),
        ('led: AI-led Standing (mean)', pct(led_b['standing']), pct(led_p['standing'])),
        ('led: idle Standing (mean)', pct(led_b['idle_standing']), pct(led_p['idle_standing'])),
        ('led: AI-led over idle', pct(led_b['over_idle']), pct(led_p['over_idle'])),
        ('led: AI-led ahead of idle (of 21)', led_b['ahead_of_idle'], led_p['ahead_of_idle']),
        ('led: AI-led fell / early', f"{led_b['fell']} / {led_b['early']}", f"{led_p['fell']} / {led_p['early']}"),
        ('led: idle fell', led_b['idle_fell'], led_p['idle_fell']),
        ('led: Reach Standing (mean)', '-', pct(led_p['reach_standing'])),
        ('led: Reach over AI-led', '-', pct(led_p['reach_over_auto'])),
        ('led: Reach ahead of AI-led (of 21)', '-', led_p['ahead_of_auto']),
        ('led: Reach fell / early', '-', f"{led_p['reach_fell']} / {led_p['reach_early']}"),
        ('armies: camps lost', tb['armies']['camps_lost'], tp['armies']['camps_lost']),
        ('armies: warriors starved', tb['armies']['warriors_starved'], tp['armies']['warriors_starved']),
        ('economy: largest army', f"{tb['economy']['largest_army']:.1f}", f"{tp['economy']['largest_army']:.1f}"),
    ]
    for r in rows:
        out(f'| {r[0]} | {r[1]} | {r[2]} |')
    out()
    out('## Health')
    out()
    out('| | base | piece |')
    out('|---|---|---|')
    for k in ('pregame_by_centres', 'panics', 'digest_mismatches'):
        out(f"| {k} | {tb['health'][k]} | {tp['health'][k]} |")
    out(f"| panics list | {len(base['panics'])} | {len(piece['panics'])} |")
    out()
    out('## The m5 Reach figures beside this piece (led civ 1, Reach Standing vs the AI-led / AI-run control)')
    out()
    out('| map | m5 Reach | m5 AI | piece Reach (civ 1) | piece AI-led (civ 1) | piece unled (civ 1) |')
    out('|---|---|---|---|---|---|')
    for m in piece['maps']:
        key = (m['size'], m['seed'])
        g = m['led'][0]
        m5 = M5_REACH.get(key)
        out(f"| {m['size']} {m['seed']} | {f'{m5[0]}%' if m5 else '-'} | {f'{m5[1]}%' if m5 else '-'} | {pct(g['reach']['standing'])} | {pct(g['auto']['standing'])} | {pct(g['unled'][0])} |")
    out()
    out('## Clan motion per map (the sweep, all civs on the AI, 200 turns past the pick)')
    out()
    out('Base: `base.md` (the claim: joined/left by land, gift / trade). Piece: `motion` of the sweep JSON, and the led civ\'s clan')
    out('motion summed over the three civs of each map (army-run: won by army / freed / freed from / gift / trade).')
    out()
    out('| map | base: land joins / left | base: gift / trade | piece: joined / left | piece: land joins | piece: gift / trade (events, below) | AI-led: army / freed / freed-from | Reach: army / freed / freed-from |')
    out('|---|---|---|---|---|---|---|---|')
    for m in piece['maps']:
        key = (m['size'], m['seed'])
        b = BASE_MOTION[key]
        mo = m['motion']
        a = collections.Counter()
        r = collections.Counter()
        for g in m['led']:
            for k, v in g['auto']['motion'].items():
                a[k] += v
            for k, v in g['reach']['motion'].items():
                r[k] += v
        out(f"| {m['size']} {m['seed']} | {b[0]} / {b[1]} | {b[2]} / {b[3]} | {mo['clans_joined']} / {mo['clans_left']} | {mo['land_joins']} | see D4 | {a['won_by_army']} / {a['freed']} / {a['freed_from']} | {r['won_by_army']} / {r['freed']} / {r['freed_from']} |")
    out()
    out(f"Sweep totals, base then piece: clans changed {tb['motion']['clans_changed']} -> {tp['motion']['clans_changed']}, clans joined {tb['motion']['clans_joined']} -> {tp['motion']['clans_joined']}, land joins {tb['motion']['land_joins']} -> {tp['motion']['land_joins']}, claims taken {tb['motion']['claim_taken']} -> {tp['motion']['claim_taken']}.")
    out(f"(The sweep's `land_joins` is its own count of joins that followed a land change; the clans' `by` field in the events is the cause: see AC4.)")
    out(f"Led-civ clan motion, all 21 games: AI-led {led_p['motion']}, Reach {led_p['reach_motion']}, idle {led_p['idle_motion']}.")
    out()


def events(size, seed, pick):
    raw = cli('run', '--seed', str(seed), '--size', size, '--turns', str(pick + 200), '--events-json')
    return json.loads(raw)['events']


def pick_standing(size, seed):
    with tempfile.TemporaryDirectory() as d:
        txt = sh(BIN, 'play', '--game', os.path.join(d, 'g.json'), '--seed', str(seed), '--size', size, '--civ', '1', stdin=subprocess.DEVNULL)
    return [float(m.group(1)) for m in re.finditer(r'civ \d+ \w+ ([\d.]+)%', txt)]


_units = {}


def units_at(size, seed, turn):
    k = (size, seed, turn)
    if k not in _units:
        try:
            _units[k] = json.loads(cli('inspect', '--seed', str(seed), '--size', size, '--turn', str(turn), '--list', 'units'))['rows']
        except Exception:
            _units[k] = []
    return _units[k]


def events_part():
    out('## Support from the events (seven retro maps, all on the AI, 200 turns past the pick)')
    out()
    all_ev = {}
    picks = {(m['size'], m['seed']): m['pick'] for m in load('sweep-piece.json.gz')['maps']}
    for size, seed in MAPS:
        all_ev[(size, seed)] = events(size, seed, picks[(size, seed)])

    out('### AC1, AC2: joined by army, freed, and who took each freed clan next')
    out()
    out('| map | joined by army (per civ) | freed (per civ, the civ that freed) | freed clans taken next by the freer / by another by army / by gift or trade / left unaligned at +200 | median turns to the next owner |')
    out('|---|---|---|---|---|')
    tot = collections.Counter()
    for (size, seed), ev in all_ev.items():
        pick = picks[(size, seed)]
        ev = [e for e in ev if e['turn'] > pick]
        j = collections.Counter(e['civ'] for e in ev if e['kind'] == 'clanJoined' and e.get('by') == 'army')
        fr = collections.Counter(e['civ'] for e in ev if e['kind'] == 'clanFreed')
        nxt = collections.Counter()
        gaps = []
        for f in (e for e in ev if e['kind'] == 'clanFreed'):
            after = [e for e in ev if e['clan'] == f['clan'] and e['turn'] > f['turn'] and e['kind'] in ('clanJoined', 'clanLeft')]
            if not after:
                nxt['unaligned'] += 1
                continue
            a = after[0]
            gaps.append(a['turn'] - f['turn'])
            if a['kind'] == 'clanJoined' and a.get('by') == 'army':
                nxt['freer' if a['civ'] == f['civ'] else 'other army'] += 1
            else:
                nxt['gift/trade'] += 1
        gaps.sort()
        med = gaps[len(gaps) // 2] if gaps else '-'
        out(f"| {size} {seed} | {dict(sorted(j.items()))} (total {sum(j.values())}) | {dict(sorted(fr.items()))} (total {sum(fr.values())}) | {nxt['freer']} / {nxt['other army']} / {nxt['gift/trade']} / {nxt['unaligned']} | {med} |")
        for k, v in nxt.items():
            tot[k] += v
        tot['joined'] += sum(j.values())
        tot['freed'] += sum(fr.values())
    out()
    out(f"All seven: joined by army {tot['joined']}, freed {tot['freed']}; after a freeing: the freer took it next {tot['freer']}, another civ by army {tot['other army']}, gift or trade {tot['gift/trade']}, still unaligned at the end {tot['unaligned']}.")
    out()

    out('### AC4, D2: every join and leave after the pick, by cause')
    out()
    out('| map | joined: army / gift / trade / land / other | left: army / gift / trade / land / other | freed | base joined by land / left by land |')
    out('|---|---|---|---|---|')
    gift_trade = {}
    for (size, seed), ev in all_ev.items():
        pick = picks[(size, seed)]
        ev = [e for e in ev if e['turn'] > pick]
        jc = collections.Counter(e.get('by') for e in ev if e['kind'] == 'clanJoined')
        lc = collections.Counter(e.get('by') for e in ev if e['kind'] == 'clanLeft')
        fmt = lambda c: ' / '.join(str(c[k]) for k in ('army', 'gift', 'trade', 'land')) + f" / {sum(v for k, v in c.items() if k not in ('army', 'gift', 'trade', 'land'))}"
        fr = sum(1 for e in ev if e['kind'] == 'clanFreed')
        b = BASE_MOTION[(size, seed)]
        out(f"| {size} {seed} | {fmt(jc)} | {fmt(lc)} | {fr} | {b[0]} / {b[1]} |")
        gift_trade[(size, seed)] = (jc['gift'], jc['trade'])
    out()

    out('### AC6, D5: Standing at the pick (`play --civ 1`, % share, largest first) against `base.md`')
    out()
    out('| map | piece | base | same |')
    out('|---|---|---|---|')
    for size, seed in MAPS:
        s = pick_standing(size, seed)
        b = BASE_PICK[(size, seed)]
        same = sorted(round(x, 1) for x in s) == sorted(b)
        out(f"| {size} {seed} | {sorted(s, reverse=True)} | {sorted(b, reverse=True)} | {'yes' if same else 'NO'} |")
    out()

    out('### D3: each ClaimTaken over a clan\'s home, and that clan\'s civ the turn after')
    out()
    out('A `claimTaken` event has the tile taken. For each clan whose home is that tile at the time (from `inspect --list clans`), its civ at the')
    out('turn before and the turn after the claim is taken (`inspect --turn`).')
    out()
    out('| map | claims taken after the pick | over a clan home | civ unchanged | changed (and why) |')
    out('|---|---|---|---|---|')
    d3_detail = []
    for (size, seed), ev in all_ev.items():
        pick = picks[(size, seed)]
        taken = [e for e in ev if e['kind'] == 'claimTaken' and e['turn'] > pick]
        over = same = 0
        diff = []
        for e in taken:
            t = e['turn']
            for cid, home in clans_at(size, seed, t - 1).items():
                if home != e['tile']:
                    continue
                a, b = clan_civ(size, seed, t - 1, cid), clan_civ(size, seed, t, cid)
                if a == '?' or b == '?':
                    continue
                over += 1
                if a == b:
                    same += 1
                else:
                    diff.append((t, cid, a, b))
        d3_detail.append((size, seed, diff))
        out(f"| {size} {seed} | {len(taken)} | {over} | {same} | {len(diff)} {diff[:4] if diff else ''} |")
    out()
    out('Each change is checked against that clan\'s ClanJoined / ClanFreed / ClanLeft events on the same two turns (an inspect at turn N shows the world after the events of turn N-1, so a change at t pairs with an event at t-1 or t); a change with no such event would be the claim:')
    out()
    for size, seed, diff in d3_detail:
        for t, cid, a, b in diff:
            es = [e['kind'] + ':' + str(e.get('by')) for e in all_ev[(size, seed)] if t - 1 <= e['turn'] <= t and e.get('clan') == cid and e['kind'] in ('clanJoined', 'clanLeft', 'clanFreed')]
            out(f'  {size} {seed} turn {t} clan {cid}: civ {a} -> {b}; events on turns {t - 1}-{t}: {es}')
    out()

    out('### D4: joins by gift and trade after the pick, per map, beside the base\'s')
    out()
    out('| map | piece gift / trade | base gift / trade |')
    out('|---|---|---|')
    for (size, seed), (g, t) in gift_trade.items():
        b = BASE_MOTION[(size, seed)]
        out(f"| {size} {seed} | {g} / {t} | {b[2]} / {b[3]} |")
    out()
    freed_join = collections.Counter()
    for (size, seed), ev in all_ev.items():
        pick = picks[(size, seed)]
        freed = {}
        for e in ev:
            if e['turn'] <= pick:
                continue
            if e['kind'] == 'clanFreed':
                freed[e['clan']] = e
            elif e['kind'] == 'clanJoined' and e['clan'] in freed and e.get('by') in ('gift', 'trade'):
                freed_join['freed clan then joined by ' + e['by']] += 1
                freed_join['of them back to its old owner'] += e['civ'] == freed[e['clan']]['other']
    out(f'A freed clan that then joined by gift or trade, all seven maps: {dict(freed_join)}.')
    out()

    out('### D6: each ClanFreed of an AI civ\'s clan: did its civ answer within 5 turns, and had it an army within 5 steps')
    out()
    out('"Freed from X" is the event\'s `other`. Answered: X\'s army stood on the clan\'s home on any of the next 5 turns (units list), or X got the clan back')
    out('(ClanJoined for X) within 5 turns. Near: X had a camp within 5 steps of the home at the freeing turn.')
    out()
    out('| map | freed from an AI civ | X had an army within 5 steps | of those, answered (stood on it / won it back) | no army near, answered anyway | far or unarmed, unanswered |')
    out('|---|---|---|---|---|---|')
    tt = collections.Counter()
    for (size, seed), ev in all_ev.items():
        pick = picks[(size, seed)]
        c = collections.Counter()
        for f in (e for e in ev if e['kind'] == 'clanFreed' and e['turn'] > pick and e['other'] is not None):
            x = f['other']
            tile = tile_xy(size, seed, f['tile'])
            near = any(u['civ'] == x and u['kind'] == 'camp' and steps(u['at'], tile) <= 5 for u in units_at(size, seed, f['turn']))
            won_back = any(e['kind'] == 'clanJoined' and e['clan'] == f['clan'] and e['civ'] == x and f['turn'] < e['turn'] <= f['turn'] + 5 for e in ev)
            stood = any(u['civ'] == x and u['kind'] == 'camp' and u['at']['tile'] == f['tile'] for t in range(f['turn'], f['turn'] + 6) for u in units_at(size, seed, t))
            ans = won_back or stood
            c['n'] += 1
            c['near'] += near
            c['near_ans'] += near and ans
            c['far_ans'] += (not near) and ans
            c['far_un'] += (not near) and not ans
        out(f"| {size} {seed} | {c['n']} | {c['near']} | {c['near_ans']} | {c['far_ans']} | {c['far_un']} |")
        for k, v in c.items():
            tt[k] += v
    out()
    out(f"All seven: {tt['n']} freed from an AI civ; X had an army within 5 steps for {tt['near']}; answered with one near {tt['near_ans']}; answered with none near {tt['far_ans']}; no army near and not answered {tt['far_un']}. (Near but unanswered: {tt['near'] - tt['near_ans']}.)")
    out()


_clans = {}


def clans_at(size, seed, turn):
    k = (size, seed, turn)
    if k not in _clans:
        try:
            rows = json.loads(cli('inspect', '--seed', str(seed), '--size', size, '--turn', str(turn), '--list', 'clans'))['rows']
            _clans[k] = {r['id']: r['at']['tile'] for r in rows}
        except Exception:
            _clans[k] = {}
    return _clans[k]


def clan_civ(size, seed, turn, cid):
    try:
        return json.loads(cli('inspect', '--seed', str(seed), '--size', size, '--turn', str(turn), f'#{cid}'))['state']['civ']
    except Exception:
        return '?'


_tiles = {}


def tile_xy(size, seed, tile):
    k = (size, seed)
    if k not in _tiles:
        _tiles[k] = {}
    if tile not in _tiles[k]:
        d = json.loads(cli('inspect', '--seed', str(seed), '--size', size, '--turn', '0', '--tile', str(tile)))
        _tiles[k][tile] = d['at']
    return _tiles[k][tile]


def reasons_part():
    out('### D6: the AI armies\' latest reason, every 20 turns past the pick (small 2, medium 8)')
    out()
    picks = {(m['size'], m['seed']): m['pick'] for m in load('sweep-piece.json.gz')['maps']}
    for size, seed in (('small', 2), ('medium', 8)):
        pick = picks[(size, seed)]
        out(f'#### {size} {seed}')
        out()
        out('| turn | civ | army | people | at | latest reason |')
        out('|---|---|---|---|---|---|')
        for t in range(pick + 20, pick + 201, 20):
            for u in units_at(size, seed, t):
                if u['kind'] != 'camp':
                    continue
                try:
                    d = json.loads(cli('inspect', '--seed', str(seed), '--size', size, '--turn', str(t), f"#{u['id']}"))
                    notes = [x['text'] for x in d.get('notes', [])]
                    n = notes[0][:110] if notes else '(none)'
                    g = next((x for x in notes if re.match(r'(goes to (win|free) clan|defends clan|keeps its capital)', x)), '(none in its notes)')
                except Exception:
                    n = g = '?'
                out(f"| {t} | {u['civ']} | {u['id']} | {u['people']:.0f} | ({u['at']['q']}, {u['at']['r']}) | {n} | {g} |")
        out()


def goal_scan():
    out('### D6: how often an army\'s notes name a clan to win or defend (every 4th turn over the 200 turns, every army)')
    out()
    out('| map | army-turns sampled | notes `goes to win/free clan`, `defends clan`, `keeps its capital` (distinct, by army and turn) | first examples |')
    out('|---|---|---|---|')
    picks = {(m['size'], m['seed']): m['pick'] for m in load('sweep-piece.json.gz')['maps']}
    pat = re.compile(r'(goes to (win|free) clan|defends clan|keeps its capital)')
    for size, seed in (('small', 2), ('small', 6), ('medium', 8)):
        pick = picks[(size, seed)]
        found = {}
        sampled = 0
        for t in range(pick + 2, pick + 201, 4):
            for u in units_at(size, seed, t):
                if u['kind'] != 'camp':
                    continue
                sampled += 1
                try:
                    d = json.loads(cli('inspect', '--seed', str(seed), '--size', size, '--turn', str(t), f"#{u['id']}"))
                except Exception:
                    continue
                for n in d.get('notes', []):
                    if pat.match(n['text']):
                        found[(u['id'], n['turn'], n['text'])] = 1
        ex = ' / '.join(f"{k[0]}@{k[1]}: {k[2][:70]}" for k in list(found)[:3])
        out(f"| {size} {seed} | {sampled} | {len(found)} | {ex or '-'} |")
    out()


if __name__ == '__main__':
    part = sys.argv[1] if len(sys.argv) > 1 else 'all'
    if part in ('all', 'sweep'):
        sweep_part()
    if part in ('all', 'events'):
        events_part()
    if part in ('all', 'reasons'):
        reasons_part()
    if part in ('all', 'goals'):
        goal_scan()
