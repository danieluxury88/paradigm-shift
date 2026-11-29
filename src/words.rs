//! The word-search minigame (`mode: Words(...)`): find the level's words in
//! a grid of letters. Touch the first and the last letter of a word, or drag
//! from one to the other; a mouse does the same.
//!
//! The grid is built from the words and a seed, separately for each
//! language, with a small deterministic generator: the same level always
//! shows the same grid, so a shared challenge is the same for everyone.
//! Early grids use forward horizontal, vertical and diagonal words. Later
//! authored challenges can enable all eight directions for a harder search.

use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use serde::Deserialize;

use crate::AppState;
use crate::campaign::Current;
use crate::i18n::{Fonts, Language, Tr, Ui, ui};
use crate::level::Mode;
use crate::minigame::{
    Feedback, MinigameRoot, RetryRound, RoundSummary, finish, mode_is, paragraph, spawn_frame,
    spawn_lost_panel,
};
use crate::player::LevelCompleted;

/// A word search as written in the level file.
#[derive(Debug, Clone, Deserialize)]
pub struct WordsData {
    /// Cells per side of the square grid.
    pub size: usize,
    pub words: Vec<Tr>,
    /// Picks the layout; change it to get another grid with the same words.
    pub seed: u64,
    /// Allow words to run left, up and along reverse diagonals.
    #[serde(default)]
    pub reversed: bool,
    /// Seconds to find every word, if the challenge is timed.
    #[serde(default)]
    pub time_limit: Option<f32>,
}

impl WordsData {
    #[cfg(test)]
    pub fn texts(&self) -> Vec<&Tr> {
        self.words.iter().collect()
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(5..=9).contains(&self.size) {
            return Err("a word search needs a size from 5 to 9".into());
        }
        for language in [Language::En, Language::De, Language::Es] {
            build(self, language).map_err(|e| format!("{language:?}: {e}"))?;
        }
        Ok(())
    }
}

/// A built grid: letters by row, and where each word lies.
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    pub letters: Vec<Vec<char>>,
    /// Per word, in the level's order: the cells it covers, first to last.
    pub placed: Vec<Vec<(usize, usize)>>,
    /// The words as shown in the grid: capitals without accents.
    pub words: Vec<String>,
}

/// Capital letters without accents, as a word appears in the grid:
/// "Lógica" becomes "LOGICA", "Maßstab" becomes "MASSSTAB".
pub fn normalize(word: &str) -> String {
    let mut out = String::new();
    for c in word.chars().filter(|c| c.is_alphabetic()) {
        match c.to_lowercase().next().unwrap_or(c) {
            'á' | 'à' | 'â' => out.push('A'),
            'é' | 'è' | 'ê' => out.push('E'),
            'í' | 'ì' | 'î' => out.push('I'),
            'ó' | 'ò' | 'ô' => out.push('O'),
            'ú' | 'ù' | 'û' => out.push('U'),
            'ä' => out.push_str("AE"),
            'ö' => out.push_str("OE"),
            'ü' => out.push_str("UE"),
            'ß' => out.push_str("SS"),
            'ñ' => out.push('N'),
            other => out.extend(other.to_uppercase()),
        }
    }
    out
}

/// A tiny deterministic random generator (xorshift): the same seed gives
/// the same grid on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// The first challenge uses these three forward directions.
const FORWARD_DIRECTIONS: [(isize, isize); 3] = [(1, 0), (0, 1), (1, 1)];
/// Advanced challenges also use reverse horizontal, vertical and diagonal paths.
const ALL_DIRECTIONS: [(isize, isize); 8] = [
    (1, 0),
    (0, 1),
    (1, 1),
    (-1, 0),
    (0, -1),
    (-1, -1),
    (1, -1),
    (-1, 1),
];

