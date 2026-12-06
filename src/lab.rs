//! Persistent application shell and experiment lifecycle for TEUS Lab.

use std::fs;
use std::path::PathBuf;

use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{observe, Activate, Button},
};

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) enum LabScreen {
    #[default]
    Home,
    SpatialRenderer,
    Physics,
    Restarting,
}

#[derive(Component)]
pub(crate) struct ExperimentEntity;

#[derive(Component)]
pub(crate) struct LabUiEntity;

#[derive(Resource, Default)]
struct LastExperiment(Option<LabScreen>);

#[derive(Resource, Default)]
struct ActiveExperiment(Option<LabScreen>);

pub(crate) struct LabShellPlugin;

impl Plugin for LabShellPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<LabScreen>()
            .init_resource::<LastExperiment>()
            .init_resource::<ActiveExperiment>()
            .add_systems(Startup, load_last_experiment)
            .add_systems(OnEnter(LabScreen::Home), setup_home)
            .add_systems(Update, (update_button_appearance, handle_escape))
            .add_systems(OnExit(LabScreen::Home), cleanup_ui)
            .add_systems(
                OnEnter(LabScreen::SpatialRenderer),
                (remember_active, setup_navigation),
            )
            .add_systems(
                OnEnter(LabScreen::Physics),
                (remember_active, setup_navigation),
            )
            .add_systems(OnEnter(LabScreen::Restarting), restart_experiment)
            .add_systems(OnExit(LabScreen::SpatialRenderer), cleanup_experiment)
            .add_systems(OnExit(LabScreen::Physics), cleanup_experiment);
    }
}

fn selection_path() -> PathBuf {
    crate::prototype::config_directory().join(".teus-lab-last-experiment")
}

fn experiment_key(screen: LabScreen) -> Option<&'static str> {
    match screen {
        LabScreen::SpatialRenderer => Some("spatial-renderer"),
        LabScreen::Physics => Some("physics"),
        LabScreen::Home | LabScreen::Restarting => None,
    }
}

fn parse_experiment_key(value: &str) -> Option<LabScreen> {
    match value.trim() {
        "spatial-renderer" => Some(LabScreen::SpatialRenderer),
        "physics" => Some(LabScreen::Physics),
        _ => None,
    }
}

fn load_last_experiment(mut last: ResMut<LastExperiment>) {
    let Ok(value) = fs::read_to_string(selection_path()) else {
        return;
    };
    last.0 = parse_experiment_key(&value);
}

fn save_last_experiment(screen: LabScreen, last: &mut LastExperiment) {
    let Some(value) = experiment_key(screen) else {
        return;
    };
    if let Err(error) = fs::write(selection_path(), value) {
        warn!("Could not save the last experiment selection: {error}");
    }
    last.0 = Some(screen);
}

fn setup_home(mut commands: Commands, last: Res<LastExperiment>) {
    commands.spawn((Camera2d, LabUiEntity));
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.025, 0.03, 0.04)),
            LabUiEntity,
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("TEUS LAB"),
                TextFont {
                    font_size: FontSize::Px(38.0),
                    ..default()
                },
                TextColor(Color::srgb(0.88, 0.88, 0.86)),
            ));
            root.spawn((
                Text::new("Select an experiment"),
                TextFont {
                    font_size: FontSize::Px(20.0),
                    ..default()
                },
                TextColor(Color::srgb(0.65, 0.67, 0.69)),
            ));
            let remembered = match last.0 {
                Some(LabScreen::SpatialRenderer) => "Last used: Spatial renderer",
                Some(LabScreen::Physics) => "Last used: Physics comparison",
                _ => "No previous experiment",
            };
            root.spawn((
                Text::new(remembered),
                TextFont {
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextColor(Color::srgb(0.55, 0.58, 0.61)),
            ));
            spawn_choice(root, "Spatial renderer", LabScreen::SpatialRenderer);
            #[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
            spawn_choice(root, physics_label(), LabScreen::Physics);
            #[cfg(not(any(feature = "physics-avian", feature = "physics-rapier")))]
            root.spawn((
                Text::new("Physics comparison: build with physics-avian or physics-rapier"),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.55, 0.58, 0.61)),
            ));
        });
    crate::diagnostics::spawn_panel(&mut commands);
}

fn spawn_choice(parent: &mut ChildSpawnerCommands, label: &str, screen: LabScreen) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            Node {
                width: Val::Px(340.0),
                min_height: Val::Px(54.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
            observe(
                move |_activate: On<Activate>,
                      mut next: ResMut<NextState<LabScreen>>,
                      mut last: ResMut<LastExperiment>| {
                    save_last_experiment(screen, &mut last);
                    next.set(screen);
                },
            ),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(19.0),
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.88)),
            ));
        });
}

