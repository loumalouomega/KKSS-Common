# Getting started

KKSS-Common provides a Rust library and a JavaScript package with a bundled Wasm binary. The same numerical and geometry functions are available in Node, browser modules and workers.

## Try a package build

Download **kkss-common-npm** from a successful GitHub Actions run. Unzip the artifact and install the tarball from your application directory. After publication you can also install the matching version from the registry.

```sh
npm install ./kkss-common-1.1.0.tgz
```

In Node.js 22.12 or newer, try a counterclockwise rectangle.

```js
import { signedDoubleAreas } from 'kkss-common/node'

const xy = new Float64Array([0, 0, 4, 0, 4, 2, 0, 2])
const offsets = new Uint32Array([0, 4])
const [twiceArea] = signedDoubleAreas(xy, offsets)
console.log(twiceArea / 2) // 8
```

For a webview or worker, initialize once with `await createCommon()` from `kkss-common/web`. You can supply an approved URL or the bytes of `kkss-common/common.wasm` when bundling. See the [package API](https://github.com/loumalouomega/KKSS-Common/blob/master/npm/README.md) for all functions and errors.

## Run the Vitest suite

Install rustup and Node.js 24. From the repository root, run the following.

```sh
npm ci
cargo test --locked --all-features
npm test
npm run test:package
```

The pinned toolchain includes the Wasm target. The build compiles the Rust library, which has no dependencies by default, with an optional Wasm interface and copies the binary and license into the package. It also compiles the shared TypeScript modules in `ts/` to `npm/lib/`. Consumers need neither Rust nor an install script.

The package check needs Chrome or Chromium. Set `CHROME_PATH` to the browser executable if necessary. [Compatibility checks](./compatibility.md) explains the edge cases.

## Compare the four repositories

This optional step needs Git, Python 3.9 or newer and a trusted KKSS checkout with the recorded commits available. For a fresh checkout next to KKSS-Common, run the following from the KKSS-Common root.

```sh
git clone https://github.com/loumalouomega/KKSS.git ../KKSS
git -C ../KKSS checkout --detach 71cde79c5550e42083a8d6205fbc538603c34568
git -C ../KKSS submodule update --init cad mesh problemtypes
python3 study/inventory.py ../KKSS
node study/probe.mjs ../KKSS
```

With an existing checkout, run just the last two commands. Both scripts read committed files. The probe executes selected TypeScript functions from the pinned revisions. It checks signed areas and point classification, then reports differences between numerical formulas.

A missing Git object usually means the checkout is shallow or a submodule has not been initialized. Fetch the revision listed in the [study](./port-study.md#evidence-and-scope) in the corresponding repository. The inventory also accepts `--rev` for a new comparison. The probe stays pinned so the reference remains reproducible.

## Build the manual

```sh
npm run docs:dev
```

Follow the local URL printed by VitePress. To inspect the production build, stop the development server and run the following.

```sh
npm run docs:build
npm run docs:preview
```

The site uses the project base path `/KKSS-Common/`. CI uploads `doc/.vitepress/dist/` as **kkss-common-docs**. The build includes the original port study so there is only one copy to maintain.
