# First shared Rust and Wasm kernels

> This is the study from before the first release. CAD-Preview and Mesh have since moved their shared kernels here and pin this repository by commit. The [README](https://github.com/loumalouomega/KKSS-Common#what-ships) lists what it holds now. The different vector lengths below are kept as separate functions in `jsmath`, and tests compare each with the code it replaced.

**Recommendation.** Start with two small modules in one Rust library. Use numeric helpers directly from Rust in CAD and Mesh. Expose a batched signed-area operation to JavaScript through a thin Wasm adapter. This gives the first npm release a real use in all four projects and tests both distribution paths. It also avoids calling another Wasm instance for every vertex in an existing Rust loop.

The first release should be additive. Keep all existing kernels, TypeScript fallbacks, pinned dependencies and generated assets in place until the release and npm package have been tested from outside this repository.

## Evidence and scope

The baseline is [KKSS 71cde79](https://github.com/loumalouomega/KKSS/tree/71cde79c5550e42083a8d6205fbc538603c34568) and its three Git links. This is the combination an application checkout actually builds.

| Repository | Revision | Rust files in crate sources | Tracked core Wasm bytes | Existing boundary |
| --- | --- | ---: | ---: | --- |
| KKSS | [71cde79](https://github.com/loumalouomega/KKSS/tree/71cde79c5550e42083a8d6205fbc538603c34568/crates/kkss-core/src) | 12 | 314,747 | Raw exports, shared scratch buffers, synchronous Node loader |
| CAD-Preview | [8cfccc1](https://github.com/loumalouomega/CAD-Preview/tree/8cfccc12e347a45509cef97fa10264f276c71410/crates/cad-core/src) | 20 | 239,185 | wasm-bindgen 0.2.130, Node and webview glue |
| VSCode-MDPA-Preview (Mesh) | [bf766b3](https://github.com/loumalouomega/VSCode-MDPA-Preview/tree/bf766b3582e24f26fbc8e07e1541c5dd9b8f2551/crates/mdpa-core/src) | 93 | 2,319,209 | wasm-bindgen 0.2.130, Node and web paths have the same binary blob |
| KKSS-Problemtypes | [9ca04a5](https://github.com/loumalouomega/KKSS-Problemtypes/tree/9ca04a5ec21e9b92ad0b781883b6b4aa8f0b7075/src/problemtype) | 0 | — | TypeScript consumed by CAD and the assembled Mesh host |

The binary sizes are raw Git blobs, counted once per distinct core. They do not predict download or installed size savings. Sharing a Rust crate removes duplicate source maintenance. Independent app binaries still contain their own compiled code.

The checked master heads of CAD (`ca03c82`) and Problemtypes (`0414d4f`) have the same trees as those pins. Mesh master [c2cb895](https://github.com/loumalouomega/VSCode-MDPA-Preview/commit/c2cb895031f3172dfd687786bd98bd3403e9fb2a) changes licensing and metadata, with the same Rust sources. Treat release and application pins as separate inputs. No generated `mesh-host` tree was counted.

### What is actually duplicated?

The [inventory](https://github.com/loumalouomega/KKSS-Common/blob/master/study/inventory.py) compares Git blob IDs across tracked `.ts`, `.mjs` and `.rs` files. It found **14 identical pairs, 2,801 extra physical lines** including comments and declarations. All identical pairs were TypeScript. This is a lower bound on duplication and an upper bound on lines removable from those pairs. The totals exclude partial matches, generated runtime copies and other extensions.

| Owners | Identical files | Extra lines | Decision |
| --- | ---: | ---: | --- |
| CAD and Mesh | 4 | 957 | Keep menu folds, navigation cube, panel navigation and ribbon tools in the browser layer. A shared UI package could address these separately. |
| Mesh and Problemtypes | 5 | 820 | Section analysis, profile, DXF, results and CDT declarations. Extract arithmetic in stages. Leave geometry libraries, file formats and case policy in their hosts. |
| Mesh and Problemtypes | 1 | 604 | `src/parser/sizeExpr.ts` is a later candidate. Its copies are compared in Problemtypes CI today. |
| Mesh and Problemtypes | 3 | 417 | Companion probing, run receipts and inventory involve host data and file access. Leave these in TypeScript. |
| KKSS and Mesh | 1 | 3 | A declaration for seek-bzip has no runtime value to port. |

### First Rust module — numeric compatibility

A bounded first PR could implement `js_min`, `js_max`, `js_round` and `norm3_scaled` with native unit tests in Common. Use the existing Mesh beam group as the compatibility target for `norm3_scaled`. Add a separate `js_hypot3` only after testing compensated summation against V8. The npm adapter should expose bulk work, leaving these scalar functions inside Rust.

The scan found **18 top-level `hypot3` definitions with seven distinct body texts**. Seven Mesh files share one implementation, including `beam_elements.rs`, `beam_sections.rs`, `shell_cells.rs` and `shell_slab.rs`. Body grouping is literal, including whitespace. Equal names do not prove equal semantics.

| Source under the crate's `src/` | Current behavior | Recommendation |
| --- | --- | --- |
| CAD `jsmath.rs` | Scaled, compensated three-term norm with infinity taking precedence over NaN | Define a JS-compatible contract and compare against the target engines. |
| Mesh `beam_elements.rs` group | Scaled, ordinary summation with infinity first | Preserve this operation order in a separate Rust helper for initial parity. |
| Mesh `collapse_slivers.rs` group | NaN checked before infinity | Keep separate until invalid-input policy is agreed. |
| Mesh `cell_locator.rs` | Chained two-argument hypot | Keep tolerance-sensitive cell location unchanged initially. |
| Mesh `boundary_flux.rs`, `tensor_invariants.rs` and KKSS `load_resultants.rs::magnitude` | Direct square-sum and square root | Test the input range and output tolerances before changing the algorithm. |

There are also five `js_min`, four `js_max` and four `js_round` definitions, plus CAD's `round`. Target the signed-zero-aware min/max pair first. Keep casts, saturation and intentional zero normalization at call sites. In particular `mesh/display.rs` returns an integer, while `field_calc.rs` returns a float. Inspect both operands on equal-zero ties in `cell_locator.rs` before migrating it.

The [31 numeric vectors](https://github.com/loumalouomega/KKSS-Common/blob/master/study/numeric-vectors.json) record the Node 24 JavaScript reference as strings to preserve negative zero and non-finite values. Examples from the probe follow. These compare formulas in JavaScript, without claiming native Rust parity or a user-visible defect.

| Input | JavaScript reference | Alternative arithmetic |
| --- | --- | --- |
| Round 0.49999999999999994 | 0 | Adding 0.5 then flooring gives 1 |
| Round −0.5 | −0 | Adding 0.5 then flooring gives +0 |
| Round 4503599627370497 | 4503599627370497 | Adding 0.5 then flooring gives 4503599627370498 |
| Norm of (1, 1.1e−8, 1.1e−8) | 1 | Direct sum gives 1.0000000000000002 |
| Norm of (1e300, 1e300, 0) | Finite | Direct sum overflows |
| Norm of (1e−300, 0, 0) | 1e−300 | Direct sum underflows to zero |

Test `round`, `min` and `max` with exact signed-zero comparisons and NaN classification. Pin the runtime used to approve hypot results. A different engine or version can round differently. Retain the existing per-consumer parity budgets, especially for values feeding discrete choices.

### First npm operation — signed areas of many rings

The [probe](https://github.com/loumalouomega/KKSS-Common/blob/master/study/probe.mjs) ran seven polygons through six actual TypeScript functions. All 42 checks agreed after accounting for a factor of two.

| Consumer | Function | Returns |
| --- | --- | --- |
| KKSS | `app/main/services/workflows/{fieldDifferences,nonmatchingInterface}.ts` → `polygonSignedArea2` | Twice signed area |
| CAD | `src/loopNesting.ts` → `signedArea2d` and `src/csgModel.ts` → `signedArea2` | Signed area, despite the CSG name |
| Mesh and Problemtypes | `src/sections/profile.ts` and `src/problemtype/sections/profile.ts` → `signed` | Signed area, with each term halved before addition |

KKSS also uses `crates/kkss-core/src/geometry.rs::polygon_signed_area2` inside triangle clipping. Call the Rust function directly there. Avoid a JS transition per triangle pair.

The proposed JavaScript signature accepts packed rings.

```ts
signedDoubleAreas(xy: Float64Array, ringOffsets: Uint32Array): Float64Array
```

- Store coordinate pairs in input order. Offsets count vertices, start at zero and end at `xy.length / 2`. One result per consecutive offset pair. For a 4 × 2 counterclockwise box plus its reverse, offsets `[0, 4, 8]` yield `[16, -16]`.
- Close each ring implicitly. Accept a repeated closing vertex. Retain winding and algebraic cancellation, including a self-crossing bow tie. The host decides whether a ring is valid, a hole or an island. No unit conversion. Section sketches use `[z,y]` in millimetres. Swapping coordinates changes the sign.
- Accept `[0]` with empty coordinates as an empty batch. Reject odd coordinate counts, invalid offsets, fewer than three vertices per supplied ring, non-finite coordinates and non-finite results. Check allocation sizes before copying. Return a stable error code without partial output. Let each host preserve its legacy fallback for unsupported inputs.
- Keep the original accumulation order. Test subnormal values, large translated coordinates and cancellation before applying a final factor of 0.5 in the section adapter. Halving each term and halving the sum can differ at floating-point extremes. Do not silently relax validation thresholds.
- Start with CAD loop collections and section contours. Keep the existing JS route for isolated small rings until a measured crossover justifies marshalling the data.

### A compatibility trap for the second port

A point on the right edge of a 4 × 2 rectangle gives different answers in the reviewed functions. The probe also exercised reversed winding, concavity and a self-crossing lasso. All four classifiers agreed on six non-boundary cases.

| Point | CAD nesting | Mesh and Problemtypes section meshers | Mesh lasso |
| --- | --- | --- | --- |
| Left edge (0,1) | Inside | Inside | Inside |
| Right edge (4,1) | Outside | Outside | Inside |
| Bottom edge (2,0) | Inside | Inside | Inside |
| Top edge (2,2) | Outside | Outside | Outside |

CAD documents boundary behavior as unspecified. Mesh's `src/parser/selectionCore.ts` handles exact hits on a crossing edge differently from horizontal edges. A blanket “include boundary” flag would change the top edge. Keep these observations as regression fixtures. For future batched point classification, separate the even-odd crossing result from boundary information and retain host-specific policies. Keep lasso screen coordinates separate from physical section coordinates.

## Port order after the pilot

1. **Section integration.** In both copies of `sections/analysis.ts`, pass validated triangle indices, coordinates and material arrays to Rust. Compare area, centroid, elastic and mass integrals for a solid rectangle, hollow box and mixed-material section. Keep `cdt2d`, `polygon-clipping`, the 16,000-node limit and the torsion solver unchanged initially. The CAD section table and KKSS frame handoff are useful independent checks. Preserve the difference between CAD millimetres and MDPA metres.
2. **Expression evaluation.** Trial a batched evaluator over a prevalidated expression. Preserve the variables, diagnostics, predicate behavior and unknown-variable handling tested by `sizeExpr.test.ts` and `caseExpressions.test.ts`. Leave the editor API and the existing equality check in place while the two paths coexist.
3. **Consider numeric token scanning only after format-specific tests.** CAD `jsnum.rs` distinguishes unsupported input from NaN for its TypeScript fallback. Mesh `obj.rs` has its own coercion and error paths. CAD and Mesh PLY readers also retain different fields and cells. Sharing entire importers would lose behavior. Leave format handling and entity ownership local.

## Distribution and cutover

**One source, two artifacts.** A pure edition-2021 Rust library can be linked into each existing core. An independent Wasm adapter can expose bulk functions to npm. An npm binary alone cannot replace inner Rust calls in already compiled modules.

| Proposed artifact | Contract |
| --- | --- |
| `kkss-common` Rust library | No dependency on Electron, VS Code, CAD kernels, Mesh models or case declarations. Use checked slices and typed errors. Use a published crate version or pin a reviewed Git revision in Cargo.toml and commit Cargo.lock. Verify clean offline and Docker builds before adopting a Git dependency. |
| Wasm adapter | Compile for `wasm32-unknown-unknown`. Keep wasm-bindgen in the adapter only. Initially match the two viewers' 0.2.130 crate and CLI pins. Build Node and web glue, verify their Wasm bytes before sharing an asset. |
| Proposed npm package `kkss-common` | Confirm registry naming and ownership first. Export explicit `./node` and `./web` entry points, TypeScript declarations and a resolvable Wasm asset. Support Node require/import and browser ESM. No postinstall build or network downloads. |

Initialize once per worker or renderer. In Node resolve the asset from the installed package, independent of the working directory. In a webview let the host supply bytes or an approved local resource URL. Preserve CSP, offline use and the host's fallback when initialization fails. Copy returned arrays before memory growth or reuse. An npm install in KKSS cannot stand in for declaring the dependency in each standalone consumer that imports it.

**Release gates**

1. Establish provenance for each file. Common starts under MIT. The pinned KKSS, Mesh and Problemtypes manifests specify AGPL-3.0-or-later and CAD specifies GPL-3.0-or-later. Mesh master has since changed to MIT. Verify the exact eligible revision, contributor rights and notices before carrying code into Common. Use independently implemented mathematics and behavior fixtures when provenance is uncertain. This study includes no copied consumer implementation or license change.
2. Run native Rust and Wasm parity against the vectors, then randomized finite values, malformed arrays, signed zeros, empty inputs and repeated calls after memory growth. Exercise CAD `cadCoreWasmParity.test.ts` and `loopNesting.test.ts`, Mesh `beamElementsWasmParity.test.ts`, `sectionsWasmParity.test.ts`, `fieldCalcWasmParity.test.ts` and `sectionDesigner.test.ts`, Problemtypes case tests and KKSS `workflowWasmParity.test.ts` and `frameBeamHandoff.test.ts`.
3. Benchmark native and packaged paths on identical inputs. Record CPU, runtime versions, cold initialization, median and p95 after warm-up, peak memory, copied bytes and compressed package size. Compare 1, 100 and 10,000 rings with 4, 32 and 128 vertices, including packing and result copying. Measure a real CAD nesting pass and Mesh beam scene. Keep a faster small-input path. No speedup has been measured in this study.
4. Test the actual `npm pack` tarball in clean Node and browser projects, including a worker, esbuild, missing Wasm and offline loading. Check packaged Electron and both standalone viewers with temporary consumer branches after publication. Build the staged Mesh host via Problemtypes. Avoid editing generated `mesh-host` or introducing a nested submodule.
5. Produce a reviewed GitHub release and matching npm version from the same commit, with checksums and provenance. Verify an install from the registry. Only then open additive consumer PRs, pinning exact versions and retaining fallbacks. Start with one CAD and one Mesh caller, then Problemtypes and KKSS. Compare outputs before enabling by default. A rollback should require only switching back to the existing implementation or previous pin. Remove duplicates in later reviewed PRs once all supported build paths pass.

## Reproduce the study

Use Git, Python 3.9+ and Node 24.22.3. The study reads the recorded Git objects even if the working trees are on other branches. A shallow clone must contain the recorded commits and initialized submodule histories. Run from KKSS-Common with a trusted KKSS checkout.

```sh
python3 study/inventory.py ../KKSS
node study/probe.mjs ../KKSS
```

The inventory accepts `--rev` to compare a later application commit and its pins. The probe deliberately stays pinned. It extracts the named top-level TypeScript functions and uses Node's type stripping without loading their applications. The fixtures cover the selected helpers only. The numeric checks exercise JavaScript reference behavior. No Rust port, native parity result, release, npm publication or consumer modification is part of this study.
