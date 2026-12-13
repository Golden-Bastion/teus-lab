//! Optional Rapier-backed collision and rigid-body test course.
//!
//! Build with `physics-rapier` to enable the course; the default build remains
//! a renderer-only baseline.

use bevy::prelude::*;

#[cfg(feature = "physics-rapier")]
use bevy::light::NotShadowCaster;

#[cfg(feature = "physics-rapier")]
use bevy::{
    input::{keyboard::KeyCode, InputSystems},
    ui::{Pressed, UiSystems},
};

#[cfg(feature = "physics-rapier")]
use bevy::{
    picking::hover::Hovered,
    ui_widgets::{observe, Activate, Button},
};

#[cfg(feature = "physics-rapier")]
use bevy::time::Real;

#[cfg(feature = "physics-rapier")]
use std::{collections::VecDeque, time::Instant};

#[cfg(feature = "physics-rapier")]
use bevy::core_pipeline::tonemapping::Tonemapping;

#[cfg(feature = "physics-rapier")]
use bevy::light::{CascadeShadowConfig, CascadeShadowConfigBuilder};

#[cfg(feature = "physics-rapier")]
use crate::scenarios::{ScenarioId, ScenarioRegistry, ScenarioTarget};
#[cfg(feature = "physics-rapier")]
use crate::{
    diagnostics::PhysicsTelemetryText,
    lab::{ExperimentEntity, LabScreen, LabUiEntity},
};

#[cfg(feature = "physics-rapier")]
const PHYSICS_SHADOW_CASCADE_COUNT: usize = 1;
#[cfg(feature = "physics-rapier")]
const PHYSICS_SHADOW_MAX_DISTANCE: f32 = 36.0;

#[cfg(feature = "physics-rapier")]
fn physics_shadow_cascade_config() -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: PHYSICS_SHADOW_CASCADE_COUNT,
        maximum_distance: PHYSICS_SHADOW_MAX_DISTANCE,
        ..default()
    }
    .build()
}

pub(crate) struct PhysicsExperimentPlugin;

impl Plugin for PhysicsExperimentPlugin {
    fn build(&self, app: &mut App) {
        backend::install(app);
        #[cfg(feature = "physics-rapier")]
        app.add_systems(Startup, crate::scenarios::register_physics_scenarios)
            .init_resource::<PhysicsRuntimeMetrics>()
            .init_resource::<PhysicsMotionObservation>()
            .init_resource::<CharacterControlInput>()
            .add_systems(
                Last,
                update_physics_telemetry.run_if(physics_diagnostics_active),
            )
            .add_systems(
                OnEnter(LabScreen::SpatialRenderer),
                reset_spatial_physics_metrics,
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
                    .after(UiSystems::Focus)
                    .run_if(in_state(LabScreen::Physics)),
            )
            .add_systems(
                Update,
                (
                    update_spawned_object_count,
                    update_character_movement_status,
                )
                    .run_if(in_state(LabScreen::Physics)),
            );
    }
}

#[cfg(feature = "physics-rapier")]
#[derive(Resource, Default)]
struct CharacterControlInput {
    direction: Vec2,
    jump_requested: bool,
    jump_button_pressed: bool,
}

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct PhysicsTestCharacter;

#[cfg(feature = "physics-rapier")]
#[derive(Component, Default)]
struct CharacterMovementState {
    velocity: Vec3,
    grounded: bool,
}

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct CharacterMovementText;

#[cfg(feature = "physics-rapier")]
#[derive(Component, Clone, Copy)]
struct CharacterTouchButton(CharacterTouchAction);

#[cfg(feature = "physics-rapier")]
#[derive(Clone, Copy)]
enum CharacterTouchAction {
    Forward,
    Backward,
    Left,
    Right,
    Jump,
}

#[cfg(feature = "physics-rapier")]
const CHARACTER_RADIUS: f32 = 0.35;

#[cfg(feature = "physics-rapier")]
const CHARACTER_SEGMENT_LENGTH: f32 = 0.9;

