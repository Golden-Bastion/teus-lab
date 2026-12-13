mod diagnostics;
mod lab;
mod physics_experiment;
mod prototype;
mod render_diagnostics;
mod scenarios;

use bevy::diagnostic::SystemInformationDiagnosticsPlugin;
use bevy::image::ImagePlugin;
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::diagnostic::{MeshAllocatorDiagnosticPlugin, RenderDiagnosticsPlugin};
#[cfg(all(target_os = "android", feature = "android-gles"))]
use bevy::render::{
    settings::{Backends, WgpuSettings},
    RenderPlugin,
};

pub fn run() {
    let crashview_config = crashview::Config::new("TEUS Lab", env!("CARGO_PKG_VERSION"));
    if let Some(report) = crashview::init(crashview_config) {
        crashview::viewer::run(report);
        return;
    }

    let default_plugins = DefaultPlugins
        .set(ImagePlugin::default_nearest())
        .set(LogPlugin {
            custom_layer: |_| Some(Box::new(crashview::log_layer())),
            ..default()
        });
    #[cfg(all(target_os = "android", feature = "android-gles"))]
    let default_plugins = default_plugins.set(RenderPlugin {
        render_creation: WgpuSettings {
            backends: Some(Backends::GL),
            ..default()
        }
        .into(),
        ..default()
    });
    #[cfg(not(target_os = "android"))]
    let default_plugins = default_plugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "TEUS Lab".to_string(),
            resolution: (1280, 720).into(),
            ..default()
        }),
        ..default()
    });

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.025, 0.03, 0.04)))
        .add_plugins(default_plugins)
        .add_plugins(crashview::viewer::CrashviewHealthyPlugin::default())
        .add_plugins(diagnostics::LabDiagnosticsPlugin)
        .add_plugins(SystemInformationDiagnosticsPlugin)
        .add_plugins(RenderDiagnosticsPlugin)
        .add_plugins(MeshAllocatorDiagnosticPlugin)
        .add_plugins(lab::LabShellPlugin)
        .add_plugins(prototype::SpatialRendererPlugin)
        .add_plugins(render_diagnostics::SpatialRenderDiagnosticsPlugin)
        .add_plugins(physics_experiment::PhysicsExperimentPlugin)
        .run();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(android_app: bevy::android::android_activity::AndroidApp) {
    let _ = bevy::android::ANDROID_APP.set(android_app);
    run();
}
