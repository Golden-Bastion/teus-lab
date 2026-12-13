//! Standalone Bevy 0.20 scene used by the TEUS Spatial Lab.
//!
//! The lab owns its camera, scene, materials, and demo motion. It reads local
//! reference assets and has no dependency on the TEUS game crate.

#[cfg(feature = "physics-rapier")]
use std::collections::HashSet;
use std::f32::consts::PI;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use bevy::asset::RenderAssetUsages;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

#[cfg(feature = "physics-rapier")]
use bevy::{
    input::{keyboard::KeyCode, InputSystems},
    picking::hover::Hovered,
    ui::{Pressed, UiSystems},
    ui_widgets::Button,
};
#[cfg(feature = "physics-rapier")]
use bevy_rapier3d::{
    control::{
        CharacterAutostep, KinematicCharacterController, KinematicCharacterControllerOutput,
    },
    dynamics::TransformInterpolation,
    geometry::TriMeshFlags,
    prelude::{CharacterLength, Collider, RigidBody},
};

#[cfg(feature = "physics-rapier")]
use crate::lab::LabUiEntity;
use crate::lab::{ExperimentEntity, LabScreen};
#[cfg(feature = "physics-rapier")]
use crate::scenarios::{ScenarioId, ScenarioRegistry, ScenarioTarget};

const CHUNK_SIZE_METRES: usize = 16;
const CHUNK_HALF_EXTENT: f32 = CHUNK_SIZE_METRES as f32 * 0.5;
const ATLAS_COLUMNS: usize = 6;
const ATLAS_ROWS: usize = 8;
const WALK_FRAME_DURATION_SECONDS: f32 = 0.12;
const PATH_CYCLE_SECONDS: f32 = 8.0;
const CAMERA_HEIGHT: f32 = 14.0;
const CAMERA_OFFSET: Vec3 = Vec3::new(10.0, 13.0, 10.0);
#[cfg(feature = "physics-rapier")]
const CAMERA_FOLLOW_RESPONSE: f32 = 8.0;
const TERRAIN_CHUNK_WINDOW_RADIUS: i32 = 1;
#[cfg(feature = "physics-rapier")]
const TERRAIN_WINDOW_SIZE_METRES: usize =
    CHUNK_SIZE_METRES * (TERRAIN_CHUNK_WINDOW_RADIUS as usize * 2 + 1);
#[cfg(feature = "physics-rapier")]
const SPATIAL_CHARACTER_RADIUS: f32 = 0.28;
#[cfg(feature = "physics-rapier")]
const SPATIAL_CHARACTER_SEGMENT_LENGTH: f32 = 0.66;
#[cfg(feature = "physics-rapier")]
const SPATIAL_CHARACTER_HALF_HEIGHT: f32 =
    SPATIAL_CHARACTER_RADIUS + SPATIAL_CHARACTER_SEGMENT_LENGTH * 0.5;
#[cfg(feature = "physics-rapier")]
const SPATIAL_CHARACTER_MOVE_SPEED: f32 = 3.0;
#[cfg(feature = "physics-rapier")]
const SPATIAL_CHARACTER_JUMP_SPEED: f32 = 5.2;
#[cfg(feature = "physics-rapier")]
const SPATIAL_CHARACTER_GRAVITY: f32 = 18.0;
#[cfg(feature = "physics-rapier")]
const SPATIAL_CHARACTER_MAX_SLOPE_ANGLE: f32 = 35.0_f32.to_radians();

#[derive(Component)]
struct SpatialCamera;

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct SpatialTerrainChunk(IVec2);

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct SpatialTerrainCollision;

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct SpatialBenchmarkProp;

#[cfg(feature = "physics-rapier")]
#[derive(Default)]
struct SpatialTerrainRuntimeMetrics {
    initial_chunk_mesh_build_ms: f64,
    initial_collision_build_ms: f64,
    window_shift_count: u64,
    last_window_update_ms: f64,
    last_chunk_mesh_build_ms: f64,
    last_collider_build_ms: f64,
    last_chunks_recycled: usize,
    max_window_update_ms: f64,
    total_window_update_ms: f64,
}

#[cfg(feature = "physics-rapier")]
#[derive(Resource, Default)]
struct SpatialChunkWindow {
    center: IVec2,
    metrics: SpatialTerrainRuntimeMetrics,
}

#[derive(Component)]
struct AnimatedActor {
    east_frames: Vec<Handle<Mesh>>,
    west_frames: Vec<Handle<Mesh>>,
    start: Vec2,
    end: Vec2,
    phase: f32,
}

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct SpatialCharacter;

#[cfg(feature = "physics-rapier")]
#[derive(Component, Default)]
struct SpatialCharacterMovement {
    velocity: Vec3,
    grounded: bool,
}

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct SpatialCharacterVisual {
    east_frames: Vec<Handle<Mesh>>,
    west_frames: Vec<Handle<Mesh>>,
}

#[cfg(feature = "physics-rapier")]
#[derive(Component, Clone, Copy)]
struct SpatialTouchButton(SpatialTouchAction);

#[cfg(feature = "physics-rapier")]
#[derive(Clone, Copy)]
enum SpatialTouchAction {
    Forward,
    Backward,
    Left,
    Right,
    Jump,
}

#[cfg(feature = "physics-rapier")]
#[derive(Resource, Default)]
struct SpatialCharacterInput {
    direction: Vec2,
    jump_requested: bool,
    jump_button_pressed: bool,
}

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct SpatialCharacterStatusText;

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct SpatialTerrainDiagnosticsText;

#[derive(Component)]
pub(crate) struct SpatialRenderConfigurationText;

pub(crate) struct SpatialRendererPlugin;

