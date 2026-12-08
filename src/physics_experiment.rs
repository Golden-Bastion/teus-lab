//! Optional, backend-specific collision and rigid-body test course.
//!
//! Build with exactly one of `physics-avian` or `physics-rapier`. Course
//! geometry and character movement settings are shared; controller APIs differ.

use bevy::prelude::*;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use bevy::{
    input::{
        keyboard::KeyCode,
        mouse::{MouseScrollUnit, MouseWheel},
        touch::{TouchInput, TouchPhase},
        InputSystems,
    },
    picking::hover::HoverMap,
    ui::UiGlobalTransform,
};

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use bevy::{
    picking::hover::Hovered,
    ui_widgets::{observe, Activate, Button},
};

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use bevy::time::Real;

#[cfg(feature = "physics-avian")]
use bevy::time::Fixed;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use std::{
    collections::{HashMap, VecDeque},
    time::Instant,
};

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use bevy::core_pipeline::tonemapping::Tonemapping;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use crate::lab::{ExperimentEntity, LabScreen, LabUiEntity};

pub(crate) struct PhysicsExperimentPlugin;

impl Plugin for PhysicsExperimentPlugin {
    fn build(&self, app: &mut App) {
        backend::install(app);
        #[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
        app.init_resource::<PhysicsRuntimeMetrics>()
            .init_resource::<CharacterControlInput>()
            .add_systems(
                Last,
                update_physics_telemetry.run_if(in_state(LabScreen::Physics)),
            )
            .add_systems(
                OnEnter(LabScreen::Physics),
                (
                    setup_course,
                    setup_physics_controls,
                    setup_character_controls,
                ),
            )
            .add_systems(
                PreUpdate,
                update_character_control_input
                    .after(InputSystems)
                    .run_if(in_state(LabScreen::Physics)),
            )
            .add_systems(
                Update,
                (
                    update_spawned_object_count,
                    update_physics_controls_scroll,
                    update_character_movement_status,
                )
                    .run_if(in_state(LabScreen::Physics)),
            );
    }
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Component)]
struct PhysicsControlsPanel;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Component, Default)]
struct PhysicsScrollStart(Vec2);

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Resource, Default)]
struct CharacterControlInput {
    direction: Vec2,
    jump_requested: bool,
    active_touches: HashMap<u64, Vec2>,
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Component)]
struct PhysicsTestCharacter;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Component, Default)]
struct CharacterMovementState {
    velocity: Vec3,
    grounded: bool,
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Component)]
struct CharacterMovementText;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Component, Clone, Copy)]
struct CharacterTouchButton(CharacterTouchAction);

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Clone, Copy)]
enum CharacterTouchAction {
    Forward,
    Backward,
    Left,
    Right,
    Jump,
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
const CHARACTER_RADIUS: f32 = 0.35;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
const CHARACTER_SEGMENT_LENGTH: f32 = 0.9;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
const CHARACTER_MOVE_SPEED: f32 = 3.0;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
const CHARACTER_JUMP_SPEED: f32 = 5.2;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
const CHARACTER_GRAVITY: f32 = 18.0;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
const CHARACTER_GROUND_PROBE_DISTANCE: f32 = 0.16;
#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
const CHARACTER_GROUND_OFFSET: f32 = 0.01;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
const CHARACTER_MAX_SLOPE_ANGLE: f32 = 35.0_f32.to_radians();

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn character_direction_from_keys(up: bool, down: bool, left: bool, right: bool) -> Vec2 {
    let horizontal = right as i8 - left as i8;
    let vertical = up as i8 - down as i8;
    Vec2::new(horizontal as f32, vertical as f32).clamp_length_max(1.0)
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Default)]
struct PhysicsTouchDrag {
    pointer_id: Option<u64>,
    last_position: Vec2,
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn physics_max_scroll_offset(node: &ComputedNode) -> Vec2 {
    ((node.content_size - node.size).max(Vec2::ZERO)) * node.inverse_scale_factor
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn physics_scroll_after_delta(current: Vec2, delta: Vec2, max_offset: Vec2) -> Vec2 {
    (current - delta).clamp(Vec2::ZERO, max_offset.max(Vec2::ZERO))
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn physics_touch_scroll_position(
    current: Vec2,
    distance: Vec2,
    inverse_scale_factor: f32,
    max_offset: Vec2,
) -> Vec2 {
    physics_scroll_after_delta(current, distance * inverse_scale_factor, max_offset)
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
const MOTION_PROBE_RADIUS: f32 = 0.35;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Component)]
struct PhysicsMotionProbe;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Component)]
struct PhysicsTelemetryText;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Resource, Default)]
struct PhysicsRuntimeMetrics {
    step_started: Option<Instant>,
    frame_deltas: VecDeque<f64>,
    window_elapsed: f64,
    window_step_count: u64,
    window_simulated_seconds: f64,
    window_step_wall_seconds: f64,
    window_simulation_time_unknown: bool,
    physics_steps_per_second: f64,
    simulated_time_ratio: Option<f64>,
    average_step_ms: f64,
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
impl PhysicsRuntimeMetrics {
    fn begin_step(&mut self) {
        self.step_started = Some(Instant::now());
    }

    fn finish_step(&mut self, simulated_delta: Option<f64>) {
        self.finish_steps(1, simulated_delta);
    }

    fn finish_steps(&mut self, step_count: u64, simulated_delta: Option<f64>) {
        let Some(started) = self.step_started.take() else {
            return;
        };

        let wall_seconds = started.elapsed().as_secs_f64();
        if step_count == 0 || simulated_delta == Some(0.0) {
            return;
        }

        self.window_step_count += step_count;
        self.window_step_wall_seconds += wall_seconds;
        if let Some(delta) = simulated_delta {
            self.window_simulated_seconds += delta;
        } else {
            self.window_simulation_time_unknown = true;
        }
    }

