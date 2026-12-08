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

Both controllers derive movement and gravity from their backend's simulation delta. In particular, the Rapier test uses the same capped simulation delta as the Rapier timing telemetry. When Rapier's current variable timestep advances less simulation time than wall-clock time, the character will also travel more slowly in real time. This is deliberate: the test should reflect the actual simulation policy rather than compensate for it with real-time movement.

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

The user reported the following observations for both backend builds:

- Both averaged approximately 20–23 FPS with the initial course.
- At the 128-body limit, both fell to approximately 17 FPS.
- Avian maintained approximately 1.0× simulation rate.
- Rapier fell to approximately 0.33× and recovered slightly as workload was removed. The slowdown was also visibly apparent in the simulation.

The test device, OS, graphics API, and shadow-map setting were not recorded with this observation. These values are user-reported estimates, not automated benchmark results. The character-controller comparison has not yet been manually validated.
