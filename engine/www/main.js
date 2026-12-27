// The page's router. It loads the wasm, the atlas and the sounds, then shows one screen at a time: start,
// play (with the pick over its map), end or tests, each a module with show(args) and hide(). `?size&seed` goes
// straight to play (`run=1` skips the pre-game, `play=1` runs it, `speed` sets its pace); `?tests` opens the
// stage tests; a bare URL opens start. `window.game` is what the scripts in www/play/ read.

import init, { Sim, terrain, goods, rules, sizes } from './pkg/web.js';
import { loadAtlas } from './atlas.js';
import { Sound } from './sound.js';
import { app } from './app.js';
import { autosave } from './save.js';
import * as look from './inspect.js';
import * as start from './screens/start.js';
import * as play from './screens/play.js';
import * as end from './screens/end.js';
import * as tests from './screens/tests.js';

await init();
app.data = {
  Sim,
  TERRAIN: JSON.parse(terrain()),
  GOODS: JSON.parse(goods()),
  RULES: JSON.parse(rules()),
  SIZES: JSON.parse(sizes()),
};
app.atlas = await loadAtlas();
app.sound = new Sound(await (await fetch('./assets/sounds.json')).json());

const SCREENS = { start, play, end, tests };

/** Shows the screen `name` (its section, and body.dataset.screen), handing it `args`. */
app.show = (name, args) => {
  if (app.screen) SCREENS[app.screen].hide();
  app.screen = name;
  document.body.dataset.screen = name;
  for (const n of Object.keys(SCREENS)) document.getElementById(`screen-${n}`).hidden = n !== name;
  SCREENS[name].show(args);
};

start.init();
play.init();
end.init();
tests.init();

const activeSim = () => app.screen === 'tests' ? tests.simulation() : play.state().sim;
const activeMap = () => app.screen === 'tests' ? tests.map() : play.map();

window.game = {
  screen: () => app.screen,
  view: () => play.state().v,
  /** The bottom panel's shape for the selection (panels.js), as the page draws it. */
  shape: () => app.screen === "tests" ? tests.shape() : play.shape(),
  model: () => play.state().model,
  layout: () => play.state().layout,
  get map() {
    return activeMap();
  },
  get feed() {
    return play.feedList();
  },
  atlas: app.atlas,
  sound: app.sound,
  autosave: () => autosave.read(),
  tileCiv: (i) => activeSim().tile_civ(i),
  save: () => JSON.parse(play.state().sim.save()),
  digest: () => play.state().sim.digest(),
  border: (civ) => activeMap().border(civ),
  notes: (id) => play.state().sim.notes(id),
  /** One thing as JSON, as `sansfiat inspect` prints it: `#ID`, `Q,R`, a tile index, `{id}` or `{tile}` (inspect.js). */
  inspect: (target) => look.inspect(activeSim(), target),
  /** Every unit, clan, civ, market or settlement (`kind`, plural): `[{id, at, ...}]`. */
  list: (kind) => look.list(activeSim(), kind),
  /** Where a target stands on the screen: its tile, the client point of its centre and whether it is on the map now. */
  where: (target) => look.where(activeSim(), activeMap(), target),
  /** What can be pressed now: each one's unique selector, role, name, state and box; `filter` a string or a function. */
  ui: (filter) => look.ui(filter),
  terrain: () => app.data.TERRAIN,
  /** Shows a staged game: the world `spec` (a StageSpec, as an object) describes. Not a save. */
  stage: (spec) => app.show('play', { sim: app.data.Sim.stage(JSON.stringify(spec)) }),
  /** The stage tests (`Sim.tests()`): each one's name, claim, turns, kept, holds and json. */
  tests: () => JSON.parse(app.data.Sim.tests()),
  /** Opens the Tests screen on a test: its name, or a test given as an object (a copy, for scripts). */
  test: (which) => app.show('tests', { test: which }),
  /** The open test's `test_state()`, or null on the list. */
  testState: () => tests.state(),
  /** The open test's view (`Sim.view()`), or null on the list: where its units stand. */
  testView: () => tests.v(),
};

const params = new URLSearchParams(location.search);
if (params.has('tests')) {
  // ?tests opens the list; ?tests=NAME opens that test. pace=MS sets how long a turn takes while played.
  app.show('tests', { test: params.get('tests') || null, pace: params.get('pace') });
} else if (params.has('size') || params.has('seed')) {
  const size = app.data.SIZES.find((s) => s.name === params.get('size')) || app.data.SIZES[0];
  const seed = Math.max(0, Math.floor(Number(params.get('seed')) || 1));
  app.show('play', {
    sim: new Sim(seed, size.radius),
    speed: params.get('speed'),
    run: params.get('run') === '1',
    play: params.get('play') === '1',
  });
} else {
  app.show('start');
}