/// Builds the grid for one language. Fails when the words cannot fit.
pub fn build(data: &WordsData, language: Language) -> Result<Grid, String> {
    let size = data.size;
    let directions: &[(isize, isize)] = if data.reversed {
        &ALL_DIRECTIONS
    } else {
        &FORWARD_DIRECTIONS
    };
    let words: Vec<String> = data
        .words
        .iter()
        .map(|w| normalize(w.get(language)))
        .collect();
    if let Some(long) = words
        .iter()
        .find(|w| w.chars().count() > size || w.len() < 3)
    {
        return Err(format!("{long:?} does not fit a {size}×{size} grid"));
    }
    // Longest words first: they have the fewest places to go.
    let mut order: Vec<usize> = (0..words.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(words[i].len()));
    let language_salt = language as u64 * 7919;

    'attempt: for attempt in 0..200u64 {
        let mut rng = Rng(data.seed.wrapping_mul(2654435761) ^ (attempt + 1) ^ language_salt | 1);
        let mut letters = vec![vec![' '; size]; size];
        let mut placed = vec![Vec::new(); words.len()];
        for (placement_index, &index) in order.iter().enumerate() {
            let word: Vec<char> = words[index].chars().collect();
            let mut done = false;
            for _ in 0..300 {
                let (dx, dy) = if data.reversed && placement_index == 0 {
                    (-1, 1)
                } else {
                    directions[rng.below(directions.len())]
                };
                let (x, y) = (rng.below(size), rng.below(size));
                let cells: Vec<(usize, usize)> = (0..word.len() as isize)
                    .map(|k| (x as isize + dx * k, y as isize + dy * k))
                    .filter(|&(cx, cy)| {
                        cx >= 0 && cy >= 0 && cx < size as isize && cy < size as isize
                    })
                    .map(|(cx, cy)| (cx as usize, cy as usize))
                    .collect();
                if cells.len() != word.len() {
                    continue;
                }
                let fits = cells
                    .iter()
                    .zip(&word)
                    .all(|(&(cx, cy), &c)| letters[cy][cx] == ' ' || letters[cy][cx] == c);
                if fits {
                    for (&(cx, cy), &c) in cells.iter().zip(&word) {
                        letters[cy][cx] = c;
                    }
                    placed[index] = cells;
                    done = true;
                    break;
                }
            }
            if !done {
                continue 'attempt;
            }
        }
        // Fill the rest with letters from the words themselves, so the grid
        // looks like the language and no letter gives a word away.
        let pool: Vec<char> = words.iter().flat_map(|w| w.chars()).collect();
        for row in &mut letters {
            for cell in row.iter_mut().filter(|c| **c == ' ') {
                *cell = pool[rng.below(pool.len())];
            }
        }
        return Ok(Grid {
            letters,
            placed,
            words,
        });
    }
    Err("the words do not fit; try another seed".into())
}

/// The cells from `a` to `b` if they form a straight line in one of the
/// grid's directions (or the reverse), first to last.
pub fn line(a: (usize, usize), b: (usize, usize)) -> Option<Vec<(usize, usize)>> {
    let dx = b.0 as isize - a.0 as isize;
    let dy = b.1 as isize - a.1 as isize;
    let steps = dx.abs().max(dy.abs());
    if steps == 0 || !(dx == 0 || dy == 0 || dx.abs() == dy.abs()) {
        return None;
    }
    let (sx, sy) = (dx.signum(), dy.signum());
    Some(
        (0..=steps)
            .map(|k| {
                (
                    (a.0 as isize + sx * k) as usize,
                    (a.1 as isize + sy * k) as usize,
                )
            })
            .collect(),
    )
}

/// The round being played.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct WordsRound {
    pub grid: Option<Grid>,
    pub found: Vec<bool>,
    /// The first letter touched, while choosing the last one.
    pub anchor: Option<(usize, usize)>,
    /// The letter the selection reaches now (while dragging).
    pub end: Option<(usize, usize)>,
    /// A pointer is held down on the grid: entering a letter extends the
    /// selection to it.
    pub dragging: bool,
    pub elapsed: f32,
    pub lost: bool,
}

