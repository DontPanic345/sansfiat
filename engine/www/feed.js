// The event feed: newest first, "turn · text", an icon and colour by kind, a filter by kind.
// Events come from `Sim.events(from)`; the page keeps the cursor and hands each new batch to `add`.

const CAP = 300; // entries in the DOM
const KEEP = 6000; // entries in memory, for re-rendering after a filter change

export const KINDS = {
  clanDivided: { icon: '÷', color: '#8fd18f', label: 'Divisions' },
  clanStarving: { icon: '!', color: '#ff7b72', label: 'Starving' },
  clanMoved: { icon: '→', color: '#9ecbff', label: 'Moves' },
  clanFarming: { icon: '≡', color: '#d9c45a', label: 'Fields' },
  clanHerding: { icon: '∴', color: '#c99a6b', label: 'Herds' },
  clanSettled: { icon: '⌂', color: '#e0b34a', label: 'Settles' },
  clanGathers: { icon: '↺', color: '#b8a77a', label: 'Back to gathering' },
  clanMerged: { icon: '⇉', color: '#9ecbff', label: 'Merges' },
  peopleLeft: { icon: '⇢', color: '#ff9f6e', label: 'People leave clans' },
  marketFormed: { icon: '◉', color: '#ffd479', label: 'Markets formed' },
  marketFaded: { icon: '○', color: '#a8a8a8', label: 'Markets faded' },
  townFormed: { icon: '⌂', color: '#ffd479', label: 'Towns formed' },
  hearthTamed: { icon: '■', color: '#ffd400', label: 'Hearths' },
  centreFormed: { icon: '★', color: '#ffc800', label: 'Centres' },
  pregameEnded: { icon: '⚑', color: '#ffffff', label: 'End' },
  civFounded: { icon: '♜', color: '#ffffff', label: 'Civs' },
  campRaised: { icon: '+', color: '#8fd18f', label: 'Armies raised' },
  warriorsRaised: { icon: '+', color: '#8fd18f', label: 'Warriors raised' },
  warriorsDisbanded: { icon: '−', color: '#a8a8a8', label: 'Warriors disbanded' },
  campResupplied: { icon: '↻', color: '#8fd18f', label: 'Army resupplied' },
  campCutOff: { icon: '✂', color: '#ffb347', label: 'Army cut off' },
  campHungry: { icon: '!', color: '#ffb347', label: 'Army hungry' },
  warriorsStarved: { icon: '✕', color: '#ff7b72', label: 'Warriors starved' },
  campForaged: { icon: '·', color: '#c9b77a', label: 'Army foraged' },
  campPillaged: { icon: '✕', color: '#d64545', label: 'Army pillaged' },
  scoutRouteFound: { icon: '✓', color: '#7fd3ff', label: 'Scout route found' },
  scoutNoRoute: { icon: '✕', color: '#d64545', label: 'Scout: no route' },
  scoutTrailBuilt: { icon: '═', color: '#f2dca4', label: 'Scout trails' },
  scoutPassFound: { icon: '▲', color: '#c4c2cc', label: 'Scout passes' },
  scoutBlocked: { icon: '⊘', color: '#ffb347', label: 'Scout blocked' },
  scoutHungry: { icon: '!', color: '#ffb347', label: 'Scout hungry' },
  scoutKilled: { icon: '✕', color: '#d64545', label: 'Scout killed' },
  scoutStarved: { icon: '✕', color: '#ff7b72', label: 'Scout starved' },
  clanJoined: { icon: '✚', color: '#3a9d5d', label: 'Clan joined' },
  deployed: { icon: '⬡', color: '#9ecbff', label: 'Army deployed' },
  held: { icon: '⬢', color: '#9ecbff', label: 'Zone held' },
  lineCut: { icon: '✂', color: '#ff7b72', label: 'Line cut' },
  routeCut: { icon: '✂', color: '#ff7b72', label: 'Route cut' },
  clanLeft: { icon: '⇄', color: '#ffb347', label: 'Clans leave a civ' },
  clanFreed: { icon: '⚑', color: '#ffb347', label: 'Clans freed' },
  claimTaken: { icon: '▧', color: '#d64545', label: 'Claims taken' },
  scoutRaised: { icon: '+', color: '#7fd3ff', label: 'Scouts raised' },
  skirmish: { icon: '⚔', color: '#ff7b72', label: 'Skirmishes' },
  retreated: { icon: '←', color: '#ffb347', label: 'Armies retreat' },
  tileTaken: { icon: '▣', color: '#d64545', label: 'Tiles taken' },
  archersRaised: { icon: '↑', color: '#8fd18f', label: 'Archers raised' },
  horsemenRaised: { icon: '↑', color: '#8fd18f', label: 'Horsemen raised' },
  packAnimals: { icon: '↻', color: '#d9b98a', label: 'Pack animals taken' },
  armySurrendered: { icon: '⚐', color: '#ffb347', label: 'Armies surrender' },
  capitalFell: { icon: '♜', color: '#ff2a2a', label: 'Capitals fall' },
  settlementFounded: { icon: '⌂', color: '#8fd18f', label: 'Settlements founded' },
  capitalThreatened: { icon: '⚠', color: '#ff2a2a', label: 'Capital threatened' },
  settlementTaken: { icon: '▣', color: '#ff2a2a', label: 'Settlements taken' },
  feastHeld: { icon: '♨', color: '#f2b01e', label: 'Feasts' },
};
/** Rare, important kinds: the last ones trimmed from the DOM. */
const PINNED = new Set(['centreFormed', 'pregameEnded', 'civFounded']);

