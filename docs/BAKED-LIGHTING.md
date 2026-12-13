# Baked environment lighting

## Purpose

The spatial renderer uses baked vertex colours for static environment lighting. This avoids adding a real-time shadow-map pass or a screen-space ambient-occlusion effect to the mobile baseline.

The current Lab implementation is a deterministic CPU-side vertex-lighting bake, not a general-purpose offline lightmap renderer.

## Representation

- Store baked illumination in the mesh `ATTRIBUTE_COLOR` vertex channel.
- Render baked surfaces with unlit materials so the baked value is not multiplied by the runtime directional light.
- Keep the lighting profile centralized in `src/baked_lighting.rs`: world-space light direction, ambient contribution, direct contribution, and occlusion strength.
- Use separate mesh assets when differently oriented surfaces require different baked values; do not generate per-instance textures or render targets.
- Keep dynamic actors and moving props on their normal lit-material path.

## Terrain workflow

The procedural heightfield generator calculates its world-space normal and a deterministic eight-sample neighbourhood estimate for each vertex. Neighbouring terrain heights above the current sample contribute a small occlusion term, darkening shallow depressions. The baked linear colour is written into the mesh alongside positions, normals, and UVs.

Chunk recycling regenerates these colours with the same world-space height function and lighting profile. Shared chunk boundaries therefore use identical world-space inputs and produce matching lighting values.

## Architecture workflow

For static architectural surfaces, author the world-facing normal and a small occlusion value at mesh construction. Surfaces facing different directions need separate baked vertex colours. For curved static props, bake from the mesh's vertex normals. If a static mesh is rotated after baking, either bake using its final world-space normals or regenerate its vertex colours for that orientation.

Textures remain unchanged: the vertex channel modulates their displayed colour. Do not edit the copied assets under `data/assets/spatial/`; their CC BY-NC-ND 4.0 terms remain in force.

## Limitations and regeneration

- The bake assumes one fixed broad light direction and is not dynamic or time-of-day aware.
- Vertex resolution limits lighting detail. It does not replace high-resolution lightmaps for complex interiors.
- The terrain occlusion estimate is a low-cost local heightfield heuristic, not physically accurate global illumination or object-to-object occlusion.
- Rebuild baked colours whenever static geometry, light direction, ambient/direct balance, or occlusion settings change.
- Dynamic entities, animated sprites, and movable props must not receive stale baked lighting.
- Ground-shadow decals remain a separate grounding treatment; vertex lighting does not cast object silhouettes.

## Validation criteria

- Terrain chunks and recycled chunks produce deterministic vertex colours from world-space inputs.
- Adjacent chunk edges have matching baked values.
- Static architecture has coherent lighting on differently oriented surfaces.
- Dynamic actors remain unaffected by the static bake.
- Renderer-only and Rapier builds use the same baked surface data.
- No performance or visual-quality claim is made without owner-side Android observation.