    fn update_window(&mut self, real_delta: f64) {
        self.window_elapsed += real_delta;
        if self.window_elapsed < 1.0 {
            return;
        }

        let elapsed = self.window_elapsed;
        self.physics_steps_per_second = self.window_step_count as f64 / elapsed;
        self.simulated_time_ratio = (!self.window_simulation_time_unknown)
            .then_some(self.window_simulated_seconds / elapsed);
        self.average_step_ms = if self.window_step_count == 0 {
            0.0
        } else {
            self.window_step_wall_seconds / self.window_step_count as f64 * 1000.0
        };

        self.window_elapsed = 0.0;
        self.window_step_count = 0;
        self.window_simulated_seconds = 0.0;
        self.window_step_wall_seconds = 0.0;
        self.window_simulation_time_unknown = false;
    }
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Resource, Default)]
struct PhysicsMotionObservation {
    started_at: Option<f64>,
    samples: VecDeque<(f64, f64)>,
    vertical_speed: Option<f64>,
    impact_after: Option<f64>,
    next_ui_update: f64,
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn update_physics_telemetry(
    real_time: Res<Time<Real>>,
    probe: Query<&Transform, With<PhysicsMotionProbe>>,
    mut metrics: ResMut<PhysicsRuntimeMetrics>,
    mut motion: ResMut<PhysicsMotionObservation>,
    mut labels: Query<&mut Text, With<PhysicsTelemetryText>>,
) {
    let frame_delta = real_time.delta_secs_f64();
    if frame_delta > 0.0 {
        metrics.frame_deltas.push_back(frame_delta);
        while metrics.frame_deltas.len() > 60 {
            metrics.frame_deltas.pop_front();
        }
    }
    metrics.update_window(frame_delta);

    let now = real_time.elapsed_secs_f64();
    let probe_status = if let Some(transform) = probe.iter().next() {
        let height = f64::from(transform.translation.y);
        let started_at = *motion.started_at.get_or_insert(now);
        motion.samples.push_back((now, height));
        while motion.samples.len() > 2
            && motion
                .samples
                .front()
                .is_some_and(|(sample_time, _)| now - *sample_time > 0.3)
        {
            motion.samples.pop_front();
        }

        if let (Some((first_time, first_height)), Some((last_time, last_height))) =
            (motion.samples.front(), motion.samples.back())
        {
            let elapsed = *last_time - *first_time;
            motion.vertical_speed =
                (elapsed > 0.001).then_some((*last_height - *first_height) / elapsed);
        }

        if motion.impact_after.is_none() && height <= f64::from(MOTION_PROBE_RADIUS + 0.05) {
            motion.impact_after = Some(now - started_at);
        }

        let speed = motion
            .vertical_speed
            .map(|value| format!("{value:+.2} m/s"))
            .unwrap_or_else(|| "measuring".to_string());
        let fall_status = motion
            .impact_after
            .map(|elapsed| format!("floor contact: {elapsed:.2} s"))
            .unwrap_or_else(|| format!("falling: {:.2} s", now - started_at));
        format!("Probe Y: {height:.2} m | Vy: {speed}\n{fall_status}")
    } else {
        "Motion probe: unavailable".to_string()
    };

    if now < motion.next_ui_update {
        return;
    }
    motion.next_ui_update = now + 0.1;

    let average_frame_seconds = if metrics.frame_deltas.is_empty() {
        0.0
    } else {
        metrics.frame_deltas.iter().sum::<f64>() / metrics.frame_deltas.len() as f64
    };
    let fps = if average_frame_seconds > 0.0 {
        1.0 / average_frame_seconds
    } else {
        0.0
    };
    let frame_ms = average_frame_seconds * 1000.0;
    let simulated_rate = metrics
        .simulated_time_ratio
        .map(|value| format!("{value:.2}x"))
        .unwrap_or_else(|| "n/a".to_string());
    let content = format!(
        "PHYSICS TELEMETRY\nFPS: {fps:.1} avg | Frame: {frame_ms:.2} ms\nSteps: {:.1}/s | Sim rate: {simulated_rate}\nStep cost: {:.3} ms avg\n{}\n{probe_status}",
        metrics.physics_steps_per_second,
        metrics.average_step_ms,
        backend::timestep_label(),
    );

    for mut label in &mut labels {
        if label.0 != content {
            label.0.clone_from(&content);
        }
    }
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
const MAX_SPAWNED_OBJECTS: usize = 128;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Component)]
struct SpawnedPhysicsObject;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Component)]
struct SpawnedObjectCountText;

#[cfg(feature = "physics-rapier")]
fn capsule_half_segment_length(segment_length: f32) -> f32 {
    segment_length * 0.5
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Clone, Copy, Debug, PartialEq)]
enum SpawnedShape {
    Sphere { radius: f32 },
    Cuboid { half_extents: Vec3 },
    Capsule { radius: f32, segment_length: f32 },
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
impl SpawnedShape {
    fn mesh(self, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        match self {
            Self::Sphere { radius } => meshes.add(Sphere::new(radius)),
            Self::Cuboid { half_extents } => meshes.add(Cuboid::new(
                half_extents.x * 2.0,
                half_extents.y * 2.0,
                half_extents.z * 2.0,
            )),
            Self::Capsule {
                radius,
                segment_length,
            } => meshes.add(Capsule3d::new(radius, segment_length)),
        }
    }
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Clone, Copy, Debug, PartialEq)]
struct PhysicsSpawnSpec {
    shape: SpawnedShape,
    position: Vec3,
    color: Color,
    restitution: f32,
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Resource)]
struct PhysicsSpawnRandom(u64);

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
impl Default for PhysicsSpawnRandom {
    fn default() -> Self {
        // A fixed seed makes the generated sequence repeatable across restarts
        // and backend builds, which is useful for side-by-side comparisons.
        Self(0x5445_5553_4C41_4201)
    }
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
impl PhysicsSpawnRandom {
    fn next_u64(&mut self) -> u64 {
        let mut value = self.0;
        value ^= value << 13;
        value ^= value >> 7;
        value ^= value << 17;
        self.0 = value;
        value
    }

    fn range_f32(&mut self, minimum: f32, maximum: f32) -> f32 {
        let unit = (self.next_u64() >> 40) as f32 / (1_u32 << 24) as f32;
        minimum + (maximum - minimum) * unit
    }

    fn choose_index(&mut self, length: usize) -> Option<usize> {
        if length == 0 {
            None
        } else {
            Some((self.next_u64() as usize) % length)
        }
    }

