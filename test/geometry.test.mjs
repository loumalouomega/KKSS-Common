import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { signedDoubleAreas } from '../npm/node.js';
import { createCommon } from '../npm/web.js';

const batch = (xy, offsets) => signedDoubleAreas(Float64Array.from(xy), Uint32Array.from(offsets));
const box = [0, 0, 4, 0, 4, 2, 0, 2];

it('preserves winding, concavity, repeated closure and cancellation', () => {
  const rings = [...box, 0, 0, 0, 2, 4, 2, 4, 0, 0, 0,
    0, 0, 4, 0, 4, 2, 2, 1, 0, 2, 0, 0, 4, 2, 0, 2, 4, 0];
  expect([...batch(rings, [0, 5, 9, 14, 18])]).toEqual([16, -16, 12, 0]);
  expect(batch([], [0])).toEqual(new Float64Array());
});

it('keeps prior results valid across Wasm memory growth and reuse', () => {
  const first = batch(box, [0, 4]);
  const count = 25000;
  const many = batch(Array(count).fill(box).flat(), Array.from({ length: count + 1 }, (_, i) => 4 * i));
  expect(many.length).toBe(count);
  expect(many.every(area => area === 16)).toBe(true);
  expect([...batch([0, 0, 1, 0, 0, 1], [0, 3])]).toEqual([1]);
  expect([...first]).toEqual([16]);
});

it.each([
  [[1], [0], 'COORDINATES'],
  [[NaN, 0, 1, 0, 1, 1], [0, 3], 'COORDINATES'],
  [box, [], 'OFFSETS'],
  [box, [1, 4], 'OFFSETS'],
  [box, [0, 3], 'OFFSETS'],
  [box, [0, 5, 4], 'OFFSETS'],
  [box, [0, 3, 4], 'SHORT_RING'],
  [[0, 0, 1e308, 0, 0, 1e308], [0, 3], 'OVERFLOW'],
])('rejects invalid batches %# without partial results', (xy, offsets, code) => {
  expect(() => batch(xy, offsets)).toThrow(expect.objectContaining({ code }));
  expect([...batch(box, [0, 4])]).toEqual([16]);
});

it('validates input types and web initialization', async () => {
  expect(() => signedDoubleAreas(box, [0, 4])).toThrow(TypeError);
  await expect(createCommon(new Uint8Array(4))).rejects.toThrow();
  const api = await createCommon(readFileSync('npm/common.wasm'));
  expect(api.hypot3(3, 4, 12)).toBe(13);
});
