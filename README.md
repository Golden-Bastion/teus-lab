# TEUS Lab

A private, standalone environment for graphics experiments supporting **The Ever-Unfolding Saga**. Rendering prototypes live here until their technical feasibility and visual direction have been demonstrated. Nothing in this repository is a production game build or a dependency of TEUS.

## Current experiment

The Bevy 0.20 spatial-renderer scene tests a three-quarter orthographic camera, textured 3D ground, depth-tested pixel-art planes, crossing animated actors, wall top/faces, an overhanging table proxy, a tree proxy, directional lighting, shadows, and tonemapping.

The scene is independent of TEUS gameplay, UI, navigation, mod management, and save data. Its images are local copies under `data/assets/spatial/`; its image loader does not import TEUS code.

## Shadow configuration

The prototype deliberately uses a small shadow budget suited to its fixed orthographic scene:

- One directional shadow-casting light.
- One shadow cascade on both targets.
- Android: a 1024 × 1024 shadow map.
- Desktop: a 2048 × 2048 shadow map.
- A 24-world-unit maximum shadow distance.

This replaces Bevy 0.20's general-purpose defaults of a 2048 × 2048 map, four cascades, and a 150-unit maximum distance. The scene is narrow and static enough that additional cascades and distant shadow coverage are not useful. Android therefore allocates 16× fewer shadow-map texels than the previous defaults, while desktop retains Bevy's default map resolution and uses one cascade.

The first Samsung Galaxy A12 test (PowerVR Rogue GE8320, Vulkan) reported GPU out-of-memory with shadows enabled; the same scene ran with the `no-shadow-maps` feature. The failing allocation was not identified. This reduced configuration is an experiment to test whether the default shadow allocation was excessive, not a confirmed device fix. Record the device result and any visual or performance trade-offs after retesting.

## Physics backend comparison

TEUS Lab can run the same collision test course with either Avian 0.8 or Rapier 0.37. Select one backend per build:

```sh
cargo run --features physics-avian
cargo run --features physics-rapier
```

The course includes a floor, ramp, two step heights, a wall, and falling sphere, capsule, and box bodies. The default build remains renderer-only. See [the physics experiment protocol](docs/PHYSICS-BACKEND-EXPERIMENT.md) for the comparison criteria and observation checklist.

This is a backend feasibility test, not a production decision. The player-controller comparison remains a separate step.

## Run on desktop

```sh
cargo run
cargo run --features no-shadow-maps
cargo test
cargo clippy --all-targets -- -D warnings
```

## Android

The Android project is under `android/`. The Android APK workflow produces installable debug-signed APKs for ARM64 and x86_64 and exposes independent `no_shadow_maps` and `physics_backend` choices. The activity copies `data/assets/` into app-private storage before Bevy starts; the native prototype reads from that copy.

Use the **Android APK** workflow's `workflow_dispatch` action to choose the ABI, physics backend, and shadow-map variant.

## CI and build caches

Pushes to `main` that change Rust sources, Cargo configuration, or workflows run the **Rust Cache Warmup** workflow. It warms separate Cargo caches for tests and Clippy; pull-request checks reuse those caches without writing to them.

Manual desktop builds keep reusable Rust caches per target. Android builds keep reusable Rust caches per ABI, as well as cached Android NDK and Gradle state. The first build for a desktop target or Android ABI populates its cache; later builds can reuse it.

## Experiment rules

1. Keep this crate small and focused on rendering and platform feasibility.
2. Do not add TEUS gameplay, save, UI, or world-simulation dependencies.
3. Keep desktop and Android paths independently selectable.
4. Record hardware, graphics backend, configuration, logs, results, and unresolved questions.
5. Keep both shadow-enabled and no-shadow variants until shadow feasibility is resolved.
6. Build and compare one physics backend at a time; keep the renderer-only configuration available.
7. Do not port experimental code into TEUS without an explicit integration decision.

## Asset provenance and licensing

The files under `data/assets/spatial/` are unmodified copies of TEUS reference art, Copyright © 2026 right-ward, licensed under **CC BY-NC-ND 4.0**. See [LICENSE-CONTENT](LICENSE-CONTENT) and the asset-folder notice. Source code is licensed under BUSL-1.1; see [LICENSE](LICENSE).