    fn next_spawn_spec(&mut self) -> PhysicsSpawnSpec {
        let shape = match self.next_u64() % 3 {
            0 => SpawnedShape::Sphere {
                radius: self.range_f32(0.2, 0.45),
            },
            1 => SpawnedShape::Cuboid {
                half_extents: Vec3::new(
                    self.range_f32(0.18, 0.38),
                    self.range_f32(0.18, 0.38),
                    self.range_f32(0.18, 0.38),
                ),
            },
            _ => SpawnedShape::Capsule {
                radius: self.range_f32(0.18, 0.3),
                segment_length: self.range_f32(0.2, 0.45),
            },
        };

        PhysicsSpawnSpec {
            shape,
            position: Vec3::new(
                self.range_f32(-7.0, 7.0),
                self.range_f32(3.0, 8.0),
                self.range_f32(-7.0, 7.0),
            ),
            color: Color::srgb(
                self.range_f32(0.25, 0.85),
                self.range_f32(0.25, 0.85),
                self.range_f32(0.25, 0.85),
            ),
            restitution: self.range_f32(0.05, 0.65),
        }
    }
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn physics_camera_bundle() -> impl Bundle {
    (
        ExperimentEntity,
        Camera3d::default(),
        IsDefaultUiCamera,
        // Avoid the default LUT-backed tonemapper in the minimal Android build.
        Tonemapping::Linear,
        Transform::from_xyz(11.0, 13.0, 11.0).looking_at(Vec3::ZERO, Vec3::Y),
    )
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn setup_course(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(PhysicsSpawnRandom::default());
    commands.insert_resource(PhysicsRuntimeMetrics::default());
    commands.insert_resource(PhysicsMotionObservation::default());
    commands.spawn(physics_camera_bundle());
    commands.spawn((
        ExperimentEntity,
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: !cfg!(feature = "no-shadow-maps"),
            ..default()
        },
        Transform::from_xyz(8.0, 14.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let floor_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.19, 0.2),
        perceptual_roughness: 1.0,
        ..default()
    });
    let obstacle_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.48, 0.34, 0.22),
        perceptual_roughness: 1.0,
        ..default()
    });
    let dynamic_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.25, 0.48, 0.72),
        perceptual_roughness: 0.65,
        ..default()
    });

    commands.spawn((
        ExperimentEntity,
        Name::new("Physics course floor"),
        Mesh3d(meshes.add(Cuboid::new(18.0, 0.16, 18.0))),
        MeshMaterial3d(floor_material),
        Transform::from_xyz(0.0, -0.08, 0.0),
    ));

    let ramp_transform = Transform::from_xyz(-3.0, 0.32, -1.5)
        .with_rotation(Quat::from_rotation_z(-20.0_f32.to_radians()));
    commands.spawn((
        ExperimentEntity,
        Name::new("Physics course ramp"),
        Mesh3d(meshes.add(Cuboid::new(3.0, 0.25, 2.0))),
        MeshMaterial3d(obstacle_material.clone()),
        ramp_transform,
    ));

    commands.spawn((
        ExperimentEntity,
        Name::new("Physics course low step"),
        Mesh3d(meshes.add(Cuboid::new(0.6, 0.25, 1.2))),
        MeshMaterial3d(obstacle_material.clone()),
        Transform::from_xyz(2.0, 0.125, -1.5),
    ));
    commands.spawn((
        ExperimentEntity,
        Name::new("Physics course high step"),
        Mesh3d(meshes.add(Cuboid::new(0.6, 0.5, 1.2))),
        MeshMaterial3d(obstacle_material.clone()),
        Transform::from_xyz(2.8, 0.25, -1.5),
    ));
    let steep_ramp_transform = Transform::from_xyz(5.0, 0.87, -1.5)
        .with_rotation(Quat::from_rotation_z(40.0_f32.to_radians()));
    commands.spawn((
        ExperimentEntity,
        Name::new("Physics course steep ramp"),
        Mesh3d(meshes.add(Cuboid::new(3.0, 0.25, 2.0))),
        MeshMaterial3d(obstacle_material.clone()),
        steep_ramp_transform,
    ));

    commands.spawn((
        ExperimentEntity,
        Name::new("Physics course wall"),
        Mesh3d(meshes.add(Cuboid::new(0.25, 1.8, 4.0))),
        MeshMaterial3d(obstacle_material),
        Transform::from_xyz(0.5, 0.9, 2.5),
    ));

    backend::spawn_colliders(&mut commands, &mut meshes, dynamic_material);
    let character_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.42, 0.2),
        perceptual_roughness: 0.7,
        ..default()
    });
    backend::spawn_character(&mut commands, &mut meshes, character_material);

    let probe_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.68, 0.18),
        perceptual_roughness: 0.58,
        ..default()
    });
    backend::spawn_motion_probe(&mut commands, &mut meshes, probe_material);
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn setup_physics_controls(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                top: Val::Px(132.0),
                width: Val::Px(248.0),
                height: Val::Percent(40.0),
                max_height: Val::Percent(40.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(10.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            PhysicsControlsPanel,
            PhysicsScrollStart::default(),
            BackgroundColor(Color::srgba(0.025, 0.03, 0.04, 0.9)),
            LabUiEntity,
        ))
        .observe(
            |drag_start: On<PointerDragStart>,
             mut panel: Query<
                (&ComputedNode, &mut PhysicsScrollStart),
                With<PhysicsControlsPanel>,
            >| {
                if drag_start.pointer.id.is_touch() {
                    return;
                }
                let Ok((computed, mut start)) = panel.single_mut() else {
                    return;
                };
                start.0 = computed.scroll_position * computed.inverse_scale_factor;
            },
        )
        .observe(
            |drag: On<PointerDrag>,
             mut panel: Query<
                (&mut ScrollPosition, &PhysicsScrollStart, &ComputedNode),
                With<PhysicsControlsPanel>,
            >| {
                if drag.pointer.id.is_touch() {
                    return;
                }
                let Ok((mut position, start, computed)) = panel.single_mut() else {
                    return;
                };
                position.0 = physics_scroll_after_delta(
                    start.0,
                    drag.distance * computed.inverse_scale_factor,
                    physics_max_scroll_offset(computed),
                );
            },
        )
        .with_children(|panel| {
            panel.spawn((
                Text::new("RANDOM TEST BODIES"),
                TextFont {
                    font_size: FontSize::Vh(1.3),
                    ..default()
                },
                TextColor(Color::srgb(0.76, 0.79, 0.82)),
            ));
            panel.spawn((
                Text::new(format!("Spawned bodies: 0/{MAX_SPAWNED_OBJECTS}")),
                TextFont {
                    font_size: FontSize::Vh(1.4),
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.88)),
                SpawnedObjectCountText,
            ));
            panel
                .spawn((
                    Button,
                    Hovered::default(),
                    Node {
                        width: Val::Percent(100.0),
                        min_height: Val::Px(44.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
                    observe(
                        |_activate: On<Activate>,
                         mut commands: Commands,
                         mut meshes: ResMut<Assets<Mesh>>,
                         mut materials: ResMut<Assets<StandardMaterial>>,
                         mut random: ResMut<PhysicsSpawnRandom>,
                         objects: Query<Entity, With<SpawnedPhysicsObject>>| {
                            if objects.iter().count() >= MAX_SPAWNED_OBJECTS {
                                return;
                            }

                            let spec = random.next_spawn_spec();
                            let mesh = spec.shape.mesh(&mut meshes);
                            let material = materials.add(StandardMaterial {
                                base_color: spec.color,
                                perceptual_roughness: 0.62,
                                ..default()
                            });
                            backend::spawn_dynamic_body(&mut commands, mesh, material, spec);
                        },
                    ),
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new("Add random body"),
                        TextFont {
                            font_size: FontSize::Vh(1.5),
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.9, 0.88)),
                    ));
                });
            panel
                .spawn((
                    Button,
                    Hovered::default(),
                    Node {
                        width: Val::Percent(100.0),
                        min_height: Val::Px(44.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
                    observe(
                        |_activate: On<Activate>,
                         mut commands: Commands,
                         mut random: ResMut<PhysicsSpawnRandom>,
                         objects: Query<Entity, With<SpawnedPhysicsObject>>| {
                            let entities = objects.iter().collect::<Vec<_>>();
                            if let Some(index) = random.choose_index(entities.len()) {
                                commands.entity(entities[index]).despawn();
                            }
                        },
                    ),
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new("Remove random body"),
                        TextFont {
                            font_size: FontSize::Vh(1.5),
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.9, 0.88)),
                    ));
                });
            panel.spawn((
                Text::new("Collecting physics telemetry…"),
                TextFont {
                    font_size: FontSize::Vh(1.3),
                    ..default()
                },
                TextColor(Color::srgb(0.76, 0.79, 0.82)),
                PhysicsTelemetryText,
            ));
        });
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn setup_character_controls(mut commands: Commands, mut input: ResMut<CharacterControlInput>) {
    *input = CharacterControlInput::default();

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
                    CharacterTouchAction::Forward,
                    "W",
                    Val::Px(60.0),
                    Val::Px(0.0),
                ),
                (CharacterTouchAction::Left, "A", Val::Px(0.0), Val::Px(60.0)),
                (
                    CharacterTouchAction::Backward,
                    "S",
                    Val::Px(60.0),
                    Val::Px(120.0),
                ),
                (
                    CharacterTouchAction::Right,
                    "D",
                    Val::Px(120.0),
                    Val::Px(60.0),
                ),
            ];

            for (action, label, left, top) in buttons {
                controls
                    .spawn((
                        CharacterTouchButton(action),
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
                        ));
                    });
            }
        });

    commands
        .spawn((
            CharacterTouchButton(CharacterTouchAction::Jump),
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
            ));
        });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                bottom: Val::Px(124.0),
                max_width: Val::Px(220.0),
                padding: UiRect::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.03, 0.04, 0.82)),
            LabUiEntity,
        ))
        .with_children(|status| {
            status.spawn((
                Text::new("Move: WASD / arrows | Jump: Space"),
                TextFont {
                    font_size: FontSize::Vh(1.3),
                    ..default()
                },
                TextColor(Color::srgb(0.86, 0.88, 0.9)),
            ));
            status.spawn((
                Text::new("Character controller: starting…"),
                TextFont {
                    font_size: FontSize::Vh(1.3),
                    ..default()
                },
                TextColor(Color::srgb(0.86, 0.88, 0.9)),
                CharacterMovementText,
            ));
        });
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn update_character_control_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut touch_inputs: MessageReader<TouchInput>,
    buttons: Query<(&ComputedNode, &UiGlobalTransform, &CharacterTouchButton)>,
    mut input: ResMut<CharacterControlInput>,
) {
    let mut jump_requested = keyboard.just_pressed(KeyCode::Space);

    for touch in touch_inputs.read() {
        match touch.phase {
            TouchPhase::Started => {
                let on_control = buttons
                    .iter()
                    .any(|(node, transform, _)| node.contains_point(*transform, touch.position));
                if on_control {
                    input.active_touches.insert(touch.id, touch.position);
                    if buttons.iter().any(|(node, transform, button)| {
                        matches!(button.0, CharacterTouchAction::Jump)
                            && node.contains_point(*transform, touch.position)
                    }) {
                        jump_requested = true;
                    }
                }
            }
            TouchPhase::Moved => {
                if input.active_touches.contains_key(&touch.id) {
                    input.active_touches.insert(touch.id, touch.position);
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                input.active_touches.remove(&touch.id);
            }
        }
    }

    let mut direction = character_direction_from_keys(
        keyboard.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]),
        keyboard.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]),
        keyboard.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]),
        keyboard.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]),
    );

    for position in input.active_touches.values() {
        for (node, transform, button) in &buttons {
            if !node.contains_point(*transform, *position) {
                continue;
            }

            direction += match button.0 {
                CharacterTouchAction::Forward => Vec2::Y,
                CharacterTouchAction::Backward => Vec2::NEG_Y,
                CharacterTouchAction::Left => Vec2::NEG_X,
                CharacterTouchAction::Right => Vec2::X,
                CharacterTouchAction::Jump => Vec2::ZERO,
            };
        }
    }

    input.direction = direction.clamp_length_max(1.0);
    input.jump_requested |= jump_requested;
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn update_character_movement_status(
    characters: Query<(&Transform, &CharacterMovementState), With<PhysicsTestCharacter>>,
    mut labels: Query<&mut Text, With<CharacterMovementText>>,
) {
    let content = if let Ok((transform, state)) = characters.single() {
        format!(
            "{}\n{} | Pos: {:.1}, {:.1}, {:.1}\nVy: {:+.1} m/s",
            backend::character_controller_label(),
            if state.grounded {
                "Grounded"
            } else {
                "Airborne"
            },
            transform.translation.x,
            transform.translation.y,
            transform.translation.z,
            state.velocity.y,
        )
    } else {
        "Character controller: unavailable".to_string()
    };

    for mut label in &mut labels {
        if label.0 != content {
            label.0.clone_from(&content);
        }
    }
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn update_physics_controls_scroll(
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut touch_inputs: MessageReader<TouchInput>,
    hover_map: Res<HoverMap>,
    mut touch_drag: Local<PhysicsTouchDrag>,
    mut panels: Query<
        (&mut ScrollPosition, &ComputedNode, &UiGlobalTransform),
        With<PhysicsControlsPanel>,
    >,
) {
    for touch in touch_inputs.read() {
        match touch.phase {
            TouchPhase::Started if touch_drag.pointer_id.is_none() => {
                let Ok((_, computed, transform)) = panels.single() else {
                    continue;
                };

                if computed.contains_point(*transform, touch.position) {
                    touch_drag.pointer_id = Some(touch.id);
                    touch_drag.last_position = touch.position;
                }
            }
            TouchPhase::Moved if touch_drag.pointer_id == Some(touch.id) => {
                let distance = touch.position - touch_drag.last_position;
                let Ok((mut position, computed, _)) = panels.single_mut() else {
                    touch_drag.pointer_id = None;
                    continue;
                };

                position.0 = physics_touch_scroll_position(
                    position.0,
                    distance,
                    computed.inverse_scale_factor,
                    physics_max_scroll_offset(computed),
                );
                touch_drag.last_position = touch.position;
            }
            TouchPhase::Ended | TouchPhase::Canceled if touch_drag.pointer_id == Some(touch.id) => {
                touch_drag.pointer_id = None;
            }
            _ => {}
        }
    }

    for wheel in mouse_wheel.read() {
        let delta = match wheel.unit {
            MouseScrollUnit::Line => wheel.y * 20.0,
            MouseScrollUnit::Pixel => wheel.y,
        };

        for pointer_map in hover_map.values() {
            for entity in pointer_map.keys() {
                if let Ok((mut position, computed, _)) = panels.get_mut(*entity) {
                    position.0 = physics_scroll_after_delta(
                        position.0,
                        Vec2::new(0.0, delta),
                        physics_max_scroll_offset(computed),
                    );
                }
            }
        }
    }
}

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
fn update_spawned_object_count(
    objects: Query<(), With<SpawnedPhysicsObject>>,
    mut labels: Query<&mut Text, With<SpawnedObjectCountText>>,
) {
    let content = format!(
        "Spawned bodies: {}/{MAX_SPAWNED_OBJECTS}",
        objects.iter().count()
    );
    for mut label in &mut labels {
        if label.0 != content {
            label.0.clone_from(&content);
        }
    }
}

#[cfg(feature = "physics-avian")]
mod backend {
    use super::*;
    use avian3d::{
        character_controller::prelude::*,
        math::*,
        prelude::*,
        schedule::{Physics, PhysicsSchedule, PhysicsStepSystems},
    };

    pub(super) fn install(app: &mut App) {
        app.add_plugins(PhysicsPlugins::default().with_length_unit(1.0))
            .add_systems(
                PhysicsSchedule,
                (
                    begin_physics_step.before(PhysicsStepSystems::First),
                    finish_avian_physics_step.after(PhysicsStepSystems::Last),
                ),
            )
            .add_systems(
                FixedUpdate,
                avian_character_movement.run_if(in_state(LabScreen::Physics)),
            );
    }

    fn begin_physics_step(mut metrics: ResMut<PhysicsRuntimeMetrics>) {
        metrics.begin_step();
    }

    fn finish_avian_physics_step(
        mut metrics: ResMut<PhysicsRuntimeMetrics>,
        physics_time: Res<Time<Physics>>,
    ) {
        metrics.finish_step(Some(physics_time.delta_secs_f64()));
    }

    pub(super) fn timestep_label() -> &'static str {
        "Timestep: fixed (Avian)"
    }

    pub(super) fn character_controller_label() -> &'static str {
        "Avian MoveAndSlide"
    }

    pub(super) fn spawn_character(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        material: Handle<StandardMaterial>,
    ) {
        commands.spawn((
            ExperimentEntity,
            PhysicsTestCharacter,
            CharacterMovementState::default(),
            Name::new("Avian character controller test"),
            RigidBody::Kinematic,
            CustomPositionIntegration,
            Collider::capsule(CHARACTER_RADIUS, CHARACTER_SEGMENT_LENGTH),
            Mesh3d(meshes.add(Capsule3d::new(CHARACTER_RADIUS, CHARACTER_SEGMENT_LENGTH))),
            MeshMaterial3d(material),
            Transform::from_xyz(-7.0, 0.85, -1.5),
        ));
    }

    fn avian_character_movement(
        mut input: ResMut<CharacterControlInput>,
        time: Res<Time<Fixed>>,
        mut characters: Query<
            (
                Entity,
                &Collider,
                &mut Transform,
                &mut CharacterMovementState,
            ),
            With<PhysicsTestCharacter>,
        >,
        move_and_slide: MoveAndSlide,
    ) {
        let Ok((entity, collider, mut transform, mut state)) = characters.single_mut() else {
            return;
        };

        let up = Vec3::Y;
        let ground_hit = move_and_slide.spatial_query.cast_shape(
            collider,
            transform.translation.real(),
            transform.rotation,
            Dir3::NEG_Y,
            &ShapeCastConfig::from_max_distance(CHARACTER_GROUND_PROBE_DISTANCE),
            &SpatialQueryFilter::from_excluded_entities([entity]),
        );
        state.grounded = ground_hit.is_some_and(|hit| {
            let normal = transform.rotation * hit.normal1;
            let walkable = up.angle_between(*normal) <= CHARACTER_MAX_SLOPE_ANGLE;
            if walkable {
                let snap_distance = (hit.distance - CHARACTER_GROUND_OFFSET).max(0.0);
                transform.translation.y -= snap_distance;
            }
            walkable
        });

        if state.grounded && state.velocity.y < 0.0 {
            state.velocity.y = 0.0;
        } else if !state.grounded {
            state.velocity.y -= CHARACTER_GRAVITY * time.delta_secs();
        }

        if input.jump_requested {
            if state.grounded {
                state.velocity.y = CHARACTER_JUMP_SPEED;
                state.grounded = false;
            }
            input.jump_requested = false;
        }

        state.velocity.x = input.direction.x * CHARACTER_MOVE_SPEED;
        state.velocity.z = -input.direction.y * CHARACTER_MOVE_SPEED;

        let mut hit_ground = false;
        let mut hit_ground_or_ceiling = false;
        let MoveAndSlideOutput {
            position: new_position,
            projected_velocity,
        } = move_and_slide.move_and_slide(
            collider,
            transform.translation.real(),
            transform.rotation,
            state.velocity.real(),
            time.delta(),
            &MoveAndSlideConfig::default(),
            &SpatialQueryFilter::from_excluded_entities([entity]),
            |hit| {
                let normal = **hit.normal;
                let angle = up.angle_between(normal);
                let is_ground = angle <= CHARACTER_MAX_SLOPE_ANGLE;
                let is_ceiling = angle >= std::f32::consts::PI - CHARACTER_MAX_SLOPE_ANGLE;

                let [horizontal_component, vertical_component] =
                    split_into_components(state.velocity, up);
                let horizontal_decomposition =
                    decompose_hit_velocity(horizontal_component, *hit.normal, up);
                let decomposition = decompose_hit_velocity(*hit.velocity, *hit.normal, up);

                let slipping_intent = up.dot(horizontal_decomposition.vertical_tangent) < -0.001;
                let slipping = up.dot(decomposition.vertical_tangent) < -0.001;
                let climbing_intent = up.dot(vertical_component) > 0.0;
                let climbing = up.dot(decomposition.vertical_tangent) > 0.0;

                let projected = if !is_ground && climbing && !climbing_intent {
                    decomposition.horizontal_tangent + decomposition.normal_part
                } else if is_ground && slipping && !slipping_intent {
                    decomposition.horizontal_tangent + decomposition.normal_part
                } else {
                    decomposition.horizontal_tangent
                        + decomposition.vertical_tangent
                        + decomposition.normal_part
                };

                *hit.velocity = projected;
                hit_ground |= is_ground;
                hit_ground_or_ceiling |= is_ground || is_ceiling;
                MoveAndSlideHitResponse::Accept
            },
        );

        transform.translation = new_position.f32();
        if hit_ground_or_ceiling {
            let velocity_along_up = state.velocity.dot(up);
            let new_velocity_along_up = projected_velocity.dot(up);
            state.velocity += (new_velocity_along_up - velocity_along_up) * up;
        }
        state.grounded |= hit_ground;
    }

    struct VelocityDecomposition {
        normal_part: Vec3,
        horizontal_tangent: Vec3,
        vertical_tangent: Vec3,
    }

    fn decompose_hit_velocity(velocity: Vec3, normal: Dir3, up: Vec3) -> VelocityDecomposition {
        let normal_part = normal * normal.dot(velocity);
        let tangent_part = velocity - normal_part;
        let horizontal_tangent_dir = normal.cross(up).normalize_or_zero();
        let horizontal_tangent = tangent_part.dot(horizontal_tangent_dir) * horizontal_tangent_dir;
        let vertical_tangent = tangent_part - horizontal_tangent;

        VelocityDecomposition {
            normal_part,
            horizontal_tangent,
            vertical_tangent,
        }
    }

    fn split_into_components(velocity: Vec3, up: Vec3) -> [Vec3; 2] {
        let vertical = up * velocity.dot(up);
        [velocity - vertical, vertical]
    }

    pub(super) fn spawn_colliders(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        dynamic_material: Handle<StandardMaterial>,
    ) {
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics floor collider"),
            RigidBody::Static,
            Collider::cuboid(18.0, 0.16, 18.0),
            Transform::from_xyz(0.0, -0.08, 0.0),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics ramp collider"),
            RigidBody::Static,
            Collider::cuboid(3.0, 0.25, 2.0),
            Transform::from_xyz(-3.0, 0.32, -1.5)
                .with_rotation(Quat::from_rotation_z(-20.0_f32.to_radians())),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics steep-ramp collider"),
            RigidBody::Static,
            Collider::cuboid(3.0, 0.25, 2.0),
            Transform::from_xyz(5.0, 0.87, -1.5)
                .with_rotation(Quat::from_rotation_z(40.0_f32.to_radians())),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics low-step collider"),
            RigidBody::Static,
            Collider::cuboid(0.6, 0.25, 1.2),
            Transform::from_xyz(2.0, 0.125, -1.5),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics high-step collider"),
            RigidBody::Static,
            Collider::cuboid(0.6, 0.5, 1.2),
            Transform::from_xyz(2.8, 0.25, -1.5),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics wall collider"),
            RigidBody::Static,
            Collider::cuboid(0.25, 1.8, 4.0),
            Transform::from_xyz(0.5, 0.9, 2.5),
        ));

        commands.spawn((
            ExperimentEntity,
            Name::new("Physics sphere body"),
            RigidBody::Dynamic,
            TransformInterpolation::default(),
            Mesh3d(meshes.add(Sphere::new(0.35))),
            MeshMaterial3d(dynamic_material.clone()),
            Collider::sphere(0.35),
            Restitution::new(0.1),
            Transform::from_xyz(-3.0, 3.0, -1.5),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics capsule body"),
            RigidBody::Dynamic,
            TransformInterpolation::default(),
            Mesh3d(meshes.add(Capsule3d::new(0.25, 0.6))),
            MeshMaterial3d(dynamic_material.clone()),
            Collider::capsule(0.25, 0.6),
            Restitution::new(0.1),
            Transform::from_xyz(0.0, 3.5, 2.5),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics box body"),
            RigidBody::Dynamic,
            TransformInterpolation::default(),
            Mesh3d(meshes.add(Cuboid::new(0.6, 0.6, 0.6))),
            MeshMaterial3d(dynamic_material),
            Collider::cuboid(0.6, 0.6, 0.6),
            Restitution::new(0.1),
            Transform::from_xyz(3.0, 4.0, -1.5),
        ));
    }

    pub(super) fn spawn_motion_probe(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        material: Handle<StandardMaterial>,
    ) {
        commands.spawn((
            ExperimentEntity,
            PhysicsMotionProbe,
            Name::new("Physics timing probe"),
            RigidBody::Dynamic,
            Mesh3d(meshes.add(Sphere::new(MOTION_PROBE_RADIUS))),
            MeshMaterial3d(material),
            Collider::sphere(MOTION_PROBE_RADIUS),
            Restitution::new(0.0),
            Transform::from_xyz(8.0, 8.0, 8.0),
        ));
    }

    pub(super) fn spawn_dynamic_body(
        commands: &mut Commands,
        mesh: Handle<Mesh>,
        material: Handle<StandardMaterial>,
        spec: PhysicsSpawnSpec,
    ) {
        let collider = match spec.shape {
            SpawnedShape::Sphere { radius } => Collider::sphere(radius),
            SpawnedShape::Cuboid { half_extents } => Collider::cuboid(
                half_extents.x * 2.0,
                half_extents.y * 2.0,
                half_extents.z * 2.0,
            ),
            SpawnedShape::Capsule {
                radius,
                segment_length,
            } => Collider::capsule(radius, segment_length),
        };
        commands.spawn((
            ExperimentEntity,
            SpawnedPhysicsObject,
            Name::new("Random physics test body"),
            RigidBody::Dynamic,
            Mesh3d(mesh),
            MeshMaterial3d(material),
            collider,
            Restitution::new(spec.restitution),
            Transform::from_translation(spec.position),
        ));
    }
}

