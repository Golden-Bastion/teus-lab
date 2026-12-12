//! Shared device and graphics-adapter diagnostics for the lab shell.

use bevy::{
    diagnostic::{
        DiagnosticPath, DiagnosticsStore, SystemInfo, SystemInformationDiagnosticsPlugin,
    },
    input::{
        mouse::{MouseScrollUnit, MouseWheel},
        touch::{TouchInput, TouchPhase},
    },
    picking::hover::HoverMap,
    prelude::*,
    render::{
        diagnostic::MeshAllocatorDiagnosticPlugin, renderer::RenderAdapterInfo, ExtractSchedule,
        MainWorld, RenderApp,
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

#[derive(Resource)]
struct DevicePlatform(String);

#[derive(Component)]
struct DiagnosticsText;

#[derive(Component)]
pub(crate) struct PhysicsTelemetryText;

#[derive(Clone, Copy)]
enum DiagnosticsPanelAnchor {
    Top,
    Bottom,
}

#[derive(Component)]
struct DiagnosticsScrollPanel {
    anchor: DiagnosticsPanelAnchor,
}

#[derive(Component, Default)]
struct DiagnosticsScrollStart(Vec2);

#[derive(Default)]
struct DiagnosticsTouchDrag {
    window: Option<Entity>,
    pointer_id: Option<u64>,
    last_position: Vec2,
}

fn max_scroll_offset(node: &ComputedNode) -> Vec2 {
    ((node.content_size - node.size).max(Vec2::ZERO)) * node.inverse_scale_factor
}

fn scroll_position_after_delta(current: Vec2, delta: Vec2, max_offset: Vec2) -> Vec2 {
    (current - delta).clamp(Vec2::ZERO, max_offset.max(Vec2::ZERO))
}

fn drag_scroll_position(
    start: Vec2,
    distance: Vec2,
    inverse_scale_factor: f32,
    max_offset: Vec2,
) -> Vec2 {
    scroll_position_after_delta(start, distance * inverse_scale_factor, max_offset)
}

fn touch_scroll_position(current: Vec2, distance: Vec2, max_offset: Vec2) -> Vec2 {
    // Bevy translates native touch positions to window-logical coordinates.
    // ScrollPosition is also expressed in logical pixels, so do not apply the
    // ComputedNode inverse scale factor a second time.
    scroll_position_after_delta(current, distance, max_offset)
}

pub(crate) struct LabDiagnosticsPlugin;

impl Plugin for LabDiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(ExtractSchedule, extract_graphics_adapter);
        }

        app.insert_resource(DevicePlatform(platform_label()))
            .add_systems(
                Update,
                (update_diagnostics_panel, update_diagnostics_scroll),
            );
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

pub(crate) fn spawn_panel(commands: &mut Commands, include_physics: bool) -> Entity {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(12.0),
                top: if include_physics {
                    Val::Px(12.0)
                } else {
                    Val::Auto
                },
                bottom: if include_physics {
                    Val::Auto
                } else {
                    Val::Px(12.0)
                },
                width: Val::Px(340.0),
                max_height: if include_physics {
                    Val::Percent(76.0)
                } else {
                    Val::Percent(45.0)
                },
                height: if include_physics {
                    Val::Percent(68.0)
                } else {
                    Val::Percent(45.0)
                },
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                overflow: Overflow::scroll_y(),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            ScrollPosition::default(),
            DiagnosticsScrollPanel {
                anchor: if include_physics {
                    DiagnosticsPanelAnchor::Top
                } else {
                    DiagnosticsPanelAnchor::Bottom
                },
            },
            DiagnosticsScrollStart::default(),
            BackgroundColor(Color::srgba(0.025, 0.03, 0.04, 0.88)),
            LabUiEntity,
        ))
        .observe(
            |drag_start: On<PointerDragStart>,
             mut panel: Query<
                (&ComputedNode, &mut DiagnosticsScrollStart),
                With<DiagnosticsScrollPanel>,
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
                (&mut ScrollPosition, &DiagnosticsScrollStart, &ComputedNode),
                With<DiagnosticsScrollPanel>,
            >| {
                if drag.pointer.id.is_touch() {
                    return;
                }
                let Ok((mut position, start, computed)) = panel.single_mut() else {
                    return;
                };
                position.0 = drag_scroll_position(
                    start.0,
                    drag.distance,
                    computed.inverse_scale_factor,
                    max_scroll_offset(computed),
                );
            },
        )
        .with_children(|panel| {
            panel.spawn((
                Text::new("DEVICE  Detecting device…\nGRAPHICS  Initializing renderer…"),
                TextFont {
                    font_size: FontSize::Vh(1.5),
                    ..default()
                },
                TextColor(Color::srgb(0.72, 0.75, 0.78)),
                Pickable::IGNORE,
                DiagnosticsText,
            ));
            if include_physics {
                panel.spawn((
                    Text::new("Collecting physics telemetry…"),
                    TextFont {
                        font_size: FontSize::Vh(1.4),
                        ..default()
                    },
                    TextColor(Color::srgb(0.76, 0.79, 0.82)),
                    Pickable::IGNORE,
                    PhysicsTelemetryText,
                ));
            }
        })
        .id()
}

