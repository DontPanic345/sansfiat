// A worker of `runPuzzles`: loads the build's wasm, says it is ready, and plays each puzzle it is sent.
import { parentPort, workerData } from 'node:worker_threads';
import { load } from './sim.mjs';
import { playPuzzle } from './puzzles.mjs';

const mod = await load(workerData.engineDir);
parentPort.on('message', ({ at, pz }) => parentPort.postMessage({ at, result: playPuzzle(mod, workerData.benchDir, pz) }));
parentPort.postMessage({});