impl Plugin for SpatialRendererPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(LabScreen::SpatialRenderer), setup)
            .add_systems(
                Update,
                (animate_actors, crate::ground_shadows::update_ground_shadows)
                    .run_if(in_state(LabScreen::SpatialRenderer)),
            );

        #[cfg(feature = "physics-rapier")]
        app.add_systems(Startup, crate::scenarios::register_spatial_scenarios)
            .init_resource::<SpatialCharacterInput>()
            .init_resource::<SpatialChunkWindow>()
            .add_systems(
                Update,
                update_spatial_terrain_diagnostics.run_if(in_state(LabScreen::SpatialRenderer)),
            )
            .add_systems(
                OnEnter(LabScreen::SpatialRenderer),
                setup_spatial_character_controls,
            )
            .add_systems(
                PreUpdate,
                update_spatial_character_input
                    .after(InputSystems)
                    .after(UiSystems::Focus)
                    .run_if(in_state(LabScreen::SpatialRenderer)),
            )
            .add_systems(
                Update,
                (
                    move_spatial_character,
                    sync_spatial_chunk_window,
                    follow_spatial_camera,
                    animate_spatial_character,
                    update_spatial_character_status,
                )
                    .chain()
                    .run_if(in_state(LabScreen::SpatialRenderer)),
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

fn spatial_camera_bundle(camera_target: Vec3) -> impl Bundle {
    (
        ExperimentEntity,
        SpatialCamera,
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
        Transform::from_translation(camera_target + CAMERA_OFFSET)
            .looking_at(camera_target, Vec3::Y),
    )
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    #[cfg(feature = "physics-rapier")] scenarios: Res<ScenarioRegistry>,
    #[cfg(feature = "physics-rapier")] mut chunk_window: ResMut<SpatialChunkWindow>,
) {
    #[cfg(feature = "physics-rapier")]
    let selected_scenario = scenarios
        .selected_id(ScenarioTarget::SpatialRenderer)
        .unwrap_or(ScenarioId::SpatialBaseline);
    #[cfg(feature = "physics-rapier")]
    let starting_grid = match selected_scenario {
        ScenarioId::SpatialObstacleCourse => Vec2::new(3.8, 6.0),
        ScenarioId::SpatialChunkBoundary => Vec2::new(15.0, 6.0),
        _ => Vec2::new(2.0, 2.0),
    };
    #[cfg(feature = "physics-rapier")]
    let initial_player_position = terrain_world_position(starting_grid);
    #[cfg(feature = "physics-rapier")]
    {
        *chunk_window = SpatialChunkWindow::default();
    }
    #[cfg(feature = "physics-rapier")]
    let camera_target = initial_player_position;
    #[cfg(not(feature = "physics-rapier"))]
    let camera_target = Vec3::ZERO;
    let sprite_rotation = Quat::from_rotation_y(PI * 0.25);
    let ground_shadow_assets =
        crate::ground_shadows::create_assets(&mut images, &mut meshes, &mut materials);
    let tree_shadow_image = load_spatial_image(&mut images, "shadows/tree-canopy.png");
    if let Some(mut image) = images.get_mut(&tree_shadow_image) {
        image.sampler = ImageSampler::linear();
    }
    let tree_shadow_material =
        crate::ground_shadows::create_authored_material(&mut materials, tree_shadow_image, 0.68);

    commands.spawn(spatial_camera_bundle(camera_target));

    // The default spatial scene uses ground-space decals, not a directional
    // shadow-map pass. Keep direct lighting simple and inexpensive.
    commands.spawn((
        ExperimentEntity,
        DirectionalLight {
            illuminance: 8_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(8.0, 14.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let wall_top_image = load_spatial_image(&mut images, "spatial/terrain_wall_top.png");
    let wall_left_image = load_spatial_image(&mut images, "spatial/wall_face_left.png");
    let wall_right_image = load_spatial_image(&mut images, "spatial/wall_face_right.png");
    let table_image = load_spatial_image(&mut images, "spatial/prop_table.png");
    let player_sheet = load_spatial_image(&mut images, "spatial/player_oathbound_animated.png");

    let wall_top_material = materials.add(baked_masked_material(wall_top_image));
    let wall_left_material = materials.add(baked_masked_material(wall_left_image));
    let wall_right_material = materials.add(baked_masked_material(wall_right_image));
    let table_material = materials.add(masked_material(table_image));
    let player_material = materials.add(masked_material(player_sheet));

    // Render the bounded 3 x 3 window as independent 16 m chunks. Every chunk
    // samples the same global height function, so adjacent border vertices
    // match exactly. This remains synthetic Lab terrain, not TEUS geography.
    let terrain_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.37, 0.35, 0.27),
        perceptual_roughness: 1.0,
        metallic: 0.0,
        // Terrain vertex colours contain the precomputed static illumination.
        unlit: true,
        ..default()
    });
    #[cfg(feature = "physics-rapier")]
    let mut initial_mesh_build_ms = 0.0;
    for chunk_z in -TERRAIN_CHUNK_WINDOW_RADIUS..=TERRAIN_CHUNK_WINDOW_RADIUS {
        for chunk_x in -TERRAIN_CHUNK_WINDOW_RADIUS..=TERRAIN_CHUNK_WINDOW_RADIUS {
            #[cfg(feature = "physics-rapier")]
            {
                initial_mesh_build_ms += spawn_terrain_chunk(
                    &mut commands,
                    &mut meshes,
                    &terrain_material,
                    IVec2::new(chunk_x, chunk_z),
                );
            }
            #[cfg(not(feature = "physics-rapier"))]
            {
                spawn_terrain_chunk(
                    &mut commands,
                    &mut meshes,
                    &terrain_material,
                    IVec2::new(chunk_x, chunk_z),
                );
            }
        }
    }
    #[cfg(feature = "physics-rapier")]
    {
        chunk_window.metrics.initial_chunk_mesh_build_ms = initial_mesh_build_ms;
        chunk_window.metrics.initial_collision_build_ms =
            spawn_spatial_terrain_collision(&mut commands, IVec2::ZERO);
    }

    // A wall is represented as a horizontal top and separate vertical face
    // pieces. The depth buffer, not hand-authored sprite Z values, resolves
    // which piece appears in front of an actor.
    let wall_ground = terrain_world_position(Vec2::new(10.5, 9.5));
    crate::ground_shadows::spawn_static(
        &mut commands,
        &ground_shadow_assets,
        wall_ground,
        Vec2::new(0.95, 0.65),
    );
    #[cfg(feature = "physics-rapier")]
    commands.spawn((
        ExperimentEntity,
        Name::new("Spatial wall collision"),
        RigidBody::Fixed,
        Collider::cuboid(0.5, 0.625, 0.5),
        Transform::from_translation(wall_ground + Vec3::Y * 0.625),
    ));
    let mut wall_top_mesh = Plane3d::default().mesh().size(1.9, 1.4).build();
    crate::baked_lighting::bake_uniform_surface(&mut wall_top_mesh, Vec3::Y, 0.0);
    let wall_top_mesh = meshes.add(wall_top_mesh);
    commands.spawn((
        ExperimentEntity,
        Mesh3d(wall_top_mesh),
        MeshMaterial3d(wall_top_material),
        Transform::from_translation(wall_ground + Vec3::Y * 1.25),
    ));
    // Differently oriented faces need separate baked vertex colours.
    let mut wall_left_mesh = vertical_quad(Vec2::new(1.0, 1.25), full_texture_uvs());
    crate::baked_lighting::bake_uniform_surface(&mut wall_left_mesh, Vec3::Z, 0.08);
    let wall_left_mesh = meshes.add(wall_left_mesh);
    commands.spawn((
        ExperimentEntity,
        Mesh3d(wall_left_mesh),
        MeshMaterial3d(wall_left_material),
        Transform::from_translation(wall_ground + Vec3::new(0.0, 0.0, 0.42)),
    ));
    let mut wall_right_mesh = vertical_quad(Vec2::new(1.0, 1.25), full_texture_uvs());
    crate::baked_lighting::bake_uniform_surface(&mut wall_right_mesh, Vec3::X, 0.08);
    let wall_right_mesh = meshes.add(wall_right_mesh);
    commands.spawn((
        ExperimentEntity,
        Mesh3d(wall_right_mesh),
        MeshMaterial3d(wall_right_material),
        Transform::from_translation(wall_ground + Vec3::new(0.42, 0.0, 0.0))
            .with_rotation(Quat::from_rotation_y(PI * 0.5)),
    ));

    // The table is a deliberately wide sprite over a smaller conceptual
    // footprint. Actors move through its ground position from both sides.
    let table_mesh = meshes.add(vertical_quad(Vec2::new(2.2, 1.45), full_texture_uvs()));
    let table_ground = terrain_world_position(Vec2::new(5.4, 6.0));
    crate::ground_shadows::spawn_static(
        &mut commands,
        &ground_shadow_assets,
        table_ground,
        Vec2::new(0.95, 0.58),
    );
    commands.spawn((
        ExperimentEntity,
        Mesh3d(table_mesh),
        MeshMaterial3d(table_material),
        // The billboard-like prop plane should not project a large rectangular shadow.
        NotShadowCaster,
        Transform::from_translation(table_ground).with_rotation(sprite_rotation),
    ));
    // The collision footprint is intentionally smaller than the wide
    // presentation plane, matching TEUS's separation of visual bounds and
    // gameplay footprint.
    #[cfg(feature = "physics-rapier")]
    commands.spawn((
        ExperimentEntity,
        Name::new("Spatial table collision footprint"),
        RigidBody::Fixed,
        Collider::cuboid(0.5, 0.4, 0.35),
        Transform::from_translation(table_ground + Vec3::Y * 0.4).with_rotation(sprite_rotation),
    ));

    // A simple canopy/trunk proxy exercises actual 3D geometry and shadows
    // alongside the existing sprite assets; it is not a production game asset.
    let tree_ground = terrain_world_position(Vec2::new(12.5, 4.0));
    crate::ground_shadows::spawn_authored_static(
        &mut commands,
        &ground_shadow_assets,
        tree_shadow_material,
        tree_ground,
        crate::ground_shadows::GroundShadowProfile::authored_silhouette(
            Vec2::new(1.9, 1.65),
            Vec2::new(0.18, 0.12),
        ),
    );
    #[cfg(feature = "physics-rapier")]
    commands.spawn((
        ExperimentEntity,
        Name::new("Spatial tree trunk collision"),
        RigidBody::Fixed,
        Collider::cuboid(0.11, 0.65, 0.11),
        Transform::from_translation(tree_ground + Vec3::Y * 0.65),
    ));
    let mut trunk_mesh = Cuboid::new(0.22, 1.3, 0.22).mesh().build();
    crate::baked_lighting::bake_mesh_normals(&mut trunk_mesh, 0.06);
    let trunk_mesh = meshes.add(trunk_mesh);
    let trunk_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.23, 0.13, 0.08),
        perceptual_roughness: 1.0,
        unlit: true,
        ..default()
    });
    commands.spawn((
        ExperimentEntity,
        Mesh3d(trunk_mesh),
        MeshMaterial3d(trunk_material),
        Transform::from_translation(tree_ground + Vec3::Y * 0.65),
    ));
    let mut canopy_mesh = Sphere::new(0.88).mesh().build();
    crate::baked_lighting::bake_mesh_normals(&mut canopy_mesh, 0.0);
    let canopy_mesh = meshes.add(canopy_mesh);
    let canopy_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.22, 0.13),
        perceptual_roughness: 1.0,
        unlit: true,
        ..default()
    });
    commands.spawn((
        ExperimentEntity,
        Mesh3d(canopy_mesh),
        MeshMaterial3d(canopy_material),
        Transform::from_translation(tree_ground + Vec3::Y * 1.75)
            .with_scale(Vec3::new(1.35, 1.05, 1.15)),
    ));

    #[cfg(feature = "physics-rapier")]
    match selected_scenario {
        ScenarioId::SpatialSharedMeshes => {
            spawn_mesh_reuse_benchmark(&mut commands, &mut meshes, &mut materials, true);
        }
        ScenarioId::SpatialUniqueMeshes => {
            spawn_mesh_reuse_benchmark(&mut commands, &mut meshes, &mut materials, false);
        }
        _ => {}
    }

    let atlas_frames = build_walk_frames(&mut meshes, Vec2::new(0.82, 1.22));
    let animated_actor = commands
        .spawn((
            ExperimentEntity,
            Mesh3d(atlas_frames.east[0].clone()),
            MeshMaterial3d(player_material.clone()),
            NotShadowCaster,
            AnimatedActor {
                east_frames: atlas_frames.east.clone(),
                west_frames: atlas_frames.west.clone(),
                start: Vec2::new(15.0, 1.0),
                end: Vec2::new(1.0, 15.0),
                phase: 0.37,
            },
            Transform::from_translation(terrain_world_position(Vec2::new(15.0, 1.0)))
                .with_rotation(sprite_rotation),
        ))
        .id();
    crate::ground_shadows::spawn_following(
        &mut commands,
        &ground_shadow_assets,
        animated_actor,
        None,
        0.0,
        Vec2::new(0.38, 0.24),
    );
    #[cfg(feature = "physics-rapier")]
    spawn_spatial_character(
        &mut commands,
        atlas_frames.east,
        atlas_frames.west,
        player_material,
        initial_player_position,
        sprite_rotation,
        &ground_shadow_assets,
    );

    info!(
        "Spatial renderer: rolling 3 x 3 terrain window of 16 m chunks with shared world-space height samples; L toggles directional-light shadow maps."
    );
}

