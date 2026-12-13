//! Lightweight ground-space shadows for the spatial renderer.
//!
//! Blob/contact shadows share one radial texture, plane mesh, and material.
//! Authored silhouettes reuse the same plane mesh and share a material per
//! authored texture/profile. Shadow entities are cleaned up with the scene.

use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::lab::ExperimentEntity;

const RADIAL_TEXTURE_SIZE: u32 = 32;
const SHADOW_PLANE_Y_OFFSET: f32 = 0.015;

pub(crate) struct GroundShadowAssets {
    mesh: Handle<Mesh>,
    blob_material: Handle<StandardMaterial>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GroundShadowRepresentation {
    Contact,
    Blob,
    AuthoredSilhouette,
}

/// Renderer-independent description of the shadow a world object requests.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GroundShadowProfile {
    pub(crate) representation: GroundShadowRepresentation,
    pub(crate) footprint: Vec2,
    pub(crate) ground_offset: f32,
    pub(crate) light_offset: Vec2,
    pub(crate) elevation_expansion: f32,
}

impl GroundShadowProfile {
    pub(crate) fn contact(footprint: Vec2) -> Self {
        Self {
            representation: GroundShadowRepresentation::Contact,
            footprint,
            ground_offset: 0.0,
            light_offset: Vec2::ZERO,
            elevation_expansion: 0.0,
        }
    }

    pub(crate) fn blob(footprint: Vec2) -> Self {
        Self {
            representation: GroundShadowRepresentation::Blob,
            footprint,
            ground_offset: 0.0,
            light_offset: Vec2::ZERO,
            elevation_expansion: 0.2,
        }
    }

    pub(crate) fn authored_silhouette(footprint: Vec2, light_offset: Vec2) -> Self {
        Self {
            representation: GroundShadowRepresentation::AuthoredSilhouette,
            footprint,
            ground_offset: 0.0,
            light_offset,
            elevation_expansion: 0.0,
        }
    }
}

#[derive(Component)]
pub(crate) struct GroundShadow {
    target: Option<Entity>,
    fixed_ground_y: Option<f32>,
    profile: GroundShadowProfile,
}

pub(crate) fn create_assets(
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> GroundShadowAssets {
    let mut pixels = Vec::with_capacity((RADIAL_TEXTURE_SIZE * RADIAL_TEXTURE_SIZE * 4) as usize);
    let half = (RADIAL_TEXTURE_SIZE - 1) as f32 * 0.5;
    for y in 0..RADIAL_TEXTURE_SIZE {
        for x in 0..RADIAL_TEXTURE_SIZE {
            let dx = (x as f32 - half) / half;
            let dy = (y as f32 - half) / half;
            let distance = (dx * dx + dy * dy).sqrt();
            let falloff = (1.0 - distance).clamp(0.0, 1.0);
            let alpha = (falloff * falloff * 220.0).round() as u8;
            pixels.extend_from_slice(&[255, 255, 255, alpha]);
        }
    }

    let mut image = Image::new_fill(
        Extent3d {
            width: RADIAL_TEXTURE_SIZE,
            height: RADIAL_TEXTURE_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &pixels,
        TextureFormat::Rgba8UnormSrgb,
        Default::default(),
    );
    image.sampler = ImageSampler::linear();
    let texture = images.add(image);

    let blob_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.025, 0.022, 0.018, 0.72),
        base_color_texture: Some(texture),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let mesh = meshes.add(Plane3d::default().mesh().size(1.0, 1.0));

    GroundShadowAssets {
        mesh,
        blob_material,
    }
}

/// Create one reusable material for an authored silhouette texture.
///
/// Call once per distinct silhouette texture/opacity profile, then reuse the
/// returned handle for every instance using that authored asset.
pub(crate) fn create_authored_material(
    materials: &mut Assets<StandardMaterial>,
    texture: Handle<Image>,
    opacity: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgba(0.025, 0.022, 0.018, opacity.clamp(0.0, 1.0)),
        base_color_texture: Some(texture),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    })
}

pub(crate) fn spawn_static(
    commands: &mut Commands,
    assets: &GroundShadowAssets,
    ground_position: Vec3,
    footprint: Vec2,
) {
    spawn_static_with_material(
        commands,
        assets,
        assets.blob_material.clone(),
        ground_position,
        GroundShadowProfile::contact(footprint),
    );
}

pub(crate) fn spawn_authored_static(
    commands: &mut Commands,
    assets: &GroundShadowAssets,
    material: Handle<StandardMaterial>,
    ground_position: Vec3,
    profile: GroundShadowProfile,
) {
    spawn_static_with_material(commands, assets, material, ground_position, profile);
}

fn spawn_static_with_material(
    commands: &mut Commands,
    assets: &GroundShadowAssets,
    material: Handle<StandardMaterial>,
    ground_position: Vec3,
    profile: GroundShadowProfile,
) {
    let offset = Vec3::new(profile.light_offset.x, 0.0, profile.light_offset.y);
    commands.spawn((
        ExperimentEntity,
        GroundShadow {
            target: None,
            fixed_ground_y: Some(ground_position.y),
            profile,
        },
        Mesh3d(assets.mesh.clone()),
        MeshMaterial3d(material),
        Transform {
            translation: ground_position + offset + Vec3::Y * SHADOW_PLANE_Y_OFFSET,
            scale: Vec3::new(profile.footprint.x, 1.0, profile.footprint.y),
            ..default()
        },
    ));
}

pub(crate) fn spawn_following(
    commands: &mut Commands,
    assets: &GroundShadowAssets,
    target: Entity,
    fixed_ground_y: Option<f32>,
    ground_offset: f32,
    footprint: Vec2,
) {
    let mut profile = GroundShadowProfile::blob(footprint);
    profile.ground_offset = ground_offset;
    commands.spawn((
        ExperimentEntity,
        GroundShadow {
            target: Some(target),
            fixed_ground_y,
            profile,
        },
        Mesh3d(assets.mesh.clone()),
        MeshMaterial3d(assets.blob_material.clone()),
        Transform::from_scale(Vec3::new(footprint.x, 1.0, footprint.y)),
    ));
}

pub(crate) fn update_ground_shadows(
    targets: Query<&Transform, Without<GroundShadow>>,
    mut shadows: Query<(&GroundShadow, &mut Transform)>,
) {
    for (shadow, mut transform) in &mut shadows {
        let Some(target_entity) = shadow.target else {
            continue;
        };
        let Ok(target) = targets.get(target_entity) else {
            continue;
        };
        let anchor = target.translation;
        let ground_y = shadow.fixed_ground_y.unwrap_or(anchor.y);
        let elevation = if shadow.fixed_ground_y.is_some() {
            (anchor.y - ground_y - shadow.profile.ground_offset).max(0.0)
        } else {
            0.0
        };
        let expansion = match shadow.profile.representation {
            GroundShadowRepresentation::Contact
            | GroundShadowRepresentation::AuthoredSilhouette => 1.0,
            GroundShadowRepresentation::Blob => {
                1.0 + elevation * shadow.profile.elevation_expansion
            }
        };
        let offset = Vec3::new(
            shadow.profile.light_offset.x,
            0.0,
            shadow.profile.light_offset.y,
        );

        transform.translation =
            Vec3::new(anchor.x, ground_y + SHADOW_PLANE_Y_OFFSET, anchor.z) + offset;
        transform.scale = Vec3::new(
            shadow.profile.footprint.x * expansion,
            1.0,
            shadow.profile.footprint.y * expansion,
        );
    }
}
