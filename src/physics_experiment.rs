//! Optional, backend-specific collision and rigid-body test course.
//!
//! Build with exactly one of `physics-avian` or `physics-rapier`. The
//! visible course and body placements are shared; only collider APIs differ.

use bevy::prelude::*;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use bevy::core_pipeline::tonemapping::Tonemapping;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use crate::lab::{ExperimentEntity, LabScreen, LabUiEntity};

pub(crate) struct PhysicsExperimentPlugin;

impl Plugin for PhysicsExperimentPlugin {
    fn build(&self, app: &mut App) {
        backend::install(app);
        #[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
        app.add_systems(
            OnEnter(LabScreen::Physics),
            (setup_course, setup_physics_controls),
        )
        .add_systems(
            Update,
            update_spawned_object_count.run_if(in_state(LabScreen::Physics)),
        );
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

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
#[derive(Clone, Copy, Debug, PartialEq)]
enum SpawnedShape {
    Sphere { radius: f32 },
    Cuboid { half_extents: Vec3 },
    Capsule { radius: f32, half_length: f32 },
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
                half_length,
            } => meshes.add(Capsule3d::new(radius, half_length)),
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
                half_length: self.range_f32(0.2, 0.45),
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
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.03, 0.04, 0.9)),
            LabUiEntity,
        ))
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
        });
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
    use avian3d::prelude::{Collider, PhysicsPlugins, Restitution, RigidBody};

    pub(super) fn install(app: &mut App) {
        app.add_plugins(PhysicsPlugins::default().with_length_unit(1.0));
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
                half_length,
            } => Collider::capsule(radius, half_length * 2.0),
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
    use bevy_rapier3d::prelude::{
        Collider, NoUserData, RapierPhysicsPlugin, Restitution, RigidBody,
    };

    pub(super) fn install(app: &mut App) {
        app.add_plugins(RapierPhysicsPlugin::<NoUserData>::default());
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

    pub(super) fn spawn_dynamic_body(
        commands: &mut Commands,
        mesh: Handle<Mesh>,
        material: Handle<StandardMaterial>,
        spec: PhysicsSpawnSpec,
    ) {
        let collider = match spec.shape {
            SpawnedShape::Sphere { radius } => Collider::ball(radius),
            SpawnedShape::Cuboid { half_extents } => Collider::cuboid(
                half_extents.x,
                half_extents.y,
                half_extents.z,
            ),
            SpawnedShape::Capsule {
                radius,
                half_length,
            } => Collider::capsule_y(half_length, radius),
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
