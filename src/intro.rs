//! The presentation: four short slides that tell the premise before the
//! first level. A new game shows it on the way to level 1; the title's
//! "intro" button shows it again and returns to the title.
//!
//! Above the text, a strip of tiles shows the idea itself: the same row seen
//! through the two lenses, alternating every second and a half, so the
//! player has seen a shift before pressing SHIFT.
//!
//! ENTER, SPACE or the button go to the next slide; ESC or "skip" end it.

use bevy::prelude::*;
use bevy_ui_widgets::Activate;

use crate::AppState;
use crate::campaign::{Campaign, Progress};
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::lens::Lens;
use crate::ui_kit::{big_button, button_row, quiet_button};

const SLIDES: [Ui; 4] = [Ui::Intro1, Ui::Intro2, Ui::Intro3, Ui::Intro4];

/// Which tiles of the strip are solid in each lens: the ends are shared,
/// the middle belongs to one lens or the other.
const STRIP: [(bool, bool); 10] = [
    (true, true),
    (true, false),
    (true, false),
    (false, true),
    (false, true),
    (true, false),
    (true, false),
    (false, true),
    (false, true),
    (true, true),
];

/// Seconds each lens is shown in the strip.
const LENS_SECONDS: f32 = 1.5;

/// The slide being read, and where the presentation leads when it ends.
#[derive(Resource, Debug, Default)]
pub struct IntroView {
    pub slide: usize,
    /// True when it was opened from the title's button: it goes back there
    /// instead of starting the level.
    pub from_title: bool,
}

#[derive(Component)]
struct IntroRoot;

#[derive(Component)]
struct StripTile(usize);

#[derive(Component)]
struct NextSlideButton;

#[derive(Component)]
struct SkipButton;

/// The title's button that replays the presentation.
#[derive(Component)]
pub struct OpenIntroButton;

pub struct IntroPlugin;

impl Plugin for IntroPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<IntroView>()
            .add_systems(OnEnter(AppState::Intro), spawn)
            .add_systems(
                Update,
                (keys, rebuild, animate_strip)
                    .chain()
                    .run_if(in_state(AppState::Intro)),
            )
            .add_observer(intro_buttons);
    }
}

/// Starts the presentation. `from_title` says where it returns.
pub fn open(view: &mut IntroView, from_title: bool, next: &mut NextState<AppState>) {
    *view = IntroView {
        slide: 0,
        from_title,
    };
    next.set(AppState::Intro);
}

/// The next slide, or the end of the presentation after the last one.
fn advance(
    view: &mut IntroView,
    campaign: &Campaign,
    progress: &Progress,
    next: &mut NextState<AppState>,
) {
    if view.slide + 1 < SLIDES.len() {
        view.slide += 1;
    } else {
        end(view, campaign, progress, next);
    }
}

fn end(view: &IntroView, campaign: &Campaign, progress: &Progress, next: &mut NextState<AppState>) {
    next.set(if view.from_title {
        AppState::Title
    } else {
        progress.level_entry(campaign)
    });
}

fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    campaign: Res<Campaign>,
    progress: Res<Progress>,
    mut view: ResMut<IntroView>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) {
        advance(&mut view, &campaign, &progress, &mut next);
    } else if keys.just_pressed(KeyCode::Escape) {
        end(&view, &campaign, &progress, &mut next);
    }
}

#[allow(clippy::too_many_arguments)]
fn intro_buttons(
    activate: On<Activate>,
    next_button: Query<(), With<NextSlideButton>>,
    skip: Query<(), With<SkipButton>>,
    opener: Query<(), With<OpenIntroButton>>,
    campaign: Res<Campaign>,
    progress: Res<Progress>,
    mut view: ResMut<IntroView>,
    mut next: ResMut<NextState<AppState>>,
) {
    let entity = activate.entity;
    if next_button.get(entity).is_ok() {
        advance(&mut view, &campaign, &progress, &mut next);
    } else if skip.get(entity).is_ok() {
        end(&view, &campaign, &progress, &mut next);
    } else if opener.get(entity).is_ok() {
        open(&mut view, true, &mut next);
    }
}

fn rebuild(
    mut commands: Commands,
    view: Res<IntroView>,
    language: Res<Language>,
    roots: Query<Entity, With<IntroRoot>>,
    fonts: Res<Fonts>,
) {
    if !(view.is_changed() || language.is_changed()) || roots.is_empty() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    spawn(commands, view, language, fonts);
}

fn spawn(mut commands: Commands, view: Res<IntroView>, language: Res<Language>, fonts: Res<Fonts>) {
    let lang = *language;
    let size = crate::hud::text_size;
    let last = view.slide + 1 == SLIDES.len();
    let next_label = if last && !view.from_title {
        ui(lang, Ui::Start)
    } else if last {
        ui(lang, Ui::Back)
    } else {
        ui(lang, Ui::NextSlide)
    };
    commands
        .spawn((
            IntroRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(16.0)),
                row_gap: Val::Px(24.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.07, 0.08, 0.10)),
            DespawnOnExit(AppState::Intro),
        ))
        .with_children(|root| {
            // The strip: two lenses of the same row.
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(3.0),
                ..default()
            })
            .with_children(|strip| {
                for index in 0..STRIP.len() {
                    strip.spawn((
                        StripTile(index),
                        Node {
                            width: Val::Px(26.0),
                            height: Val::Px(26.0),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                    ));
                }
            });
            root.spawn((
                Text::new(ui(lang, SLIDES[view.slide])),
                Node {
                    max_width: Val::Px(620.0),
                    ..default()
                },
                TextFont {
                    font: fonts.bold.clone().into(),
                    ..size(22.0)
                },
                TextLayout::justify(Justify::Center),
            ));
            // Progress dots: which slide of how many.
            let dots = (0..SLIDES.len())
                .map(|i| if i == view.slide { "•" } else { "·" })
                .collect::<Vec<_>>()
                .join(" ");
            root.spawn((
                Text::new(dots),
                size(28.0),
                TextColor(Color::srgb(0.72, 0.74, 0.70)),
            ));
            root.spawn(button_row()).with_children(|row| {
                if !last {
                    row.spawn(quiet_button(ui(lang, Ui::Skip), &fonts, SkipButton));
                }
                row.spawn(big_button(
                    format!("{next_label} ›"),
                    &fonts,
                    NextSlideButton,
                ));
            });
        });
}

/// Colours the strip with the lens being shown: solid tiles take the lens
/// colour, the rest stay as faint outlines of empty space.
fn animate_strip(time: Res<Time>, mut tiles: Query<(&StripTile, &mut BackgroundColor)>) {
    let lens = if ((time.elapsed_secs() / LENS_SECONDS) as u32).is_multiple_of(2) {
        Lens::First
    } else {
        Lens::Second
    };
    for (tile, mut background) in &mut tiles {
        let (first, second) = STRIP[tile.0];
        let solid = match lens {
            Lens::First => first,
            Lens::Second => second,
        };
        background.0 = if solid {
            lens.color()
        } else {
            Color::srgba(0.72, 0.74, 0.70, 0.10)
        };
    }
}
