//! Spatial-scene rendering configuration and workload diagnostics.
//!
//! These are observable scene/configuration values, not GPU profiler counters.
//! In particular, mesh instances are not equivalent to GPU draw calls.

use bevy::{
    ecs::system::SystemParam,
    light::DirectionalLightShadowMap,
    prelude::*,
    window::PrimaryWindow,
};

use crate::lab::{LabScreen, LabUiEntity};

#[derive(Component)]
struct SpatialRenderDiagnosticsText;

pub(crate) struct SpatialRenderDiagnosticsPlugin;

impl Plugin for SpatialRenderDiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(LabScreen::SpatialRenderer), setup_panel)
            .add_systems(
                Update,
                update_panel.run_if(in_state(LabScreen::SpatialRenderer)),
            );
    }
}

fn setup_panel(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                top: Val::Px(104.0),
                width: Val::Px(300.0),
                max_height: Val::Percent(42.0),
                padding: UiRect::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.03, 0.04, 0.84)),
            LabUiEntity,
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("RENDERING\\nCollecting scene diagnostics…"),
                TextFont {
                    font_size: FontSize::Px(11.0),
                    ..default()
                },
                TextColor(Color::srgb(0.82, 0.85, 0.88)),
                Pickable::IGNORE,
                SpatialRenderDiagnosticsText,
            ));
        });
}

#[derive(SystemParam)]
struct RenderDiagnosticsParams<'w> {
    windows: Query<'w, 'w, &'static Window, With<PrimaryWindow>>,
    cameras: Query<'w, 'w, &'static Msaa, With<Camera3d>>,
    lights: Query<'w, 'w, &'static DirectionalLight>,
    mesh_instances: Query<'w, 'w, &'static Mesh3d>,
    meshes: Res<'w, Assets<Mesh>>,
    shadow_map: Option<Res<'w, DirectionalLightShadowMap>>,
    labels: Query<'w, 'w, &'static mut Text, With<SpatialRenderDiagnosticsText>>,
}

fn update_panel(
    time: Res<Time>,
    mut diagnostics: RenderDiagnosticsParams,
    mut refresh_elapsed: Local<f32>,
) {
    *refresh_elapsed += time.delta_secs();
    if *refresh_elapsed < 0.25 {
        return;
    }
    *refresh_elapsed = 0.0;

    let resolution = diagnostics
        .windows
        .single()
        .map(|window| {
            format!(
                "{} × {} px (scale {:.2})",
                window.physical_width(),
                window.physical_height(),
                window.scale_factor()
            )
        })
        .unwrap_or_else(|_| "Unavailable".to_string());

    let msaa = diagnostics
        .cameras
        .single()
        .map(|value| format!("{value:?}"))
        .unwrap_or_else(|_| "Unavailable".to_string());

    let shadow_enabled = diagnostics
        .lights
        .iter()
        .filter(|light| light.shadow_maps_enabled)
        .count();
    let shadow_lights = diagnostics.lights.iter().count();
    let shadow_resolution = diagnostics
        .shadow_map
        .as_deref()
        .map(|map| format!("{}²", map.size))
        .unwrap_or_else(|| "Unavailable".to_string());

    let mut instance_count = 0usize;
    let mut vertex_instances = 0usize;
    for mesh_handle in &diagnostics.mesh_instances {
        instance_count += 1;
        if let Some(mesh) = diagnostics.meshes.get(&mesh_handle.0) {
            vertex_instances += mesh.count_vertices();
        }
    }

    let content = format!(
        "RENDER CONFIGURATION\\n         Output: {resolution}\\n         Camera MSAA: {msaa}\\n         Shadows: {shadow_enabled}/{shadow_lights} lights enabled · map {shadow_resolution}\\n\\n         SCENE WORKLOAD\\n         Mesh instances: {instance_count}\\n         Referenced vertex instances: {vertex_instances}\\n\\n         LIMITATIONS\\n         Mesh instances are not GPU draw calls.\\n         GPU timings and CPU render-stage timings are not exposed here; no bottleneck is inferred."
    );

    for mut label in &mut diagnostics.labels {
        if label.0 != content {
            label.0.clone_from(&content);
        }
    }
}