#[cfg(feature = "physics-rapier")]
mod backend {
    use super::*;
    use bevy_rapier3d::{
        control::{
            CharacterAutostep, KinematicCharacterController, KinematicCharacterControllerOutput,
        },
        dynamics::TransformInterpolation,
        plugin::{context::RapierContextSimulation, PhysicsSet, TimestepMode},
        prelude::{
            CharacterLength, Collider, NoUserData, RapierPhysicsPlugin, Restitution, RigidBody,
        },
    };

    pub(super) fn install(app: &mut App) {
        app.insert_resource(TimestepMode::Interpolated {
            dt: 1.0 / 60.0,
            time_scale: 1.0,
            substeps: 1,
        })
            .add_plugins(RapierPhysicsPlugin::<NoUserData>::default())
            .add_systems(
                PostUpdate,
                (
                    begin_physics_step.before(PhysicsSet::StepSimulation),
                    finish_rapier_physics_step.after(PhysicsSet::StepSimulation),
                ),
            )
            .add_systems(
                Update,
                rapier_character_movement.run_if(in_state(LabScreen::Physics)),
            );
    }

    fn begin_physics_step(mut metrics: ResMut<PhysicsRuntimeMetrics>) {
        metrics.begin_step();
    }

    fn finish_rapier_physics_step(
        mut metrics: ResMut<PhysicsRuntimeMetrics>,
        physics_time: Res<Time>,
        timestep: Res<TimestepMode>,
        contexts: Query<&RapierContextSimulation>,
    ) {
        let executed_steps = contexts
            .iter()
            .map(|context| context.step_stats().num_steps)
            .sum::<usize>();
        let simulated_delta = rapier_simulated_delta(
            &timestep,
            physics_time.delta_secs_f64(),
            executed_steps,
        );
        metrics.finish_steps(executed_steps as u64, Some(simulated_delta));
    }

