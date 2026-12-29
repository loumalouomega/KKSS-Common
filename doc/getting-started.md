# Getting started

KKSS-Common currently provides a port study and reproducible compatibility checks. The proposed Rust library and npm runtime are still in planning. You can run the numerical checks without building KKSS, installing Rust or running a solver.

## Run the Vitest suite

Use Node.js 24 and run these commands from the repository root.

```sh
npm ci
npm test
```

Each numeric vector has its own test. If a case fails, compare the input, expected result and Node version before updating the reference. [Compatibility checks](./compatibility.md) explains the edge cases.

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
