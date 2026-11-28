//! Shared touch-friendly widgets. Every screen that offers a choice shows it
//! as a large button, so a phone needs no keyboard; the keys stay available.
//!
//! A screen spawns `big_button(...)` with its own marker component and
//! reacts with an observer on `Activate` filtered by that marker. Painting
//! the pressed state is done once, here, for every button.

use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy_ui_widgets::{ActivateOnPress, Button};

use crate::i18n::Fonts;

const IDLE: Color = Color::srgb(0.16, 0.48, 0.52);
const PRESSED: Color = Color::srgb(0.20, 0.58, 0.62);
const QUIET_IDLE: Color = Color::srgba(0.30, 0.34, 0.38, 0.55);
const QUIET_PRESSED: Color = Color::srgba(0.40, 0.46, 0.50, 0.75);

/// How prominent a button is: the main action of a screen, or a secondary one.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Main,
    Quiet,
}

/// A large button: at least 60 px tall for a thumb, label in bold.
pub fn big_button(label: impl Into<String>, fonts: &Fonts, marker: impl Bundle) -> impl Bundle {
    button(label, fonts, marker, Weight::Main)
}

/// A secondary button: same size for a thumb, quieter colour.
pub fn quiet_button(label: impl Into<String>, fonts: &Fonts, marker: impl Bundle) -> impl Bundle {
    button(label, fonts, marker, Weight::Quiet)
}

fn button(
    label: impl Into<String>,
    fonts: &Fonts,
    marker: impl Bundle,
    weight: Weight,
) -> impl Bundle {
    (
        Button,
        ActivateOnPress,
        weight,
        marker,
        Node {
            min_width: Val::Px(150.0),
            min_height: Val::Px(56.0),
            padding: UiRect::axes(Val::Px(20.0), Val::Px(8.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(14.0)),
            ..default()
        },
        BackgroundColor(match weight {
            Weight::Main => IDLE,
            Weight::Quiet => QUIET_IDLE,
        }),
        children![(
            Text::new(label),
            TextFont {
                font: fonts.bold.clone().into(),
                font_size: FontSize::Px(20.0),
                ..default()
            },
            TextLayout::justify(Justify::Center),
            TextColor(Color::srgb(0.98, 0.98, 0.95)),
        )],
    )
}

/// A row of buttons that wraps on a narrow phone screen.
pub fn button_row() -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::Center,
        column_gap: Val::Px(12.0),
        row_gap: Val::Px(10.0),
        ..default()
    }
}

pub struct UiKitPlugin;

impl Plugin for UiKitPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, paint_buttons);
    }
}

fn paint_buttons(mut buttons: Query<(&Weight, Has<Pressed>, &mut BackgroundColor)>) {
    for (weight, pressed, mut background) in &mut buttons {
        background.0 = match (weight, pressed) {
            (Weight::Main, false) => IDLE,
            (Weight::Main, true) => PRESSED,
            (Weight::Quiet, false) => QUIET_IDLE,
            (Weight::Quiet, true) => QUIET_PRESSED,
        };
    }
}
