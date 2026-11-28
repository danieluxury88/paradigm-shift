//! Platform controls: keyboard and UI buttons produce the same player actions.

use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy_ui_widgets::{Activate, ActivateOnPress, Button};

use crate::AppState;
use crate::i18n::{Fonts, Language, Ui, ui};

/// Device-independent platform actions for the current frame.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PlatformActions {
    /// -1 left, 0 none, 1 right.
    pub direction: i8,
    /// Jump was pressed this frame.
    pub jump_just_pressed: bool,
    /// Shift was pressed this frame.
    pub shift_just_pressed: bool,
}

/// The input collection point that gameplay systems run after.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlatformInputSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlatformAction {
    Left,
    Right,
    Jump,
    Shift,
}

#[derive(Component)]
struct ActionButton(PlatformAction);

#[derive(Component)]
struct ActionButtonLabel(PlatformAction);

#[derive(Message)]
struct ActionTapped(PlatformAction);

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlatformActions>()
            .add_message::<ActionTapped>()
            .add_observer(forward_action_tap)
            .configure_sets(Update, PlatformInputSet.run_if(in_state(AppState::Playing)))
            .add_systems(OnEnter(AppState::Playing), (spawn_controls, reset_actions))
            .add_systems(Update, collect_actions.in_set(PlatformInputSet))
            .add_systems(
                Update,
                (paint_controls, update_control_labels).run_if(in_state(AppState::Playing)),
            );
    }
}

fn spawn_controls(mut commands: Commands, language: Res<Language>, fonts: Res<Fonts>) {
    let language = *language;
    let controls = [
        (PlatformAction::Left, Ui::LeftControl, true, 16.0, false),
        (PlatformAction::Right, Ui::RightControl, true, 88.0, false),
        (PlatformAction::Jump, Ui::JumpControl, false, 88.0, true),
        (PlatformAction::Shift, Ui::ShiftControl, false, 16.0, true),
    ];

    for (action, label, left_side, offset, activate_on_press) in controls {
        let mut node = Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(56.0),
            width: Val::Px(64.0),
            height: Val::Px(64.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(14.0)),
            ..default()
        };
        if left_side {
            node.left = Val::Px(offset);
        } else {
            node.right = Val::Px(offset);
        }

        let mut entity = commands.spawn((
            Button,
            ActionButton(action),
            ActionButtonLabel(action),
            node,
            BackgroundColor(Color::srgba(0.08, 0.11, 0.14, 0.78)),
            Text::new(ui(language, label)),
            TextFont {
                font: fonts.bold.clone().into(),
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(Color::srgb(0.96, 0.97, 0.95)),
            DespawnOnExit(AppState::Playing),
        ));
        if activate_on_press {
            entity.insert(ActivateOnPress);
        }
    }
}

fn reset_actions(mut actions: ResMut<PlatformActions>) {
    *actions = PlatformActions::default();
}

fn forward_action_tap(
    activate: On<Activate>,
    buttons: Query<&ActionButton>,
    mut tapped: MessageWriter<ActionTapped>,
) {
    if let Ok(button) = buttons.get(activate.entity) {
        if matches!(button.0, PlatformAction::Jump | PlatformAction::Shift) {
            tapped.write(ActionTapped(button.0));
        }
    }
}

fn collect_actions(
    keys: Res<ButtonInput<KeyCode>>,
    held_buttons: Query<(&ActionButton, Has<Pressed>)>,
    mut tapped: MessageReader<ActionTapped>,
    mut actions: ResMut<PlatformActions>,
) {
    let left = keys.any_pressed([KeyCode::ArrowLeft, KeyCode::KeyA])
        || held_buttons
            .iter()
            .any(|(button, pressed)| pressed && button.0 == PlatformAction::Left);
    let right = keys.any_pressed([KeyCode::ArrowRight, KeyCode::KeyD])
        || held_buttons
            .iter()
            .any(|(button, pressed)| pressed && button.0 == PlatformAction::Right);

    actions.direction = match (left, right) {
        (true, false) => -1,
        (false, true) => 1,
        _ => 0,
    };
    let mut jump_tapped = false;
    let mut shift_tapped = false;
    for action in tapped.read() {
        jump_tapped |= action.0 == PlatformAction::Jump;
        shift_tapped |= action.0 == PlatformAction::Shift;
    }
    actions.jump_just_pressed =
        jump_tapped || keys.any_just_pressed([KeyCode::Space, KeyCode::ArrowUp, KeyCode::KeyW]);
    actions.shift_just_pressed =
        shift_tapped || keys.any_just_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
}

fn paint_controls(mut controls: Query<(&ActionButton, Has<Pressed>, &mut BackgroundColor)>) {
    for (button, pressed, mut background) in &mut controls {
        background.0 = if pressed {
            Color::srgb(0.20, 0.55, 0.60)
        } else if button.0 == PlatformAction::Shift {
            Color::srgba(0.08, 0.11, 0.14, 0.62)
        } else {
            Color::srgba(0.08, 0.11, 0.14, 0.78)
        };
    }
}

fn update_control_labels(
    language: Res<Language>,
    mut labels: Query<(&ActionButtonLabel, &mut Text)>,
) {
    if !language.is_changed() || language.is_added() {
        return;
    }
    for (label, mut text) in &mut labels {
        let key = match label.0 {
            PlatformAction::Left => Ui::LeftControl,
            PlatformAction::Right => Ui::RightControl,
            PlatformAction::Jump => Ui::JumpControl,
            PlatformAction::Shift => Ui::ShiftControl,
        };
        text.0 = ui(*language, key).to_string();
    }
}
