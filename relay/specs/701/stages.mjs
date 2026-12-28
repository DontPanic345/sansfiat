import assert from 'node:assert/strict';
import {open} from '../../../engine/www/play.mjs';
const p = await open('');
try {
  for (const name of ['army-wins-a-clan', 'only-unopposed-armies-win-clans']) {
    await p.goto('?tests&pace=20');
    await p.until("document.body.dataset.screen === 'tests'");
    await p.press(`[data-test="${name}"]`);
    await p.button('Play');
    await p.until("document.body.dataset.testDone === 'true'");
    const state = await p.eval('game.testState()');
    console.log(JSON.stringify({name, turn:state.turn, passed:state.passed, holds:state.holds}));
    assert.equal(state.passed, true);
  }
} finally { await p.close(); }
