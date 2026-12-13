# TEUS Lab

TEUS Lab is a standalone development environment for rendering, physics, animation, terrain, streaming, and other technical experiments supporting **The Ever-Unfolding Saga**. It is not a production game build or a dependency of TEUS.

## Lab shell

The application starts at a stable experiment-selection screen. Experiments are registered independently and run inside the same application lifecycle. Use the on-screen **Return to lab** control or Escape/Backspace to leave an experiment; use **Restart experiment** to relaunch the current one without restarting the app.

The last selected experiment is remembered in app-private storage on Android, and in the user's home directory on desktop (or the directory selected by `TEUS_LAB_CONFIG_DIR`). If that preference cannot be read or written, the lab still starts normally. The owner has verified experiment switching and selection persistence on Android.

The shell is responsible for application startup, experiment selection, navigation, lifecycle cleanup, and shared device/graphics diagnostics. Experiment modules own their own scenes and systems. New experiments should be added as independent plugins rather than changing the application's startup path.

A diagnostics panel is visible on the home screen and during experiments. It reports the desktop platform or Android manufacturer/model, architecture, selected graphics adapter, wgpu backend, adapter type, driver details, and vendor/device identifiers. Adapter information is read from Bevy's active renderer; it is not inferred from the operating system or a manually selected backend. It also reports system OS/kernel, CPU model/core count, physical RAM, process/system CPU use, process RAM, mesh-allocator GPU buffer slabs/allocations, and render-pass CPU/GPU timing where the active backend supports timestamp queries. System information is refreshed asynchronously and may lag behind the current frame. Mesh-allocator values cover Bevy's mesh buffers only; they exclude texture, shadow-map, swapchain, and driver allocations and are not total VRAM usage. GPU render timing is unavailable on backends without timestamp-query support and is shown as such rather than as zero. The compact home/renderer-only panel is constrained to 45% of the viewport height; physics-enabled experiment panels expand to 68% with a 76% maximum to accommodate runtime telemetry. Android touch scrolling uses explicit window-logical panel bounds, with each gesture tracked by its originating window and touch ID. The owner has installed the updated APK and confirmed that touch scrolling now works. Mouse dragging and desktop mouse-wheel scrolling remain separate input paths; desktop mouse-wheel verification is still pending.

On experiment screens, the scene's 3D camera is also the default UI camera. Navigation controls and diagnostics are routed through that camera instead of a second compositing camera. Both 3D experiments explicitly use linear tonemapping, so the renderer-only Android build does not depend on optional tonemapping LUT assets. Use **Next scenario** in the experiment navigation to cycle through each experiment's registered repeatable setups; changing scenarios restarts that experiment while preserving the selected scenario for the current app session.

## Available experiments

### Spatial renderer

The Bevy 0.20 spatial experiment is now a genuine 3D surface scene rather than a flat tile-grid presentation. Its initial terrain window contains nine adjacent 16 × 16 m render chunks. Each chunk uses a 17 × 17 vertex heightfield at one-metre intervals, matching TEUS's current base chunk and surface-sampling contract. X/Z are horizontal, Y is elevation, and one Bevy world unit represents one metre.

The height values come from one deterministic world-space function, so neighboring chunks produce identical shared-edge heights and normals. They are still synthetic Lab data: they do not reproduce TEUS macro-geography or read TEUS world/save data. Pixel-art character and prop planes remain presentation assets anchored to sampled terrain heights; they do not define collision geometry or gameplay footprints. The closer follow camera uses a flexible three-quarter orthographic view rather than a locked isometric projection.

With `physics-rapier` enabled, the spatial scene spawns a controllable capsule player and smoothly follows it with the three-quarter camera. The render window recenters as the player crosses chunk boundaries and keeps a bounded 3 × 3 set of terrain chunks resident. Collision uses one connected 49 × 49 vertex Rapier trimesh covering that same 48 × 48 m window, so adjacent render-chunk seams are internal edges of one collider rather than separate collider borders. Wall, table-footprint, and tree-trunk collision proxies remain in the starting area. Use WASD or arrow keys and Space on desktop, or the on-screen D-pad and Jump control on touch devices.