impl WordsRound {
    /// Checks a selection; returns the word found, if any.
    pub fn select(&mut self, a: (usize, usize), b: (usize, usize)) -> Option<usize> {
        let grid = self.grid.as_ref()?;
        let cells = line(a, b)?;
        let mut reversed = cells.clone();
        reversed.reverse();
        let index =
            grid.placed.iter().enumerate().position(|(i, placed)| {
                !self.found[i] && (*placed == cells || *placed == reversed)
            })?;
        self.found[index] = true;
        Some(index)
    }

    pub fn all_found(&self) -> bool {
        self.found.iter().all(|&f| f)
    }
}

/// A letter cell of the grid at (column, row).
#[derive(Component, Debug, Clone, Copy)]
struct LetterCell(usize, usize);

/// The grid's container, redrawn only when a word is found or the language
/// changes, so a drag in progress keeps its cells.
#[derive(Component)]
struct GridRoot;

#[derive(Component)]
struct ClockText;

pub struct WordsPlugin;

fn is_words(mode: &Mode) -> bool {
    matches!(mode, Mode::Words(_))
}

/// Something that ends a selection this frame: a word to check.
#[derive(Message, Debug, Clone, Copy)]
struct Selection((usize, usize), (usize, usize));

impl Plugin for WordsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WordsRound>()
            .add_message::<Selection>()
            .add_systems(OnEnter(AppState::Minigame), start.run_if(mode_is(is_words)))
            .add_systems(
                Update,
                (tick, play, redraw, paint, show_clock)
                    .chain()
                    // A finished round is recorded in the same frame,
                    // before the state changes to the card.
                    .before(crate::campaign::record_completion)
                    .run_if(in_state(AppState::Minigame))
                    .run_if(crate::pause::not_paused)
                    // Each system checks the mode itself: a level change
                    // (the dev keys) inside the chain must not reach the rest.
                    .distributive_run_if(mode_is(is_words)),
            )
            .add_systems(
                PreUpdate,
                read_pointer
                    .after(bevy::input::InputSystems)
                    .run_if(in_state(AppState::Minigame))
                    .run_if(crate::pause::not_paused)
                    .run_if(mode_is(is_words)),
            );
    }
}

fn data<'a>(current: &'a Current) -> &'a WordsData {
    match &current.level().data.mode {
        Mode::Words(data) => data,
        _ => unreachable!("run only in word-search levels"),
    }
}

fn start(current: Current, language: Res<Language>, mut round: ResMut<WordsRound>) {
    let data = data(&current);
    let grid = build(data, *language).expect("validated at startup");
    *round = WordsRound {
        found: vec![false; grid.words.len()],
        grid: Some(grid),
        ..default()
    };
}

/// One frame of the pointer over the grid: whether it went down, is held
/// or came up, and the letter under it, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointerFrame {
    pub pressed: bool,
    pub held: bool,
    pub released: bool,
    pub cell: Option<(usize, usize)>,
}

impl WordsRound {
    /// Applies one frame of pointer input; returns a selection to check.
    /// A press starts a selection; dragging extends it; lifting the pointer
    /// on another letter ends it. Lifting it where it started leaves the
    /// first letter waiting, and a press on another letter then ends the
    /// selection: two taps work as well as a drag.
    pub fn pointer(&mut self, frame: PointerFrame) -> Option<((usize, usize), (usize, usize))> {
        if frame.pressed {
            let cell = frame.cell?;
            match self.anchor {
                Some(anchor) if anchor != cell && !self.dragging => {
                    self.anchor = None;
                    self.end = None;
                    return Some((anchor, cell));
                }
                _ => {
                    self.anchor = Some(cell);
                    self.end = Some(cell);
                    self.dragging = true;
                }
            }
        } else if frame.held && self.dragging {
            if let Some(cell) = frame.cell {
                self.end = Some(cell);
            }
        } else if frame.released && self.dragging {
            self.dragging = false;
            if let Some(cell) = frame.cell {
                self.end = Some(cell);
            }
            if let (Some(anchor), Some(end)) = (self.anchor, self.end)
                && anchor != end
            {
                self.anchor = None;
                self.end = None;
                return Some((anchor, end));
            }
        }
        None
    }
}

