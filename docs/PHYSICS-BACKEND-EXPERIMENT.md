# Physics backend experiment

## Goal

Compare Avian 3D and Rapier 3D as possible collision and physics foundations for TEUS. This is an isolated TEUS-Lab experiment; neither backend is selected for production, and no code is to be ported into TEUS as a result of this prototype alone.

Both candidates target the lab's existing Bevy 0.20 line:

- Avian 0.8 (`physics-avian`)
- Rapier 0.37 (`physics-rapier`)

Build exactly one backend at a time. The default build remains the existing renderer-only scene.

## Test course

The same visible course and collider placements are used for both backends:

- A static floor.
- A rotated ramp.
- Two step heights.
- A vertical wall.
- Dynamic sphere, capsule, and box bodies dropped onto the course.

The backend-specific collider dimensions are translated to the same world-space dimensions. Both plugins use their default simulation settings, with optional parallel execution disabled in both builds to keep the initial comparison single-threaded. Do not tune one backend independently to make it look better.

## Randomized load controls

The physics screen provides **Add random body** and **Remove random body** controls. Added bodies are randomly selected spheres, cuboids, or capsules with varied dimensions, positions, colours, and restitution. The fixed-seed generator produces the same sequence in both backend builds, making repeated comparisons more controlled. Removal selects only a body added by these controls; the original course bodies are preserved. The number of generated bodies is displayed, and spawning is capped at 128 bodies.

For a side-by-side load check, start each backend from a fresh experiment, add the same number of bodies, and compare after the same settling period. Use the on-screen count to keep loads matched. Until frame-time instrumentation is available, perceived smoothness is only a subjective observation and must not be reported as a measured speed advantage.

## Build variants

Desktop:

```sh
cargo run --features physics-avian
cargo run --features physics-rapier
```

Android: use the **Android APK** workflow and select the ABI and physics backend. Keep the shadow-map option identical between comparison builds.

The `no-shadow-maps` feature remains independently selectable.

## What to record

For each backend, record:

- Device, OS, GPU, and graphics API.
- APK/backend variant and whether shadow maps were enabled.
- Startup success and any crash log.
- Whether each body settles, jitters, tunnels, or penetrates.
- Behavior on the ramp, steps, and wall.
- Frame-time/performance observations after the scene has settled.
- Any backend-specific warnings or setup complexity.

Use the same device, ABI, graphics backend, shadow setting, and observation period. Repeat each run after a fresh process start. Do not infer Android runtime support from a successful CI build.

## Character movement is a separate evaluation

This first pass compares the shared rigid-body and collider baseline. It is not yet a player-controller bake-off.

Rapier provides a built-in kinematic character controller. Avian provides a `MoveAndSlide` system parameter for implementing a custom controller, but does not ship a built-in character controller. A second experiment should compare equivalent movement behavior—grounding, slope limits, autostep, sliding, and collision response—before a backend is selected for TEUS player movement.

## Decision criteria

Do not choose based on API preference alone. The eventual decision should account for:

1. Correct collision behavior with the geometry TEUS actually needs.
2. Android runtime stability and resource use on representative hardware.
3. Player-controller quality and the amount of custom code required.
4. Collider generation and spatial-query support for streamed world geometry.
5. Bevy upgrade compatibility, maintenance activity, and integration cost.

No performance or compatibility conclusion should be recorded until actual runtime measurements are available.


## Initial manual observation (7 December 2026)

Both backend builds have been manually exercised without observed functional defects. Avian felt faster subjectively, but no timing data have been collected. Treat that impression as a question for matched-load measurement, not as a performance conclusion.