#[cfg(feature = "physics-rapier")]
fn spawn_mesh_reuse_benchmark(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    share_mesh: bool,
) {
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.34, 0.29, 0.21),
        perceptual_roughness: 1.0,
        metallic: 0.0,
        ..default()
    });
    let shared_mesh = share_mesh.then(|| meshes.add(Cuboid::new(0.34, 0.22, 0.34)));

    // Keep entity count, transforms, and material count identical between
    // scenarios. Only mesh-asset sharing differs.
    for row in 0..6 {
        for column in 0..8 {
            let mesh = if let Some(shared_mesh) = &shared_mesh {
                shared_mesh.clone()
            } else {
                meshes.add(Cuboid::new(0.34, 0.22, 0.34))
            };
            let grid_position = Vec2::new(1.0 + column as f32 * 2.0, 1.0 + row as f32 * 2.5);
            let ground = terrain_world_position(grid_position);
            commands.spawn((
                ExperimentEntity,
                SpatialBenchmarkProp,
                // Benchmark clutter remains visible and receives shadows, but does not
                // multiply shadow-pass work with dozens of tiny casters.
                NotShadowCaster,
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(ground + Vec3::Y * 0.11),
            ));
        }
    }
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

fn baked_masked_material(texture: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        unlit: true,
        ..masked_material(texture)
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
    position.y = test_terrain_height(position.x, position.z);
    position
}