    pub(super) fn rapier_simulated_delta(
        timestep: &TimestepMode,
        frame_delta: f64,
        executed_steps: usize,
    ) -> f64 {
        let step_delta = match *timestep {
            TimestepMode::Variable {
                max_dt,
                time_scale,
                substeps,
            } => {
                (frame_delta * f64::from(time_scale)).min(f64::from(max_dt))
                    / substeps.max(1) as f64
            }
            TimestepMode::Fixed { dt, substeps } => {
                f64::from(dt) / substeps.max(1) as f64
            }
            TimestepMode::Interpolated {
                dt,
                time_scale,
                substeps,
            } => {
                f64::from(dt) * f64::from(time_scale) / substeps.max(1) as f64
            }
        };

        executed_steps as f64 * step_delta
    }

    pub(super) fn timestep_label() -> &'static str {
        "Timestep: interpolated (60 Hz)"
    }

    pub(super) fn character_controller_label() -> &'static str {
        "Rapier native controller"
    }

    pub(super) fn spawn_character(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        material: Handle<StandardMaterial>,
    ) {
        commands.spawn((
            ExperimentEntity,
            PhysicsTestCharacter,
            CharacterMovementState::default(),
            Name::new("Rapier character controller test"),
            RigidBody::KinematicPositionBased,
            TransformInterpolation::default(),
            Collider::capsule_y(CHARACTER_SEGMENT_LENGTH * 0.5, CHARACTER_RADIUS),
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
                max_slope_climb_angle: CHARACTER_MAX_SLOPE_ANGLE,
                min_slope_slide_angle: 30.0_f32.to_radians(),
                snap_to_ground: Some(CharacterLength::Absolute(CHARACTER_GROUND_PROBE_DISTANCE)),
                ..default()
            },
            Mesh3d(meshes.add(Capsule3d::new(CHARACTER_RADIUS, CHARACTER_SEGMENT_LENGTH))),
            MeshMaterial3d(material),
            Transform::from_xyz(-7.0, 0.85, -1.5),
        ));
    }

    fn rapier_character_movement(
        physics_time: Res<Time>,
        mut input: ResMut<CharacterControlInput>,
        mut characters: Query<
            (
                &mut KinematicCharacterController,
                &mut CharacterMovementState,
                Option<&KinematicCharacterControllerOutput>,
            ),
            With<PhysicsTestCharacter>,
        >,
    ) {
        let Ok((mut controller, mut state, output)) = characters.single_mut() else {
            return;
        };

        // The character controller requests one displacement per rendered-frame update;
        // Rapier's interpolated scheduler may execute several fixed physics steps afterward.
        let delta_seconds = physics_time.delta_secs();

        state.grounded = output.is_some_and(|output| output.grounded);
        if state.grounded && state.velocity.y < 0.0 {
            state.velocity.y = 0.0;
        } else if !state.grounded {
            state.velocity.y -= CHARACTER_GRAVITY * delta_seconds;
        }

        if input.jump_requested {
            if state.grounded {
                state.velocity.y = CHARACTER_JUMP_SPEED;
                state.grounded = false;
            }
            input.jump_requested = false;
        }

        state.velocity.x = input.direction.x * CHARACTER_MOVE_SPEED;
        state.velocity.z = -input.direction.y * CHARACTER_MOVE_SPEED;
        controller.translation = Some(state.velocity * delta_seconds);
    }

    pub(super) fn spawn_colliders(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        dynamic_material: Handle<StandardMaterial>,
    ) {
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics floor collider"),
            RigidBody::Fixed,
            Collider::cuboid(9.0, 0.08, 9.0),
            Transform::from_xyz(0.0, -0.08, 0.0),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics ramp collider"),
            RigidBody::Fixed,
            Collider::cuboid(1.5, 0.125, 1.0),
            Transform::from_xyz(-3.0, 0.32, -1.5)
                .with_rotation(Quat::from_rotation_z(-20.0_f32.to_radians())),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics steep-ramp collider"),
            RigidBody::Fixed,
            Collider::cuboid(1.5, 0.125, 1.0),
            Transform::from_xyz(5.0, 0.87, -1.5)
                .with_rotation(Quat::from_rotation_z(40.0_f32.to_radians())),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics low-step collider"),
            RigidBody::Fixed,
            Collider::cuboid(0.3, 0.125, 0.6),
            Transform::from_xyz(2.0, 0.125, -1.5),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics high-step collider"),
            RigidBody::Fixed,
            Collider::cuboid(0.3, 0.25, 0.6),
            Transform::from_xyz(2.8, 0.25, -1.5),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics wall collider"),
            RigidBody::Fixed,
            Collider::cuboid(0.125, 0.9, 2.0),
            Transform::from_xyz(0.5, 0.9, 2.5),
        ));

        commands.spawn((
            ExperimentEntity,
            Name::new("Physics sphere body"),
            RigidBody::Dynamic,
            Mesh3d(meshes.add(Sphere::new(0.35))),
            MeshMaterial3d(dynamic_material.clone()),
            Collider::ball(0.35),
            Restitution::coefficient(0.1),
            Transform::from_xyz(-3.0, 3.0, -1.5),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics capsule body"),
            RigidBody::Dynamic,
            Mesh3d(meshes.add(Capsule3d::new(0.25, 0.6))),
            MeshMaterial3d(dynamic_material.clone()),
            Collider::capsule_y(0.3, 0.25),
            Restitution::coefficient(0.1),
            Transform::from_xyz(0.0, 3.5, 2.5),
        ));
        commands.spawn((
            ExperimentEntity,
            Name::new("Physics box body"),
            RigidBody::Dynamic,
            Mesh3d(meshes.add(Cuboid::new(0.6, 0.6, 0.6))),
            MeshMaterial3d(dynamic_material),
            Collider::cuboid(0.3, 0.3, 0.3),
            Restitution::coefficient(0.1),
            Transform::from_xyz(3.0, 4.0, -1.5),
        ));
    }

    pub(super) fn spawn_motion_probe(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        material: Handle<StandardMaterial>,
    ) {
        commands.spawn((
            ExperimentEntity,
            PhysicsMotionProbe,
            Name::new("Physics timing probe"),
            RigidBody::Dynamic,
            Mesh3d(meshes.add(Sphere::new(MOTION_PROBE_RADIUS))),
            MeshMaterial3d(material),
            Collider::ball(MOTION_PROBE_RADIUS),
            Restitution::coefficient(0.0),
            Transform::from_xyz(8.0, 8.0, 8.0),
        ));
    }

    pub(super) fn spawn_dynamic_body(
        commands: &mut Commands,
        mesh: Handle<Mesh>,
        material: Handle<StandardMaterial>,
        spec: PhysicsSpawnSpec,
    ) {
        let collider = match spec.shape {
            SpawnedShape::Sphere { radius } => Collider::ball(radius),
            SpawnedShape::Cuboid { half_extents } => {
                Collider::cuboid(half_extents.x, half_extents.y, half_extents.z)
            }
            SpawnedShape::Capsule {
                radius,
                segment_length,
            } => Collider::capsule_y(capsule_half_segment_length(segment_length), radius),
        };
        commands.spawn((
            ExperimentEntity,
            SpawnedPhysicsObject,
            Name::new("Random physics test body"),
            RigidBody::Dynamic,
            TransformInterpolation::default(),
            Mesh3d(mesh),
            MeshMaterial3d(material),
            collider,
            Restitution::coefficient(spec.restitution),
            Transform::from_translation(spec.position),
        ));
    }
}

