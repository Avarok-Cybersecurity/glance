// Entry of dist/glance.js and dist/glance.min.js: one script that defines window.axe.
import { createAxe } from './api/index.js';
import { loadEngine } from './wasm.js';

const axe = createAxe({ win: window, loadEngine, log: (line) => console.log(line) });
(window as unknown as { axe: typeof axe }).axe = axe;
