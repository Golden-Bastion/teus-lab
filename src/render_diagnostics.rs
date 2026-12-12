//! Spatial-scene rendering configuration and workload diagnostics.
//!
//! These are observable scene/configuration values, not GPU profiler counters.
//! In particular, mesh instances are not equivalent to GPU draw calls.

use bevy::{
    ecs::system::SystemParam,
    light::{CascadeShadowConfig, DirectionalLightShadowMap},
    prelude::*,
    window::PrimaryWindow,
};

use crate::{lab::LabScreen, prototype::SpatialRenderConfigurationText};

pub(crate) struct SpatialRenderDiagnosticsPlugin;

impl Plugin for SpatialRenderDiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            update_panel.run_if(in_state(LabScreen::SpatialRenderer)),
        );
    }
}

#[derive(SystemParam)]
struct RenderDiagnosticsParams<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    cameras: Query<'w, 's, &'static Msaa, With<Camera3d>>,
    lights: Query<'w, 's, (&'static DirectionalLight, &'static CascadeShadowConfig)>,
    mesh_instances: Query<'w, 's, &'static Mesh3d>,
    meshes: Res<'w, Assets<Mesh>>,
    shadow_map: Option<Res<'w, DirectionalLightShadowMap>>,
    labels: Query<'w, 's, &'static mut Text, With<SpatialRenderConfigurationText>>,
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
        .filter(|(light, _)| light.shadow_maps_enabled)
        .count();
    let shadow_lights = diagnostics.lights.iter().count();
    let shadow_cascades = diagnostics
        .lights
        .iter()
        .find(|(light, _)| light.shadow_maps_enabled)
        .map(|(_, config)| config.bounds.len())
        .unwrap_or_default();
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
        "RENDER CONFIGURATION (INFO)\n         Output: {resolution}\n         Camera MSAA: {msaa}\n         Shadows: {shadow_enabled}/{shadow_lights} lights · {shadow_cascades} cascades · map {shadow_resolution}\n\n         SCENE WORKLOAD\n         Mesh instances: {instance_count}\n         Referenced vertex instances: {vertex_instances}\n\n         Informational only; these values are not adjustable here.\n         Mesh instances are not GPU draw calls."
    );

    for mut label in &mut diagnostics.labels {
        if label.0 != content {
            label.0.clone_from(&content);
        }
    }
}