#[cfg(all(test, any(feature = "physics-avian", feature = "physics-rapier")))]
mod tests {
    use super::*;

    #[cfg(feature = "physics-rapier")]
    #[test]
    fn capsule_segment_length_matches_mesh_and_backend_parameter_conventions() {
        let segment_length = 0.8;
        let mesh = Capsule3d::new(0.25, segment_length);

        assert!((mesh.half_length - capsule_half_segment_length(segment_length)).abs() < 0.000_001);
        assert!((2.0 * mesh.half_length - segment_length).abs() < 0.000_001);
    }

    #[test]
    fn keyboard_character_direction_is_normalized_for_diagonal_movement() {
        assert_eq!(
            character_direction_from_keys(true, false, false, false),
            Vec2::Y,
        );

        let diagonal = character_direction_from_keys(true, false, true, false);
        assert!((diagonal.length() - 1.0).abs() < 0.000_001);
        assert!(diagonal.x < 0.0 && diagonal.y > 0.0);
        assert_eq!(
            character_direction_from_keys(true, true, false, false),
            Vec2::ZERO,
        );
    }

    #[test]
    fn physics_panel_touch_drag_scrolls_and_clamps_to_content() {
        let max_offset = Vec2::new(0.0, 160.0);

        assert_eq!(
            physics_touch_scroll_position(
                Vec2::new(0.0, 40.0),
                Vec2::new(0.0, -30.0),
                1.0,
                max_offset,
            ),
            Vec2::new(0.0, 70.0),
        );
        assert_eq!(
            physics_touch_scroll_position(
                Vec2::new(0.0, 40.0),
                Vec2::new(0.0, 50.0),
                0.5,
                max_offset,
            ),
            Vec2::new(0.0, 15.0),
        );
        assert_eq!(
            physics_touch_scroll_position(
                Vec2::new(0.0, 150.0),
                Vec2::new(0.0, -50.0),
                1.0,
                max_offset,
            ),
            max_offset,
        );
    }

