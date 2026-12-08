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
- A 20° ramp and a steeper 40° ramp.
- Two step heights (0.25 m and 0.5 m).
- A vertical wall.
- Dynamic sphere, capsule, and box bodies dropped onto the course.

The backend-specific collider dimensions are translated to the same world-space dimensions. Avian keeps its existing fixed-step schedule; Rapier is explicitly configured for 60 Hz interpolated stepping. Optional parallel execution is disabled in both builds to keep the comparison single-threaded. Record the timestep policy alongside measurements; do not tune either backend independently during a comparison.

## Randomized load controls

The physics screen provides **Add random body** and **Remove random body** controls. Added bodies are randomly selected spheres, cuboids, or capsules with varied dimensions, positions, colours, and restitution. The fixed-seed generator produces the same sequence in both backend builds, making repeated comparisons more controlled. Removal selects only a body added by these controls; the original course bodies are preserved. The number of generated bodies is displayed, and spawning is capped at 128 bodies. Collider dimensions are converted to each backend's parameter convention; for example, Avian capsule colliders take the full straight-segment length while Rapier takes its half-length.

For a side-by-side load check, start each backend from a fresh experiment, add the same number of bodies, and compare after the same settling period. Use the on-screen count to keep loads matched.

## Runtime telemetry and timestep behaviour

The physics panel reports:

- Rolling average FPS and frame time (last 60 rendered frames).
- Executed physics steps per real-time second (Rapier's count includes substeps and excludes render frames on which no physics step ran).
- Simulation rate: physics time advanced divided by real wall-clock time. A value below 1.0x means the physics simulation is advancing more slowly than wall time.
- Average measured wall-clock cost per executed physics step.
- A separate, non-interpolated sphere probe's height and observed vertical speed, plus elapsed real time at first floor contact.

The step-cost measurement brackets Avian's internal PhysicsSchedule and Rapier's PhysicsSet::StepSimulation. These are the respective core simulation phases; surrounding backend synchronization/writeback overhead is not included identically, so interpret this value as an indicative engine-step cost, not a perfect full-plugin benchmark. For Rapier, the number of steps comes from its per-update simulation statistics, which count actual steps including substeps. The wall-clock cost measured around the full Rapier simulation phase is divided by that count to produce an approximate per-step cost. The probe's speed is estimated from rendered-frame transform samples over a short rolling window, and contact time is therefore approximate to one frame.

Avian runs its physics on a fixed timestep. It may execute no physics step on a rendered frame or multiple steps to catch up. Rapier previously used its default variable mode, capped at 1/60 second per Bevy update; that configuration explained the earlier ~0.33x simulation rate observed at ~20 FPS, but it was a configuration cap rather than a fundamental Rapier limitation.

Rapier now uses `TimestepMode::Interpolated` with a 1/60-second step, time scale 1, and one substep. It can execute multiple fixed steps during a slow rendered frame to catch up with elapsed real time, or skip a step when its simulation is already ahead. This removes the previous one-step-per-frame cap, but catch-up work costs CPU time: if the device cannot complete the required steps, the simulation rate may still fall below 1.0x and rendered FPS may decline further. The moving character and dynamic test bodies use `TransformInterpolation` for smoother visuals between physics steps. The timing probe deliberately remains without that component so its displayed trajectory measures physics writeback rather than an interpolated visual position.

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
- Behavior on both ramps, both step heights, and the wall.
- Character grounding, jumping, movement along walls, and the visible character position/vertical-speed readout.
- Frame-time/performance observations after the scene has settled.
- Any backend-specific warnings or setup complexity.

Use the same device, ABI, graphics backend, shadow setting, and observation period. Repeat each run after a fresh process start. Do not infer Android runtime support from a successful CI build.

## Character-controller comparison

The physics scene now includes a controllable capsule character so each backend's controller can be assessed on the same course. The avatar uses a 0.35 m radius and a 0.9 m straight capsule segment (1.6 m total height), starts at the same position, and uses the same nominal movement speed (3 m/s), jump speed (5.2 m/s), gravity (18 m/s²), and ground probe range (0.16 m). Both aim to maintain a 0.01 m gap from walkable ground; Avian applies that small snap manually after its shape cast, while Rapier provides a native snap-to-ground setting.

Controls:

- Desktop: WASD or arrow keys to move; Space to jump.
- Touch: use the on-screen D-pad and Jump control.
- Move from the starting area toward the 20° ramp, low and high steps, 40° ramp, and wall. The 40° ramp tests the 35° climb limit. Restart the experiment to restore the starting position.

The backend implementations intentionally expose their different controller trade-offs rather than pretending the implementations are identical:

- **Rapier:** uses its native kinematic character controller with sliding, a 35° maximum climb angle, 30° minimum slide angle, 0.16 m ground snap, and autostep up to 0.35 m high with 0.25 m minimum width. The low step is 0.25 m high and is within the configured autostep limit; the 0.5 m high step is above it. Impulses against dynamic bodies are disabled so this first pass compares static-course movement rather than pushing behaviour.
- **Avian:** uses its `MoveAndSlide` system parameter with custom ground detection, a 35° slope limit, gravity, jumping, and collision sliding. Avian does not provide a built-in character controller or a built-in autostep setting; this test does not implement custom step-up logic. The amount of application code required to build and maintain this behavior is part of the comparison.

The Avian MoveAndSlide controller runs on Avian's fixed physics schedule. Rapier's kinematic character controller receives one requested displacement per rendered-frame update, so its movement and custom gravity integration use the Bevy frame delta. Rapier then resolves that movement against its interpolated fixed-step simulation, which may execute several 60 Hz steps to catch up during a slow frame. Scaling the requested displacement by a single 1/60-second step per rendered frame would incorrectly slow the character whenever the display runs below 60 FPS.

Compare grounding stability, ramp traversal, the low and high steps, jumping, sliding along the wall, and recovery from landing. Record controller behavior separately from raw FPS and simulation-rate measurements. Do not treat the Rapier autostep advantage as evidence that Avian cannot support step-up; it would require custom implementation and a separate comparison.

## Decision criteria

Do not choose based on API preference alone. The eventual decision should account for:

1. Correct collision behavior with the geometry TEUS actually needs.
2. Android runtime stability and resource use on representative hardware.
3. Player-controller quality and the amount of custom code required.
4. Collider generation and spatial-query support for streamed world geometry.
5. Bevy upgrade compatibility, maintenance activity, and integration cost.

No performance or compatibility conclusion should be recorded until actual runtime measurements are available.


## Manual load observation (8 December 2026)

The user reported the following observations for both backend builds, before the Rapier timestep change (while Rapier still used the capped variable mode):

- Both averaged approximately 20–23 FPS with the initial course.
- At the 128-body limit, both fell to approximately 17 FPS.
- Avian maintained approximately 1.0× simulation rate.
- Rapier fell to approximately 0.33× and recovered slightly as workload was removed. The slowdown was also visibly apparent in the simulation.

These are pre-change observations and must not be treated as measurements of the current interpolated configuration. Repeat the same load comparison after this change. The test device, OS, graphics API, and shadow-map setting were not recorded with the original observation. These values are user-reported estimates, not automated benchmark results. The character-controller comparison has not yet been manually validated.
