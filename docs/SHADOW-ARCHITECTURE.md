# Hybrid ground-shadow architecture

## Decision

The spatial renderer must not require runtime shadow maps to communicate grounding, object height, or broad lighting direction. The default path uses inexpensive ground-space representations. Real-time shadow maps remain an optional experiment and are not part of the default scene.

This is a renderer architecture decision for the Lab only. It is not authorization to port Lab code into TEUS.

## Shadow data contract

World objects describe the shadow they need without depending on a particular rendering technique. A shadow description should carry:

- a ground-space anchor, independent of the visible mesh or sprite bounds;
- a footprint or silhouette reference;
- an optional height/elevation above the ground;
- opacity and softness;
- a light-direction/offset hint where the selected representation can use it;
- a representation hint (contact, blob, authored sprite, baked).

The rendering layer selects a supported representation. Gameplay, physics, and world simulation must not depend on shadow-map components or renderer-specific materials.

## Default representations

### Dynamic entities: procedural blob/contact shadows

Use one small radial-gradient texture shared by all shadows and one shared ground-plane mesh/material. Shadows are ground-space decals, not child geometry that rises with the entity. Their X/Z position follows the entity while their Y remains anchored to the ground.

Elevation can expand and soften the footprint and reduce apparent contact. The initial implementation may use a fixed-opacity radial texture if per-instance opacity would require material duplication; do not create one texture or material per entity.

### Static environment: reusable ground decals

Use the same radial representation for initial static contact shadows beneath the spatial scene's tree, table, and wall. This is a low-cost placeholder and a test of the common data path, not the final art treatment.

### Authored silhouettes and baked environment lighting

Support these as later content workflows. Large props such as trees and buildings can supply separate pre-rendered ground silhouettes. Static terrain/building lighting can be baked into textures or authored vertex colours. These are asset-pipeline additions, not reasons to retain runtime shadow-map passes.

### Optional real-time shadows

Keep shadow maps as an explicitly selected high-end/diagnostic option only. The default Android and desktop spatial scene must not allocate directional shadow maps. Do not silently fall back to a shadow map when a cheaper representation is missing.

## Resource and performance constraints

- Share the radial texture, mesh, and material across all blob/contact shadows.
- Avoid per-entity render targets, generated textures, and unique materials.
- Keep shadow geometry simple and ground-aligned.
- Keep shadow rendering independent of physics backend availability.
- Preserve the no-shadow-map build configuration as a useful baseline, but do not confuse it with the hybrid path.
- Measure on the owner's Galaxy A12 before claiming performance or memory improvements.

## Implementation sequence

1. Introduce a dedicated ground-shadow module and shared procedural radial asset.
2. Add ground-anchored following shadows for the animated actor and controllable character; add static contact decals to representative props.
3. Disable runtime directional shadow maps in the default spatial scene and remove shadow-map-only setup from the default path.
4. Expose the active shadow representation in diagnostics and update the spatial-renderer documentation.
5. Keep authored silhouette sprites, baked environment lighting, and opt-in real-time shadow maps as separately scoped follow-ups.

## Acceptance criteria

- The default spatial renderer does not configure or allocate a directional shadow map.
- The player shadow remains on the ground while the character moves and jumps.
- Moving actor shadows follow their ground-space anchors.
- Multiple shadows share one texture, one mesh, and one material.
- Static prop contact shadows are visible without shadow-map rendering.
- Exiting/restarting the experiment cleans up shadow entities with the rest of the scene.
- The same default behavior is available in renderer-only and Rapier builds.
- Runtime FPS, GPU memory, and visual quality remain unverified until the owner tests the Android build.
