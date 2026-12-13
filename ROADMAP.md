# TEUS Lab Roadmap

## Current foundation

- [x] Stable application shell and experiment-selection home screen.
- [x] Independent experiment lifecycle with launch, restart, and return-to-lab navigation.
- [x] Remember the last selected experiment when the user-data path is writable; the owner verified experiment switching and selection persistence on Android.
- [x] Register the spatial renderer and physics course as separate experiments.
- [x] Keep the renderer-only baseline and optional Rapier course selection.
- [x] Show shared platform and graphics-adapter diagnostics on the home screen and in experiments.
- [x] Constrain the shared diagnostics overlay and retain mouse dragging plus desktop mouse-wheel scrolling.
- [x] Replace Android touch hit testing with explicit window-logical panel bounds and track gestures by window and touch ID.
- [x] Verify the replacement Android touch-scroll path on-device; the owner confirmed it works.
- [ ] Verify desktop mouse-wheel scrolling.
- [x] Constrain the physics random-body and telemetry panel and route its touch scrolling through the shared diagnostics input path.
- [x] Verify physics-panel touch scrolling on Android; the owner confirmed it works.
- [ ] Verify desktop mouse-wheel scrolling.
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
- [x] Verify grounding, obstacle collision, slopes, steps, and jumping through the physics course and spatial renderer; the owner confirmed the relevant behavior works.
- [x] Verify the shadow-caster budget changes on Android. The owner reports no measurable change: the physics course remains at approximately 5–7 FPS and the shadow-enabled spatial renderer still fails with GPU out of memory. The approximately 12 FPS no-shadow spatial result remains acceptable and is not a performance blocker. The 2026-12-13 log identifies Vulkan device loss as the primary failure; the swapchain-semaphore panic happens during teardown.
- [x] Show the physics-course device/GPU and runtime physics telemetry layout in the spatial renderer.
- [x] Report active terrain chunks, mesh geometry counts, and clearly scoped raw geometry-input payload estimates in the spatial diagnostics panel.
- [x] Replace the fixed 60-frame FPS average with a one-second rolling window and report last-frame and 95th-percentile frame times.
- [x] Add render-configuration/workload readouts to the shared spatial diagnostics panel, reporting output resolution, camera MSAA, shadow-map configuration, mesh-instance count, and referenced vertex-instance count; explicitly distinguish these informational values from GPU draw calls or timings.

- [x] Keep the rolling terrain-chunk mesh query disjoint from the player query, preventing Bevy's mutable/read-only `Transform` access conflict during spatial startup.
- [x] Publish CrashView 0.1.3 with bounded Android JNI local-reference frames and resolve the published patch release in the Lab lockfile.

## Static resource reuse increment

- [x] Keep the bounded spatial renderer's nine terrain entities and mesh asset handles resident while recycling their coordinates and rebuilding mesh data in place when the player crosses chunk boundaries.
- [x] Add repeatable 48-prop scenarios comparing one shared mesh asset against independent identical mesh assets while keeping entity transforms and material count constant.
- [x] Report recycled terrain mesh slots, benchmark prop count, and unique benchmark mesh-asset count in spatial diagnostics.
- [x] Compare terrain-window recycling and shared/unique-mesh workloads on the owner's Android device. The owner reports approximately 7 MB of GPU buffer allocation for the 32-entity shared-mesh scenario and 7 MB for the 70-entity unique-mesh scenario, with no meaningful visible performance difference beyond the buffer figure. These observations do not establish a general performance advantage for either arrangement.

## Next

- [x] Add process/system CPU and memory diagnostics, system hardware details, GPU mesh-allocator slab/allocations metrics, and Bevy render-pass CPU/GPU timing where the active backend supports timestamp queries; explicitly label unsupported timings and partial GPU-memory coverage.
- [x] Add a scenario registry with selectable spatial baseline, obstacle-approach, chunk-boundary, shared-mesh/unique-mesh prop comparisons, physics-baseline, and deterministic 64-body load scenarios.
- [x] Compare character movement using Rapier's native kinematic character controller with desktop keyboard and Android touch controls; the owner selected Rapier for the Lab.
- [x] Add character grounded/airborne and position readout; reduce physics diagnostics text to viewport-relative sizing.
- [x] Combine device/GPU diagnostics, physics telemetry, and random-body controls in one scrollable top-right physics panel; keep navigation at the top-left.
- [x] Use Bevy UI button press states for the on-screen character controls, with held movement and edge-triggered jumping.
- [x] Configure Rapier's 60 Hz interpolated timestep and report actual executed physics steps, including catch-up substeps.
- [x] Verify selection persistence and experiment switching on Android.
- [x] Record representative Android runtime and performance observations for the implemented scenarios; see the spatial renderer notes for the owner's latest shared/unique-mesh measurements.
- [x] Add Bevy render-pass CPU timing and GPU timestamp diagnostics where supported; GPU timing remains unavailable on backends without timestamp-query support.
- [x] Instrument initial terrain mesh/collider construction and later chunk-window rebuild CPU costs, including recycled mesh slots and maximum observed update time.
- [x] Verify process/memory, render timing, scenario cycling, deterministic load, and terrain-rebuild diagnostics on Android; the owner confirmed the profilers and diagnostics are working.
- [x] Verify the replacement diagnostics-panel touch scrolling on Android; the owner confirmed it works.
- [ ] Verify diagnostics-panel mouse-wheel scrolling on desktop.
- [x] Use one shadow cascade in both the spatial renderer and physics course so their shadow-pass counts are comparable.
- [x] Reduce the Android directional shadow-map resolution from 1024 × 1024 to 512 × 512, reducing shadow-map texel storage to one quarter of the previous size.
- [x] Exclude broad terrain surfaces, flat alpha-masked character/table cards, benchmark clutter, and the physics-course floor from shadow casting while preserving shadow reception.
- [x] Verify the reduced shadow-caster workload on-device; the owner confirmed it did not change the observed FPS or OOM failure. Mesh-allocator diagnostics do not report total GPU memory, and system memory readings are not GPU memory.
- [x] Align the physics-course camera's MSAA setting with the spatial renderer by explicitly disabling MSAA on both cameras, removing the previous 4× versus 1× sampling mismatch from FPS comparisons.
- [x] Add an opt-in Android GLES renderer build for a controlled comparison against the existing Vulkan default.
- [ ] Compare shadow-enabled Vulkan and GLES builds on the owner's Galaxy A12. Record backend/driver, physics-course FPS, and whether the spatial renderer reaches the same GPU OOM failure.

## Constraints

- Do not treat CI build success as Android runtime validation.
- Do not claim performance improvements without representative measurements.
- Keep the renderer-only build available and do not port Lab renderer or physics code into TEUS without an explicit integration decision.