    #[test]
    fn telemetry_reports_simulation_rate_and_average_step_cost() {
        let mut metrics = PhysicsRuntimeMetrics {
            window_elapsed: 0.9,
            window_step_count: 60,
            window_simulated_seconds: 0.75,
            window_step_wall_seconds: 0.03,
            ..default()
        };

        metrics.update_window(0.1);

        assert!((metrics.physics_steps_per_second - 60.0).abs() < 0.001);
        assert!((metrics.simulated_time_ratio.unwrap() - 0.75).abs() < 0.001);
        assert!((metrics.average_step_ms - 0.5).abs() < 0.001);
    }

    #[cfg(feature = "physics-rapier")]
    #[test]
    fn rapier_interpolated_timestep_counts_actual_catch_up_steps() {
        use bevy_rapier3d::plugin::TimestepMode;

        let timestep = TimestepMode::Interpolated {
            dt: 1.0 / 60.0,
            time_scale: 1.0,
            substeps: 1,
        };

        let simulated_delta = backend::rapier_simulated_delta(&timestep, 0.05, 3);
        assert!((simulated_delta - 0.05).abs() < 0.000_001);
        assert_eq!(backend::rapier_simulated_delta(&timestep, 0.05, 0), 0.0);
    }

    #[cfg(feature = "physics-rapier")]
    #[test]
    fn rapier_variable_timestep_accounts_for_its_cap_and_substeps() {
        use bevy_rapier3d::plugin::TimestepMode;

        let timestep = TimestepMode::Variable {
            max_dt: 1.0 / 60.0,
            time_scale: 1.0,
            substeps: 2,
        };

        let simulated_delta = backend::rapier_simulated_delta(&timestep, 0.05, 2);
        assert!((simulated_delta - (1.0 / 60.0)).abs() < 0.000_001);
    }

