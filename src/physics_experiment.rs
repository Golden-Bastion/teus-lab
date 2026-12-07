//! Optional, backend-specific collision and rigid-body test course.
//!
//! Build with exactly one of `physics-avian` or `physics-rapier`. The
//! visible course and body placements are shared; only collider APIs differ.

use bevy::prelude::*;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use bevy::core_pipeline::tonemapping::Tonemapping;

#[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
use crate::lab::{ExperimentEntity, LabScreen};

pub(crate) struct PhysicsExperimentPlugin;

impl Plugin for PhysicsExperimentPlugin {
    fn build(&self, app: &mut App) {
        backend::install(app);
        #[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
        app.add_systems(OnEnter(LabScreen::Physics), setup_course);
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
}

#[cfg(all(test, any(feature = "physics-avian", feature = "physics-rapier")))]
mod tests {
    use super::*;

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
