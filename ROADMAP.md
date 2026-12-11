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
- [ ] Investigate the shadow-enabled Android GPU out-of-memory failure. The owner later confirmed that spatial presentation is smooth and acceptable despite the approximately 12 FPS readout; do not treat that number as a current performance blocker or change rendering quality without a reproducible issue.
- [x] Show the physics-course device/GPU and runtime physics telemetry layout in the spatial renderer.
- [x] Report active terrain chunks, mesh geometry counts, and clearly scoped raw geometry-input payload estimates in the spatial diagnostics panel.
- [x] Replace the fixed 60-frame FPS average with a one-second rolling window and report last-frame and 95th-percentile frame times.
- [x] Add render-configuration/workload readouts to the shared spatial diagnostics panel, reporting output resolution, camera MSAA, shadow-map configuration, mesh-instance count, and referenced vertex-instance count; explicitly distinguish these informational values from GPU draw calls or timings.

- [x] Keep the rolling terrain-chunk mesh query disjoint from the player query, preventing Bevy's mutable/read-only `Transform` access conflict during spatial startup.
- [ ] Publish CrashView 0.1.3 with bounded Android JNI local-reference frames, then let the Lab lockfile sync resolve the compatible crates.io patch release.

## Static resource reuse increment

- [x] Keep the bounded spatial renderer's nine terrain entities and mesh asset handles resident while recycling their coordinates and rebuilding mesh data in place when the player crosses chunk boundaries.
- [x] Add repeatable 48-prop scenarios comparing one shared mesh asset against independent identical mesh assets while keeping entity transforms and material count constant.
- [x] Report recycled terrain mesh slots, benchmark prop count, and unique benchmark mesh-asset count in spatial diagnostics.
- [ ] Compare terrain-window shift CPU time and mesh-allocator behavior before/after recycling on Android; confirm the nine mesh allocations remain stable across repeated boundary crossings.
- [ ] Compare shared-mesh and unique-mesh prop scenarios on Android and desktop, recording FPS/frame-time, CPU/GPU timings where supported, mesh allocator data, and visual correctness. Do not infer draw-call reduction from asset-handle reuse alone.

## Next

- [x] Add process/system CPU and memory diagnostics, system hardware details, GPU mesh-allocator slab/allocations metrics, and Bevy render-pass CPU/GPU timing where the active backend supports timestamp queries; explicitly label unsupported timings and partial GPU-memory coverage.
- [x] Add a scenario registry with selectable spatial baseline, obstacle-approach, chunk-boundary, shared-mesh/unique-mesh prop comparisons, physics-baseline, and deterministic 64-body load scenarios.
- [x] Compare character movement using Rapier's native kinematic character controller with desktop keyboard and Android touch controls; the owner selected Rapier for the Lab.
- [x] Add character grounded/airborne and position readout; reduce physics diagnostics text to viewport-relative sizing.
- [x] Combine device/GPU diagnostics, physics telemetry, and random-body controls in one scrollable top-right physics panel; keep navigation at the top-left.
- [x] Use Bevy UI button press states for the on-screen character controls, with held movement and edge-triggered jumping.
- [x] Configure Rapier's 60 Hz interpolated timestep and report actual executed physics steps, including catch-up substeps.
- [ ] Verify selection persistence and experiment switching on Android.
- [ ] Record representative Android runtime and performance observations for each experiment.
- [x] Add Bevy render-pass CPU timing and GPU timestamp diagnostics where supported; GPU timing remains unavailable on backends without timestamp-query support.
- [x] Instrument initial terrain mesh/collider construction and later chunk-window rebuild CPU costs, including recycled mesh slots and maximum observed update time.
- [ ] Verify the new process/memory, render timing, scenario cycling, deterministic load, and terrain-rebuild diagnostics on Android and desktop; record actual device/backend observations.
- [ ] Use the first representative measurements to decide whether terrain-window generation, mesh allocation, collision rebuilding, or shadow resources need a separate optimization. Current mesh allocator diagnostics are not total GPU memory, and system memory readings are not GPU memory.

## Constraints

- Do not treat CI build success as Android runtime validation.
- Do not claim performance improvements without representative measurements.
- Keep the renderer-only build available and do not port Lab renderer or physics code into TEUS without an explicit integration decision.
