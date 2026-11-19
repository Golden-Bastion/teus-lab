# TEUS Lab — Agent Guidelines

This repository is an isolated graphics experimentation environment for The Ever-Unfolding Saga.

## Scope

- Keep the project standalone and small.
- Use the same Bevy 0.20 line as TEUS unless a version comparison is the explicit experiment.
- Keep rendering experiments independent from TEUS gameplay, UI, world simulation, persistence, and mod management.
- Do not add this repository as a dependency or submodule of TEUS.
- Do not port experimental code or assets back into TEUS without an explicit proceed decision from the project owner.

## Experiments

- Prefer one focused experiment or diagnostic axis per change.
- Keep desktop and Android paths available.
- Preserve the build option for compiling with shadow maps disabled.
- Document configurations, tested hardware, graphics backend, logs, results, and unresolved questions.
- Keep a known-good configuration available when changing rendering settings.

## Validation

- CI runs formatting, tests, Clippy, desktop builds, and Android APK builds.
- For same-repository pull requests, a dedicated formatting job runs `cargo fmt --all`, commits any resulting tracked-file changes to the PR source branch, and pushes with `SYNC_PUSH_TOKEN` so the PR synchronization event starts a fresh CI run against the formatted commit.
- Fork pull requests are not modified by automation.
- Formatting commits use the project owner's GitHub identity.
- Do not claim Android runtime support solely because an APK compiles or packages.
- Do not claim performance improvements without measurements on representative hardware.

## Assets and licensing

- Source code is under BUSL-1.1.
- Copied TEUS art under `data/assets/spatial/` remains under CC BY-NC-ND 4.0 and must not be modified or redistributed as modified assets.
- Preserve attribution and the included content-license notice.
