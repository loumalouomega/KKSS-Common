# kkss-common

MIT-licensed Rust kernels compiled to WebAssembly. A single local Wasm binary ships with the JavaScript entry points and TypeScript declarations. It also holds the TypeScript modules the KKSS viewers share. No install scripts or runtime dependencies.

## Node.js 22.12+ and Node.js 24

```js
import { signedDoubleAreas, hypot3 } from 'kkss-common/node';

const xy = new Float64Array([0, 0, 4, 0, 4, 2, 0, 2]);
const offsets = new Uint32Array([0, 4]);
console.log(signedDoubleAreas(xy, offsets)); // Float64Array [16]
console.log(hypot3(3, 4, 12)); // 13
```

With CommonJS use `require('kkss-common/node')`. Bundlers must preserve the Wasm asset alongside the module or externalize the package.

## Browsers and module workers

```js
import { createCommon } from 'kkss-common/web';
const common = await createCommon();
console.log(common.round(-1.5)); // -1
```

The default URL resolves beside the web module. You can also pass a URL, a URL string or Wasm bytes. The asset is exported as `kkss-common/common.wasm`. Initialize once per worker. Allow WebAssembly and local asset loading in the host's content security policy.

## TypeScript modules

CAD-Preview, Mesh and KKSS-Problemtypes share these. Each is its own import, for example `kkss-common/sizeExpr`, and none loads the Wasm.

| Import | Runs in | Contents |
| --- | --- | --- |
| `menuFolds` | Browser | Remember which groups of a menu are open |
| `navigationCube` | Browser | Draw and pick the orientation cube |
| `panelNavigation` | Browser | Switch and resize the side panels |
| `ribbonTools` | Browser | Search, pin and customize the ribbon |
| `sizeExpr` | Both | Parse and evaluate formulas without `eval` |
| `runReceipt` | Node | Read the record of a simulation run |
| `companionProbe` | Node | Ask a Python installation which mesh formats it supports |

## API

- `round(x)`, `min(a,b)`, `max(a,b)` follow JavaScript signed-zero and NaN rules.
- `hypot3(x,y,z)` uses scaled, compensated summation. Infinity takes priority over NaN.
- `signedDoubleAreas(xy, ringOffsets)` returns a new Float64Array of twice the signed area of each implicitly closed ring. Offsets count vertices, start at zero and end at half the coordinate count. Each ring needs at least three vertices. Counterclockwise winding is positive. Holes, units and topology are caller decisions. Empty coordinates with offsets [0] give an empty result.

Wrong array types throw TypeError. Invalid batches throw RangeError with a code of COORDINATES, OFFSETS, SHORT_RING, OVERFLOW or CAPACITY. Results remain valid after subsequent calls.
