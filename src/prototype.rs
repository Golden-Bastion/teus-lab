//! Standalone Bevy 0.20 scene used by the TEUS Spatial Lab.
//!
//! The lab owns its camera, scene, materials, and demo motion. It reads local
//! reference assets and has no dependency on the TEUS game crate.

use std::f32::consts::PI;
use std::fs;
use std::path::PathBuf;

use bevy::asset::RenderAssetUsages;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::lab::{ExperimentEntity, LabScreen};

const CHUNK_SIZE_METRES: usize = 16;
const HEIGHTFIELD_SAMPLES_PER_AXIS: usize = CHUNK_SIZE_METRES + 1;
const CHUNK_HALF_EXTENT: f32 = CHUNK_SIZE_METRES as f32 * 0.5;
const ATLAS_COLUMNS: usize = 6;
const ATLAS_ROWS: usize = 8;
const WALK_FRAME_DURATION_SECONDS: f32 = 0.12;
const PATH_CYCLE_SECONDS: f32 = 8.0;
const CAMERA_HEIGHT: f32 = 20.0;
#[cfg(target_os = "android")]
const SHADOW_MAP_RESOLUTION: usize = 1_024;
#[cfg(not(target_os = "android"))]
const SHADOW_MAP_RESOLUTION: usize = 2_048;
const SHADOW_CASCADE_COUNT: usize = 1;
const SHADOW_MAX_DISTANCE: f32 = 24.0;

#[derive(Component)]
struct AnimatedActor {
    frames: Vec<Handle<Mesh>>,
    start: Vec2,
    end: Vec2,
    phase: f32,
}

#[derive(Component)]
struct ShadowToggleLight;

pub(crate) struct SpatialRendererPlugin;

impl Plugin for SpatialRendererPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(DirectionalLightShadowMap {
            size: SHADOW_MAP_RESOLUTION,
        })
        .add_systems(OnEnter(LabScreen::SpatialRenderer), setup)
        .add_systems(
            Update,
            (animate_actors, toggle_shadow_maps).run_if(in_state(LabScreen::SpatialRenderer)),
        );
    }
}

#[cfg(not(target_os = "android"))]
pub(crate) fn config_directory() -> PathBuf {
    std::env::var_os("TEUS_LAB_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

#[cfg(target_os = "android")]
pub(crate) fn config_directory() -> PathBuf {
    android_game_root().unwrap_or_else(|error| {
        warn!("Could not resolve Android app storage for lab preferences: {error}");
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    })
}

#[cfg(target_os = "android")]
fn android_game_root() -> Result<PathBuf, String> {
    let app = bevy::android::ANDROID_APP
        .get()
        .ok_or_else(|| "Android Activity is unavailable".to_string())?;
    let vm_ptr = app.vm_as_ptr().cast::<jni::sys::JavaVM>();
    if vm_ptr.is_null() {
        return Err("Android Activity did not provide a Java VM".to_string());
    }
    let vm = unsafe { jni::vm::JavaVM::from_raw(vm_ptr) };
    let root = vm
        .attach_current_thread(|env| -> jni::errors::Result<Option<String>> {
            let raw_activity = app.activity_as_ptr() as jni::sys::jobject;
            let activity = unsafe {
                env.as_cast_raw::<jni::refs::Global<jni::objects::JObject>>(&raw_activity)?
            };
            let value = env.call_method(
                activity.as_ref(),
                jni::jni_str!("getNativeGameRootPath"),
                jni::jni_sig!("()Ljava/lang/String;"),
                &[],
            )?;
            let object = value.l()?;
            if object.as_raw().is_null() {
                return Ok(None);
            }
            let string = jni::objects::JString::cast_local(env, object)?;
            Ok(Some(string.try_to_string(env)?))
        })
        .map_err(|error| format!("could not resolve Android private storage: {error}"))?
        .ok_or_else(|| "Android Activity returned an empty storage path".to_string())?;
    Ok(PathBuf::from(root))
}

fn spatial_camera_bundle(camera_position: Vec3) -> impl Bundle {
    (
        ExperimentEntity,
        Camera3d::default(),
        IsDefaultUiCamera,
        // Bevy's default camera tonemapper depends on optional LUT assets that
        // this lightweight lab deliberately does not bundle.
        Tonemapping::Linear,
        Projection::from(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                viewport_height: CAMERA_HEIGHT,
            },
            ..OrthographicProjection::default_3d()
        }),
        Msaa::Off,
        Transform::from_translation(camera_position).looking_at(Vec3::ZERO, Vec3::Y),
    )
}

