//! Shared device and graphics-adapter diagnostics for the lab shell.

use bevy::{
    prelude::*,
    render::{
        ExtractSchedule, MainWorld, RenderApp,
        renderer::RenderAdapterInfo,
    },
};

use crate::lab::LabUiEntity;

#[derive(Resource, Clone, Debug, PartialEq, Eq)]
struct GraphicsAdapterDiagnostics {
    name: String,
    backend: String,
    device_type: String,
    driver: String,
    driver_info: String,
    vendor: u32,
    device: u32,
}

#[derive(Component)]
struct DiagnosticsText;

pub(crate) struct LabDiagnosticsPlugin;

impl Plugin for LabDiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(ExtractSchedule, extract_graphics_adapter);
        }

        app.add_systems(Update, update_diagnostics_panel);
    }
}

fn extract_graphics_adapter(
    adapter: Res<RenderAdapterInfo>,
    mut main_world: ResMut<MainWorld>,
) {
    if !adapter.is_changed()
        && main_world.contains_resource::<GraphicsAdapterDiagnostics>()
    {
        return;
    }

    main_world.insert_resource(GraphicsAdapterDiagnostics {
        name: adapter.name.clone(),
        backend: format!("{:?}", adapter.backend),
        device_type: format!("{:?}", adapter.device_type),
        driver: adapter.driver.clone(),
        driver_info: adapter.driver_info.clone(),
        vendor: adapter.vendor,
        device: adapter.device,
    });
}

pub(crate) fn spawn_panel(commands: &mut Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(12.0),
                bottom: Val::Px(12.0),
                width: Val::Px(340.0),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.03, 0.04, 0.88)),
            LabUiEntity,
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new(diagnostics_text(None)),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.72, 0.75, 0.78)),
                DiagnosticsText,
            ));
        });
}

fn update_diagnostics_panel(
    adapter: Option<Res<GraphicsAdapterDiagnostics>>,
    mut labels: Query<&mut Text, With<DiagnosticsText>>,
) {
    let content = diagnostics_text(adapter.as_deref());
    for mut label in &mut labels {
        if label.0 != content {
            label.0.clone_from(&content);
        }
    }
}

fn diagnostics_text(adapter: Option<&GraphicsAdapterDiagnostics>) -> String {
    let platform = format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH);

    let Some(adapter) = adapter else {
        return format!("DEVICE  {platform}\nGRAPHICS  Initializing renderer…");
    };

    let driver = if adapter.driver.is_empty() {
        "Unknown".to_string()
    } else if adapter.driver_info.is_empty() {
        adapter.driver.clone()
    } else {
        format!("{} ({})", adapter.driver, adapter.driver_info)
    };

    format!(
        "DEVICE  {platform}\nGPU  {}\nBackend  {}  ·  Type  {}\nDriver  {}\nVendor / device  {:04X}:{:04X}",
        adapter.name,
        adapter.backend,
        adapter.device_type,
        driver,
        adapter.vendor,
        adapter.device,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_include_platform_and_adapter_details() {
        let adapter = GraphicsAdapterDiagnostics {
            name: "PowerVR Rogue GE8320".to_string(),
            backend: "Vulkan".to_string(),
            device_type: "IntegratedGpu".to_string(),
            driver: "vendor-driver".to_string(),
            driver_info: "1.2.3".to_string(),
            vendor: 0x1234,
            device: 0x5678,
        };

        let text = diagnostics_text(Some(&adapter));

        assert!(text.contains(std::env::consts::OS));
        assert!(text.contains("PowerVR Rogue GE8320"));
        assert!(text.contains("Vulkan"));
        assert!(text.contains("IntegratedGpu"));
        assert!(text.contains("vendor-driver (1.2.3)"));
        assert!(text.contains("1234:5678"));
    }

    #[test]
    fn diagnostics_show_initializing_state_before_adapter_is_available() {
        let text = diagnostics_text(None);

        assert!(text.contains("Initializing renderer"));
        assert!(text.contains(std::env::consts::ARCH));
    }
}
