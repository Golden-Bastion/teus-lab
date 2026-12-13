//! Lightweight ground-space shadows for the spatial renderer.
//!
//! Every decal shares one radial texture, one plane mesh, and one material.
//! Shadow entities are ordinary experiment entities and are cleaned up with
//! the scene when the experiment exits.

use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::lab::ExperimentEntity;

const RADIAL_TEXTURE_SIZE: u32 = 32;
const SHADOW_PLANE_Y_OFFSET: f32 = 0.015;

pub(crate) struct GroundShadowAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(crate) struct GroundShadow {
    target: Option<Entity>,
    fixed_ground_y: Option<f32>,
    ground_offset: f32,
    radius: Vec2,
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

    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.025, 0.022, 0.018, 0.72),
        base_color_texture: Some(texture),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let mesh = meshes.add(Plane3d::default().mesh().size(1.0, 1.0));

    GroundShadowAssets { mesh, material }
}

pub(crate) fn spawn_static(
    commands: &mut Commands,
    assets: &GroundShadowAssets,
    ground_position: Vec3,
    radius: Vec2,
) {
    commands.spawn((
        ExperimentEntity,
        GroundShadow {
            target: None,
            fixed_ground_y: Some(ground_position.y),
            ground_offset: 0.0,
            radius,
        },
        Mesh3d(assets.mesh.clone()),
        MeshMaterial3d(assets.material.clone()),
        Transform {
            translation: ground_position + Vec3::Y * SHADOW_PLANE_Y_OFFSET,
            scale: Vec3::new(radius.x, 1.0, radius.y),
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
    radius: Vec2,
) {
    commands.spawn((
        ExperimentEntity,
        GroundShadow {
            target: Some(target),
            fixed_ground_y,
            ground_offset,
            radius,
        },
        Mesh3d(assets.mesh.clone()),
        MeshMaterial3d(assets.material.clone()),
        Transform::from_scale(Vec3::new(radius.x, 1.0, radius.y)),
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
            (anchor.y - ground_y - shadow.ground_offset).max(0.0)
        } else {
            0.0
        };
        let expansion = 1.0 + elevation * 0.2;

        transform.translation = Vec3::new(
            anchor.x,
            ground_y + SHADOW_PLANE_Y_OFFSET,
            anchor.z,
        );
        transform.scale = Vec3::new(
            shadow.radius.x * expansion,
            1.0,
            shadow.radius.y * expansion,
        );
    }
}