fn shadow_cascade_config() -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: SHADOW_CASCADE_COUNT,
        maximum_distance: SHADOW_MAX_DISTANCE,
        ..default()
    }
    .build()
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let camera_position = Vec3::new(14.0, 18.0, 14.0);
    let sprite_rotation = Quat::from_rotation_y(PI * 0.25);

    commands.spawn(spatial_camera_bundle(camera_position));

    // Keep one directional light and a bounded cascade budget. L toggles its
    // shadow maps for a direct comparison against the same scene without them.
    commands.spawn((
        ExperimentEntity,
        DirectionalLight {
            illuminance: 8_000.0,
            shadow_maps_enabled: !cfg!(feature = "no-shadow-maps"),
            ..default()
        },
        shadow_cascade_config(),
        ShadowToggleLight,
        Transform::from_xyz(8.0, 14.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let wall_top_image = load_spatial_image(&mut images, "spatial/terrain_wall_top.png");
    let wall_left_image = load_spatial_image(&mut images, "spatial/wall_face_left.png");
    let wall_right_image = load_spatial_image(&mut images, "spatial/wall_face_right.png");
    let table_image = load_spatial_image(&mut images, "spatial/prop_table.png");
    let player_sheet = load_spatial_image(&mut images, "spatial/player_oathbound_animated.png");

    let wall_top_material = materials.add(masked_material(wall_top_image));
    let wall_left_material = materials.add(masked_material(wall_left_image));
    let wall_right_material = materials.add(masked_material(wall_right_image));
    let table_material = materials.add(masked_material(table_image));
    let player_material = materials.add(masked_material(player_sheet));

    // This is a true 3D 16 m surface chunk with the same 17 x 17, one-metre
    // vertex layout used by TEUS's current heightfield contract. The sampled
    // heights below are a deterministic lab placeholder, not TEUS geography.
    let terrain_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.37, 0.35, 0.27),
        perceptual_roughness: 1.0,
        metallic: 0.0,
        ..default()
    });
    commands.spawn((
        ExperimentEntity,
        Name::new("16 m test surface chunk"),
        Mesh3d(meshes.add(build_test_heightfield())),
        MeshMaterial3d(terrain_material),
        Transform::default(),
    ));

    // A wall is represented as a horizontal top and separate vertical face
    // pieces. The depth buffer, not hand-authored sprite Z values, resolves
    // which piece appears in front of an actor.
    let wall_ground = terrain_world_position(Vec2::new(10.5, 9.5));
    let wall_top_mesh = meshes.add(Plane3d::default().mesh().size(1.9, 1.4));
    commands.spawn((
        ExperimentEntity,
        Mesh3d(wall_top_mesh),
        MeshMaterial3d(wall_top_material),
        Transform::from_translation(wall_ground + Vec3::Y * 1.25),
    ));
    let wall_face_mesh = meshes.add(vertical_quad(Vec2::new(1.0, 1.25), full_texture_uvs()));
    commands.spawn((
        ExperimentEntity,
        Mesh3d(wall_face_mesh.clone()),
        MeshMaterial3d(wall_left_material),
        Transform::from_translation(wall_ground + Vec3::new(0.0, 0.0, 0.42)),
    ));
    commands.spawn((
        ExperimentEntity,
        Mesh3d(wall_face_mesh),
        MeshMaterial3d(wall_right_material),
        Transform::from_translation(wall_ground + Vec3::new(0.42, 0.0, 0.0))
            .with_rotation(Quat::from_rotation_y(PI * 0.5)),
    ));

    // The table is a deliberately wide sprite over a smaller conceptual
    // footprint. Actors move through its ground position from both sides.
    let table_mesh = meshes.add(vertical_quad(Vec2::new(2.2, 1.45), full_texture_uvs()));
    commands.spawn((
        ExperimentEntity,
        Mesh3d(table_mesh),
        MeshMaterial3d(table_material),
        Transform::from_translation(terrain_world_position(Vec2::new(5.4, 6.0)))
            .with_rotation(sprite_rotation),
    ));

    // A simple canopy/trunk proxy exercises actual 3D geometry and shadows
    // alongside the existing sprite assets; it is not a production game asset.
    let tree_ground = terrain_world_position(Vec2::new(12.5, 4.0));
    let trunk_mesh = meshes.add(Cuboid::new(0.22, 1.3, 0.22));
    let trunk_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.23, 0.13, 0.08),
        perceptual_roughness: 1.0,
        ..default()
    });
    commands.spawn((
        ExperimentEntity,
        Mesh3d(trunk_mesh),
        MeshMaterial3d(trunk_material),
        Transform::from_translation(tree_ground + Vec3::Y * 0.65),
    ));
    let canopy_mesh = meshes.add(Sphere::new(0.88));
    let canopy_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.22, 0.13),
        perceptual_roughness: 1.0,
        ..default()
    });
    commands.spawn((
        ExperimentEntity,
        Mesh3d(canopy_mesh),
        MeshMaterial3d(canopy_material),
        Transform::from_translation(tree_ground + Vec3::Y * 1.75)
            .with_scale(Vec3::new(1.35, 1.05, 1.15)),
    ));

    let atlas_frames = build_walk_frames(&mut meshes, Vec2::new(0.82, 1.22));
    commands.spawn((
        ExperimentEntity,
        Mesh3d(atlas_frames.east[0].clone()),
        MeshMaterial3d(player_material.clone()),
        AnimatedActor {
            frames: atlas_frames.east,
            start: Vec2::new(1.0, 1.0),
            end: Vec2::new(15.0, 15.0),
            phase: 0.0,
        },
        Transform::from_translation(terrain_world_position(Vec2::new(1.0, 1.0)))
            .with_rotation(sprite_rotation),
    ));
    commands.spawn((
        ExperimentEntity,
        Mesh3d(atlas_frames.west[0].clone()),
        MeshMaterial3d(player_material),
        AnimatedActor {
            frames: atlas_frames.west,
            start: Vec2::new(15.0, 1.0),
            end: Vec2::new(1.0, 15.0),
            phase: 0.37,
        },
        Transform::from_translation(terrain_world_position(Vec2::new(15.0, 1.0)))
            .with_rotation(sprite_rotation),
    ));

    info!(
        "Spatial renderer foundation: 16 m heightfield chunk (17 x 17 samples), pixel-art props and actors; L toggles directional-light shadow maps."
    );
}

