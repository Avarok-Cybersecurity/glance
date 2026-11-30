// Instantiates the embedded core synchronously on first use, so the synchronous parts of the
// interface (setup, utils, commons, getFrameContexts) can call it (docs/design/02-architecture.md 2.4).
import * as glue from '../wasm-pkg/glance_wasm.js';
import wasmBase64 from 'glance:wasm-base64';
import type { Engine } from './api/core-types.js';

let ready: Engine | null = null;

function decode(b64: string): Uint8Array {
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

export function engine(): Engine {
  if (ready === null) {
    glue.initSync({ module: decode(wasmBase64) });
    ready = glue;
  }
  return ready;
}
