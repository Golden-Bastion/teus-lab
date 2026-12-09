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

## Deliberate boundaries

The sample terrain is synthetic lab data. It does not call TEUS's procedural macro-geography, use its persistent world model, or read its save data. This keeps the Lab standalone and allows renderer behavior to be exercised independently of game simulation.

A rendered sprite's dimensions and visible bounds remain presentation details. The terrain mesh is not yet a collision source, and actor visual placement does not establish movement, navigation, interaction reach, or authoritative global positions.

This increment does not yet implement:

- Rapier collision from terrain or structure geometry.
- Player-controlled 3D traversal or actor capabilities.
- Camera follow, zoom, rotation, or room-aware framing.
- Multiple chunk residency, origin rebasing, or predictive streaming.
- Authored indoor/underground geometry, destructible structures, or water volumes.
- Integration with TEUS runtime data or the production game renderer.
- Representative Android performance, memory, or thermal measurements.

## Next technical sequence

1. Add Rapier-backed collision for the generated surface and representative modular geometry; keep the physics integration behind the optional `physics-rapier` feature.
2. Add a controllable spatial actor using the selected physics backend, then validate grounding, slopes, steps, jumping, and terrain transitions.
3. Establish camera movement and framing around actual traversable geometry without locking every environment to a rigid isometric grid.
4. Replace the single-chunk placeholder with deterministic adjacent chunk sampling and bounded geometry residency, preserving shared edges and explicit local origins.
5. Exercise the renderer with modular character layers and representative environment assets while measuring CPU/GPU/memory use on desktop and Android.
6. Only after these contracts are proven, decide what can be adapted into TEUS. Do not copy Lab code into TEUS automatically.

## Validation status

The Lab code and scene have not yet been built or run as part of this change. CI formatting and Clippy are the repository's automated checks. The project owner remains responsible for APK installation, runtime inspection, graphics-backend observations, and representative hardware profiling. A successful build alone will not establish Android runtime support or production readiness.