#[cfg(feature = "physics-rapier")]
fn terrain_chunk_coordinate(world_position: Vec3) -> IVec2 {
    let chunk_size = CHUNK_SIZE_METRES as f32;
    IVec2::new(
        ((world_position.x + CHUNK_HALF_EXTENT) / chunk_size).floor() as i32,
        ((world_position.z + CHUNK_HALF_EXTENT) / chunk_size).floor() as i32,
    )
}

fn spawn_terrain_chunk(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: &Handle<StandardMaterial>,
    coordinate: IVec2,
) -> f64 {
    let started = Instant::now();
    let geometry = test_heightfield_geometry(coordinate, CHUNK_SIZE_METRES);
    let chunk_translation = Vec3::new(
        coordinate.x as f32 * CHUNK_SIZE_METRES as f32,
        0.0,
        coordinate.y as f32 * CHUNK_SIZE_METRES as f32,
    );
    let _entity = commands
        .spawn((
            ExperimentEntity,
            Name::new("Reusable 16 m terrain mesh slot"),
            Mesh3d(meshes.add(build_test_heightfield(&geometry))),
            MeshMaterial3d(material.clone()),
            // Terrain remains a shadow receiver; its broad heightfield surface
            // does not need to be rendered again into the directional shadow map.
            NotShadowCaster,
            Transform::from_translation(chunk_translation),
        ))
        .id();

    #[cfg(feature = "physics-rapier")]
    commands
        .entity(_entity)
        .insert(SpatialTerrainChunk(coordinate));

    started.elapsed().as_secs_f64() * 1000.0
}

struct TestHeightfieldGeometry {
    vertices: Vec<Vec3>,
    normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    uvs: Vec<[f32; 2]>,
    triangles: Vec<[u32; 3]>,
}

fn test_heightfield_geometry(
    chunk_coordinate: IVec2,
    size_metres: usize,
) -> TestHeightfieldGeometry {
    let sample_count = size_metres + 1;
    let half_extent = size_metres as f32 * 0.5;
    let vertex_count = sample_count * sample_count;
    let mut vertices = Vec::with_capacity(vertex_count);
    let mut normals = Vec::with_capacity(vertex_count);
    let mut colors = Vec::with_capacity(vertex_count);
    let mut uvs = Vec::with_capacity(vertex_count);

    for z in 0..sample_count {
        for x in 0..sample_count {
            let sample_x = x as f32;
            let sample_z = z as f32;
            let local_x = sample_x - half_extent;
            let local_z = sample_z - half_extent;
            let world_x = chunk_coordinate.x as f32 * CHUNK_SIZE_METRES as f32 + local_x;
            let world_z = chunk_coordinate.y as f32 * CHUNK_SIZE_METRES as f32 + local_z;
            let height = test_terrain_height(world_x, world_z);
            let slope_x = test_terrain_height(world_x + 0.25, world_z)
                - test_terrain_height(world_x - 0.25, world_z);
            let slope_z = test_terrain_height(world_x, world_z + 0.25)
                - test_terrain_height(world_x, world_z - 0.25);
            let normal = Vec3::new(-slope_x, 0.5, -slope_z).normalize();

            let occlusion = terrain_vertex_occlusion(world_x, world_z, height);
            vertices.push(Vec3::new(local_x, height, local_z));
            normals.push(normal);
            colors.push(crate::baked_lighting::vertex_color(normal, occlusion));
            uvs.push([sample_x / size_metres as f32, sample_z / size_metres as f32]);
        }
    }

    let mut triangles = Vec::with_capacity(size_metres * size_metres * 2);
    for z in 0..size_metres {
        for x in 0..size_metres {
            let top_left = (z * sample_count + x) as u32;
            let bottom_left = top_left + sample_count as u32;
            let top_right = top_left + 1;
            let bottom_right = bottom_left + 1;
            triangles.extend_from_slice(&[
                [top_left, bottom_left, top_right],
                [top_right, bottom_left, bottom_right],
            ]);
        }
    }

    TestHeightfieldGeometry {
        vertices,
        normals,
        colors,
        uvs,
        triangles,
    }
}

