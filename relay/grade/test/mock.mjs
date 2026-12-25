// A toy engine with the `Sim` calls the grader makes, so the grader's tests run with no wasm build.
// Its one rule: at a turn's end a camp alone on a clan's home wins it, or frees it when it is a rival's.
export function toyModule() {
  class Sim {
    static stage_test(json) {
      return new Sim(JSON.parse(json), true);
    }
    static stage(json) {
      return new Sim(JSON.parse(json), false);
    }
    static tests() {
      return JSON.stringify([]);
    }
    constructor(spec, test) {
      if (spec.broken) throw new Error('the spec is broken');
      this.turn = 0;
      this.test = test;
      this.names = ['Red', 'Blue'];
      this.civs = spec.civs.map((c, k) => ({ id: 10 + k, name: this.names[k], capital: c.tile }));
      this.lead = this.civs[spec.lead ?? 0].id;
      this.clans = Object.fromEntries(
        spec.clans.map((k, i) => [100 + i, { id: 100 + i, home: k.home.tile, people: k.people, civ: k.civ == null ? null : this.civs[k.civ].id }]),
      );
      this.units = {};
      (spec.armies ?? []).forEach((a, i) => (this.units[200 + i] = { id: 200 + i, civ: this.civs[a.civ].id, kind: 'camp', tile: a.at.tile, people: a.people }));
      this.standing = [[0, this.shares()]];
    }
    shares() {
      const all = Object.values(this.clans).reduce((s, c) => s + c.people, 0) + Object.values(this.units).reduce((s, u) => s + u.people, 0);
      return Object.fromEntries(this.civs.map((c) => [c.id, (Object.values(this.clans).filter((k) => k.civ === c.id).reduce((s, k) => s + k.people, 0) + Object.values(this.units).filter((u) => u.civ === c.id).reduce((s, u) => s + u.people, 0)) / all]));
    }
    state() {
      return JSON.stringify({ clans: this.clans, units: this.units });
    }
    view() {
      return JSON.stringify({ civs: Object.fromEntries(this.civs.map((c) => [c.id, c])), units: this.units, standing: this.standing });
    }
    inspect(target) {
      const c = this.clans[Number(target.slice(1))];
      if (!c) throw new Error(`nothing at ${target}`);
      return JSON.stringify({ ...c, freed: c.freedBy ? { by: c.freedBy } : null });
    }
    act(json) {
      const a = JSON.parse(json);
      if (a.type === 'endTurn') return this.end();
      if (a.type === 'order' && a.order.type === 'move') {
        if (!this.units[a.order.unit]) throw new Error('no such unit');
        this.units[a.order.unit].dest = a.order.to;
        return undefined;
      }
      if (a.type === 'order' && a.order.type === 'raise') {
        const id = 300 + Object.keys(this.units).length;
        this.units[id] = { id, civ: this.lead, kind: 'camp', tile: this.civs[0].capital, people: 1 };
        return undefined;
      }
      throw new Error(`the toy takes no ${a.type}`);
    }
    end() {
      this.turn++;
      for (const u of Object.values(this.units)) if (u.dest !== undefined) u.tile = u.dest;
      for (const c of Object.values(this.clans)) {
        const here = Object.values(this.units).filter((u) => u.tile === c.home);
        if (here.length === 1 && here[0].civ !== c.civ) {
          if (c.civ === null) c.civ = here[0].civ;
          else {
            c.freedBy = here[0].civ;
            c.civ = null;
          }
        }
      }
      this.standing.push([this.turn, this.shares()]);
    }
    test_step() {
      this.end();
      return JSON.stringify({ turn: this.turn });
    }
    test_state() {
      return JSON.stringify({ turn: this.turn, done: false, passed: false, holds: [] });
    }
  }
  return { Sim, sizes: () => '[]' };
}