fn touch_starts_inside_panel(
    touch_position: Vec2,
    window_size: Vec2,
    computed: &ComputedNode,
    panel: &DiagnosticsScrollPanel,
) -> bool {
    // TouchInput positions are window-logical coordinates. ComputedNode sizes
    // are physical pixels, so convert the panel dimensions into the same space.
    // The panel is a top-level node anchored 12 logical pixels from the right
    // edge and either the top or bottom edge of the window.
    const EDGE_INSET: f32 = 12.0;
    let panel_size = computed.size * computed.inverse_scale_factor;
    let panel_min = Vec2::new(
        window_size.x - EDGE_INSET - panel_size.x,
        match panel.anchor {
            DiagnosticsPanelAnchor::Top => EDGE_INSET,
            DiagnosticsPanelAnchor::Bottom => window_size.y - EDGE_INSET - panel_size.y,
        },
    );
    let panel_max = panel_min + panel_size;

    touch_position.cmpge(panel_min).all() && touch_position.cmple(panel_max).all()
}

fn update_diagnostics_scroll(
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut touch_inputs: MessageReader<TouchInput>,
    hover_map: Res<HoverMap>,
    windows: Query<&Window>,
    mut touch_drag: Local<DiagnosticsTouchDrag>,
    mut panels: Query<(&mut ScrollPosition, &ComputedNode, &DiagnosticsScrollPanel)>,
) {
    for touch in touch_inputs.read() {
        match touch.phase {
            TouchPhase::Started
                if touch_drag.pointer_id.is_none() && touch_drag.window.is_none() =>
            {
                let Ok(window) = windows.get(touch.window) else {
                    continue;
                };
                let Ok((_, computed, panel)) = panels.single() else {
                    continue;
                };

                if touch_starts_inside_panel(
                    touch.position,
                    window.resolution.size(),
                    computed,
                    panel,
                ) {
                    touch_drag.window = Some(touch.window);
                    touch_drag.pointer_id = Some(touch.id);
                    touch_drag.last_position = touch.position;
                }
            }
            TouchPhase::Moved
                if touch_drag.window == Some(touch.window)
                    && touch_drag.pointer_id == Some(touch.id) =>
            {
                let distance = touch.position - touch_drag.last_position;
                let Ok((mut position, computed, _)) = panels.single_mut() else {
                    touch_drag = DiagnosticsTouchDrag::default();
                    continue;
                };

                position.0 = touch_scroll_position(
                    position.0,
                    distance,
                    max_scroll_offset(computed),
                );
                touch_drag.last_position = touch.position;
            }
            TouchPhase::Ended | TouchPhase::Canceled
                if touch_drag.window == Some(touch.window)
                    && touch_drag.pointer_id == Some(touch.id) =>
            {
                touch_drag = DiagnosticsTouchDrag::default();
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
                    position.0 = scroll_position_after_delta(
                        position.0,
                        Vec2::new(0.0, delta),
                        max_scroll_offset(computed),
                    );
                }
            }
        }
    }
}