The spatial renderer's render-configuration and workload readouts are integrated into the existing scrollable diagnostics panel. They report physical output resolution and scale factor, camera MSAA, directional-shadow enablement and configured shadow-map size, mesh-instance count, and referenced vertex-instance count. These values are informational; they are not live configuration controls. Mesh instances are only a scene workload indicator; they are not actual GPU draw calls. Terrain diagnostics additionally time initial chunk-mesh and collision construction, then report chunk-window update CPU time, collider rebuild time, mesh-generation time, and how many of the nine retained mesh slots were reassigned on each window shift. The nine terrain entities and their mesh asset handles are reused; mesh vertex data is regenerated for the newly assigned coordinates. This avoids repeated entity and mesh-asset creation, but it does not eliminate terrain geometry generation or GPU buffer updates. These timings cover synchronous CPU-side construction and command queuing, not GPU upload or completion. The spatial scene also uses the same scrollable top-right diagnostics panel layout as the physics course. It combines device/GPU details, a one-second rolling FPS average, last-frame time and 95th-percentile frame time, executed Rapier steps, simulated/real-time ratio, average step cost, player grounded/airborne state and position, and terrain residency. Terrain diagnostics show the active chunk count, mesh vertex/triangle counts, and raw geometry input estimates for render meshes and the connected collider. Those estimates exclude engine/backend overhead and GPU allocations; they are not total memory measurements. Build with `--features physics-rapier` to enable spatial collision, the player, camera follow, the extended diagnostics panel, terrain-window metrics, and repeatable spatial scenarios. The renderer-only build displays the initial 3 × 3 area without a controllable player and retains the compact shared hardware/runtime diagnostics panel.

Terrain residency is bounded to nine render chunks and one connected collision mesh. The panel reports raw geometry input payloads, not total process, GPU, or physics-backend memory. Predictive/asynchronous streaming beyond this 3 × 3 window, local-origin rebasing, zoom/rotation controls, authoritative world integration, and measured device budgets are not yet implemented. See [the spatial renderer foundation](docs/SPATIAL-RENDERER.md) for the current boundary and next steps.

Its images are local copies under `data/assets/spatial/`; the image loader does not import TEUS code.

The prototype uses one directional shadow-casting light, one cascade, and a 36-world-unit maximum shadow distance. The Android shadow map is 512 × 512; desktop remains 2048 × 2048. Shadow casting is restricted to geometry that contributes useful silhouettes: terrain and flat alpha-masked character/table cards remain shadow receivers but do not enter the shadow pass, and the repeatable prop-load clutter does not cast shadows. The physics course floor is likewise receiver-only; its ramps, obstacles, and moving test bodies still cast shadows. The `no-shadow-maps` build feature remains available, and L toggles shadows at runtime in the spatial renderer.

The owner tested the 0.7.4 shadow-caster reduction on a Galaxy A12 (PowerVR Rogue GE8320, Vulkan). It did not change the result: the physics course still averages approximately 5–7 FPS, and entering the spatial renderer causes a GPU device-loss error reported as out of memory. The subsequent Vulkan swapchain-semaphore panic occurs during teardown after device loss and is not the initial failure. In this single-camera, one-cascade scene, the configured 512 × 512 `Depth32Float` shadow layer is only about 1 MiB of texel storage, so its nominal size alone does not explain the device-wide OOM. The allocation that fails remains unidentified.

The physics-course camera now explicitly disables MSAA to match the spatial camera. The Android APK workflow also offers an opt-in GLES backend build while keeping Vulkan as the default. Comparing the same shadow-enabled scenes on both backends is the next diagnostic step; neither backend is currently claimed to solve the problem.

### Physics course (Rapier)

