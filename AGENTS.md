# TEUS Lab — Agent Guidelines

This repository is a standalone development and experimentation environment for The Ever-Unfolding Saga. It is not a game build or a dependency of TEUS.

## Scope

- Keep the project standalone and aligned with TEUS's Bevy 0.20 line unless a version comparison is the explicit experiment.
- Keep experiments independent from TEUS gameplay, world simulation, persistence, and mod management.
- Do not add this repository as a dependency or submodule of TEUS.
- Do not port experimental code or assets back into TEUS without an explicit proceed decision from the project owner.

## Lab shell and experiment architecture

- Keep application startup, the home screen, shared navigation, and experiment lifecycle in the lab shell.
- The home screen is the stable entry point; do not make an individual experiment own application startup.
- Register experiments as independent Bevy plugins and give each a distinct state/lifecycle.
- Experiments must clean up their entities and UI when exited so another experiment can be launched in the same process.
- Keep the experiment selection screen usable on desktop and Android touch input.
- Preserve the last selected experiment where the platform's app data directory permits it; failure to persist a preference must not prevent startup.
- Shared lab facilities belong in the shell, not duplicated across experiments. Suitable facilities include navigation, diagnostics, configuration, and performance observation.
- Keep a known-good baseline and make optional experiment dependencies/features explicit.

## Pull-request workflow

- Assign every pull request to the project owner, GitHub user `right-ward`, unless the owner explicitly requests otherwise.
- Keep pull-request bodies focused on change summary, design boundaries, and follow-up work. Do not add validation, CI, build-status, or similar operational-status sections unless explicitly requested.

## Experiments

- Prefer one focused experiment or diagnostic axis per change.
- Keep desktop and Android paths available.
- Preserve the build option for compiling with shadow maps disabled.
- Document configurations, tested hardware, graphics backend, logs, results, and unresolved questions.
- Keep the selected Rapier integration behind the explicit `physics-rapier` feature so the renderer-only baseline remains available.
- Rapier is the lab's selected backend based on the owner's device-side comparison; do not reintroduce another backend unless the owner explicitly reopens the decision. This does not authorize copying or porting the Lab implementation into TEUS.
- Do not claim Android runtime support solely because an APK compiles or packages.
- Do not claim performance improvements without measurements on representative hardware.

## Validation and CI caching

- Do not add automated tests or execute test suites locally or in GitHub Actions. Existing test code may remain in the repository, but do not expand or run it.
- CI pull-request checks run formatting and Clippy. Keep Clippy scoped to the normal library and binary targets; do not use `--all-targets`, which also compiles test and benchmark targets.
- Automatically triggered CI runs only for Rust source, Cargo manifests/configuration, Rust toolchain files, and workflow changes. `Cargo.lock`-only changes are excluded because the cache-warmup workflow generates and commits lockfile updates itself. Documentation, artwork, and other non-code-only changes do not consume CI minutes. Keep the push and pull-request path filters aligned.
- Manual desktop and Android workflows build requested targets when explicitly dispatched; these builds are not substitutes for on-device runtime verification.
- For same-repository pull requests, a dedicated formatting job runs `cargo fmt --all`, commits any resulting tracked-file changes to the PR source branch, and pushes with `SYNC_PUSH_TOKEN` so the PR synchronization event starts a fresh CI run against the formatted commit.
- Fork pull requests are not modified by formatting automation.
- Formatting commits use the project owner's GitHub identity.
- On main-branch changes, the `Rust Cache Warmup` workflow resolves dependencies with `cargo metadata` before warming caches. If Cargo updates `Cargo.lock`, the workflow commits only that file to `main` using `SYNC_PUSH_TOKEN` and the project owner's GitHub identity. The generated `[lockfile-sync]` commit is excluded from a second warm-up run and uses a separate concurrency group so it cannot cancel the originating run.
- The warm-up job checks out the updated `main` before running Clippy for every supported physics configuration. PR Clippy uses the same cache key. The Rust cache intentionally retains dependency artifacts rather than the changing lab crate; Clippy must still analyze and compile the PR's crate source.
- Android builds use Rust caches separated by ABI, physics backend, renderer backend, and shadow-map feature configuration, plus a reusable NDK cache and a Gradle dependency cache. The Android workflow provisions its pinned Gradle distribution with `setup-gradle` and caches only `~/.gradle/caches`; it saves that dependency cache only after a successful APK build on `main`. The project invokes the provisioned Gradle executable directly and does not use a Gradle Wrapper.
- Keep cache keys consistent between warm-up and consumer jobs. Change the shared key when a cache layout or relevant build configuration becomes incompatible.

## Assets and licensing

- TEUS Lab source code and project files are licensed under Apache License 2.0.
- Copied TEUS creative assets under `data/assets/spatial/` retain their original CC BY-NC-ND 4.0 license; do not modify or redistribute them as modified assets.
- Preserve the copied assets' attribution and the included `LICENSE-CONTENT` notice.
- Do not add REUSE configuration or claim that the asset license applies to the source code.
