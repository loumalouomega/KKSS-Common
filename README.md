<div align="center">
  <img src="doc/public/logo.png" width="96" height="96" alt="Three connected mesh cells above KKSS" />
  <h1>KKSS-Common</h1>
  <p>Shared Rust and WebAssembly utilities for KKSS, CAD-Preview, Mesh and KKSS-Problemtypes.</p>
  <a href="https://github.com/loumalouomega/KKSS-Common/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/loumalouomega/KKSS-Common/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-008784" /></a>
</div>

## Current scope

The [initial port study](study/initial-port.md) identifies duplicated code and compares existing behavior across the four projects. The first proposed utilities cover floating-point arithmetic and signed polygon areas. The implementations still live in their original repositories.

[Getting started](doc/getting-started.md) · [Compatibility checks](doc/compatibility.md) · [Release plan](study/initial-port.md#distribution-and-cutover)

## Run locally

Use Node.js 24 and npm. The development package is private. There is no published runtime to install yet.

```sh
npm ci
npm test
npm run docs:dev
```

Run `npm run docs:build` and `npm run docs:preview` to check the static site. CI uploads the built manual as **kkss-common-docs** and checks the geometry probes against the pinned sources.
