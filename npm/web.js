import { bind } from './bind.js';

/** Each call creates an independent instance, also usable inside a worker. */
export async function createCommon(source = new URL('./common.wasm', import.meta.url)) {
  if (typeof source === 'string' || source instanceof URL) {
    const response = await fetch(source);
    if (!response.ok) throw new Error('Failed to load kkss-common Wasm: ' + response.status);
    source = await response.arrayBuffer();
  }
  const { instance } = await WebAssembly.instantiate(source);
  return bind(instance);
}