/// Reads the mouse or a finger each frame and finds the letter under it
/// with the UI's own geometry. A press and a release can arrive in the same
/// frame (a quick tap, or a slow frame), so they are applied in order: press,
/// hold, release. Reading raw input, instead of relying on the order of
/// picking events, behaves the same at any frame rate.
fn read_pointer(
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cells: Query<(&LetterCell, &ComputedNode, &UiGlobalTransform)>,
    mut round: ResMut<WordsRound>,
    mut selection: MessageWriter<Selection>,
) {
    let cell_at = |position: Vec2| {
        cells.iter().find_map(|(cell, node, transform)| {
            // Logical pointer position to the UI's physical pixels.
            let physical = position / node.inverse_scale_factor();
            node.contains_point(*transform, physical)
                .then_some((cell.0, cell.1))
        })
    };
    let mut frames = Vec::new();
    for touch in touches.iter_just_pressed() {
        frames.push(PointerFrame {
            pressed: true,
            cell: cell_at(touch.position()),
            ..default()
        });
    }
    if let Some(touch) = touches.iter().next() {
        frames.push(PointerFrame {
            held: true,
            cell: cell_at(touch.position()),
            ..default()
        });
    }
    for touch in touches.iter_just_released() {
        frames.push(PointerFrame {
            released: true,
            cell: cell_at(touch.position()),
            ..default()
        });
    }
    if frames.is_empty() {
        let cursor = windows.single().ok().and_then(Window::cursor_position);
        let cell = cursor.and_then(cell_at);
        if mouse.just_pressed(MouseButton::Left) {
            frames.push(PointerFrame {
                pressed: true,
                cell,
                ..default()
            });
        }
        if mouse.pressed(MouseButton::Left) {
            frames.push(PointerFrame {
                held: true,
                cell,
                ..default()
            });
        }
        if mouse.just_released(MouseButton::Left) {
            frames.push(PointerFrame {
                released: true,
                cell,
                ..default()
            });
        }
    }
    for frame in frames {
        if let Some((a, b)) = round.pointer(frame) {
            selection.write(Selection(a, b));
        }
    }
}

