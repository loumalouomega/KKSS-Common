# Publishing to npm

The root package is private. The public package is built from `npm/`. The Git tag `1.0.0` predates the runtime. Keep that tag intact. Versions `1.0.1` and `1.0.2` failed before publication. The next candidate is `1.0.3`.

## Verify the candidate

1. Set the same version in `Cargo.toml` and `npm/package.json`, regenerate `Cargo.lock` and update the installation example.
2. Run the [local checks](./getting-started.md#run-the-vitest-suite) and `npm run docs:build`. Inspect the file list with `npm publish ./kkss-common-1.0.3.tgz --dry-run --ignore-scripts`.
3. Merge the reviewed change into master. Check that the **CI** workflow passed on the commit to release. Download **kkss-common-npm** to try the package before publication.

## Publish the tested tarball

Push an annotated numeric tag matching the version on the approved master commit, without a leading v. A release tag starts the same checks as a pull request. After they pass, a separate publishing job verifies the tag, master ancestry, package name and version. It downloads the tarball from that run and publishes it with public npm access. npm accepts provenance only for public source repositories. The workflow enables provenance for public repositories and disables it for private or internal repositories. Publishing leaves GitHub repository visibility unchanged. The binary is built once per workflow run.

The publishing step reads the GitHub Actions secret `NPM_TOKEN`. Use a granular npm token with permission to publish the package and the required non-interactive publishing permissions. Keep credentials out of the checkout, release archives and logs.

Branch and pull request runs never publish. If a release fails, check `npm view kkss-common@1.0.3 version dist.integrity` first. If publication did not occur, fix any credential issue and rerun the failed job on the original tag. If the version is already present or the code needs a change, prepare a new version. Published versions and tags stay immutable.

## Rust consumers

The Rust library is built from the same commit, with the Wasm adapter disabled by default. Cargo registry publication is disabled. Consumers can pin the reviewed Git revision independently of npm once their compatibility checks pass.
