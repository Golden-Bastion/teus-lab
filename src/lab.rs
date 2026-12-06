//! Persistent application shell and experiment lifecycle for TEUS Lab.

use std::fs;
use std::path::PathBuf;

use bevy::prelude::*;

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
struct LabUiEntity;

#[derive(Component)]
struct ExperimentChoice(LabScreen);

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
            .add_systems(
                Update,
                (handle_home_buttons, handle_return_to_home, handle_escape),
            )
            .add_systems(OnExit(LabScreen::Home), cleanup_ui)
            .add_systems(OnEnter(LabScreen::SpatialRenderer), (remember_active, setup_navigation))
            .add_systems(OnEnter(LabScreen::Physics), (remember_active, setup_navigation))
            .add_systems(OnEnter(LabScreen::Restarting), restart_experiment)
            .add_systems(OnExit(LabScreen::SpatialRenderer), cleanup_experiment)
            .add_systems(OnExit(LabScreen::Physics), cleanup_experiment);
    }
}

fn selection_path() -> PathBuf {
    let root = std::env::var_os("TEUS_LAB_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    root.join(".teus-lab-last-experiment")
}

fn load_last_experiment(mut last: ResMut<LastExperiment>) {
    let Ok(value) = fs::read_to_string(selection_path()) else {
        return;
    };
    last.0 = match value.trim() {
        "spatial-renderer" => Some(LabScreen::SpatialRenderer),
        "physics" => Some(LabScreen::Physics),
        _ => None,
    };
}

fn save_last_experiment(screen: LabScreen, last: &mut LastExperiment) {
    let value = match screen {
        LabScreen::SpatialRenderer => "spatial-renderer",
        LabScreen::Physics => "physics",
        LabScreen::Home => return,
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
                    font_size: 38.0,
                    ..default()
                },
                TextColor(Color::srgb(0.88, 0.88, 0.86)),
                LabUiEntity,
            ));
            root.spawn((
                Text::new("Select an experiment"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.65, 0.67, 0.69)),
                LabUiEntity,
            ));
            let remembered = match last.0 {
                Some(LabScreen::SpatialRenderer) => "Last used: Spatial renderer",
                Some(LabScreen::Physics) => "Last used: Physics comparison",
                _ => "No previous experiment",
            };
            root.spawn((
                Text::new(remembered),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(Color::srgb(0.55, 0.58, 0.61)),
                LabUiEntity,
            ));
            spawn_choice(root, "Spatial renderer", LabScreen::SpatialRenderer);
            #[cfg(any(feature = "physics-avian", feature = "physics-rapier"))]
            spawn_choice(root, physics_label(), LabScreen::Physics);
            #[cfg(not(any(feature = "physics-avian", feature = "physics-rapier")))]
            root.spawn((
                Text::new("Physics comparison: build with physics-avian or physics-rapier"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.55, 0.58, 0.61)),
                LabUiEntity,
            ));
        });
}

fn spawn_choice(parent: &mut ChildSpawnerCommands, label: &str, screen: LabScreen) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(340.0),
                min_height: Val::Px(54.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
            ExperimentChoice(screen),
            LabUiEntity,
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font_size: 19.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.88)),
                LabUiEntity,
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

fn restart_experiment(
    active: Res<ActiveExperiment>,
    mut next: ResMut<NextState<LabScreen>>,
) {
    if let Some(screen) = active.0 {
        next.set(screen);
    } else {
        next.set(LabScreen::Home);
    }
}

fn setup_navigation(mut commands: Commands, screen: Res<State<LabScreen>>) {
    commands.spawn((Camera2d, Camera { order: 1, ..default() }, LabUiEntity));
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                top: Val::Px(16.0),
                ..default()
            },
            LabUiEntity,
        ))
        .with_children(|root| {
            root.spawn((
                Button,
                Node {
                    min_width: Val::Px(150.0),
                    min_height: Val::Px(48.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
                ExperimentChoice(LabScreen::Home),
                LabUiEntity,
            ))
            .with_children(|button| {
                button.spawn((
                    Text::new("Return to lab"),
                    TextFont {
                        font_size: 17.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.88)),
                    LabUiEntity,
                ));
            });
            root.spawn((
                Button,
                Node {
                    min_width: Val::Px(150.0),
                    min_height: Val::Px(48.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
                ExperimentChoice(LabScreen::Restarting),
                LabUiEntity,
            ))
            .with_children(|button| {
                button.spawn((
                    Text::new("Restart experiment"),
                    TextFont {
                        font_size: 17.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.88)),
                    LabUiEntity,
                ));
            });
        });
    info!("Entered lab experiment screen: {:?}", screen.get());
}

fn handle_home_buttons(
    mut interactions: Query<
        (&Interaction, &ExperimentChoice, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    mut next: ResMut<NextState<LabScreen>>,
    mut last: ResMut<LastExperiment>,
) {
    for (interaction, choice, mut color) in &mut interactions {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.22, 0.25, 0.29));
                if matches!(choice.0, LabScreen::SpatialRenderer | LabScreen::Physics) {
                    save_last_experiment(choice.0, &mut last);
                }
                next.set(choice.0);
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.17, 0.2, 0.24));
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.12, 0.14, 0.17));
            }
        }
    }
}

fn handle_return_to_home(
    interactions: Query<(&Interaction, &ExperimentChoice), (Changed<Interaction>, With<Button>)>,
    mut next: ResMut<NextState<LabScreen>>,
) {
    for (interaction, choice) in &interactions {
        if *interaction == Interaction::Pressed && choice.0 == LabScreen::Home {
            next.set(LabScreen::Home);
        }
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