fn load_spatial_image(images: &mut Assets<Image>, reference: &str) -> Handle<Image> {
    let path = resolve_asset_path(reference)
        .unwrap_or_else(|error| panic!("Could not resolve spatial lab image {reference}: {error}"));
    let bytes = fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "Could not read spatial lab image {}: {error}",
            path.display()
        )
    });
    let mut image = Image::from_buffer(
        &bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        RenderAssetUsages::default(),
    )
    .unwrap_or_else(|error| {
        panic!(
            "Could not decode spatial lab image {}: {error}",
            path.display()
        )
    });
    image.sampler = ImageSampler::nearest();
    images.add(image)
}

fn resolve_asset_path(reference: &str) -> Result<PathBuf, String> {
    #[cfg(not(target_os = "android"))]
    {
        Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("data")
            .join("assets")
            .join(reference))
    }

    #[cfg(target_os = "android")]
    {
        let app = bevy::android::ANDROID_APP
            .get()
            .ok_or_else(|| "Android Activity is unavailable".to_string())?;
        let vm_ptr = app.vm_as_ptr().cast::<jni::sys::JavaVM>();
        if vm_ptr.is_null() {
            return Err("Android Activity did not provide a Java VM".to_string());
        }
        // Bevy supplies the live VM pointer; jni 0.22 returns JavaVM directly.
        let vm = unsafe { jni::vm::JavaVM::from_raw(vm_ptr) };
        let root = vm
            .attach_current_thread(|env| -> jni::errors::Result<Option<String>> {
                let raw_activity = app.activity_as_ptr() as jni::sys::jobject;
                let activity = unsafe {
                    env.as_cast_raw::<jni::refs::Global<jni::objects::JObject>>(&raw_activity)?
                };
                let value = env.call_method(
                    activity.as_ref(),
                    jni::jni_str!("getNativeGameRootPath"),
                    jni::jni_sig!("()Ljava/lang/String;"),
                    &[],
                )?;
                let object = value.l()?;
                if object.as_raw().is_null() {
                    return Ok(None);
                }
                let string = jni::objects::JString::cast_local(env, object)?;
                Ok(Some(string.try_to_string(env)?))
            })
            .map_err(|error| format!("could not resolve Android private storage: {error}"))?
            .ok_or_else(|| "Android Activity returned an empty storage path".to_string())?;
        Ok(PathBuf::from(root)
            .join("bundled")
            .join("assets")
            .join(reference))
    }
}

