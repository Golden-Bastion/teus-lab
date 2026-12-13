# Spatial renderer foundation

## Purpose

This document records the current technical state of the Lab's spatial renderer. TEUS's approved target behavior remains defined by its own [3D spatial-world architecture](https://github.com/Golden-Bastion/the-ever-unfolding-saga/blob/main/docs/design/3d-spatial-world-and-presentation.md) and [pixel-art visual direction](https://github.com/Golden-Bastion/the-ever-unfolding-saga/blob/main/docs/design/pixel-art-direction.md). This file records only what the Lab currently demonstrates and what remains to be validated.

The intended result is a genuinely three-dimensional world with a flexible three-quarter presentation and a predominantly 2D pixel-art visual identity. It is not a conventional realistic 3D art direction, nor a rigid isometric scene.

## Implemented foundation

- A rolling 3 × 3 window of nine adjacent 16 × 16 m horizontal render chunks.
- Each render chunk uses a 17 × 17 vertex heightfield sampled at one-metre intervals, including shared boundary vertices. The geometry layout mirrors TEUS's current base chunk and surface-heightfield contract.
- One deterministic world-space height function produces identical positions and normals at shared edges between neighboring chunks.
- The 3 × 3 render window is recentered around the player when `physics-rapier` is enabled; terrain mesh residency is capped at nine chunks. The nine chunk entities and their mesh asset handles are retained and reassigned to new coordinates on window shifts instead of despawning and recreating entities/assets. Mesh vertex/index data is still regenerated for each newly assigned chunk, and the renderer still has to process the updated mesh data.
- X/Z are horizontal, Y is elevation, and one world unit is one metre.
- A real indexed 3D triangle mesh with generated surface normals and UV coordinates.
- Smooth deterministic placeholder elevations so terrain shape, depth, normals, and lighting can be inspected without introducing a second geography implementation.
- Existing pixel-art props and animated actor planes are positioned using the same placeholder height function, keeping their ground anchors on the terrain.
- A closer, smoothly following camera preserves the flexible three-quarter orthographic framing; it does not rotate or snap to an isometric grid.
- With `physics-rapier`, the spatial renderer uses the same scrollable top-right diagnostics-panel layout as the physics course: device/GPU information, a one-second rolling FPS average, last-frame and 95th-percentile frame times, Rapier step/simulation telemetry, player grounded/airborne state and position, and terrain residency.
- The simulation/real-time ratio reports whether physics time advances at the same rate as wall-clock time. A value near 1× is compatible with low render FPS because Rapier may execute multiple fixed steps between rendered frames.
- Terrain diagnostics report active render chunks, mesh vertex/triangle counts, approximate raw CPU geometry-input payload sizes for render meshes and the connected collider, and the number of retained mesh slots reassigned on the last window shift. They explicitly exclude engine/backend overhead and GPU allocations.
- Two repeatable spatial workload scenarios spawn 48 static props with identical transforms and one shared material: one uses a single shared mesh asset, the other uses 48 independent but identical mesh assets. Diagnostics report prop entity count and unique mesh-asset count. This isolates asset sharing while keeping scene entity count and material count constant; it does not claim a specific GPU draw-call count or guarantee that the backend uses hardware instancing.
- The default spatial scene disables directional shadow maps and uses a hybrid ground-shadow path: shared radial decals for contact/blob shadows and authored transparent silhouettes for large static props. The physics course retains its independent real-time shadow-map experiment. The `no-shadow-maps` feature remains available for that experiment.
- The shared spatial diagnostics panel includes informational render-configuration/workload readouts: physical output resolution/scale factor, camera MSAA, shadow enablement/map size, mesh-instance count, and referenced vertex-instance count. These are not interactive settings; mesh instances are not GPU draw calls, and the panel does not present frame intervals or scene estimates as CPU/GPU profiler timings.
- With `physics-rapier`, the render chunks are paired with one connected 49 × 49 vertex / 48 × 48 m Rapier trimesh collider for the active window. The collider uses the same world-space height function and `FIX_INTERNAL_EDGES`, making render-chunk seams internal to one collider.
- Rapier fixed colliders represent the terrain, a wall block, the table's smaller gameplay footprint, and the tree trunk.
- A controllable capsule player uses Rapier's native kinematic character controller, desktop keyboard input, and Android touch controls. The default build omits these physics components and controls.

## Deliberate boundaries

The sample terrain is synthetic lab data. It does not call TEUS's procedural macro-geography, use its persistent world model, or read its save data. This keeps the Lab standalone and allows renderer behavior to be exercised independently of game simulation.

A rendered sprite's dimensions and visible bounds remain presentation details. The table collider deliberately represents a smaller gameplay footprint than its wide sprite. The test heightfield remains synthetic and is not a collision or geography authority for TEUS itself.

The spatial player currently exercises local controller motion only. Chunk coordinates are used to manage the Lab's bounded window, but transforms remain floating-point world coordinates. The player is not connected to TEUS's authoritative global millimetre positions, actor capabilities, navigation, interaction reach, or world persistence.

This increment does not yet implement:

- Camera zoom, rotation, or room-aware framing.
- Predictive/asynchronous streaming beyond the bounded 3 × 3 window.
- Local-origin rebasing; the prototype still uses floating-point world transforms and is not designed for unbounded travel.
- Authored indoor/underground geometry or water volumes. Destructible environments are explicitly out of scope for TEUS.
- Integration with TEUS runtime data or the production game renderer.
- Total GPU memory including textures, shadow maps, swapchain and driver allocations; the shared diagnostics panel exposes only Bevy mesh-allocator slab measurements plus process/system CPU and RAM. GPU render timings are unavailable on backends without timestamp-query support. System-information values are sampled asynchronously and may be stale relative to the current frame.

## Device observations

On 9 December 2026, the owner reported that the shadow-enabled spatial renderer crashed on the target Android device with a GPU out-of-memory failure. On 12 December 2026, the owner reported that the shadow-enabled physics course runs without crashing but averages approximately 5–7 FPS, while the spatial renderer still crashes with an out-of-memory failure. The failing allocation has not been isolated. The `no-shadow-maps` build option remains available.

On 10 December 2026, the owner reported that the spatial renderer averaged approximately 12 FPS on-device, while the reported simulated/real-time ratio remained at 1× without noticeable variation. The ratio means Rapier's simulated time was keeping pace with real time; it does not mean rendering was keeping up with the display refresh rate. No CPU/GPU profiler trace, allocation breakdown, or frame-time distribution was captured, so the low FPS is not attributed to a specific subsystem. The owner subsequently confirmed that spatial presentation is smooth and acceptable and asked to leave the approximately 12 FPS observation alone unless it becomes a real problem; it is not being treated as a performance target.

The owner also noted that the camera felt too distant and that the chunk-recycling boundary was visible. The Lab camera has since been brought closer. The owner later confirmed that traveling across several chunks and back worked without observed chunk-transition or collision problems. The visible chunk boundary is intentionally retained as a streaming diagnostic in this experiment; it is not an approved production-game presentation. TEUS should avoid visible chunk pop-in, but its production streaming/transition design remains a separate decision and must not inherit this Lab behavior by default.

## Runtime diagnostics and scenarios

The shared diagnostics panel reports system hardware information, process/system CPU and RAM readings, Bevy mesh-allocator slab size/allocation count, and render-pass CPU/GPU spans where supported. Mesh allocator readings cover mesh buffers only, not all GPU memory. GPU timestamp data is available only on supported backends; the UI reports it as unavailable otherwise. System information is collected asynchronously and can be stale relative to the current frame. The owner confirmed that the profiler and diagnostics displays are working.

The experiment navigation provides a **Next scenario** control. Spatial scenarios start at the default position, beside the table collider, or one metre before the east chunk boundary, and include shared-mesh and unique-mesh 48-prop workloads. Physics scenarios use the default course or load 64 fixed-seed randomized bodies. Scenario selection is session-local and restarts the active experiment. The owner has verified experiment switching and selection persistence on Android.

On the owner's Android device, the shared-mesh scenario (32 entities) and unique-mesh scenario (70 entities) each reported approximately 7 MB of GPU buffer allocation. No meaningful visible performance difference was observed beyond that allocation reading. These are device-specific observations, not a general benchmark result or evidence that either arrangement is faster.

Spatial terrain diagnostics report initial mesh/collider build time and subsequent window-update CPU time, mesh-data rebuild time, collider rebuild time, recycled mesh-slot count, maximum update time, and cumulative update time. The render window retains nine entities and mesh handles; each shift rewrites the mesh data of outgoing slots and moves them to the missing coordinates. The collider is still rebuilt when the window shifts. These measurements cover CPU-side geometry preparation and command queuing; they do not measure GPU upload completion or total memory use. The owner reports that the profiler and diagnostics are functioning and has exercised chunk travel in both directions without observing a streaming or collision issue.

## Static resource reuse increment

The terrain window now uses a fixed nine-slot mesh cache. Crossing a chunk boundary does not create or destroy terrain entities or mesh assets; it regenerates the mesh data in the outgoing slots and reassigns those slots to the missing chunk coordinates. This bounds mesh-asset/entity residency and avoids repeated asset allocation, but does not cache the generated geometry for previously visited coordinates. The connected Rapier terrain collider is still rebuilt when the window shifts.

The shared/unique prop scenarios compare mesh-handle reuse independently of entity count and material count. The owner's Android observation was approximately 7 MB of GPU buffer allocation for both the 32-entity shared-mesh scenario and the 70-entity unique-mesh scenario, with no meaningful visible performance difference beyond that reading. This is a device-specific observation; shared mesh handles are not demonstrated to reduce GPU buffer allocation or improve frame performance in this test.

## Hybrid ground shadows

The spatial renderer's default path uses ground-space shadow decals rather than directional shadow maps. Dynamic actors use a shared 32 × 32 radial-gradient texture, plane mesh, and unlit blended material. Static simple props can use the same radial contact fallback; large static props can instead use an authored transparent silhouette texture on the shared plane mesh. The player decal remains anchored to the ground and expands as the player rises. The tree in the Lab scene demonstrates the authored-silhouette path. The physics course retains its independent shadow-map experiment.

GroundShadowProfile values describe footprint, ground offset, light offset, elevation expansion, and the requested representation. Authored image alpha defines silhouette and edge softness; material opacity is shared by all instances using the same image/profile.

Static terrain and architectural surfaces carry baked vertex colours. Terrain lighting is generated deterministically alongside each heightfield mesh, including a small height-neighbourhood occlusion estimate; wall faces and the tree proxy receive per-surface or per-normal lighting at mesh creation. These surfaces use unlit materials so their vertex colours represent baked illumination instead of being multiplied by the runtime directional light. Dynamic actors and the movable player remain on their existing material path. See [Baked environment lighting](BAKED-LIGHTING.md) for authoring rules and limitations.

The owner built and tested all scenarios on Android and reports that the hybrid-shadow build no longer crashes. This confirms stability for those tested scenarios, not a measured FPS or GPU-memory improvement. See [the hybrid shadow architecture](SHADOW-ARCHITECTURE.md) for the data contract and asset-authoring rules.
