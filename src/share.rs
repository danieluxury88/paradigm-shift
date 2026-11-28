//! Sharing, on the concept card: a "share" button puts a short message
//! about the concept just collected on the clipboard and, where the browser
//! offers it (phones, mostly), opens the system's share sheet. The message
//! names the concept and the level, never the player's name or city.
//!
//! The game's public address is set at build time with the `SHARE_URL`
//! environment variable (`SHARE_URL=https://... make web`); without it the
//! message has no link. Sharing exists only in the web build.

use bevy::prelude::*;

use crate::campaign::Current;
use crate::card::{CardButtons, CardSlot};
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::ui_kit::quiet_button;

/// The address shared with the message, if the build was given one.
const SHARE_URL: Option<&str> = option_env!("SHARE_URL");

#[derive(Component)]
struct ShareButton;

pub struct SharePlugin;

impl Plugin for SharePlugin {
    fn build(&self, app: &mut App) {
        if cfg!(target_arch = "wasm32") {
            app.add_systems(Update, add_button.run_if(in_state(crate::AppState::Card)))
                .add_observer(share_on_button);
        }
    }
}

/// The message for the level on screen: the concept and where it was found.
pub fn message(current: &Current, language: Language) -> String {
    let level = &current.level().data;
    let mut text = format!(
        "{} «{}» · Paradigm Shift, {} · {}",
        ui(language, Ui::ShareText),
        level.card.term.get(language),
        level.title.get(language),
        ui(language, Ui::Tagline)
    );
    if let Some(url) = SHARE_URL {
        text.push(' ');
        text.push_str(url);
    }
    text
}

fn add_button(
    mut commands: Commands,
    rows: Query<Entity, Added<CardButtons>>,
    language: Res<Language>,
    fonts: Res<Fonts>,
) {
    if let Ok(row) = rows.single() {
        commands.entity(row).with_child(quiet_button(
            ui(*language, Ui::Share),
            &fonts,
            ShareButton,
        ));
    }
}

fn share_on_button(
    activate: On<bevy_ui_widgets::Activate>,
    buttons: Query<(), With<ShareButton>>,
    slots: Query<Entity, With<CardSlot>>,
    current: Current,
    language: Res<Language>,
    mut commands: Commands,
) {
    if buttons.get(activate.entity).is_err() {
        return;
    }
    let copied = share(&message(&current, *language));
    if copied && let Ok(slot) = slots.single() {
        commands.entity(slot).with_child((
            Text::new(ui(*language, Ui::ShareCopied)),
            crate::hud::text_size(15.0),
            TextColor(Color::srgb(0.45, 0.80, 0.70)),
        ));
    }
}

/// Copies the text and opens the share sheet where there is one. Returns
/// whether the clipboard was available.
#[cfg(target_arch = "wasm32")]
fn share(text: &str) -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let navigator = window.navigator();
    // Older or embedded browsers may lack either API: check before calling.
    let has = |name: &str| js_sys::Reflect::has(&navigator, &name.into()).unwrap_or(false);
    let copied = has("clipboard");
    if copied {
        let _ = navigator.clipboard().write_text(text);
    }
    if has("share") {
        let data = web_sys::ShareData::new();
        data.set_text(text);
        let _ = navigator.share_with_data(&data);
    }
    copied
}

#[cfg(not(target_arch = "wasm32"))]
fn share(_text: &str) -> bool {
    false
}
