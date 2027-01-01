# Maintaining Dioform

In the `devenv` shell, run `just ci-lib` for [CI](../.github/workflows/ci.yaml),
`just demo ci` for [Demo / CI](../.github/workflows/demo-ci.yaml), or `just ci` for both.
See the [workspace](../justfile) and [demo](../demo/justfile) recipes for
individual checks.

## Lint rollout

Both workspaces forbid unsafe code, enable Clippy's `all` group and deny broken
rustdoc links. `missing_docs` applies to the seven public libraries so private
applications and test targets don't need crate-level API documentation.

The initial native audit with Rust 1.100.1 found 1,372 distinct pedantic
diagnostics across library, example and test targets. `dioform-derive` was
clean and enables `clippy::pedantic`. Recheck the remaining packages with:

```bash
cargo clippy --workspace --all-targets --all-features --locked -- -W clippy::pedantic
```

Review the return-value contracts (`must_use_candidate`, 521 findings) and
ownership of arguments (`needless_pass_by_value`, 326) before changing public
signatures. Handle the test assertions separately. Check native and WASM builds
before enabling the group across the workspace.

## Browser checks

Start the [local demo](../demo/README.md#run-locally) first. In a separate
terminal at the repository root, set `PLAYWRIGHT_BASE_URL` if the server is
not at `http://127.0.0.1:8080`.

```bash
just demo e2e
just demo e2e browser-submission.spec.ts
just demo screenshots --project desktop
```

The readiness check waits for `Ready` at `/_dioxus/build_status` and checks
hydration. HTTP 200 alone can mean the loading page is still up. Find reports
in `demo/build/playwright` and screenshots in `demo/build/screenshots`.
Omit `--project desktop` to capture all viewports.

CI checks both backends. To test the Nix-built SPA and Worker in local
Wrangler, run these commands from the repository root in the devenv shell:

```bash
just demo build
npm ci --prefix demo --ignore-scripts
just demo e2e-production
```

Playwright uses Chromium by default. Set `E2E_BROWSER` to `firefox` or
`webkit` to run the other Worker profiles. `just demo e2e-fullstack` starts
the native server if needed and runs the same tests against it.

## Vendored controls

Make changes to [daisyUI controls](../demo/src/components/daisyui/) in the
upstream registry. To add a component, run the following from `demo/`,
replacing `dialog` with the component name. The CLI copies the source and
adds its dependencies to `Cargo.toml`.

```bash
dx components add \
  --git https://github.com/sagikazarmark/dioxus-daisyui-components \
  --module-path src/components/daisyui \
  dialog
cargo fmt
```

## Releases

Run [Release](../.github/workflows/release.yaml) on `main` with an exact
version or a patch, minor or major bump. It verifies all seven public crates,
pushes the version commit and annotated tag, publishes missing crates and
creates the GitHub Release. [Demo / Update](../.github/workflows/demo-update.yaml)
then refreshes `demo/Cargo.lock` if needed.

If publication is interrupted, use **Re-run failed jobs** on the original
run. Already published, non-yanked versions are skipped. Check the remote tag
and GitHub Release before retrying an uncertain push or release creation.
