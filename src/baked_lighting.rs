//! CPU-generated vertex lighting for static spatial-environment geometry.
use bevy::prelude::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct BakedLightingProfile {
    /// World-space direction from a surface toward the fixed light source.
    pub(crate) light_direction: Vec3,
    pub(crate) ambient: f32,
    pub(crate) direct: f32,
    pub(crate) occlusion_strength: f32,
}

pub(crate) const SPATIAL_BAKED_LIGHTING: BakedLightingProfile = BakedLightingProfile {
    light_direction: Vec3::new(0.42, 0.82, 0.38),
    ambient: 0.56,
    direct: 0.44,
    occlusion_strength: 0.72,
};

impl BakedLightingProfile {
    pub(crate) fn illuminate(self, normal: Vec3, occlusion: f32) -> [f32; 4] {
        let diffuse = normal
            .normalize()
            .dot(self.light_direction.normalize())
            .max(0.0);
        let ambient_direct = self.ambient + self.direct * diffuse;
        let visibility = 1.0 - occlusion.clamp(0.0, 1.0) * self.occlusion_strength;
        let value = (ambient_direct * visibility).clamp(0.0, 1.0);
        [value, value, value, 1.0]
    }
}

pub(crate) fn vertex_color(normal: Vec3, occlusion: f32) -> [f32; 4] {
    SPATIAL_BAKED_LIGHTING.illuminate(normal, occlusion)
}

pub(crate) fn bake_uniform_surface(mesh: &mut Mesh, world_normal: Vec3, occlusion: f32) {
    let color = vertex_color(world_normal, occlusion);
    let vertex_count = mesh.count_vertices();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![color; vertex_count]);
}

pub(crate) fn bake_mesh_normals(mesh: &mut Mesh, occlusion: f32) {
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        warn!("Skipping baked lighting for a mesh without Float32x3 normals");
        return;
    };
    let colors = normals
        .iter()
        .map(|normal| vertex_color(Vec3::from_array(*normal), occlusion))
        .collect::<Vec<_>>();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
}