Rapier 0.37 is the selected physics backend for the lab. Build the optional course with:

```sh
cargo run --features physics-rapier
```

The course includes a floor, 20° and 40° ramps, two step heights, a wall, and falling sphere, capsule, and box bodies. On-screen controls add and remove up to 128 randomized test bodies. The generated sequence is fixed-seed for repeatable runs. The default build remains renderer-only.

The physics screen also includes a controllable capsule character. Use WASD or the arrow keys and Space on desktop, or the on-screen D-pad and Jump control on touch devices. Rapier uses its native kinematic character controller with a 35° maximum climb angle, 30° minimum slide angle, 0.16 m ground snap, and autostep up to 0.35 m high with 0.25 m minimum width.

The physics panel reports a one-second rolling FPS average, last-frame time and 95th-percentile frame time, executed physics steps per real-time second (including Rapier catch-up substeps), simulation-time advancement relative to real time, approximate measured cost per executed step, and a dedicated drop probe's height, vertical speed, and time to floor contact. The `Sim/real` ratio reports time advancement, not rendering performance: a value near 1× means simulated time is keeping pace with real time even when FPS is low. The controller readout reports the active backend controller, grounded/airborne state, and character position. The panel is height-constrained and uses the shared touch-scroll capture path. The owner confirmed Android touch scrolling works; mouse dragging and desktop mouse-wheel scrolling use separate input paths.

Rapier uses a 60 Hz interpolated timestep, executing catch-up steps when rendered frames take longer than 1/60 second. Moving rigid bodies use transform interpolation for smoother display between physics steps. Catch-up work can increase CPU use, so the updated configuration needs fresh device measurements.

The owner selected Rapier after device-side comparison: character movement felt smoother than the previous implementation, and no meaningful frame-rate difference was observed. This is a qualitative project decision, not a measured Rapier performance advantage. The lab choice does not automatically select or port a physics implementation into TEUS. See [the physics decision record](docs/PHYSICS-BACKEND-EXPERIMENT.md). Android touch scrolling is verified working by the owner; desktop mouse-wheel scrolling remains awaiting verification.

## Runtime diagnostics and repeatable scenarios

The shared panel combines hardware details with Bevy system-information and rendering diagnostics. Process/system CPU, process RAM, system RAM use, CPU model/core count, and physical RAM details are displayed where the platform exposes them. The Bevy mesh allocator reports slab bytes and allocation count for mesh GPU buffers; this is not a total GPU-memory figure and excludes textures, render targets, shadow maps, swapchain buffers, and driver allocations.

Bevy's render diagnostics report CPU elapsed time for render passes and GPU elapsed time when the graphics backend supports timestamp queries (Vulkan and DirectX 12). Other backends report CPU timing only; missing GPU timings are displayed as unavailable. System-information sampling is asynchronous and may not describe the current frame. The owner confirmed that the profiler and diagnostics displays are working.

With `physics-rapier` enabled, the navigation panel exposes **Next scenario** for experiment-owned repeatable setups. Spatial scenarios are the baseline start, an obstacle-approach start near the table collider, a start one metre before the east chunk boundary, and two controlled 48-prop comparisons: shared mesh assets versus independent identical mesh assets. Both prop scenarios keep entity count, transforms, and material count constant; only mesh-asset sharing differs. Diagnostics report prop count and unique mesh-asset count, not actual GPU draw calls or guaranteed hardware instancing. Physics scenarios are the default course and a deterministic 64-rigid-body load. Selecting a scenario restarts the active experiment; the selection is session-local and does not alter saved user preferences. The owner has verified experiment switching and selection persistence on Android.

On the owner's Android device, the shared-mesh scenario (32 entities) and unique-mesh scenario (70 entities) each reported approximately 7 MB of GPU buffer allocation. No meaningful visible performance difference was observed beyond that allocation reading. These are device-specific observations, not a general benchmark result or evidence that either arrangement is faster.

