//! Platform controls: keyboard and UI buttons produce the same player actions.

use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy_ui_widgets::{Activate, ActivateOnPress, Button};

use crate::AppState;
use crate::campaign::{Current, Feature};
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
    /// The gadget (Steelman) was used this frame.
    pub gadget_just_pressed: bool,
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
    Gadget,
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
            .configure_sets(
                Update,
                PlatformInputSet
                    .run_if(in_state(AppState::Playing))
                    .run_if(crate::pause::not_paused),
            )
            .add_systems(OnEnter(AppState::Playing), (spawn_controls, reset_actions))
            .add_systems(Update, collect_actions.in_set(PlatformInputSet))
            .add_systems(
                Update,
                (paint_controls, update_control_labels).run_if(in_state(AppState::Playing)),
            );
    }
}

fn spawn_controls(
    mut commands: Commands,
    language: Res<Language>,
    fonts: Res<Fonts>,
    current: Current,
) {
    let language = *language;
    let mut controls = vec![
        (PlatformAction::Left, true, 16.0, 56.0, false),
        (PlatformAction::Right, true, 88.0, 56.0, false),
        (PlatformAction::Jump, false, 88.0, 56.0, true),
        (PlatformAction::Shift, false, 16.0, 56.0, true),
    ];
    // The gadget button only exists once the gadget does; it sits above
    // SHIFT, within reach of the same thumb.
    if current
        .campaign
        .is_unlocked(Feature::Steelman, current.progress.level)
    {
        controls.push((PlatformAction::Gadget, false, 16.0, 128.0, true));
    }

    for (action, left_side, offset, bottom, activate_on_press) in controls {
        let label = label_of(action);
        let mut node = Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(bottom),
            width: Val::Px(64.0),
            height: Val::Px(64.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(14.0)),
            border: UiRect::all(Val::Px(1.5)),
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
            node,
            BackgroundColor(IDLE),
            BorderColor::all(Color::srgba(0.96, 0.97, 0.95, 0.35)),
            DespawnOnExit(AppState::Playing),
            // The label is a child so it centres in the button; taps on it
            // reach the button.
            children![(
                ActionButtonLabel(action),
                Text::new(ui(language, label)),
                TextFont {
                    font: fonts.bold.clone().into(),
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.97, 0.95)),
                Pickable::IGNORE,
            )],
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
    if let Ok(button) = buttons.get(activate.entity)
        && matches!(
            button.0,
            PlatformAction::Jump | PlatformAction::Shift | PlatformAction::Gadget
        )
    {
        tapped.write(ActionTapped(button.0));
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
    let mut gadget_tapped = false;
    for action in tapped.read() {
        jump_tapped |= action.0 == PlatformAction::Jump;
        shift_tapped |= action.0 == PlatformAction::Shift;
        gadget_tapped |= action.0 == PlatformAction::Gadget;
    }
    actions.jump_just_pressed =
        jump_tapped || keys.any_just_pressed([KeyCode::Space, KeyCode::ArrowUp, KeyCode::KeyW]);
    actions.shift_just_pressed =
        shift_tapped || keys.any_just_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    actions.gadget_just_pressed = gadget_tapped || keys.just_pressed(KeyCode::KeyE);
}

/// The resting colour of an on-screen control: visible over both lens
/// backgrounds without hiding the level behind it.
const IDLE: Color = Color::srgba(0.32, 0.36, 0.40, 0.55);

fn paint_controls(mut controls: Query<(&ActionButton, Has<Pressed>, &mut BackgroundColor)>) {
    for (button, pressed, mut background) in &mut controls {
        background.0 = if pressed {
            Color::srgb(0.20, 0.55, 0.60)
        } else if button.0 == PlatformAction::Gadget {
            Color::srgba(0.33, 0.45, 0.70, 0.70)
        } else {
            IDLE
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
        text.0 = ui(*language, label_of(label.0)).to_string();
    }
}

fn label_of(action: PlatformAction) -> Ui {
    match action {
        PlatformAction::Left => Ui::LeftControl,
        PlatformAction::Right => Ui::RightControl,
        PlatformAction::Jump => Ui::JumpControl,
        PlatformAction::Shift => Ui::ShiftControl,
        PlatformAction::Gadget => Ui::GadgetControl,
    }
}