#[cfg(feature = "physics-rapier")]
fn terrain_window_collider(center: IVec2) -> Collider {
    // A single connected collider spans the active render window. This keeps
    // chunk boundaries internal to the trimesh instead of exposing a separate
    // collider edge at every 16 m render-chunk seam.
    let geometry = test_heightfield_geometry(center, TERRAIN_WINDOW_SIZE_METRES);
    Collider::trimesh_with_flags(
        geometry.vertices,
        geometry.triangles,
        TriMeshFlags::FIX_INTERNAL_EDGES,
    )
    .expect("The active spatial terrain window must form a valid Rapier triangle mesh")
}

#[cfg(feature = "physics-rapier")]
fn spawn_spatial_terrain_collision(commands: &mut Commands, center: IVec2) -> f64 {
    let started = Instant::now();
    let collider = terrain_window_collider(center);
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    commands.spawn((
        ExperimentEntity,
        SpatialTerrainCollision,
        Name::new("Continuous 3 x 3 terrain collision window"),
        RigidBody::Fixed,
        collider,
        Transform::from_xyz(
            center.x as f32 * CHUNK_SIZE_METRES as f32,
            0.0,
            center.y as f32 * CHUNK_SIZE_METRES as f32,
        ),
    ));
    elapsed_ms
}

fn build_test_heightfield(geometry: &TestHeightfieldGeometry) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        geometry
            .vertices
            .iter()
            .map(|position| position.to_array())
            .collect::<Vec<_>>(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        geometry
            .normals
            .iter()
            .map(|normal| normal.to_array())
            .collect::<Vec<_>>(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, geometry.colors.clone());
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, geometry.uvs.clone());
    mesh.insert_indices(Indices::U32(
        geometry.triangles.iter().flatten().copied().collect(),
    ));
    mesh
}

fn terrain_vertex_occlusion(world_x: f32, world_z: f32, height: f32) -> f32 {
    // Deterministic eight-sample horizon estimate; nearby higher terrain
    // darkens shallow depressions without a screen-space pass.
    let offsets = [
        Vec2::new(1.0, 0.0),
        Vec2::new(-1.0, 0.0),
        Vec2::new(0.0, 1.0),
        Vec2::new(0.0, -1.0),
        Vec2::new(0.707, 0.707),
        Vec2::new(-0.707, 0.707),
        Vec2::new(0.707, -0.707),
        Vec2::new(-0.707, -0.707),
    ];
    let raised_neighbourhood = offsets
        .iter()
        .map(|offset| {
            (test_terrain_height(world_x + offset.x, world_z + offset.y) - height).max(0.0)
        })
        .sum::<f32>()
        / offsets.len() as f32;
    (raised_neighbourhood * 1.4).clamp(0.0, 0.32)
}

fn test_terrain_height(world_x: f32, world_z: f32) -> f32 {
    // One global deterministic function means adjacent chunks sample the
    // exact same height and normal at their shared boundary vertices.
    0.24 * (world_x * 0.19).sin() * (world_z * 0.16).cos()
        + 0.12 * ((world_x + world_z) * 0.23).cos()
}

