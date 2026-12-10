# TEUS Lab Roadmap

## Current foundation

- [x] Stable application shell and experiment-selection home screen.
- [x] Independent experiment lifecycle with launch, restart, and return-to-lab navigation.
- [x] Remember the last selected experiment when the user-data path is writable.
- [x] Register the spatial renderer and physics course as separate experiments.
- [x] Keep the renderer-only baseline and optional Rapier course selection.
- [x] Show shared platform and graphics-adapter diagnostics on the home screen and in experiments.
- [x] Constrain the shared diagnostics overlay and implement direct touch-input dragging, mouse dragging, and desktop mouse-wheel scrolling.
- [ ] Verify diagnostics scrolling on Android touch input and desktop mouse-wheel input.
- [x] Constrain the physics random-body and telemetry panel and add direct touch dragging, mouse dragging, and mouse-wheel scrolling.
- [ ] Verify physics-panel scrolling on Android touch input and desktop mouse-wheel input.
- [x] Route experiment navigation and diagnostics through the active 3D scene camera.
- [x] Use LUT-independent linear tonemapping for both 3D experiments.
- [x] Add fixed-seed, capped random-body spawn/removal controls to the physics experiment.
- [x] Add Rapier stepping and motion telemetry to the physics course.

## Current spatial renderer increment

- [x] Replace the flat 8 × 8 tile-grid floor with a 3 × 3 window of genuine 16 × 16 m 3D surface chunks, each using the TEUS-aligned 17 × 17 one-metre heightfield layout and sampled terrain anchors for existing pixel-art props/actors.
- [x] Remove the superseded physics comparison backend and retain Rapier as the only optional physics implementation.
- [x] Add one connected 49 × 49 vertex Rapier terrain collider for the active 3 × 3 render window, using the same world-space height function and internal-edge correction.
- [x] Add fixed collision proxies for the wall, table footprint, and tree trunk.
- [x] Add a controllable spatial capsule actor with Rapier's native character controller and desktop/touch inputs.
- [x] Add smooth player-follow camera framing while retaining the flexible three-quarter view.
- [x] Bring the Lab follow camera closer while preserving the three-quarter angle; production camera framing remains a TEUS design decision.
- [x] Generate adjacent chunk heights and normals from one world-space function so shared render boundaries line up exactly.
- [x] Maintain a rolling 3 × 3 render-chunk window with bounded terrain entity residency.
- [x] Verify camera follow, chunk transitions, and bounded-window recycling on Android; the owner built and installed the change and confirmed it works.
- [ ] Verify the closer camera framing, grounding, obstacle collision, slopes, steps, and jumping on Android and desktop.
- [ ] Investigate the shadow-enabled Android GPU out-of-memory failure and profile the spatial renderer's approximately 12 FPS observation and the earlier approximately 5 FPS physics-course result. The owner observed a 1× simulated/real-time ratio in the spatial scene; this indicates physics timekeeping, not healthy frame rate.
- [x] Show the physics-course device/GPU and runtime physics telemetry layout in the spatial renderer.
- [x] Report active terrain chunks, mesh geometry counts, and clearly scoped raw geometry-input payload estimates in the spatial diagnostics panel.
- [x] Replace the fixed 60-frame FPS average with a one-second rolling window and report last-frame and 95th-percentile frame times.
- [x] Add render-configuration/workload readouts to the shared spatial diagnostics panel, reporting output resolution, camera MSAA, shadow-map configuration, mesh-instance count, and referenced vertex-instance count; explicitly distinguish these informational values from GPU draw calls or timings.

## Next

- [ ] Extend runtime observation with native process/system memory and GPU-resource metrics where supported; current terrain geometry estimates are not total memory measurements.
- [ ] Add scenario registration within experiments for repeatable test cases.
- [x] Compare character movement using Rapier's native kinematic character controller with desktop keyboard and Android touch controls; the owner selected Rapier for the Lab.
- [x] Add character grounded/airborne and position readout; reduce physics diagnostics text to viewport-relative sizing.
- [x] Combine device/GPU diagnostics, physics telemetry, and random-body controls in one scrollable top-right physics panel; keep navigation at the top-left.
- [x] Use Bevy UI button press states for the on-screen character controls, with held movement and edge-triggered jumping.
- [x] Configure Rapier's 60 Hz interpolated timestep and report actual executed physics steps, including catch-up substeps.
- [ ] Verify selection persistence and experiment switching on Android.
- [ ] Record representative Android runtime and performance observations for each experiment.
- [ ] Add trustworthy CPU frame-stage and GPU timing instrumentation where Bevy/wgpu and the active Android driver expose it; do not substitute frame intervals or scene estimates for profiler measurements.
- [ ] Revisit terrain-window CPU/GPU/memory costs after on-device traversal verification.

## Constraints

- Do not treat CI build success as Android runtime validation.
- Do not claim performance improvements without representative measurements.
- Keep the renderer-only build available and do not port Lab renderer or physics code into TEUS without an explicit integration decision.
