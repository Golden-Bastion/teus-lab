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

The physics screen provides **Add random body** and **Remove random body** controls. Added bodies are randomly selected spheres, cuboids, or capsules with varied dimensions, positions, colours, and restitution. The fixed-seed generator produces the same sequence in both backend builds, making repeated comparisons more controlled. Removal selects only a body added by these controls; the original course bodies are preserved. The number of generated bodies is displayed, and spawning is capped at 128 bodies. Collider dimensions are converted to each backend's parameter convention; for example, Avian capsule colliders take the full straight-segment length while Rapier takes its half-length.

For a side-by-side load check, start each backend from a fresh experiment, add the same number of bodies, and compare after the same settling period. Use the on-screen count to keep loads matched.

## Runtime telemetry and timestep behaviour

The physics panel reports:

- Rolling average FPS and frame time (last 60 rendered frames).
- Physics updates per real-time second.
- Simulation rate: physics time advanced divided by real wall-clock time. A value below 1.0x means the physics simulation is advancing more slowly than wall time.
- Average measured wall-clock cost of a physics step.
- A separate, non-interpolated sphere probe's height and observed vertical speed, plus elapsed real time at first floor contact.

The step-cost measurement brackets Avian's internal PhysicsSchedule and Rapier's PhysicsSet::StepSimulation. These are the respective core simulation phases; surrounding backend synchronization/writeback overhead is not included identically, so interpret this value as an indicative engine-step cost, not a perfect full-plugin benchmark. The probe's speed is estimated from rendered-frame transform samples over a short rolling window, and contact time is therefore approximate to one frame.

The default timestep policies differ:

- Avian runs its physics on a fixed timestep. It may execute no physics step on a rendered frame or multiple steps to catch up.
- Rapier 0.37 defaults to variable stepping with a 1/60-second maximum, time scale 1, and one substep. The applied simulation delta is capped at 1/60 second per Bevy update. When the application frame interval is longer than 1/60 second, the simulation can advance less time than has elapsed in the real world.

This difference is a plausible explanation for slower-looking Rapier motion on a device that does not sustain 60 FPS. The telemetry is intended to confirm or reject that explanation before either backend's timestep policy is changed. Both engines support optional per-body transform interpolation; the timing probe is deliberately left without an interpolation component so its displayed trajectory measures physics writeback rather than an interpolated visual position.

For a useful comparison, first observe the probe with no additional bodies. Then add an equal number of randomized bodies to each backend and compare FPS, step cost, simulation rate, and probe motion after the same settling period. Do not infer a backend performance advantage from FPS alone or from a subjective impression.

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
