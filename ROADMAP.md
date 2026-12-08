# TEUS Lab Roadmap

## Current foundation

- [x] Stable application shell and experiment-selection home screen.
- [x] Independent experiment lifecycle with launch, restart, and return-to-lab navigation.
- [x] Remember the last selected experiment when the user-data path is writable.
- [x] Register the spatial renderer and physics course as separate experiments.
- [x] Keep the renderer-only baseline and optional Avian/Rapier feature selection.
- [x] Show shared platform and graphics-adapter diagnostics on the home screen and in experiments.
- [x] Constrain the shared diagnostics overlay and implement direct touch-input dragging, mouse dragging, and desktop mouse-wheel scrolling.
- [ ] Verify diagnostics scrolling on Android touch input and desktop mouse-wheel input.
- [x] Constrain the physics random-body and telemetry panel and add direct touch dragging, mouse dragging, and mouse-wheel scrolling.
- [ ] Verify physics-panel scrolling on Android touch input and desktop mouse-wheel input.
- [x] Route experiment navigation and diagnostics through the active 3D scene camera.
- [x] Use LUT-independent linear tonemapping for both 3D experiments.
- [x] Add fixed-seed, capped random-body spawn/removal controls to the physics experiment.
- [x] Add physics timing and motion telemetry for matched-load backend comparisons.

## Next

- [ ] Extend runtime observation with broader resource/memory metrics where supported.
- [ ] Add scenario registration within experiments for repeatable test cases.
- [x] Add Avian MoveAndSlide and Rapier native kinematic character-controller tests with desktop keyboard and Android touch controls.
- [x] Add character grounded/airborne and position readout; reduce physics diagnostics text to viewport-relative sizing.
- [x] Combine device/GPU diagnostics, physics telemetry, and random-body controls in one scrollable top-right physics panel; keep navigation at the top-left.
- [x] Use Bevy UI button press states for the on-screen character controls, with held movement and edge-triggered jumping.
- [x] Configure Rapier's 60 Hz interpolated timestep and report actual executed physics steps, including catch-up substeps.
- [ ] Verify character movement, ramp handling, low/high steps, jumping, and collision response on Android and desktop.
- [ ] Compare character-controller behavior under matched load, recording Avian's fixed-step and Rapier's interpolated-step behavior separately.
- [ ] Verify selection persistence and experiment switching on Android.
- [ ] Record representative Android runtime and performance observations for each experiment.

## Constraints

- Do not treat CI build success as Android runtime validation.
- Do not claim performance improvements without representative measurements.
- Do not select or port a physics backend into TEUS until the required runtime and controller comparisons are complete.
