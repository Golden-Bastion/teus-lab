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

Build with exactly one backend feature to enable the physics experiment:

```sh
cargo run --features physics-avian
cargo run --features physics-rapier
```

The shared course includes a floor, 20° and 40° ramps, two step heights, a wall, and falling sphere, capsule, and box bodies. The default build remains renderer-only. See [the physics experiment protocol](docs/PHYSICS-BACKEND-EXPERIMENT.md).

The physics screen also includes a capsule character test. Use WASD or the arrow keys and Space on desktop, or the on-screen D-pad and Jump control on touch devices. Both backends use the same character dimensions, start position, movement speed, gravity, and jump strength. Rapier uses its built-in kinematic character controller; Avian uses a custom controller built on MoveAndSlide. Their available features are intentionally not identical: the Rapier test enables autostep, while the Avian test exercises custom grounding, slope handling, and sliding without a custom step-up implementation.

## Physics backend comparison

TEUS Lab can run the same collision test course with either Avian 0.8 or Rapier 0.37. Select one backend per build:

```sh
cargo run --features physics-avian
cargo run --features physics-rapier
```

The course includes a floor, 20° and 40° ramps, two step heights, a wall, and falling sphere, capsule, and box bodies. On-screen controls add and remove up to 128 randomized test bodies (spheres, boxes, and capsules); the generated sequence is fixed-seed so both backend builds receive the same test objects. The physics panel is height-constrained and supports direct touch dragging, mouse dragging, and mouse-wheel scrolling so its random-body controls and telemetry remain reachable on compact displays. It reports rolling FPS/frame time, executed physics steps per real-time second (including Rapier catch-up substeps), simulation-time advancement relative to real time, approximate measured cost per executed step, and a dedicated drop probe's height, vertical speed, and time to floor contact. Android touch scrolling still requires on-device verification. The default build remains renderer-only. See [the physics experiment protocol](docs/PHYSICS-BACKEND-EXPERIMENT.md) for the comparison criteria and observation checklist.

The Rapier build uses a 60 Hz interpolated timestep, executing catch-up steps when rendered frames take longer than 1/60 second. Moving rigid bodies use transform interpolation for smoother display between physics steps. Telemetry counts Rapier's actual executed steps, including substeps, rather than assuming one step per rendered frame. Catch-up work can increase CPU use, so the updated configuration needs fresh device measurements.

The controller readout reports which backend controller is active, grounded/airborne state, and character position. The physics diagnostics use viewport-relative text sizing to remain compact on mobile. Controller behavior and touch controls still require on-device verification; this experiment does not by itself select a backend for TEUS.

## Run on desktop

```sh
cargo run
cargo run --features no-shadow-maps
cargo test
cargo clippy --all-targets -- -D warnings
```

## Android

The Android project is under `android/`. The Android APK workflow produces debug-signed APKs for ARM64 and x86_64 and exposes independent `no_shadow_maps` and `physics_backend` choices. The activity copies `data/assets/` into app-private storage before Bevy starts.

Use the **Android APK** workflow's `workflow_dispatch` action to choose the ABI, physics backend, and shadow-map variant.

## CI and build caches

Pushes to `main` that change Rust sources, Cargo configuration, or workflows run the **Rust Cache Warmup** workflow. It warms separate Cargo caches for tests and Clippy; pull-request checks reuse those caches without writing to them.

Manual desktop builds keep reusable Rust caches per target. Android builds keep reusable Rust caches per ABI, as well as cached Android NDK and Gradle state.

## Experiment rules

1. Keep experiments modular and independent of TEUS gameplay systems.
2. Preserve the renderer-only baseline and the no-shadow build option.
3. Keep desktop and Android paths independently selectable.
4. Record hardware, graphics backend, configuration, logs, results, and unresolved questions.
5. Build and compare one physics backend at a time.
6. Do not port experimental code into TEUS without an explicit integration decision.

## Asset provenance and licensing

The files under `data/assets/spatial/` are unmodified copies of TEUS reference art, Copyright © 2026 right-ward, licensed under **CC BY-NC-ND 4.0**. See [LICENSE-CONTENT](LICENSE-CONTENT) and the asset-folder notice. Source code is licensed under BUSL-1.1; see [LICENSE](LICENSE).