fn masked_material(texture: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(texture),
        alpha_mode: AlphaMode::Mask(0.5),
        cull_mode: None,
        double_sided: true,
        perceptual_roughness: 1.0,
        metallic: 0.0,
        ..default()
    }
}

fn build_walk_frames(meshes: &mut Assets<Mesh>, size: Vec2) -> DirectionalWalkFrames {
    let east = (0..ATLAS_COLUMNS)
        .map(|column| {
            meshes.add(vertical_quad(
                size,
                atlas_frame_uvs(3, column, ATLAS_COLUMNS, ATLAS_ROWS),
            ))
        })
        .collect();
    let west = (0..ATLAS_COLUMNS)
        .map(|column| {
            meshes.add(vertical_quad(
                size,
                atlas_frame_uvs(7, column, ATLAS_COLUMNS, ATLAS_ROWS),
            ))
        })
        .collect();
    DirectionalWalkFrames { east, west }
}

struct DirectionalWalkFrames {
    east: Vec<Handle<Mesh>>,
    west: Vec<Handle<Mesh>>,
}

fn vertical_quad(size: Vec2, uvs: [[f32; 2]; 4]) -> Mesh {
    let half_width = size.x * 0.5;
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-half_width, 0.0, 0.0],
            [half_width, 0.0, 0.0],
            [half_width, size.y, 0.0],
            [-half_width, size.y, 0.0],
        ],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs.to_vec());
    mesh.insert_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));
    mesh
}

fn full_texture_uvs() -> [[f32; 2]; 4] {
    [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]
}

/// UVs follow Bevy's top-left texture origin. The mesh origin is at the feet,
/// so every atlas frame keeps the same ground-contact anchor.
fn atlas_frame_uvs(row: usize, column: usize, columns: usize, rows: usize) -> [[f32; 2]; 4] {
    let u0 = column as f32 / columns as f32;
    let u1 = (column + 1) as f32 / columns as f32;
    let v0 = row as f32 / rows as f32;
    let v1 = (row + 1) as f32 / rows as f32;
    [[u0, v1], [u1, v1], [u1, v0], [u0, v0]]
}

fn grid_to_world(grid_position: Vec2) -> Vec3 {
    let centered = grid_position - Vec2::splat(CHUNK_HALF_EXTENT);
    Vec3::new(centered.x, 0.0, centered.y)
}

fn terrain_world_position(grid_position: Vec2) -> Vec3 {
    let mut position = grid_to_world(grid_position);
    position.y = test_terrain_height(grid_position.x, grid_position.y);
    position
}