#[cfg(feature = "physics-rapier")]
fn sync_spatial_chunk_window(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut window: ResMut<SpatialChunkWindow>,
    player: Query<&Transform, With<SpatialCharacter>>,
    mut chunks: Query<
        (&mut SpatialTerrainChunk, &Mesh3d, &mut Transform),
        Without<SpatialCharacter>,
    >,
    collision_entities: Query<Entity, With<SpatialTerrainCollision>>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };

    let center = terrain_chunk_coordinate(player_transform.translation);
    if center == window.center {
        return;
    }
    window.center = center;
    let update_started = Instant::now();
    let mut chunk_mesh_build_ms = 0.0;

    let collision_transform = Transform::from_xyz(
        center.x as f32 * CHUNK_SIZE_METRES as f32,
        0.0,
        center.y as f32 * CHUNK_SIZE_METRES as f32,
    );
    if let Ok(entity) = collision_entities.single() {
        let collider_started = Instant::now();
        let collider = terrain_window_collider(center);
        window.metrics.last_collider_build_ms = collider_started.elapsed().as_secs_f64() * 1000.0;
        commands
            .entity(entity)
            .insert((collider, collision_transform));
    } else {
        window.metrics.last_collider_build_ms =
            spawn_spatial_terrain_collision(&mut commands, center);
    }

    // The active window always owns nine mesh assets/entities. Reassign the
    // outgoing slots to missing coordinates instead of despawning entities
    // and allocating replacement meshes on every boundary crossing.
    let current_coordinates: Vec<IVec2> = chunks.iter_mut().map(|(chunk, _, _)| chunk.0).collect();
    let mut missing_coordinates = Vec::new();
    for chunk_z in center.y - TERRAIN_CHUNK_WINDOW_RADIUS..=center.y + TERRAIN_CHUNK_WINDOW_RADIUS {
        for chunk_x in
            center.x - TERRAIN_CHUNK_WINDOW_RADIUS..=center.x + TERRAIN_CHUNK_WINDOW_RADIUS
        {
            let coordinate = IVec2::new(chunk_x, chunk_z);
            if !current_coordinates.contains(&coordinate) {
                missing_coordinates.push(coordinate);
            }
        }
    }

    let mut recycled = 0;
    for (mut chunk, mesh, mut transform) in &mut chunks {
        if recycled >= missing_coordinates.len() {
            break;
        }
        let distance = chunk.0 - center;
        if distance.x.abs() <= TERRAIN_CHUNK_WINDOW_RADIUS
            && distance.y.abs() <= TERRAIN_CHUNK_WINDOW_RADIUS
        {
            continue;
        }

        let coordinate = missing_coordinates[recycled];
        let mesh_started = Instant::now();
        let geometry = test_heightfield_geometry(coordinate, CHUNK_SIZE_METRES);
        if let Some(mut mesh_asset) = meshes.get_mut(mesh.0.id()) {
            *mesh_asset = build_test_heightfield(&geometry);
        }
        chunk.0 = coordinate;
        transform.translation = Vec3::new(
            coordinate.x as f32 * CHUNK_SIZE_METRES as f32,
            0.0,
            coordinate.y as f32 * CHUNK_SIZE_METRES as f32,
        );
        chunk_mesh_build_ms += mesh_started.elapsed().as_secs_f64() * 1000.0;
        recycled += 1;
    }

    window.metrics.last_chunk_mesh_build_ms = chunk_mesh_build_ms;
    window.metrics.last_chunks_recycled = recycled;
    window.metrics.last_window_update_ms = update_started.elapsed().as_secs_f64() * 1000.0;
    window.metrics.max_window_update_ms = window
        .metrics
        .max_window_update_ms
        .max(window.metrics.last_window_update_ms);
    window.metrics.total_window_update_ms += window.metrics.last_window_update_ms;
    window.metrics.window_shift_count += 1;
}

#[cfg(feature = "physics-rapier")]
fn follow_spatial_camera(
    time: Res<Time>,
    characters: Query<&Transform, With<SpatialCharacter>>,
    mut cameras: Query<&mut Transform, (With<SpatialCamera>, Without<SpatialCharacter>)>,
) {
    let Ok(character) = characters.single() else {
        return;
    };
    let Ok(mut camera) = cameras.single_mut() else {
        return;
    };

    let focus = character.translation + Vec3::Y * 0.65;
    let desired_translation = focus + CAMERA_OFFSET;
    let desired_rotation = Transform::from_translation(desired_translation)
        .looking_at(focus, Vec3::Y)
        .rotation;
    let smoothing = 1.0 - (-CAMERA_FOLLOW_RESPONSE * time.delta_secs()).exp();

    camera.translation = camera.translation.lerp(desired_translation, smoothing);
    camera.rotation = camera.rotation.slerp(desired_rotation, smoothing);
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

        let frames = if actor.end.x < actor.start.x {
            &actor.west_frames
        } else {
            &actor.east_frames
        };
        if !frames.is_empty() {
            let animation_frame =
                ((elapsed / WALK_FRAME_DURATION_SECONDS).floor() as usize) % frames.len();
            mesh.0 = frames[animation_frame].clone();
        }
    }
}

#[cfg(feature = "physics-rapier")]
fn spawn_spatial_character(
    commands: &mut Commands,
    east_frames: Vec<Handle<Mesh>>,
    west_frames: Vec<Handle<Mesh>>,
    material: Handle<StandardMaterial>,
    ground_position: Vec3,
    sprite_rotation: Quat,
    shadow_assets: &crate::ground_shadows::GroundShadowAssets,
) {
    let character = commands
        .spawn((
            ExperimentEntity,
            SpatialCharacter,
            SpatialCharacterMovement::default(),
            Name::new("Spatial player character"),
            RigidBody::KinematicPositionBased,
            TransformInterpolation::default(),
            Collider::capsule_y(
                SPATIAL_CHARACTER_SEGMENT_LENGTH * 0.5,
                SPATIAL_CHARACTER_RADIUS,
            ),
            KinematicCharacterController {
                up: Vec3::Y,
                offset: CharacterLength::Absolute(0.01),
                slide: true,
                apply_impulse_to_dynamic_bodies: false,
                autostep: Some(CharacterAutostep {
                    max_height: CharacterLength::Absolute(0.35),
                    min_width: CharacterLength::Absolute(0.25),
                    include_dynamic_bodies: false,
                }),
                max_slope_climb_angle: SPATIAL_CHARACTER_MAX_SLOPE_ANGLE,
                min_slope_slide_angle: 30.0_f32.to_radians(),
                snap_to_ground: Some(CharacterLength::Absolute(0.16)),
                ..default()
            },
            Transform::from_translation(
                ground_position + Vec3::Y * (SPATIAL_CHARACTER_HALF_HEIGHT + 0.01),
            ),
        ))
        .id();

    crate::ground_shadows::spawn_following(
        commands,
        shadow_assets,
        character,
        Some(ground_position.y),
        SPATIAL_CHARACTER_HALF_HEIGHT + 0.01,
        Vec2::new(0.36, 0.25),
    );

    commands.entity(character).with_children(|parent| {
        parent.spawn((
            Mesh3d(east_frames[0].clone()),
            MeshMaterial3d(material),
            // Keep the animated alpha-masked player card out of the shadow pass.
            NotShadowCaster,
            SpatialCharacterVisual {
                east_frames,
                west_frames,
            },
            Transform::from_translation(Vec3::NEG_Y * SPATIAL_CHARACTER_HALF_HEIGHT)
                .with_rotation(sprite_rotation),
        ));
    });
}

