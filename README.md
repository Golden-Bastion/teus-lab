# TEUS Lab

TEUS Lab is a standalone development environment for rendering, physics, animation, terrain, streaming, and other technical experiments supporting **The Ever-Unfolding Saga**. It is not a production game build or a dependency of TEUS.

## Lab shell

The application starts at a stable experiment-selection screen. Experiments are registered independently and run inside the same application lifecycle. Use the on-screen **Return to lab** control or Escape/Backspace to leave an experiment; use **Restart experiment** to relaunch the current one without restarting the app.

The last selected experiment is remembered in app-private storage on Android, and in the user's home directory on desktop (or the directory selected by `TEUS_LAB_CONFIG_DIR`). If that preference cannot be read or written, the lab still starts normally.

The shell is responsible for application startup, experiment selection, navigation, lifecycle cleanup, and shared device/graphics diagnostics. Experiment modules own their own scenes and systems. New experiments should be added as independent plugins rather than changing the application's startup path.

A diagnostics panel is visible on the home screen and during experiments. It reports the desktop platform or Android manufacturer/model, architecture, selected graphics adapter, wgpu backend, adapter type, driver details, and vendor/device identifiers. Adapter information is read from Bevy's active renderer; it is not inferred from the operating system or a manually selected backend. The diagnostics panel is constrained to 45% of the viewport height. Touch scrolling reads Bevy's raw touch-input stream and hit-tests the panel bounds directly, independently of pointer picking; mouse dragging and desktop mouse-wheel scrolling use their own input paths. Android touch scrolling still requires on-device verification.

On experiment screens, the scene's 3D camera is also the default UI camera. Navigation controls and diagnostics are routed through that camera instead of a second compositing camera. Both 3D experiments explicitly use linear tonemapping, so the renderer-only Android build does not depend on optional tonemapping LUT assets.

## Available experiments

### Spatial renderer

The Bevy 0.20 scene tests a three-quarter orthographic camera, textured 3D ground, depth-tested pixel-art planes, crossing animated actors, wall top/faces, an overhanging table proxy, a tree proxy, directional lighting, shadows, and tonemapping.

Its images are local copies under `data/assets/spatial/`; the image loader does not import TEUS code.

The prototype uses one directional shadow-casting light, one cascade, a 24-world-unit maximum shadow distance, and a 1024 × 1024 Android / 2048 × 2048 desktop shadow map. The `no-shadow-maps` build feature remains available, and L toggles shadows at runtime when enabled.

The first Samsung Galaxy A12 test (PowerVR Rogue GE8320, Vulkan) reported GPU out-of-memory with shadows enabled; the same scene ran with `no-shadow-maps`. The failing allocation was not identified. The reduced configuration remains an experiment, not a confirmed device fix.

### Physics comparison

TEUS Lab can run the same collision test course with either Avian 0.8 or Rapier 0.37. Select exactly one backend per build:

```sh
cargo run --features physics-avian
cargo run --features physics-rapier
```

The course includes a floor, 20° and 40° ramps, two step heights, a wall, and falling sphere, capsule, and box bodies. On-screen controls add and remove up to 128 randomized test bodies; the generated sequence is fixed-seed so both backend builds receive the same test objects. The default build remains renderer-only.

The physics screen also includes a controllable capsule character. Use WASD or the arrow keys and Space on desktop, or the on-screen D-pad and Jump control on touch devices. Both backends use the same character dimensions, start position, movement speed, gravity, and jump strength. Rapier uses its built-in kinematic character controller; Avian uses a custom controller built on MoveAndSlide. Their available features are intentionally not identical: the Rapier test enables autostep, while the Avian test exercises custom grounding, slope handling, and sliding without a custom step-up implementation.

