# Hybrid ground-shadow architecture

## Decision

The spatial renderer must not require runtime shadow maps to communicate grounding, object height, or broad lighting direction. The default path uses inexpensive ground-space representations. Real-time shadow maps remain an optional experiment and are not part of the default scene.

This is a renderer architecture decision for the Lab only. It is not authorization to port Lab code into TEUS.

## Shadow data contract

World objects describe the shadow they need without depending on a particular rendering technique. GroundShadowProfile carries:

- a footprint in world-space metres, independent of visible mesh/sprite bounds;
- a ground offset for following entities whose visual origin is above the floor;
- an X/Z light-offset hint for shifting the projected footprint;
- an elevation-expansion coefficient for following shadows;
- a representation hint: contact, blob, or authored silhouette.

The profile is renderer-neutral data. GroundShadow is the renderer-owned component that combines that profile with an optional target and ground-height anchor. Gameplay, physics, and world simulation must not depend on shadow-map components or renderer-specific materials.

Opacity and edge softness belong to the shared material/texture profile, not to every shadow entity. Reuse one material for all decals that use the same source texture and opacity. The alpha channel of an authored texture defines its silhouette and edge falloff.

## Default representations

### Dynamic entities: procedural blob/contact shadows

Use one small radial-gradient texture shared by all blob/contact shadows and one shared ground-plane mesh/material. Shadows are ground-space decals, not child geometry that rises with the entity. Their X/Z position follows the entity while their Y remains anchored to the ground.

Elevation expands the footprint according to the profile's elevation_expansion. The default radial material has fixed opacity, avoiding per-entity material duplication.

### Static environment: reusable ground decals

Use the same radial representation for small contact shadows beneath simple props. This remains a low-cost fallback and is appropriate when no authored silhouette is available.

### Authored silhouettes

Large static props can supply a pre-rendered ground silhouette as a transparent PNG. The image alpha channel defines silhouette shape and softness; the material opacity controls overall strength. The renderer places it on the shared ground-plane mesh, using a profile for footprint and light offset.

Create one material per distinct authored image/opacity combination, then share that handle among every instance using the same profile. Do not create a material, texture, or mesh per prop instance. Authored images belong under data/assets/shadows/; do not modify the copied, separately licensed assets under data/assets/spatial/.

The Lab includes a small tree-canopy silhouette as a reference asset. It is an authored content example, not a baked lighting solution.

### Baked environment lighting

Static terrain and architectural meshes use precomputed vertex colours as a lightweight baked-lighting representation. The Lab's procedural terrain computes deterministic directional illumination and a small heightfield-horizon occlusion estimate while generating each chunk mesh. Static architectural surfaces receive authored world-facing lighting values when their meshes are created. These colours are stored in the mesh and rendered through unlit materials, so they do not depend on a per-frame lighting or shadow-map pass.

This is a content-generation workflow, not a general-purpose lightmap baker. It is appropriate for static geometry with known lighting and must be regenerated when the baked light direction, geometry, or occlusion assumptions change. Dynamic actors and props remain on their normal material path. See [Baked environment lighting](BAKED-LIGHTING.md) for the profile, authoring rules, and limitations.

### Optional real-time shadows

Keep shadow maps as an explicitly selected high-end/diagnostic option only. The default Android and desktop spatial scene must not allocate directional shadow maps. Do not silently fall back to a shadow map when a cheaper representation is missing.

## Resource and performance constraints

- Share the radial texture, mesh, and material across all blob/contact shadows.
- Share authored materials by source image and opacity profile.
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
5. Introduce renderer-independent shadow profiles and a shared authored-silhouette material path.
6. Keep baked environment lighting and opt-in real-time shadow maps as separately scoped follow-ups.

## Acceptance criteria

- The default spatial renderer does not configure or allocate a directional shadow map.
- The player shadow remains on the ground while the character moves and jumps.
- Moving actor shadows follow their ground-space anchors.
- Multiple blob/contact shadows share one texture, one mesh, and one material.
- Authored silhouettes reuse the shared ground-plane mesh and share materials by authored image/profile.
- Static prop contact shadows are visible without shadow-map rendering.
- Exiting/restarting the experiment cleans up shadow entities with the rest of the scene.
- The same default behavior is available in renderer-only and Rapier builds.
- Runtime FPS, GPU memory, and visual quality are not claimed without device measurements.