#[cfg(feature = "physics-rapier")]
fn setup_spatial_character_controls(
    mut commands: Commands,
    mut input: ResMut<SpatialCharacterInput>,
) {
    *input = SpatialCharacterInput::default();

    let panel_entity = crate::diagnostics::spawn_panel(&mut commands, true);
    commands.entity(panel_entity).with_children(|panel| {
        panel.spawn((
            Text::new("RENDER CONFIGURATION (INFO)\\nCollecting render configuration…"),
            TextFont {
                font_size: FontSize::Vh(1.5),
                ..default()
            },
            TextColor(Color::srgb(0.86, 0.88, 0.9)),
            SpatialRenderConfigurationText,
            Pickable::IGNORE,
        ));
        panel.spawn((
            Text::new("SPATIAL CHARACTER"),
            TextFont {
                font_size: FontSize::Vh(1.45),
                ..default()
            },
            TextColor(Color::srgb(0.76, 0.79, 0.82)),
            Pickable::IGNORE,
        ));
        panel.spawn((
            Text::new("Move: WASD / arrows | Jump: Space"),
            TextFont {
                font_size: FontSize::Vh(1.35),
                ..default()
            },
            TextColor(Color::srgb(0.86, 0.88, 0.9)),
            Pickable::IGNORE,
        ));
        panel.spawn((
            Text::new("Spatial player: starting…"),
            TextFont {
                font_size: FontSize::Vh(1.25),
                ..default()
            },
            TextColor(Color::srgb(0.9, 0.9, 0.88)),
            SpatialCharacterStatusText,
            Pickable::IGNORE,
        ));
        panel.spawn((
            Text::new("TERRAIN RESIDENCY"),
            TextFont {
                font_size: FontSize::Vh(1.45),
                ..default()
            },
            TextColor(Color::srgb(0.76, 0.79, 0.82)),
            Pickable::IGNORE,
        ));
        panel.spawn((
            Text::new("Collecting terrain diagnostics…"),
            TextFont {
                font_size: FontSize::Vh(1.3),
                ..default()
            },
            TextColor(Color::srgb(0.86, 0.88, 0.9)),
            SpatialTerrainDiagnosticsText,
            Pickable::IGNORE,
        ));
    });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(18.0),
                bottom: Val::Px(18.0),
                width: Val::Px(176.0),
                height: Val::Px(176.0),
                ..default()
            },
            LabUiEntity,
        ))
        .with_children(|controls| {
            let buttons = [
                (
                    SpatialTouchAction::Forward,
                    "W",
                    Val::Px(60.0),
                    Val::Px(0.0),
                ),
                (SpatialTouchAction::Left, "A", Val::Px(0.0), Val::Px(60.0)),
                (
                    SpatialTouchAction::Backward,
                    "S",
                    Val::Px(60.0),
                    Val::Px(120.0),
                ),
                (
                    SpatialTouchAction::Right,
                    "D",
                    Val::Px(120.0),
                    Val::Px(60.0),
                ),
            ];

            for (action, label, left, top) in buttons {
                controls
                    .spawn((
                        Button,
                        Hovered::default(),
                        SpatialTouchButton(action),
                        Node {
                            position_type: PositionType::Absolute,
                            left,
                            top,
                            width: Val::Px(56.0),
                            height: Val::Px(56.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.12, 0.15, 0.19, 0.9)),
                    ))
                    .with_children(|button| {
                        button.spawn((
                            Text::new(label),
                            TextFont {
                                font_size: FontSize::Vh(2.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            Pickable::IGNORE,
                        ));
                    });
            }
        });

    commands
        .spawn((
            Button,
            Hovered::default(),
            SpatialTouchButton(SpatialTouchAction::Jump),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(24.0),
                bottom: Val::Px(34.0),
                width: Val::Px(76.0),
                height: Val::Px(76.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.3, 0.14, 0.1, 0.92)),
            LabUiEntity,
        ))
        .with_children(|button| {
            button.spawn((
                Text::new("JUMP"),
                TextFont {
                    font_size: FontSize::Vh(1.5),
                    ..default()
                },
                TextColor(Color::WHITE),
                Pickable::IGNORE,
            ));
        });
}

#[cfg(feature = "physics-rapier")]
fn update_spatial_terrain_diagnostics(
    time: Res<Time>,
    window: Res<SpatialChunkWindow>,
    mut refresh_elapsed: Local<f32>,
    chunks: Query<(), With<SpatialTerrainChunk>>,
    colliders: Query<(), With<SpatialTerrainCollision>>,
    benchmark_props: Query<&Mesh3d, With<SpatialBenchmarkProp>>,
    mut labels: Query<&mut Text, With<SpatialTerrainDiagnosticsText>>,
) {
    *refresh_elapsed += time.delta_secs();
    if *refresh_elapsed < 0.1 {
        return;
    }
    *refresh_elapsed = 0.0;

    let chunk_count = chunks.iter().count();
    let mesh_vertices_per_chunk = (CHUNK_SIZE_METRES + 1) * (CHUNK_SIZE_METRES + 1);
    let mesh_triangles_per_chunk = CHUNK_SIZE_METRES * CHUNK_SIZE_METRES * 2;
    let mesh_vertices = chunk_count * mesh_vertices_per_chunk;
    let mesh_triangles = chunk_count * mesh_triangles_per_chunk;

    // Approximate raw CPU-side attribute/index payload. This excludes Bevy
    // asset overhead, renderer/GPU copies, and Rapier's internal acceleration
    // structures; it is not a measurement of total memory consumption.
    let mesh_bytes = chunk_count * (mesh_vertices_per_chunk * 32 + mesh_triangles_per_chunk * 12);
    let collider_count = colliders.iter().count();
    let benchmark_prop_count = benchmark_props.iter().count();
    let unique_benchmark_meshes = benchmark_props
        .iter()
        .map(|mesh| mesh.0.id())
        .collect::<HashSet<_>>()
        .len();
    let collision_vertices = collider_count * (TERRAIN_WINDOW_SIZE_METRES + 1).pow(2);
    let collision_triangles =
        collider_count * TERRAIN_WINDOW_SIZE_METRES * TERRAIN_WINDOW_SIZE_METRES * 2;
    let collider_bytes = collision_vertices * 12 + collision_triangles * 12;

    let metrics = &window.metrics;
    let content = format!(
        "Render chunks: {chunk_count}/9\nMesh: {mesh_vertices} vertices | {mesh_triangles} triangles\nRaw input estimate: mesh {:.1} KiB | collider {:.1} KiB\nInitial CPU build: meshes {:.2} ms | collider {:.2} ms\nWindow shifts: {} | last update {:.2} ms | max {:.2} ms\nLast shift: {} cached meshes reassigned | mesh {:.2} ms | collider {:.2} ms\nRepeated props: {benchmark_prop_count} entities | {unique_benchmark_meshes} unique mesh assets\nCumulative window-update CPU: {:.2} ms\nGPU copies and engine/backend overhead excluded",
        mesh_bytes as f64 / 1024.0,
        collider_bytes as f64 / 1024.0,
        metrics.initial_chunk_mesh_build_ms,
        metrics.initial_collision_build_ms,
        metrics.window_shift_count,
        metrics.last_window_update_ms,
        metrics.max_window_update_ms,
        metrics.last_chunks_recycled,
        metrics.last_chunk_mesh_build_ms,
        metrics.last_collider_build_ms,
        metrics.total_window_update_ms,
    );

    for mut label in &mut labels {
        if label.0 != content {
            label.0.clone_from(&content);
        }
    }
}

