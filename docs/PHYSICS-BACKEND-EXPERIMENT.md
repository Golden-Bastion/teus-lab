# Physics backend decision

## Decision

**Rapier 0.37 is the selected physics backend for TEUS Lab's Bevy 0.20 line.** The previous comparison implementation and its build configuration have been removed. The optional `physics-rapier` feature keeps the default renderer-only build independent of physics.

## Evidence and reasoning

The project owner installed and exercised both backend variants on the target Android device. The owner reported no meaningful frame-rate difference, found Rapier's character movement smoother, and found the alternative implementation too rigid.

This is a qualitative selection based on direct use, not a measured performance win. The earlier Rapier timing configuration was changed to 60 Hz interpolated stepping so it could catch up across slow rendered frames; the old capped-variable-step observations are not evidence of current relative performance.

## Current Rapier course

The optional physics course remains available with:

```sh
cargo run --features physics-rapier
```

It contains the fixed collision course, dynamic body load controls, frame/physics telemetry, and a controllable capsule using Rapier's native kinematic character controller. The controller uses sliding, a 35° maximum climb angle, 30° minimum slide angle, 0.16 m ground snap, and a bounded autostep configuration.

The course is a focused physics diagnostic. It does not yet provide the spatial renderer's terrain collider, streamed collision lifecycle, or the production actor movement system.

## Latest Android observation

On 9 December 2026, the owner reported that the physics course ran at approximately 5 average FPS on the target Android device. The same testing period also reproduced a GPU out-of-memory crash in the shadow-enabled spatial renderer. No profiler trace was available to separate rendering, shadow-map, and Rapier costs; the physics-course frame rate must not be attributed to Rapier alone.

## Boundaries

- The default build remains renderer-only; the `physics-rapier` feature enables the course and physics plugin.
- This decision applies to TEUS Lab. It is not approval to copy the course or its controller implementation into TEUS.
- TEUS's authoritative 3D spatial contracts remain engine-neutral. Production integration must follow TEUS's global millimetre positions, local-origin rebasing, 16 m chunk addressing, actor capabilities, and geometry ownership boundaries.
- No performance superiority is claimed. Updated terrain rendering, controller behavior, and resource use still require representative Android verification.