#[cfg(feature = "physics-rapier")]
const CHARACTER_MOVE_SPEED: f32 = 3.0;

#[cfg(feature = "physics-rapier")]
const CHARACTER_JUMP_SPEED: f32 = 5.2;

#[cfg(feature = "physics-rapier")]
const CHARACTER_GRAVITY: f32 = 18.0;

#[cfg(feature = "physics-rapier")]
const CHARACTER_GROUND_PROBE_DISTANCE: f32 = 0.16;

#[cfg(feature = "physics-rapier")]
const CHARACTER_MAX_SLOPE_ANGLE: f32 = 35.0_f32.to_radians();

#[cfg(feature = "physics-rapier")]
fn character_direction_from_keys(up: bool, down: bool, left: bool, right: bool) -> Vec2 {
    let horizontal = right as i8 - left as i8;
    let vertical = up as i8 - down as i8;
    Vec2::new(horizontal as f32, vertical as f32).clamp_length_max(1.0)
}

#[cfg(feature = "physics-rapier")]
const MOTION_PROBE_RADIUS: f32 = 0.35;

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct PhysicsMotionProbe;

#[cfg(feature = "physics-rapier")]
const FRAME_DIAGNOSTIC_WINDOW_SECONDS: f64 = 1.0;

#[cfg(feature = "physics-rapier")]
#[derive(Resource, Default)]
struct PhysicsRuntimeMetrics {
    step_started: Option<Instant>,
    frame_deltas: VecDeque<(f64, f64)>,
    window_elapsed: f64,
    window_step_count: u64,
    window_simulated_seconds: f64,
    window_step_wall_seconds: f64,
    window_simulation_time_unknown: bool,
    physics_steps_per_second: f64,
    simulated_time_ratio: Option<f64>,
    average_step_ms: f64,
}