    #[test]
    fn random_spawn_sequence_is_repeatable_and_stays_within_course_bounds() {
        let mut first = PhysicsSpawnRandom::default();
        let mut second = PhysicsSpawnRandom::default();

        for _ in 0..256 {
            let first_spec = first.next_spawn_spec();
            let second_spec = second.next_spawn_spec();

            assert_eq!(first_spec, second_spec);
            assert!((-7.0..=7.0).contains(&first_spec.position.x));
            assert!((3.0..=8.0).contains(&first_spec.position.y));
            assert!((-7.0..=7.0).contains(&first_spec.position.z));
            assert!((0.05..=0.65).contains(&first_spec.restitution));
        }
    }

    #[test]
    fn random_removal_does_not_choose_an_index_when_no_spawned_objects_exist() {
        let mut random = PhysicsSpawnRandom::default();

        assert_eq!(random.choose_index(0), None);
        assert!(random.choose_index(1).is_some());
    }

    #[test]
    fn physics_camera_routes_ui_and_avoids_tonemapping_lut_dependencies() {
        let mut world = World::new();
        let camera = world.spawn(physics_camera_bundle()).id();

        assert!(world.get::<IsDefaultUiCamera>(camera).is_some());
        assert!(matches!(
            world.get::<Tonemapping>(camera),
            Some(Tonemapping::Linear)
        ));
    }
}

#[cfg(not(any(feature = "physics-avian", feature = "physics-rapier")))]
mod backend {
    use bevy::prelude::App;

    pub(super) fn install(_app: &mut App) {}
}