#[cfg(feature = "physics-avian")]
fn physics_label() -> &'static str {
    "Physics comparison (Avian)"
}

#[cfg(all(not(feature = "physics-avian"), feature = "physics-rapier"))]
fn physics_label() -> &'static str {
    "Physics comparison (Rapier)"
}

fn remember_active(screen: Res<State<LabScreen>>, mut active: ResMut<ActiveExperiment>) {
    active.0 = Some(*screen.get());
}

fn restart_experiment(active: Res<ActiveExperiment>, mut next: ResMut<NextState<LabScreen>>) {
    if let Some(screen) = active.0 {
        next.set(screen);
    } else {
        next.set(LabScreen::Home);
    }
}

fn experiment_overlay_camera() -> Camera {
    Camera {
        order: 1,
        clear_color: ClearColorConfig::None,
        ..default()
    }
}

fn setup_navigation(mut commands: Commands, screen: Res<State<LabScreen>>) {
    crate::diagnostics::spawn_panel(&mut commands);
    commands.spawn((
        Camera2d,
        experiment_overlay_camera(),
        LabUiEntity,
    ));
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                top: Val::Px(16.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            },
            LabUiEntity,
        ))
        .with_children(|root| {
            root.spawn((
                Button,
                Hovered::default(),
                Node {
                    min_width: Val::Px(150.0),
                    min_height: Val::Px(48.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
                observe(
                    |_activate: On<Activate>, mut next: ResMut<NextState<LabScreen>>| {
                        next.set(LabScreen::Home);
                    },
                ),
            ))
            .with_children(|button| {
                button.spawn((
                    Text::new("Return to lab"),
                    TextFont {
                        font_size: FontSize::Px(17.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.88)),
                ));
            });
            root.spawn((
                Button,
                Hovered::default(),
                Node {
                    min_width: Val::Px(150.0),
                    min_height: Val::Px(48.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
                observe(
                    |_activate: On<Activate>, mut next: ResMut<NextState<LabScreen>>| {
                        next.set(LabScreen::Restarting);
                    },
                ),
            ))
            .with_children(|button| {
                button.spawn((
                    Text::new("Restart experiment"),
                    TextFont {
                        font_size: FontSize::Px(17.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.88)),
                ));
            });
        });
    info!("Entered lab experiment screen: {:?}", screen.get());
}

fn update_button_appearance(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, pressed, mut color) in &mut buttons {
        *color = match (hovered.get(), pressed) {
            (_, true) => BackgroundColor(Color::srgb(0.22, 0.25, 0.29)),
            (true, false) => BackgroundColor(Color::srgb(0.17, 0.2, 0.24)),
            (false, false) => BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
        };
    }
}

fn handle_escape(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<State<LabScreen>>,
    mut next: ResMut<NextState<LabScreen>>,
) {
    if *screen.get() != LabScreen::Home
        && (keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Backspace))
    {
        next.set(LabScreen::Home);
    }
}

fn cleanup_ui(mut commands: Commands, entities: Query<Entity, With<LabUiEntity>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

fn cleanup_experiment(
    mut commands: Commands,
    experiment_entities: Query<Entity, With<ExperimentEntity>>,
    ui_entities: Query<Entity, With<LabUiEntity>>,
) {
    for entity in &experiment_entities {
        commands.entity(entity).despawn();
    }
    for entity in &ui_entities {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn experiment_ui_camera_preserves_the_scene_rendered_below_it() {
        let camera = experiment_overlay_camera();

        assert_eq!(camera.order, 1);
        assert!(matches!(camera.clear_color, ClearColorConfig::None));
    }

    #[test]
    fn experiment_selection_round_trips_through_stable_keys() {
        assert_eq!(
            parse_experiment_key(experiment_key(LabScreen::SpatialRenderer).unwrap()),
            Some(LabScreen::SpatialRenderer)
        );
        assert_eq!(
            parse_experiment_key(experiment_key(LabScreen::Physics).unwrap()),
            Some(LabScreen::Physics)
        );
    }

    #[test]
    fn non_experiment_screens_are_not_persisted() {
        assert_eq!(experiment_key(LabScreen::Home), None);
        assert_eq!(experiment_key(LabScreen::Restarting), None);
        assert_eq!(parse_experiment_key("unknown"), None);
    }
}