#[cfg(feature = "physics-rapier")]
impl PhysicsRuntimeMetrics {
    fn begin_step(&mut self) {
        self.step_started = Some(Instant::now());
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

#[cfg(feature = "physics-rapier")]
#[derive(Resource, Default)]
struct PhysicsMotionObservation {
    started_at: Option<f64>,
    samples: VecDeque<(f64, f64)>,
    vertical_speed: Option<f64>,
    impact_after: Option<f64>,
    next_ui_update: f64,
}

#[cfg(feature = "physics-rapier")]
fn physics_diagnostics_active(screen: Res<State<LabScreen>>) -> bool {
    matches!(
        *screen.get(),
        LabScreen::Physics | LabScreen::SpatialRenderer
    )
}

#[cfg(feature = "physics-rapier")]
fn reset_spatial_physics_metrics(
    mut metrics: ResMut<PhysicsRuntimeMetrics>,
    mut motion: ResMut<PhysicsMotionObservation>,
) {
    *metrics = PhysicsRuntimeMetrics::default();
    *motion = PhysicsMotionObservation::default();
}

#[cfg(feature = "physics-rapier")]
fn update_physics_telemetry(
    screen: Res<State<LabScreen>>,
    real_time: Res<Time<Real>>,
    probe: Query<&Transform, With<PhysicsMotionProbe>>,
    mut metrics: ResMut<PhysicsRuntimeMetrics>,
    mut motion: ResMut<PhysicsMotionObservation>,
    mut labels: Query<&mut Text, With<PhysicsTelemetryText>>,
) {
    let frame_delta = real_time.delta_secs_f64();
    let now = real_time.elapsed_secs_f64();
    if frame_delta > 0.0 {
        metrics.frame_deltas.push_back((now, frame_delta));
        while metrics
            .frame_deltas
            .front()
            .is_some_and(|(sample_time, _)| now - *sample_time > FRAME_DIAGNOSTIC_WINDOW_SECONDS)
        {
            metrics.frame_deltas.pop_front();
        }
    }
    metrics.update_window(frame_delta);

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
    } else if *screen.get() == LabScreen::Physics {
        "Motion probe: unavailable".to_string()
    } else {
        String::new()
    };

    if now < motion.next_ui_update {
        return;
    }
    motion.next_ui_update = now + 0.1;

    let total_frame_seconds = metrics
        .frame_deltas
        .iter()
        .map(|(_, delta)| *delta)
        .sum::<f64>();
    let fps = if total_frame_seconds > 0.0 {
        metrics.frame_deltas.len() as f64 / total_frame_seconds
    } else {
        0.0
    };
    let last_frame_ms = frame_delta * 1000.0;
    let mut sorted_frame_deltas = metrics
        .frame_deltas
        .iter()
        .map(|(_, delta)| *delta)
        .collect::<Vec<_>>();
    sorted_frame_deltas.sort_unstable_by(f64::total_cmp);
    let p95_frame_ms = sorted_frame_deltas
        .get(
            (sorted_frame_deltas.len() * 95)
                .div_ceil(100)
                .saturating_sub(1),
        )
        .copied()
        .unwrap_or_default()
        * 1000.0;
    let simulated_rate = metrics
        .simulated_time_ratio
        .map(|value| format!("{value:.2}x"))
        .unwrap_or_else(|| "n/a".to_string());
    let probe_line = if probe_status.is_empty() {
        String::new()
    } else {
        format!("\n{probe_status}")
    };
    let content = format!(
        "PHYSICS TELEMETRY\nFPS: {fps:.1} avg (1s) | Last: {last_frame_ms:.1} ms | P95: {p95_frame_ms:.1} ms\nSteps: {:.1}/s | Sim/real: {simulated_rate}\nStep cost: {:.3} ms avg\n{}{}",
        metrics.physics_steps_per_second,
        metrics.average_step_ms,
        backend::timestep_label(),
        probe_line,
    );

    for mut label in &mut labels {
        if label.0 != content {
            label.0.clone_from(&content);
        }
    }
}

#[cfg(feature = "physics-rapier")]
const MAX_SPAWNED_OBJECTS: usize = 128;

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct SpawnedPhysicsObject;

#[cfg(feature = "physics-rapier")]
#[derive(Component)]
struct SpawnedObjectCountText;

#[cfg(feature = "physics-rapier")]
fn capsule_half_segment_length(segment_length: f32) -> f32 {
    segment_length * 0.5
}

#[cfg(feature = "physics-rapier")]
#[derive(Clone, Copy, Debug, PartialEq)]
enum SpawnedShape {
    Sphere { radius: f32 },
    Cuboid { half_extents: Vec3 },
    Capsule { radius: f32, segment_length: f32 },
}

#[cfg(feature = "physics-rapier")]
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

#[cfg(feature = "physics-rapier")]
#[derive(Clone, Copy, Debug, PartialEq)]
struct PhysicsSpawnSpec {
    shape: SpawnedShape,
    position: Vec3,
    color: Color,
    restitution: f32,
}

#[cfg(feature = "physics-rapier")]
#[derive(Resource)]
struct PhysicsSpawnRandom(u64);

#[cfg(feature = "physics-rapier")]
impl Default for PhysicsSpawnRandom {
    fn default() -> Self {
        // A fixed seed makes the generated sequence repeatable across restarts
        // and backend builds, which is useful for side-by-side comparisons.
        Self(0x5445_5553_4C41_4201)
    }
}

#[cfg(feature = "physics-rapier")]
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

#[cfg(feature = "physics-rapier")]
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

#[cfg(feature = "physics-rapier")]
fn setup_course(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    scenarios: Res<ScenarioRegistry>,
) {
    let mut spawn_random = PhysicsSpawnRandom::default();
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
        // Match the spatial renderer's single-cascade budget. The Bevy
        // default uses more cascades and adds unnecessary shadow-pass work
        // for this compact, mostly fixed physics course.
        physics_shadow_cascade_config(),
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
        // The flat course floor receives shadows but does not need to cast them.
        NotShadowCaster,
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

    if scenarios.selected_id(ScenarioTarget::PhysicsCourse) == Some(ScenarioId::PhysicsBodyLoad64) {
        for _ in 0..64 {
            let spec = spawn_random.next_spawn_spec();
            let mesh = spec.shape.mesh(&mut meshes);
            let material = materials.add(StandardMaterial {
                base_color: spec.color,
                perceptual_roughness: 0.62,
                ..default()
            });
            backend::spawn_dynamic_body(&mut commands, mesh, material, spec);
        }
    }

    commands.insert_resource(spawn_random);
}

#[cfg(feature = "physics-rapier")]
fn setup_physics_controls(mut commands: Commands) {
    let panel_entity = crate::diagnostics::spawn_panel(&mut commands, true);
    commands.entity(panel_entity).with_children(|panel| {
        panel.spawn((
            Text::new("RANDOM TEST BODIES"),
            TextFont {
                font_size: FontSize::Vh(1.5),
                ..default()
            },
            TextColor(Color::srgb(0.76, 0.79, 0.82)),
            Pickable::IGNORE,
        ));
        panel.spawn((
            Text::new(format!("Spawned bodies: 0/{MAX_SPAWNED_OBJECTS}")),
            TextFont {
                font_size: FontSize::Vh(1.5),
                ..default()
            },
            TextColor(Color::srgb(0.9, 0.9, 0.88)),
            SpawnedObjectCountText,
            Pickable::IGNORE,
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
                        font_size: FontSize::Vh(1.6),
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.88)),
                    Pickable::IGNORE,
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
                        font_size: FontSize::Vh(1.6),
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.88)),
                    Pickable::IGNORE,
                ));
            });
    });
}