fn update_diagnostics_panel(
    platform: Res<DevicePlatform>,
    adapter: Option<Res<GraphicsAdapterDiagnostics>>,
    diagnostics: Option<Res<DiagnosticsStore>>,
    system_info: Option<Res<SystemInfo>>,
    time: Res<Time>,
    mut refresh_timer: Local<f32>,
    mut labels: Query<&mut Text, With<DiagnosticsText>>,
) {
    *refresh_timer -= time.delta_secs();
    if *refresh_timer > 0.0 {
        return;
    }
    *refresh_timer = 0.25;

    let content = diagnostics_text(
        &platform.0,
        adapter.as_deref(),
        diagnostics.as_deref(),
        system_info.as_deref(),
    );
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

fn diagnostics_text(
    platform: &str,
    adapter: Option<&GraphicsAdapterDiagnostics>,
    diagnostics: Option<&DiagnosticsStore>,
    system_info: Option<&SystemInfo>,
) -> String {
    let graphics = if let Some(adapter) = adapter {
        let driver = if adapter.driver.is_empty() {
            "Unknown".to_string()
        } else if adapter.driver_info.is_empty() {
            adapter.driver.clone()
        } else {
            format!("{} ({})", adapter.driver, adapter.driver_info)
        };

        format!(
            "GPU  {}\nBackend  {}  ·  Type  {}\nDriver  {}\nVendor / device  {:04X}:{:04X}",
            adapter.name,
            adapter.backend,
            adapter.device_type,
            driver,
            adapter.vendor,
            adapter.device,
        )
    } else {
        "GRAPHICS  Initializing renderer…".to_string()
    };

    let hardware = system_info
        .map(|info| {
            format!(
                "SYSTEM  {} · {}\nCPU  {} · {} cores\nRAM  {}",
                info.os, info.kernel, info.cpu, info.core_count, info.memory
            )
        })
        .unwrap_or_else(|| "SYSTEM  Hardware details unavailable".to_string());
    let runtime = diagnostics
        .map(runtime_diagnostics_text)
        .unwrap_or_else(|| "RUNTIME  Diagnostics are initializing…".to_string());

    format!("DEVICE  {platform}\n{graphics}\n{hardware}\n\n{runtime}")
}

fn runtime_diagnostics_text(diagnostics: &DiagnosticsStore) -> String {
    let process_cpu = diagnostic_value(
        diagnostics,
        &SystemInformationDiagnosticsPlugin::PROCESS_CPU_USAGE,
    );
    let process_memory = diagnostic_value(
        diagnostics,
        &SystemInformationDiagnosticsPlugin::PROCESS_MEM_USAGE,
    );
    let system_cpu = diagnostic_value(
        diagnostics,
        &SystemInformationDiagnosticsPlugin::SYSTEM_CPU_USAGE,
    );
    let system_memory = diagnostic_value(
        diagnostics,
        &SystemInformationDiagnosticsPlugin::SYSTEM_MEM_USAGE,
    );
    let mesh_bytes = diagnostic_value(
        diagnostics,
        MeshAllocatorDiagnosticPlugin::slabs_size_diagnostic_path(),
    );
    let mesh_allocations = diagnostic_value(
        diagnostics,
        MeshAllocatorDiagnosticPlugin::allocations_diagnostic_path(),
    );

    let cpu_spans = render_timing_summary(diagnostics, "/elapsed_cpu");
    let gpu_spans = render_timing_summary(diagnostics, "/elapsed_gpu");

    let gpu_timing = if gpu_spans.is_empty() {
        "not reported by the active backend/adapter".to_string()
    } else {
        gpu_spans
    };

    format!(
        "RUNTIME  Process CPU: {}  ·  RAM: {} GiB\nSystem CPU: {}  ·  RAM used: {}\nGPU mesh buffers: {} MiB across {} mesh allocations\nRender CPU spans: {}\nRender GPU spans: {}\nGPU memory note: mesh buffers only; textures, shadow targets, and driver allocations are excluded.",
        format_percent(process_cpu),
        format_optional_number(process_memory, 3),
        format_percent(system_cpu),
        format_percent(system_memory),
        format_optional_number(mesh_bytes.map(|bytes| bytes / (1024.0 * 1024.0)), 2),
        mesh_allocations
            .map(|count| format!("{count:.0}"))
            .unwrap_or_else(|| "n/a".to_string()),
        if cpu_spans.is_empty() {
            "awaiting render-span samples".to_string()
        } else {
            cpu_spans
        },
        gpu_timing,
    )
}

fn diagnostic_value(diagnostics: &DiagnosticsStore, path: &DiagnosticPath) -> Option<f64> {
    diagnostics
        .get(path)
        .and_then(|diagnostic| diagnostic.value())
}

fn format_percent(value: Option<f64>) -> String {
    value
        .map(|value| format!("{value:.1}%"))
        .unwrap_or_else(|| "n/a".to_string())
}

fn format_optional_number(value: Option<f64>, decimals: usize) -> String {
    value
        .map(|value| format!("{:.*}", decimals, value))
        .unwrap_or_else(|| "n/a".to_string())
}

fn render_timing_summary(diagnostics: &DiagnosticsStore, suffix: &str) -> String {
    let mut timings = diagnostics
        .iter()
        .filter_map(|diagnostic| {
            let path = diagnostic.path().as_str();
            let label = path.strip_prefix("render/")?.strip_suffix(suffix)?;
            let value = diagnostic.value()?;
            Some((value, label.to_string()))
        })
        .collect::<Vec<_>>();
    timings.sort_unstable_by(|left, right| right.0.total_cmp(&left.0));

    timings
        .into_iter()
        .take(3)
        .map(|(milliseconds, label)| format!("{label}: {milliseconds:.2} ms"))
        .collect::<Vec<_>>()
        .join("  ·  ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_scrolling_tracks_pointer_movement_and_clamps_to_content() {
        let max_offset = Vec2::new(0.0, 120.0);

        assert_eq!(
            drag_scroll_position(Vec2::new(0.0, 40.0), Vec2::new(0.0, -30.0), 1.0, max_offset),
            Vec2::new(0.0, 70.0),
        );
        assert_eq!(
            drag_scroll_position(Vec2::new(0.0, 40.0), Vec2::new(0.0, 80.0), 1.0, max_offset),
            Vec2::ZERO,
        );
        assert_eq!(
            drag_scroll_position(
                Vec2::new(0.0, 100.0),
                Vec2::new(0.0, -50.0),
                0.5,
                max_offset
            ),
            max_offset,
        );
    }

    #[test]
    fn touch_drag_uses_window_logical_deltas_without_double_scaling() {
        let max_offset = Vec2::new(0.0, 120.0);

        assert_eq!(
            touch_scroll_position(Vec2::new(0.0, 40.0), Vec2::new(0.0, -30.0), max_offset),
            Vec2::new(0.0, 70.0),
        );
        assert_eq!(
            touch_scroll_position(Vec2::new(0.0, 40.0), Vec2::new(0.0, 50.0), max_offset),
            Vec2::ZERO,
        );
        assert_eq!(
            touch_scroll_position(
                Vec2::new(0.0, 110.0),
                Vec2::new(0.0, -50.0),
                max_offset,
            ),
            max_offset,
        );
    }

    #[test]
    fn wheel_scrolling_moves_content_and_clamps_to_content() {
        let max_offset = Vec2::new(0.0, 120.0);

        assert_eq!(
            scroll_position_after_delta(Vec2::new(0.0, 40.0), Vec2::new(0.0, -25.0), max_offset),
            Vec2::new(0.0, 65.0),
        );
        assert_eq!(
            scroll_position_after_delta(Vec2::new(0.0, 110.0), Vec2::new(0.0, -25.0), max_offset),
            max_offset,
        );
    }
}
