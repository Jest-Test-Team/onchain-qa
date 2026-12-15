# Releasing

Each channel is released by hand from the **release** workflow (Actions → release → Run workflow).
A run without `publish` is a dry run: version check, tests, WASM rebuild check, packaging. With
`publish`, the run must be on `main` and waits for approval of the `release` environment.

| Channel | Published as | Auth |
|---|---|---|
| npm | `onchain-qa` on npmjs.com, with provenance | `NPM_TOKEN` secret for the first release, then trusted publishing |
| rust | `onchain-qa-core`, then `onchain-qa` on crates.io | `CARGO_REGISTRY_TOKEN` secret for the first release, then trusted publishing |
| go | tag `go/vX.Y.Z` → `github.com/Jest-Test-Team/onchain-qa/go` | the workflow's own token (pushes the tag) |

## One-time setup

1. **Environment.** Settings → Environments → New environment `release`. Add yourself as a required
   reviewer and restrict deployment branches to `main`.
2. **npm.** Sign in at npmjs.com with two-factor authentication on. Create a *granular access token*
   with read and write access to packages, expiring in 7 days. Add it as the `NPM_TOKEN` secret of
   the `release` environment.
3. **crates.io.** Sign in with GitHub and verify your email. Create an API token with the
   `publish-new` and `publish-update` scopes, expiring in 7 days. Add it as the
   `CARGO_REGISTRY_TOKEN` secret of the `release` environment.
4. Go needs no account.

## Every release

1. On a branch: `scripts/set-version.sh X.Y.Z` (updates Cargo and npm, rebuilds the WASM module).
   Commit and push. The version is embedded in the module, so `wasm-drift` fails on the first push:
   run `scripts/fetch-ci-wasm.sh`, commit, push again. Open a PR, wait for CI, merge.
2. Run the workflow for each channel with `publish` off first, then on, and approve the `release`
   environment when asked.
3. **npm only:** the trusted publisher has the *stage publish* permission, so the workflow runs
   `npm stage publish` (a plain `npm publish` is refused with 403) and a release first lands in
   npm's staging area. Approve it on npmjs.com (package → staged versions) with two-factor
   authentication; until then `npm view` does not show the version.
4. Check the result:
   - npm: `npm view onchain-qa@X.Y.Z` and the provenance badge on npmjs.com
   - crates.io: `cargo search onchain-qa`
   - Go: `go list -m github.com/Jest-Test-Team/onchain-qa/go@vX.Y.Z`

A channel whose version is already released is skipped, so re-running a run is safe.

## After the first release: drop the tokens

- **npm:** package settings → *Trusted publishing* → GitHub Actions, repository
  `Jest-Test-Team/onchain-qa`, workflow `release.yml`, environment `release`. Then delete `NPM_TOKEN`.
  npm marks the configuration *Pending validation* and shows a deadline (about 48 hours) by which
  one release must be published through it, so release soon after configuring it. Delete the token
  first, so the release cannot fall back to it.
- **crates.io:** for each of `onchain-qa-core` and `onchain-qa`: Settings → *Trusted Publishing* →
  add repository `Jest-Test-Team/onchain-qa`, workflow `release.yml`, environment `release`. Then
  delete `CARGO_REGISTRY_TOKEN`; the workflow switches to OIDC on its own.
- Once a release has gone through trusted publishing on both registries, tick *Require trusted
  publishing for all new versions* on each crate, so a leaked token cannot publish.

Published versions cannot be deleted from crates.io (only yanked) and npm allows unpublishing only
within 72 hours, so do a dry run first.
