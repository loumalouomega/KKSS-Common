<div align="center">
  <img src="doc/public/logo.png" width="96" height="96" alt="Three connected mesh cells above KKSS" />
  <h1>KKSS-Common</h1>
  <p>Shared Rust and WebAssembly utilities for KKSS, CAD-Preview, Mesh and KKSS-Problemtypes.</p>
  <a href="https://github.com/loumalouomega/KKSS-Common/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/loumalouomega/KKSS-Common/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-008784" /></a>
</div>

## What ships

The [Rust library](src/lib.rs) and [npm package](npm/README.md) provide signed polygon areas, rounding, minimum, maximum and three-component vector lengths. Node and browser entry points use the same local Wasm binary. The existing KKSS, CAD, Mesh and Problemtypes implementations remain in place.

[Getting started](doc/getting-started.md) · [Compatibility checks](doc/compatibility.md) · [Initial study](study/initial-port.md) · [Releasing](doc/releasing.md)

## Build and test

Install rustup, Node.js 24 and npm. The Rust toolchain file selects the compiler and Wasm target.

```sh
npm ci
cargo test --locked
npm test
npm run test:package
npm run docs:build
```

Vitest builds the runtime before running the reference and geometry checks. The package check installs the packed tarball offline and exercises Node, Chromium and a module worker. Set `CHROME_PATH` if Chrome or Chromium is outside the standard Linux paths.

The repository root is a private development workspace. CI uploads the publishable tarball as **kkss-common-npm** and the site as **kkss-common-docs**. Only a matching release tag can publish to npm.
