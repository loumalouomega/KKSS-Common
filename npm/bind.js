const codes = ['OK', 'COORDINATES', 'OFFSETS', 'SHORT_RING', 'OVERFLOW', 'CAPACITY'];

function check(status) {
  if (status) {
    const code = codes[status] ?? 'UNKNOWN';
    throw Object.assign(new RangeError('Invalid polygon batch: ' + code), { code });
  }
}

export function bind({ exports: wasm }) {
  const { round, min, max, hypot, memory } = wasm;
  function signedDoubleAreas(xy, ringOffsets) {
    if (!(xy instanceof Float64Array) || !(ringOffsets instanceof Uint32Array)) {
      throw new TypeError('Expected Float64Array coordinates and Uint32Array offsets');
    }
    const count = ringOffsets.length;
    if (xy.length > 0x1fffffff || count > 0x3fffffff) check(5);
    check(wasm.prepare(xy.length, count));
    new Float64Array(memory.buffer, wasm.xy_ptr() >>> 0, xy.length).set(xy);
    new Uint32Array(memory.buffer, wasm.offsets_ptr() >>> 0, count).set(ringOffsets);
    check(wasm.areas());
    // Allocation may have grown memory. Do not retain a view into the instance.
    return new Float64Array(memory.buffer, wasm.result_ptr() >>> 0, count - 1).slice();
  }
  return { round, min, max, hypot3: hypot, signedDoubleAreas };
}