#[cfg(feature = "physics-rapier")]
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
                        Button,
                        Hovered::default(),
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
                            Pickable::IGNORE,
                        ));
                    });
            }
        });

    commands
        .spawn((
            Button,
            Hovered::default(),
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
                Pickable::IGNORE,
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

#[cfg(feature = "physics-rapier")]
fn update_character_control_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    buttons: Query<(&CharacterTouchButton, Has<Pressed>)>,
    mut input: ResMut<CharacterControlInput>,
) {
    let mut direction = character_direction_from_keys(
        keyboard.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]),
        keyboard.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]),
        keyboard.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]),
        keyboard.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]),
    );
    let mut jump_button_pressed = false;

    for (button, pressed) in &buttons {
        if !pressed {
            continue;
        }

        match button.0 {
            CharacterTouchAction::Forward => direction += Vec2::Y,
            CharacterTouchAction::Backward => direction += Vec2::NEG_Y,
            CharacterTouchAction::Left => direction += Vec2::NEG_X,
            CharacterTouchAction::Right => direction += Vec2::X,
            CharacterTouchAction::Jump => jump_button_pressed = true,
        }
    }

    let jump_just_pressed = keyboard.just_pressed(KeyCode::Space)
        || (jump_button_pressed && !input.jump_button_pressed);
    input.jump_button_pressed = jump_button_pressed;
    input.direction = direction.clamp_length_max(1.0);
    input.jump_requested |= jump_just_pressed;
}

#[cfg(feature = "physics-rapier")]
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

#[cfg(feature = "physics-rapier")]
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
        let simulated_delta =
            rapier_simulated_delta(&timestep, physics_time.delta_secs_f64(), executed_steps);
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
            TimestepMode::Fixed { dt, substeps } => f64::from(dt) / substeps.max(1) as f64,
            TimestepMode::Interpolated {
                dt,
                time_scale,
                substeps,
            } => f64::from(dt) * f64::from(time_scale) / substeps.max(1) as f64,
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
            TransformInterpolation::default(),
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
            TransformInterpolation::default(),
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
            TransformInterpolation::default(),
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

#[cfg(all(test, feature = "physics-rapier"))]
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

#[cfg(not(feature = "physics-rapier"))]
mod backend {
    use bevy::prelude::App;

    pub(super) fn install(_app: &mut App) {}
}