fn build_test_heightfield() -> Mesh {
    let vertex_count = HEIGHTFIELD_SAMPLES_PER_AXIS * HEIGHTFIELD_SAMPLES_PER_AXIS;
    let mut positions = Vec::with_capacity(vertex_count);
    let mut normals = Vec::with_capacity(vertex_count);
    let mut uvs = Vec::with_capacity(vertex_count);

    for z in 0..HEIGHTFIELD_SAMPLES_PER_AXIS {
        for x in 0..HEIGHTFIELD_SAMPLES_PER_AXIS {
            let sample_x = x as f32;
            let sample_z = z as f32;
            let height = test_terrain_height(sample_x, sample_z);
            let slope_x = test_terrain_height(sample_x + 0.25, sample_z)
                - test_terrain_height(sample_x - 0.25, sample_z);
            let slope_z = test_terrain_height(sample_x, sample_z + 0.25)
                - test_terrain_height(sample_x, sample_z - 0.25);
            let normal = Vec3::new(-slope_x, 0.5, -slope_z).normalize();

            positions.push([
                sample_x - CHUNK_HALF_EXTENT,
                height,
                sample_z - CHUNK_HALF_EXTENT,
            ]);
            normals.push(normal.to_array());
            uvs.push([
                sample_x / CHUNK_SIZE_METRES as f32,
                sample_z / CHUNK_SIZE_METRES as f32,
            ]);
        }
    }

    let mut indices = Vec::with_capacity(CHUNK_SIZE_METRES * CHUNK_SIZE_METRES * 6);
    for z in 0..CHUNK_SIZE_METRES {
        for x in 0..CHUNK_SIZE_METRES {
            let top_left = (z * HEIGHTFIELD_SAMPLES_PER_AXIS + x) as u32;
            let bottom_left = top_left + HEIGHTFIELD_SAMPLES_PER_AXIS as u32;
            let top_right = top_left + 1;
            let bottom_right = bottom_left + 1;

            // Both triangles wind toward +Y, so the terrain is a visible top
            // surface from the three-quarter camera.
            indices.extend_from_slice(&[
                top_left,
                bottom_left,
                top_right,
                top_right,
                bottom_left,
                bottom_right,
            ]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn test_terrain_height(sample_x: f32, sample_z: f32) -> f32 {
    // Smooth deterministic undulation makes elevation and depth visible
    // without introducing a second terrain-generation implementation.
    let world_x = sample_x - CHUNK_HALF_EXTENT;
    let world_z = sample_z - CHUNK_HALF_EXTENT;
    0.24 * (world_x * 0.19).sin() * (world_z * 0.16).cos()
        + 0.12 * ((world_x + world_z) * 0.23).cos()
}

fn animate_actors(
    time: Res<Time>,
    mut actors: Query<(&AnimatedActor, &mut Mesh3d, &mut Transform)>,
) {
    let elapsed = time.elapsed_secs();
    for (actor, mut mesh, mut transform) in &mut actors {
        let path_progress = ((elapsed / PATH_CYCLE_SECONDS) + actor.phase).rem_euclid(1.0);
        let grid_position = actor.start.lerp(actor.end, path_progress);
        transform.translation = terrain_world_position(grid_position);

        let animation_frame =
            ((elapsed / WALK_FRAME_DURATION_SECONDS).floor() as usize) % actor.frames.len();
        mesh.0 = actor.frames[animation_frame].clone();
    }
}

fn toggle_shadow_maps(
    keys: Res<ButtonInput<KeyCode>>,
    mut lights: Query<&mut DirectionalLight, With<ShadowToggleLight>>,
) {
    if cfg!(feature = "no-shadow-maps") || !keys.just_pressed(KeyCode::KeyL) {
        return;
    }
    for mut light in &mut lights {
        light.shadow_maps_enabled = !light.shadow_maps_enabled;
        info!(
            "Directional-light shadow maps: {}",
            light.shadow_maps_enabled
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spatial_camera_routes_ui_and_avoids_tonemapping_lut_dependencies() {
        let mut world = World::new();
        let camera = world
            .spawn(spatial_camera_bundle(Vec3::new(10.0, 14.0, 10.0)))
            .id();

        assert!(world.get::<IsDefaultUiCamera>(camera).is_some());
        assert!(matches!(
            world.get::<Tonemapping>(camera),
            Some(Tonemapping::Linear)
        ));
    }

    #[test]
    fn shadow_configuration_uses_one_bounded_cascade() {
        assert!(SHADOW_MAP_RESOLUTION.is_power_of_two());
        #[cfg(target_os = "android")]
        assert_eq!(SHADOW_MAP_RESOLUTION, 1_024);
        #[cfg(not(target_os = "android"))]
        assert_eq!(SHADOW_MAP_RESOLUTION, 2_048);

        let config = shadow_cascade_config();
        assert_eq!(config.bounds, vec![SHADOW_MAX_DISTANCE]);
    }

    #[test]
    fn atlas_frame_uvs_select_the_expected_top_left_cell() {
        let uvs = atlas_frame_uvs(0, 0, ATLAS_COLUMNS, ATLAS_ROWS);
        assert_eq!(uvs[3], [0.0, 0.0]);
        assert_eq!(uvs[2], [1.0 / 6.0, 0.0]);
        assert_eq!(uvs[0], [0.0, 1.0 / 8.0]);
    }

    #[test]
    fn atlas_frame_uvs_select_the_last_cell_without_exceeding_the_sheet() {
        let uvs = atlas_frame_uvs(7, 5, ATLAS_COLUMNS, ATLAS_ROWS);
        assert_eq!(uvs[3], [5.0 / 6.0, 7.0 / 8.0]);
        assert_eq!(uvs[2], [1.0, 7.0 / 8.0]);
        assert_eq!(uvs[0], [5.0 / 6.0, 1.0]);
    }

    #[test]
    fn grid_projection_preserves_orthogonal_unit_gameplay_axes() {
        let origin = grid_to_world(Vec2::ZERO);
        let x_axis = grid_to_world(Vec2::X) - origin;
        let y_axis = grid_to_world(Vec2::Y) - origin;
        assert!(x_axis.dot(y_axis).abs() < 0.0001);
        assert!((x_axis.length() - 1.0).abs() < 0.0001);
        assert!((y_axis.length() - 1.0).abs() < 0.0001);
    }
}