The physics panel reports rolling FPS/frame time, executed physics steps per real-time second (including Rapier catch-up substeps), simulation-time advancement relative to real time, approximate measured cost per executed step, and a dedicated drop probe's height, vertical speed, and time to floor contact. The controller readout reports the active backend controller, grounded/airborne state, and character position. The panel is height-constrained and supports direct touch dragging, mouse dragging, and mouse-wheel scrolling.

Rapier uses a 60 Hz interpolated timestep, executing catch-up steps when rendered frames take longer than 1/60 second. Moving rigid bodies use transform interpolation for smoother display between physics steps. Catch-up work can increase CPU use, so the updated configuration needs fresh device measurements.

See [the physics experiment protocol](docs/PHYSICS-BACKEND-EXPERIMENT.md) for the comparison criteria, configuration details, and observation checklist. Android touch scrolling, controller behavior, and runtime performance still require on-device verification. This experiment does not by itself select a physics backend for TEUS.

## Run on desktop

```sh
cargo run
cargo run --features no-shadow-maps
cargo run --features physics-avian
cargo run --features physics-rapier
```

## Android

The Android project is under `android/`. The Android APK workflow produces debug-signed APKs for ARM64 and x86_64 and exposes independent `no_shadow_maps` and `physics_backend` choices. The activity copies `data/assets/` into app-private storage before Bevy starts.

Use the **Android APK** workflow's `workflow_dispatch` action to choose the ABI, physics backend, and shadow-map variant.

## CI and build caches

Pull-request checks run only when Rust source, Cargo manifests/configuration, Rust toolchain files, or workflow files change. `Cargo.lock`-only changes are excluded because the cache-warmup workflow generates and commits lockfile updates itself. Documentation-only, artwork-only, and other non-code-only changes are ignored by automatic CI triggers. Main-branch changes use the same path filter for Rust Cache Warmup. Manual desktop and Android build workflows remain available through `workflow_dispatch`.

When triggered, pull requests run formatting and Clippy checks. The formatting job applies `cargo fmt --all` and pushes a formatting commit to same-repository PR branches when needed; fork PR branches are not modified. Clippy checks the default build and both optional physics configurations:

```sh
cargo clippy -- -D warnings
cargo clippy --features physics-avian -- -D warnings
cargo clippy --features physics-rapier -- -D warnings
```

Automated test suites are intentionally not run by the current CI configuration.

Changes to Rust sources, Cargo configuration, or workflows on `main` trigger **Rust Cache Warmup**. Before warming the cache, it resolves the dependency graph with `cargo metadata` and commits any resulting `Cargo.lock` update to `main` using the project's `SYNC_PUSH_TOKEN` and the owner's GitHub identity. The generated lockfile commit does not start a second warm-up run. The workflow then checks out the updated `main` and populates the shared Clippy dependency cache for all three configurations. PR Clippy jobs reuse that cache but still compile and analyze the current lab source. Manual desktop builds keep reusable Rust caches per target. Android builds keep reusable Rust caches per ABI, physics backend, and shadow-map configuration, as well as cached Android NDK and Gradle dependency state.

Desktop and Android builds can also be dispatched manually through the **CI** and **Android APK** workflows. A successful CI build is not a substitute for runtime verification on representative hardware.

## Experiment rules

1. Keep experiments modular and independent of TEUS gameplay systems.
2. Preserve the renderer-only baseline and the no-shadow build option.
3. Keep desktop and Android paths independently selectable.
4. Record hardware, graphics backend, configuration, logs, results, and unresolved questions.
5. Build and compare one physics backend at a time.
6. Do not port experimental code into TEUS without an explicit integration decision.

## Licensing

TEUS Lab source code and project files are licensed under the **Apache License 2.0**; see [LICENSE](LICENSE).

The copied TEUS artwork under `data/assets/spatial/` is excluded from that license and remains licensed under **CC BY-NC-ND 4.0**, Copyright © 2026 right-ward. See [LICENSE-CONTENT](LICENSE-CONTENT) and the [asset-folder notice](data/assets/spatial/README.md).
