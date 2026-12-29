import * as wasm from '../npm/node.js';
import { describe, expect, it } from 'vitest';
import vectors from '../study/numeric-vectors.json';

const arities = { round: 1, min: 2, max: 2, hypot: 3 };

describe('JavaScript numerical reference', () => {
  it('covers every operation without duplicate inputs', () => {
    expect(new Set(vectors.map(v => v.op))).toEqual(new Set(Object.keys(arities)));
    const inputs = vectors.map(({ op, args }) => JSON.stringify([op, args]));
    expect(new Set(inputs).size).toBe(vectors.length);
  });

  for (const { op, args, result } of vectors) {
    it(`Math.${op}(${args.join(', ')}) → ${result}`, () => {
      expect(args).toHaveLength(arities[op]);
      for (const value of [...args, result]) {
        expect(typeof value).toBe('string');
        if (value !== 'NaN') expect(Number(value)).not.toBeNaN();
      }
      // toBe uses Object.is, distinguishing -0 from +0 and accepting NaN.
      expect(Math[op](...args.map(Number))).toBe(Number(result));
      const kernel = op === "hypot" ? wasm.hypot3 : wasm[op];
      expect(kernel(...args.map(Number))).toBe(Number(result));
    });
  }
});