fn tick(time: Res<Time>, current: Current, mut round: ResMut<WordsRound>) {
    if round.lost {
        return;
    }
    round.elapsed += time.delta_secs();
    if let Some(limit) = data(&current).time_limit
        && round.elapsed > limit
    {
        round.lost = true;
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut selections: MessageReader<Selection>,
    mut retry: MessageReader<RetryRound>,
    current: Current,
    language: Res<Language>,
    mut round: ResMut<WordsRound>,
    mut feedback: MessageWriter<Feedback>,
    mut summary: ResMut<RoundSummary>,
    mut completed: MessageWriter<LevelCompleted>,
    mut next: ResMut<NextState<AppState>>,
) {
    if retry.read().count() > 0 {
        let grid = build(data(&current), *language).expect("validated at startup");
        *round = WordsRound {
            found: vec![false; grid.words.len()],
            grid: Some(grid),
            ..default()
        };
        return;
    }
    let Some(&Selection(a, b)) = selections.read().last() else {
        return;
    };
    if round.lost {
        return;
    }
    if round.select(a, b).is_some() {
        feedback.write(Feedback::Right);
        if round.all_found() {
            let line = format!(
                "{}: {} · {:.0} s",
                ui(*language, Ui::WordsFound),
                round.found.len(),
                round.elapsed
            );
            finish(vec![line], &mut summary, &mut completed, &mut next);
        }
    } else {
        feedback.write(Feedback::Wrong);
    }
}

/// Redraws the screen when a word is found, the round restarts or the
/// language changes (a new language builds that language's grid).
#[allow(clippy::too_many_arguments)]
fn redraw(
    mut commands: Commands,
    roots: Query<Entity, With<MinigameRoot>>,
    mut round: ResMut<WordsRound>,
    language: Res<Language>,
    current: Current,
    fonts: Res<Fonts>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut last: Local<(Vec<bool>, bool, Option<Language>)>,
) {
    let lang = *language;
    let state = (round.found.clone(), round.lost, Some(lang));
    if !roots.is_empty() && *last == state {
        return;
    }
    if last.2.is_some_and(|previous| previous != lang) {
        // Another language has other words: start its grid afresh.
        let grid = build(data(&current), lang).expect("validated at startup");
        round.found = vec![false; grid.words.len()];
        round.grid = Some(grid);
    }
    *last = (round.found.clone(), round.lost, Some(lang));
    for root in &roots {
        commands.entity(root).despawn();
    }
    let body = spawn_frame(&mut commands, &current, lang, &fonts);
    if round.lost {
        spawn_lost_panel(&mut commands, body, ui(lang, Ui::OutOfTime), lang, &fonts);
        return;
    }
    let Some(grid) = round.grid.clone() else {
        return;
    };
    let width = windows.single().map(Window::width).unwrap_or(800.0);
    let cell = ((width - 32.0) / grid.letters.len() as f32 - 4.0).clamp(28.0, 46.0);
    let soft = Color::srgb(0.72, 0.74, 0.70);

    commands.entity(body).with_children(|body| {
        if data(&current).time_limit.is_some() {
            body.spawn((paragraph("", 16.0, soft), ClockText));
        }
        body.spawn((
            GridRoot,
            Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::px(grid.letters.len() as u16, cell),
                column_gap: Val::Px(4.0),
                row_gap: Val::Px(4.0),
                ..default()
            },
        ))
        // A drag across letters selects a word instead of scrolling the screen.
        .observe(|mut drag: On<bevy::picking::events::PointerDrag>| drag.propagate(false))
        .with_children(|cells| {
            for (row, letters) in grid.letters.iter().enumerate() {
                for (col, letter) in letters.iter().enumerate() {
                    cells
                        .spawn((
                            LetterCell(col, row),
                            Node {
                                width: Val::Px(cell),
                                height: Val::Px(cell),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.14, 0.16, 0.19)),
                        ))
                        .with_child((
                            Text::new(letter.to_string()),
                            TextFont {
                                font: fonts.bold.clone().into(),
                                font_size: FontSize::Px(cell * 0.55),
                                ..default()
                            },
                            // Taps land on the cell, not on its letter.
                            Pickable::IGNORE,
                        ));
                }
            }
        });
        // The words to find, struck through once found.
        body.spawn(crate::ui_kit::button_row())
            .with_children(|row| {
                for (index, word) in grid.words.iter().enumerate() {
                    let found = round.found[index];
                    row.spawn((
                        Text::new(if found {
                            format!("• {word}")
                        } else {
                            word.clone()
                        }),
                        TextFont {
                            font: fonts.bold.clone().into(),
                            font_size: FontSize::Px(17.0),
                            ..default()
                        },
                        TextColor(if found {
                            Color::srgb(0.45, 0.80, 0.70)
                        } else {
                            Color::WHITE
                        }),
                    ));
                }
            });
        body.spawn(paragraph(ui(lang, Ui::WordsHowTo), 15.0, soft));
    });
}

/// Colours the cells: found words, and the selection being made.
fn paint(round: Res<WordsRound>, mut cells: Query<(&LetterCell, &mut BackgroundColor)>) {
    let Some(grid) = &round.grid else {
        return;
    };
    let selecting: Vec<(usize, usize)> = match (round.anchor, round.end) {
        (Some(a), Some(b)) => line(a, b).unwrap_or_else(|| vec![a]),
        (Some(a), None) => vec![a],
        _ => Vec::new(),
    };
    for (cell, mut background) in &mut cells {
        let at = (cell.0, cell.1);
        let found = grid
            .placed
            .iter()
            .zip(&round.found)
            .any(|(placed, &found)| found && placed.contains(&at));
        background.0 = if selecting.contains(&at) {
            Color::srgb(0.95, 0.55, 0.25)
        } else if found {
            Color::srgb(0.16, 0.48, 0.52)
        } else {
            Color::srgb(0.14, 0.16, 0.19)
        };
    }
}

