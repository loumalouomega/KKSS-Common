import { readFileSync } from 'node:fs';
import { bind } from './bind.js';

const bytes = readFileSync(new URL('./common.wasm', import.meta.url));
const instance = new WebAssembly.Instance(new WebAssembly.Module(bytes));
export const { round, min, max, hypot3, signedDoubleAreas } = bind(instance);
