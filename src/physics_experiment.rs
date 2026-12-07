//! Optional, backend-specific collision and rigid-body test course.
//!
//! Build with exactly one of `physics-avian` or `physics-rapier`. The
//! visible course and body placements are shared; only collider APIs differ.

use bevy::prelude::*;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use bevy::{
    input::{
        mouse::{MouseScrollUnit, MouseWheel},
        touch::{TouchInput, TouchPhase},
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

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use std::{collections::VecDeque, time::Instant};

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
            .add_systems(
                Last,
                update_physics_telemetry.run_if(in_state(LabScreen::Physics)),
            )
            .add_systems(
                OnEnter(LabScreen::Physics),
                (setup_course, setup_physics_controls),
            )
            .add_systems(
                Update,
                (
                    update_spawned_object_count,
                    update_physics_controls_scroll,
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
        let Some(started) = self.step_started.take() else {
            return;
        };

        let wall_seconds = started.elapsed().as_secs_f64();
        if simulated_delta == Some(0.0) {
            return;
        }

        self.window_step_count += 1;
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
    commands.spawn((
        ExperimentEntity,
        Name::new("Physics course wall"),
        Mesh3d(meshes.add(Cuboid::new(0.25, 1.8, 4.0))),
        MeshMaterial3d(obstacle_material),
        Transform::from_xyz(0.5, 0.9, 2.5),
    ));

    backend::spawn_colliders(&mut commands, &mut meshes, dynamic_material);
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
                height: Val::Percent(50.0),
                max_height: Val::Percent(50.0),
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
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.76, 0.79, 0.82)),
            ));
            panel.spawn((
                Text::new(format!("Spawned bodies: 0/{MAX_SPAWNED_OBJECTS}")),
                TextFont {
                    font_size: FontSize::Px(14.0),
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
                            font_size: FontSize::Px(16.0),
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
                            font_size: FontSize::Px(16.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.9, 0.88)),
                    ));
                });
            panel.spawn((
                Text::new("Collecting physics telemetry…"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.76, 0.79, 0.82)),
                PhysicsTelemetryText,
            ));
        });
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
            TouchPhase::Ended | TouchPhase::Canceled
                if touch_drag.pointer_id == Some(touch.id) =>
            {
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
        prelude::{Collider, PhysicsPlugins, Restitution, RigidBody},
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
            } => {
                // Avian expects the full straight-segment length (excluding caps).
                Collider::capsule(radius, segment_length)
            }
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
        plugin::{PhysicsSet, TimestepMode},
        prelude::{Collider, NoUserData, RapierPhysicsPlugin, Restitution, RigidBody},
    };

    pub(super) fn install(app: &mut App) {
        app.add_plugins(RapierPhysicsPlugin::<NoUserData>::default())
            .add_systems(
                PostUpdate,
                (
                    begin_physics_step.before(PhysicsSet::StepSimulation),
                    finish_rapier_physics_step.after(PhysicsSet::StepSimulation),
                ),
            );
    }

    fn begin_physics_step(mut metrics: ResMut<PhysicsRuntimeMetrics>) {
        metrics.begin_step();
    }

    fn finish_rapier_physics_step(
        mut metrics: ResMut<PhysicsRuntimeMetrics>,
        physics_time: Res<Time>,
        timestep: Res<TimestepMode>,
    ) {
        let simulated_delta = rapier_simulated_delta(&timestep, physics_time.delta_secs_f64());
        metrics.finish_step(simulated_delta);
    }

    fn rapier_simulated_delta(timestep: &TimestepMode, frame_delta: f64) -> Option<f64> {
        match *timestep {
            TimestepMode::Variable {
                max_dt, time_scale, ..
            } => Some((frame_delta * f64::from(time_scale)).min(f64::from(max_dt))),
            TimestepMode::Fixed { dt, .. } => Some(f64::from(dt)),
            TimestepMode::Interpolated { .. } => None,
        }
    }

    pub(super) fn timestep_label() -> &'static str {
        "Timestep: variable (max 16.67 ms)"
    }

    #[cfg(test)]
    #[test]
    fn variable_timestep_caps_simulated_time_per_frame() {
        let mode = TimestepMode::Variable {
            max_dt: 1.0 / 60.0,
            time_scale: 1.0,
            substeps: 1,
        };

        let thirty_fps_delta = rapier_simulated_delta(&mode, 1.0 / 30.0).unwrap();
        let sixty_fps_delta = rapier_simulated_delta(&mode, 1.0 / 60.0).unwrap();

        assert!((thirty_fps_delta - 1.0 / 60.0).abs() < 0.000_001);
        assert!((sixty_fps_delta - 1.0 / 60.0).abs() < 0.000_001);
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
            } => {
                // Rapier expects the half-height of the straight segment.
                Collider::capsule_y(capsule_half_segment_length(segment_length), radius)
            }
        };
        commands.spawn((
            ExperimentEntity,
            SpawnedPhysicsObject,
            Name::new("Random physics test body"),
            RigidBody::Dynamic,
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

    #[test]
    fn telemetry_marks_interpolated_simulation_rate_as_unknown() {
        let mut metrics = PhysicsRuntimeMetrics {
            window_elapsed: 1.0,
            window_step_count: 60,
            window_simulation_time_unknown: true,
            ..default()
        };

        metrics.update_window(0.0);

        assert_eq!(metrics.simulated_time_ratio, None);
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