fn show_clock(
    round: Res<WordsRound>,
    current: Current,
    language: Res<Language>,
    mut text: Query<&mut Text, With<ClockText>>,
) {
    let Some(limit) = data(&current).time_limit else {
        return;
    };
    for mut text in &mut text {
        let left = (limit - round.elapsed).max(0.0);
        text.0 = format!("{}: {:.0} s", ui(*language, Ui::TimeLeft), left.ceil());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr(en: &str, de: &str, es: &str) -> Tr {
        Tr {
            en: en.into(),
            de: de.into(),
            es: es.into(),
        }
    }

    fn data() -> WordsData {
        WordsData {
            size: 8,
            words: vec![
                tr("map", "Karte", "mapa"),
                tr("land", "Gebiet", "terreno"),
                tr("scale", "Maßstab", "escala"),
            ],
            seed: 3,
            time_limit: None,
            reversed: false,
        }
    }

    #[test]
    fn words_are_written_in_capitals_without_accents() {
        assert_eq!(normalize("Lógica"), "LOGICA");
        assert_eq!(normalize("Maßstab"), "MASSSTAB");
        assert_eq!(normalize("Brücke"), "BRUECKE");
        assert_eq!(normalize("año"), "ANO");
    }

    #[test]
    fn the_same_seed_builds_the_same_grid() {
        let data = data();
        assert_eq!(build(&data, Language::Es), build(&data, Language::Es));
    }

    #[test]
    fn every_word_can_be_read_where_it_was_placed() {
        let data = data();
        for language in [Language::En, Language::De, Language::Es] {
            let grid = build(&data, language).unwrap();
            for (word, cells) in grid.words.iter().zip(&grid.placed) {
                let read: String = cells.iter().map(|&(x, y)| grid.letters[y][x]).collect();
                assert_eq!(&read, word);
            }
        }
    }

    fn frame(pressed: bool, held: bool, released: bool, cell: (usize, usize)) -> PointerFrame {
        PointerFrame {
            pressed,
            held,
            released,
            cell: Some(cell),
        }
    }

    #[test]
    fn a_drag_selects_from_the_press_to_the_release() {
        let mut round = WordsRound::default();
        assert_eq!(round.pointer(frame(true, false, false, (0, 0))), None);
        assert_eq!(round.pointer(frame(false, true, false, (1, 0))), None);
        assert_eq!(
            round.pointer(frame(false, false, true, (3, 0))),
            Some(((0, 0), (3, 0)))
        );
        assert_eq!(round.anchor, None);
    }

    #[test]
    fn two_taps_select_from_the_first_to_the_second() {
        let mut round = WordsRound::default();
        round.pointer(frame(true, false, false, (2, 2)));
        assert_eq!(round.pointer(frame(false, false, true, (2, 2))), None);
        assert_eq!(round.anchor, Some((2, 2)), "the first letter waits");
        assert_eq!(
            round.pointer(frame(true, false, false, (2, 6))),
            Some(((2, 2), (2, 6)))
        );
    }

    #[test]
    fn selecting_a_word_in_either_direction_finds_it_once() {
        let grid = build(&data(), Language::En).unwrap();
        let cells = grid.placed[0].clone();
        let mut round = WordsRound {
            found: vec![false; 3],
            grid: Some(grid),
            ..default()
        };
        let (first, last) = (cells[0], *cells.last().unwrap());
        assert_eq!(round.select(last, first), Some(0));
        assert_eq!(round.select(first, last), None, "already found");
        assert_eq!(round.select((0, 0), (2, 1)), None, "not a straight line");
    }
}
