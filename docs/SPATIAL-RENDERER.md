# Spatial renderer foundation

## Purpose

This document records the current technical state of the Lab's spatial renderer. TEUS's approved target behavior remains defined by its own [3D spatial-world architecture](https://github.com/Golden-Bastion/the-ever-unfolding-saga/blob/main/docs/design/3d-spatial-world-and-presentation.md) and [pixel-art visual direction](https://github.com/Golden-Bastion/the-ever-unfolding-saga/blob/main/docs/design/pixel-art-direction.md). This file records only what the Lab currently demonstrates and what remains to be validated.

The intended result is a genuinely three-dimensional world with a flexible three-quarter presentation and a predominantly 2D pixel-art visual identity. It is not a conventional realistic 3D art direction, nor a rigid isometric scene.

## Implemented foundation

- A single 16 × 16 m horizontal surface chunk.
- A 17 × 17 vertex heightfield sampled at one-metre intervals, including shared boundary vertices. The geometry layout mirrors TEUS's current base chunk and surface-heightfield contract.
- X/Z are horizontal, Y is elevation, and one world unit is one metre.
- A real indexed 3D triangle mesh with generated surface normals and UV coordinates.
- Smooth deterministic placeholder elevations so terrain shape, depth, normals, and lighting can be inspected without introducing a second geography implementation.
- Existing pixel-art props and animated actor planes are positioned using the same placeholder height function, keeping their ground anchors on the terrain.
- A three-quarter orthographic camera, directional light, bounded shadow cascade, nearest-neighbour image sampling, and a selectable no-shadow build remain in place.
- With `physics-rapier`, the rendered heightfield and its collider are built from one shared geometry data set: 17 × 17 vertices and the same indexed triangles. The Rapier terrain collider enables `FIX_INTERNAL_EDGES` to suppress false contact bumps along internal triangle edges.
- Rapier fixed colliders represent the terrain, a wall block, the table's smaller gameplay footprint, and the tree trunk.
- A controllable capsule player uses Rapier's native kinematic character controller, desktop keyboard input, and Android touch controls. The default build omits these physics components and controls.

## Deliberate boundaries

The sample terrain is synthetic lab data. It does not call TEUS's procedural macro-geography, use its persistent world model, or read its save data. This keeps the Lab standalone and allows renderer behavior to be exercised independently of game simulation.

A rendered sprite's dimensions and visible bounds remain presentation details. The table collider deliberately represents a smaller gameplay footprint than its wide sprite. The test heightfield remains synthetic and is not a collision or geography authority for TEUS itself.

The spatial player currently exercises local controller motion only. It is not connected to TEUS's authoritative global millimetre positions, actor capabilities, navigation, interaction reach, or world persistence.

This increment does not yet implement:

- Camera follow, zoom, rotation, or room-aware framing.
- Continuous terrain traversal across adjacent chunks.
- Multi-chunk residency, local-origin rebasing, and predictive streaming.
- Authored indoor/underground geometry, destructible structures, or water volumes.
- Integration with TEUS runtime data or the production game renderer.
- Representative Android performance, memory, or thermal measurements.

## Device observations

On 9 December 2026, the owner reported that the shadow-enabled spatial renderer crashed on the target Android device with a GPU out-of-memory failure. In the same testing period, the physics course remained launchable but averaged approximately 5 FPS. No GPU allocation breakdown or CPU/GPU profile was captured, so neither observation is attributed to one specific renderer or physics subsystem.

## Next technical sequence

1. Investigate the Android shadow-map memory failure and establish a viable mobile shadow configuration without increasing the current GPU budget.
2. Profile the approximately 5 FPS physics-course result on the target device, separating render cost from Rapier step cost before increasing scene complexity.
3. Establish camera movement and framing around traversable geometry without locking every environment to a rigid isometric grid.
4. Replace the single-chunk placeholder with deterministic adjacent chunk sampling and bounded geometry residency, preserving shared edges and explicit local origins.
5. Exercise the renderer with modular character layers and representative environment assets while measuring CPU/GPU/memory use on desktop and Android.
6. Only after these contracts are proven, decide what can be adapted into TEUS. Do not copy Lab code into TEUS automatically.