export class Feed {
  /** @param {{list: HTMLElement, filters: HTMLElement, alerts?: HTMLElement, onClick(item: object): void, mine?(item: object): boolean, onUnread?(n: number): void}} o
   *  `alerts` is the box of the alerts not yet seen (it scrolls past five); `onUnread` hears their count, which is the Feed toggle's. */
  constructor({ list, filters, alerts = null, onClick, mine = () => false, onUnread = () => {} }) {
    this.mine = mine;
    this.box = alerts;
    this.onUnread = onUnread;
    this.open = true;
    this.list = list;
    this.onClick = onClick;
    this.items = [];
    this.next = 0;
    this.shown = new Set(Object.keys(KINDS));
    this.selected = null;
    for (const [kind, k] of Object.entries(KINDS)) {
      const label = document.createElement('label');
      const box = document.createElement('input');
      box.type = 'checkbox';
      box.checked = true;
      box.addEventListener('change', () => {
        if (box.checked) this.shown.add(kind);
        else this.shown.delete(kind);
        this.render();
      });
      const icon = document.createElement('span');
      icon.textContent = k.icon;
      icon.style.color = k.color;
      icon.setAttribute('aria-hidden', 'true');
      label.append(box, ' ', icon, ' ', k.label);
      filters.append(label);
    }
    const clicked = (e) => {
      const li = e.target.closest('li');
      if (!li) return;
      const item = this.items.find((it) => it.id === Number(li.dataset.id));
      if (!item) return;
      this.see((it) => it === item);
      this.select(item.id);
      this.onClick(item);
    };
    this.list.addEventListener('click', clicked);
    this.box?.addEventListener('click', clicked);
  }

  reset() {
    this.items = [];
    this.selected = null;
    this.list.replaceChildren();
    this.renderAlerts();
  }

  /** The feed is shown or hidden. Alerts stay until seen, so this changes nothing about them. */
  setOpen(on) {
    this.open = on;
  }

  /** Marks the alerts `match` picks as seen: a click on one, or the selection of its subject. */
  see(match) {
    let changed = false;
    for (const item of this.items) {
      if (item.alert && !item.seen && match(item)) {
        item.seen = true;
        changed = true;
      }
    }
    if (changed) this.renderAlerts();
  }

  /** The alerts not yet seen, newest first, in the box at the top; the count goes to `onUnread`. */
  renderAlerts() {
    const rows = [];
    for (let i = this.items.length - 1; i >= 0; i--) if (this.items[i].alert && !this.items[i].seen) rows.push(this.row(this.items[i]));
    this.onUnread(rows.length);
    if (!this.box) return;
    this.box.replaceChildren(...rows);
    this.box.hidden = rows.length === 0;
  }

  select(id) {
    this.selected = id;
    for (const li of this.list.children) li.classList.toggle('selected', Number(li.dataset.id) === id);
  }

  /** Appends a batch of events (oldest first, as the engine gives them). Starving clans of one turn become one line. */
  add(events) {
    const fresh = [];
    const starving = new Map();
    for (const e of events) {
      if (e.kind === 'clanStarving') {
        const have = starving.get(e.turn);
        if (have) {
          have.clans.push(e.clan);
          continue;
        }
        const item = { ...e, id: this.next++, clans: [e.clan] };
        starving.set(e.turn, item);
        fresh.push(item);
      } else {
        fresh.push({ ...e, id: this.next++ });
      }
    }
    for (const item of fresh) {
      if (item.clans && item.clans.length > 1) {
        const n = item.clans.length;
        const some = item.clans.slice(0, 4).join(', ');
        item.text = `${n} clans are starving (${some}${n > 4 ? ', …' : ''})`;
      }
    }
    this.items.push(...fresh);
    if (this.items.length > KEEP) this.items.splice(0, this.items.length - KEEP);
    for (const item of fresh) {
      if (this.shown.has(item.kind)) this.list.prepend(this.row(item));
    }
    this.trim();
    if (fresh.some((item) => item.alert)) this.renderAlerts();
  }

  row(item) {
    const k = KINDS[item.kind] || { icon: '·', color: '#ccc' };
    const li = document.createElement('li');
    li.dataset.role = 'feed-item';
    li.dataset.id = item.id;
    li.dataset.kind = item.kind;
    li.dataset.turn = item.turn;
    if (item.id === this.selected) li.classList.add('selected');
    if (this.mine(item)) li.classList.add('mine');
    if (item.alert) li.classList.add('alert');
    const b = document.createElement('button');
    b.type = 'button';
    const turn = document.createElement('span');
    turn.className = 'turn';
    turn.textContent = `${item.turn} ·`;
    const icon = document.createElement('span');
    icon.className = 'icon';
    icon.textContent = k.icon;
    icon.style.color = k.color;
    icon.setAttribute('aria-hidden', 'true');
    const text = document.createElement('span');
    text.className = 'text';
    text.textContent = item.alert ? `! ${item.text}` : item.text;
    b.append(turn, icon, text);
    li.append(b);
    return li;
  }

  /** Keeps the DOM to the latest `CAP` lines, dropping the oldest common ones before the rare ones. */
  trim() {
    let n = this.list.children.length;
    if (n <= CAP) return;
    for (let li = this.list.lastElementChild; li && n > CAP; ) {
      const prev = li.previousElementSibling;
      if (!PINNED.has(li.dataset.kind)) {
        li.remove();
        n--;
      }
      li = prev;
    }
    while (n > CAP) {
      this.list.lastElementChild.remove();
      n--;
    }
  }

  /** Rebuilds the list from memory under the current filter. */
  render() {
    const rows = [];
    // Newest first, the latest CAP lines that pass the filter.
    for (let i = this.items.length - 1; i >= 0 && rows.length < CAP; i--) {
      const item = this.items[i];
      if (!this.shown.has(item.kind)) continue;
      rows.push(this.row(item));
    }
    this.list.replaceChildren(...rows);
  }
}