Spatial terrain diagnostics time initial mesh and collider construction plus subsequent terrain-window updates. The nine render-chunk entities and mesh handles remain resident and are reassigned to newly needed coordinates; their vertex/index data is rebuilt in place. The collider is still rebuilt on a shift. Timings measure synchronous CPU-side construction and command queuing, not GPU upload/completion or total resource residency. The owner reports that the profiler and diagnostics are functioning, and has exercised travel across several chunks and back without observing a streaming or collision issue.

## Run on desktop

```sh
cargo run
cargo run --features no-shadow-maps
cargo run --features physics-rapier
```

## Android

The Android project is under `android/`. The Android APK workflow produces debug-signed APKs for ARM64 and x86_64 and exposes independent `no_shadow_maps`, `physics_backend` (`none` or `rapier`), and `renderer_backend` (`vulkan` or `gles`) choices. Vulkan remains the normal default. The opt-in GLES build is a backend comparison for the PowerVR Vulkan OOM investigation, not a claim that GLES is faster or more reliable. The activity copies `data/assets/` into app-private storage before Bevy starts.

Use the **Android APK** workflow's `workflow_dispatch` action to choose the ABI, physics backend, renderer backend, and shadow-map variant. The equivalent Rust feature for the GLES variant is `android-gles`.

## CI and build caches

Pull-request checks run only when Rust source, Cargo manifests/configuration, Rust toolchain files, or workflow files change. `Cargo.lock`-only changes are excluded because the cache-warmup workflow generates and commits lockfile updates itself. Documentation-only, artwork-only, and other non-code-only changes are ignored by automatic CI triggers. Main-branch changes use the same path filter for Rust Cache Warmup. Manual desktop and Android build workflows remain available through `workflow_dispatch`.

When triggered, pull requests run formatting and Clippy checks. The formatting job applies `cargo fmt --all` and pushes a formatting commit to same-repository PR branches when needed; fork PR branches are not modified. Clippy checks the renderer-only baseline and the optional Rapier configuration:

```sh
cargo clippy -- -D warnings
cargo clippy --features physics-rapier -- -D warnings
```

Automated test suites are intentionally not run by the current CI configuration.

Changes to Rust sources, Cargo configuration, or workflows on `main` trigger **Rust Cache Warmup**. Before warming the cache, it resolves the dependency graph with `cargo metadata` and commits any resulting `Cargo.lock` update to `main` using the project's `SYNC_PUSH_TOKEN` and the owner's GitHub identity. The generated lockfile commit does not start a second warm-up run. The workflow then checks out the updated `main` and populates the shared Clippy dependency cache for the default and Rapier configurations. PR Clippy jobs reuse that cache but still compile and analyze the current lab source. Manual desktop builds keep reusable Rust caches per target. Android builds keep reusable Rust caches per ABI, physics backend, renderer backend, and shadow-map configuration, as well as cached Android NDK and Gradle dependency state.

Desktop and Android builds can also be dispatched manually through the **CI** and **Android APK** workflows. A successful CI build is not a substitute for runtime verification on representative hardware.

## Experiment rules

1. Keep experiments modular and independent of TEUS gameplay systems.
2. Preserve the renderer-only baseline and the no-shadow build option.
3. Keep desktop and Android paths independently selectable.
4. Record hardware, graphics backend, configuration, logs, results, and unresolved questions.
5. Keep Rapier as the selected physics backend unless the owner explicitly reopens that decision.
6. Do not port experimental code into TEUS without an explicit integration decision.

## Licensing

TEUS Lab source code and project files are licensed under the **Apache License 2.0**; see [LICENSE](LICENSE).

The copied TEUS artwork under `data/assets/spatial/` is excluded from that license and remains licensed under **CC BY-NC-ND 4.0**, Copyright © 2026 right-ward. See [LICENSE-CONTENT](LICENSE-CONTENT) and the [asset-folder notice](data/assets/spatial/README.md).
