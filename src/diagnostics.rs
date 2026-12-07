//! Shared device and graphics-adapter diagnostics for the lab shell.

use bevy::{
    prelude::*,
    render::{renderer::RenderAdapterInfo, ExtractSchedule, MainWorld, RenderApp},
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

#[derive(Resource)]
struct DevicePlatform(String);

#[derive(Component)]
struct DiagnosticsText;

#[derive(Component, Default)]
struct DiagnosticsScrollStart(Vec2);

fn max_scroll_offset(node: &ComputedNode) -> Vec2 {
    ((node.content_size - node.size).max(Vec2::ZERO)) * node.inverse_scale_factor
}

fn scroll_position_after_delta(current: Vec2, delta: Vec2, max_offset: Vec2) -> Vec2 {
    (current - delta).clamp(Vec2::ZERO, max_offset.max(Vec2::ZERO))
}

fn drag_scroll_position(
    start: Vec2,
    distance: Vec2,
    ui_scale: f32,
    max_offset: Vec2,
) -> Vec2 {
    scroll_position_after_delta(start, distance / ui_scale.max(f32::EPSILON), max_offset)
}

pub(crate) struct LabDiagnosticsPlugin;

impl Plugin for LabDiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(ExtractSchedule, extract_graphics_adapter);
        }

        app.insert_resource(DevicePlatform(platform_label()))
            .add_systems(Update, update_diagnostics_panel);
    }
}

fn extract_graphics_adapter(adapter: Res<RenderAdapterInfo>, mut main_world: ResMut<MainWorld>) {
    if !adapter.is_changed() && main_world.contains_resource::<GraphicsAdapterDiagnostics>() {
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
                max_height: Val::Percent(45.0),
                overflow: Overflow::scroll_y(),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            ScrollPosition::default(),
            DiagnosticsScrollStart::default(),
            BackgroundColor(Color::srgba(0.025, 0.03, 0.04, 0.88)),
            LabUiEntity,
        ))
        .observe(
            |_: On<Pointer<DragStart>>,
             mut panel: Query<(&ScrollPosition, &mut DiagnosticsScrollStart)>| {
                let Ok((position, mut start)) = panel.single_mut() else {
                    return;
                };
                start.0 = position.0;
            },
        )
        .observe(
            |drag: On<Pointer<Drag>>,
             ui_scale: Res<UiScale>,
             mut panel: Query<(
                &mut ScrollPosition,
                &DiagnosticsScrollStart,
                &ComputedNode,
            )>| {
                let Ok((mut position, start, computed)) = panel.single_mut() else {
                    return;
                };
                position.0 = drag_scroll_position(
                    start.0,
                    drag.distance,
                    ui_scale.0,
                    max_scroll_offset(computed),
                );
            },
        )
        .observe(
            |mut scroll: On<Pointer<Scroll>>,
             mut panel: Query<(&mut ScrollPosition, &ComputedNode)>| {
                let Ok((mut position, computed)) = panel.single_mut() else {
                    return;
                };
                let delta = match scroll.unit {
                    MouseScrollUnit::Line => scroll.y * 20.0,
                    MouseScrollUnit::Pixel => scroll.y,
                };
                position.0 = scroll_position_after_delta(
                    position.0,
                    Vec2::new(0.0, delta),
                    max_scroll_offset(computed),
                );
                scroll.propagate(false);
            },
        )
        .with_children(|panel| {
            panel.spawn((
                Text::new("DEVICE  Detecting device…\nGRAPHICS  Initializing renderer…"),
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
    platform: Res<DevicePlatform>,
    adapter: Option<Res<GraphicsAdapterDiagnostics>>,
    mut labels: Query<&mut Text, With<DiagnosticsText>>,
) {
    let content = diagnostics_text(&platform.0, adapter.as_deref());
    for mut label in &mut labels {
        if label.0 != content {
            label.0.clone_from(&content);
        }
    }
}

#[cfg(not(target_os = "android"))]
fn platform_label() -> String {
    format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH)
}

#[cfg(target_os = "android")]
fn platform_label() -> String {
    let device = android_device_label().unwrap_or_else(|| "Android device".to_string());
    format!("{device} ({})", std::env::consts::ARCH)
}

#[cfg(target_os = "android")]
fn android_device_label() -> Option<String> {
    let app = bevy::android::ANDROID_APP.get()?;
    let vm_ptr = app.vm_as_ptr().cast::<jni::sys::JavaVM>();
    if vm_ptr.is_null() {
        return None;
    }

    // Bevy supplies the live VM pointer for the Android activity.
    let vm = unsafe { jni::vm::JavaVM::from_raw(vm_ptr) };
    vm.attach_current_thread(|env| -> jni::errors::Result<Option<String>> {
        let raw_activity = app.activity_as_ptr() as jni::sys::jobject;
        let activity =
            unsafe { env.as_cast_raw::<jni::refs::Global<jni::objects::JObject>>(&raw_activity)? };
        let value = env.call_method(
            activity.as_ref(),
            jni::jni_str!("getNativeDeviceLabel"),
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
    .ok()
    .flatten()
}

fn diagnostics_text(platform: &str, adapter: Option<&GraphicsAdapterDiagnostics>) -> String {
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

        let text = diagnostics_text("Test handset (test-arch)", Some(&adapter));

        assert!(text.contains("Test handset (test-arch)"));
        assert!(text.contains("PowerVR Rogue GE8320"));
        assert!(text.contains("Vulkan"));
        assert!(text.contains("IntegratedGpu"));
        assert!(text.contains("vendor-driver (1.2.3)"));
        assert!(text.contains("1234:5678"));
    }

    #[test]
    fn diagnostics_show_initializing_state_before_adapter_is_available() {
        let text = diagnostics_text("Test platform (test-arch)", None);

        assert!(text.contains("Initializing renderer"));
        assert!(text.contains("Test platform (test-arch)"));
    }

    #[test]
    fn drag_scrolling_follows_the_pointer_and_stays_within_bounds() {
        let max_offset = Vec2::new(0.0, 100.0);

        assert_eq!(
            drag_scroll_position(
                Vec2::new(0.0, 40.0),
                Vec2::new(0.0, -30.0),
                1.0,
                max_offset,
            ),
            Vec2::new(0.0, 70.0),
        );
        assert_eq!(
            drag_scroll_position(
                Vec2::new(0.0, 40.0),
                Vec2::new(0.0, 80.0),
                1.0,
                max_offset,
            ),
            Vec2::ZERO,
        );
        assert_eq!(
            drag_scroll_position(
                Vec2::new(0.0, 90.0),
                Vec2::new(0.0, -30.0),
                1.0,
                max_offset,
            ),
            max_offset,
        );
    }

    #[test]
    fn wheel_scrolling_moves_content_and_clamps_to_the_available_range() {
        let max_offset = Vec2::new(0.0, 100.0);

        assert_eq!(
            scroll_position_after_delta(
                Vec2::new(0.0, 40.0),
                Vec2::new(0.0, -20.0),
                max_offset,
            ),
            Vec2::new(0.0, 60.0),
        );
        assert_eq!(
            scroll_position_after_delta(
                Vec2::new(0.0, 95.0),
                Vec2::new(0.0, -20.0),
                max_offset,
            ),
            max_offset,
        );
    }
}
