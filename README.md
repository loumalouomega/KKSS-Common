<div align="center">
  <img src="doc/public/logo.png" width="96" height="96" alt="Three connected mesh cells above KKSS" />
  <h1>KKSS-Common</h1>
  <p>Shared Rust and WebAssembly utilities for KKSS, CAD-Preview, Mesh and KKSS-Problemtypes.</p>
  <a href="https://github.com/loumalouomega/KKSS-Common/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/loumalouomega/KKSS-Common/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-008784" /></a>
</div>

## What ships

The [Rust library](src/lib.rs) holds the kernels that CAD-Preview, Mesh and KKSS link into their own Wasm cores:

| Module | Contents |
| --- | --- |
| `jsmath`, `vec3`, `area` | JavaScript-compatible rounding, minimum and maximum, vector lengths, signed polygon areas |
| `hash`, `facet` | Fast integer hashing, node-number lookup, and edge and face tables |
| `surface` | Triangle meshes: welding, components, mass properties, clipping, ray and distance queries, hidden lines |
| `cells` | Finite element meshes: boundary skin, quality, isosurfaces, display triangles, refinement and decomposition tables, point location, nodal sampling, averages between nodes and cells |
| `tensor`, `field_component`, `section_force` | Symmetric tensors and their invariants, one number per field row, forces and moments over a section |
| `formats` (feature) | STL, OBJ and PLY readers and writers |

The [npm package](npm/README.md) provides signed polygon areas, rounding, minimum, maximum and three-component vector lengths to JavaScript, in Node and the browser, from one local Wasm binary. It also carries the [TypeScript modules](npm/README.md#typescript-modules) that CAD-Preview, Mesh and KKSS-Problemtypes share, compiled from [ts](ts/).

[Getting started](doc/getting-started.md) · [Compatibility checks](doc/compatibility.md) · [Initial study](study/initial-port.md) · [Releasing](doc/releasing.md)

## Build and test

Install rustup, Node.js 24 and npm. The Rust toolchain file selects the compiler and Wasm target.

```sh
npm ci
cargo test --locked --all-features
npm test
npm run test:package
npm run docs:build
```

Vitest builds the runtime before running the reference and geometry checks. The package check installs the packed tarball offline and exercises Node, Chromium and a module worker. Set `CHROME_PATH` if Chrome or Chromium is outside the standard Linux paths.

The repository root is a private development workspace. CI uploads the publishable tarball as **kkss-common-npm** and the site as **kkss-common-docs**. Only a matching release tag can publish to npm.