#[cfg(feature = "physics-rapier")]
fn update_spatial_character_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    buttons: Query<(&SpatialTouchButton, Has<Pressed>)>,
    mut input: ResMut<SpatialCharacterInput>,
) {
    let right = keyboard.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]);
    let left = keyboard.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]);
    let forward = keyboard.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]);
    let backward = keyboard.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]);
    let mut direction = Vec2::new(
        (right as i8 - left as i8) as f32,
        (forward as i8 - backward as i8) as f32,
    );
    let mut jump_button_pressed = false;

    for (button, pressed) in &buttons {
        if !pressed {
            continue;
        }

        match button.0 {
            SpatialTouchAction::Forward => direction += Vec2::Y,
            SpatialTouchAction::Backward => direction += Vec2::NEG_Y,
            SpatialTouchAction::Left => direction += Vec2::NEG_X,
            SpatialTouchAction::Right => direction += Vec2::X,
            SpatialTouchAction::Jump => jump_button_pressed = true,
        }
    }

    let jump_just_pressed = keyboard.just_pressed(KeyCode::Space)
        || (jump_button_pressed && !input.jump_button_pressed);
    input.jump_button_pressed = jump_button_pressed;
    input.direction = direction.clamp_length_max(1.0);
    input.jump_requested |= jump_just_pressed;
}

#[cfg(feature = "physics-rapier")]
fn move_spatial_character(
    time: Res<Time>,
    mut input: ResMut<SpatialCharacterInput>,
    mut characters: Query<
        (
            &mut KinematicCharacterController,
            &mut SpatialCharacterMovement,
            Option<&KinematicCharacterControllerOutput>,
        ),
        With<SpatialCharacter>,
    >,
) {
    let Ok((mut controller, mut state, output)) = characters.single_mut() else {
        return;
    };

    let delta_seconds = time.delta_secs();
    state.grounded = output.is_some_and(|output| output.grounded);
    if state.grounded && state.velocity.y < 0.0 {
        state.velocity.y = 0.0;
    } else if !state.grounded {
        state.velocity.y -= SPATIAL_CHARACTER_GRAVITY * delta_seconds;
    }

    if input.jump_requested {
        if state.grounded {
            state.velocity.y = SPATIAL_CHARACTER_JUMP_SPEED;
            state.grounded = false;
        }
        input.jump_requested = false;
    }

    state.velocity.x = input.direction.x * SPATIAL_CHARACTER_MOVE_SPEED;
    state.velocity.z = -input.direction.y * SPATIAL_CHARACTER_MOVE_SPEED;
    controller.translation = Some(state.velocity * delta_seconds);
}

#[cfg(feature = "physics-rapier")]
fn animate_spatial_character(
    time: Res<Time>,
    input: Res<SpatialCharacterInput>,
    mut visuals: Query<(&SpatialCharacterVisual, &mut Mesh3d)>,
) {
    let moving = input.direction.length_squared() > 0.001;
    let use_west_frames = input.direction.x < -0.1;

    for (visual, mut mesh) in &mut visuals {
        let selected_frames = if use_west_frames {
            &visual.west_frames
        } else {
            &visual.east_frames
        };
        if selected_frames.is_empty() {
            continue;
        }

        let frame_index = if moving {
            ((time.elapsed_secs() / WALK_FRAME_DURATION_SECONDS).floor() as usize)
                % selected_frames.len()
        } else {
            0
        };
        mesh.0 = selected_frames[frame_index].clone();
    }
}

#[cfg(feature = "physics-rapier")]
fn update_spatial_character_status(
    characters: Query<(&Transform, &SpatialCharacterMovement), With<SpatialCharacter>>,
    mut labels: Query<&mut Text, With<SpatialCharacterStatusText>>,
) {
    let content = if let Ok((transform, movement)) = characters.single() {
        format!(
            "{} | {:.1}, {:.1}, {:.1}",
            if movement.grounded {
                "Grounded"
            } else {
                "Airborne"
            },
            transform.translation.x,
            transform.translation.y,
            transform.translation.z,
        )
    } else {
        "Spatial player: unavailable".to_string()
    };

    for mut label in &mut labels {
        if label.0 != content {
            label.0.clone_from(&content);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spatial_camera_routes_ui_and_avoids_tonemapping_lut_dependencies() {
        let mut world = World::new();
        let camera = world.spawn(spatial_camera_bundle(Vec3::ZERO)).id();

        assert!(world.get::<IsDefaultUiCamera>(camera).is_some());
        assert!(matches!(
            world.get::<Tonemapping>(camera),
            Some(Tonemapping::Linear)
        ));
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
