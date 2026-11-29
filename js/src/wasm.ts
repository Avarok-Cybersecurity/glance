// Loads the embedded core once, asynchronously, on first run (docs/design/02-architecture.md 2.4).
import init, { run } from '../wasm-pkg/glance_wasm.js';
import wasmBase64 from 'glance:wasm-base64';
import type { Engine } from './api/core-types.js';

let ready: Promise<Engine> | null = null;

function decode(b64: string): Uint8Array {
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

export function loadEngine(): Promise<Engine> {
  ready ??= init({ module_or_path: decode(wasmBase64) }).then(() => ({ run }));
  return ready;
}
