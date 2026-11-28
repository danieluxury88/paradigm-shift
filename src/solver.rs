//! A level solver for the tests: a best-first search over the game's own
//! physics (`player::step`, `lens::try_shift`) that finds a sequence of
//! inputs reaching the goal. The simulation tests then replay that plan in
//! the real Bevy app, so "every level is solvable" is proven, not assumed.
//!
//! Straw is treated as empty ground: it collapses a quarter of a second after
//! the player lands on it, so a route must never depend on it.
//!
//! The search also models what the level's `rules` add: its physics, a
//! rising hazard and a time limit (states caught by the hazard or past the
//! limit are dropped), and optionally the Steelman's one charge.

use std::collections::{BinaryHeap, HashSet};

use bevy::prelude::*;

use crate::gadgets::steelman_target;
use crate::lens::{Lens, try_shift};
use crate::level::{Cell, LevelGrid, Rules};
use crate::player::{MoveInput, Physics, Player, step, touches_goal};

/// Frames each search action is held for. Shorter finds tighter routes but
/// searches more states.
pub const FRAMES_PER_ACTION: usize = 4;

/// One search action, held for `FRAMES_PER_ACTION` frames. Jump, SHIFT and
/// the Steelman act on the first of those frames only, like a key tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action {
    pub direction: i8,
    pub jump: bool,
    pub shift: bool,
    pub steel: bool,
}

/// What the solver may use: proving that a level *needs* SHIFT or the
/// Steelman means failing without it and succeeding with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub shift: bool,
    pub steel: bool,
}

/// A level as the game would play it: its map, the physics its rules give
/// and the frame time the replay will use.
#[derive(Clone)]
pub struct Problem {
    pub grid: LevelGrid,
    pub physics: Physics,
    /// For the time-based rules: the rising hazard and the time limit.
    pub rules: Rules,
    pub delta: f32,
}

/// The state the search explores: exactly what the game would have.
#[derive(Clone)]
pub struct State {
    pub position: Vec2,
    pub player: Player,
    pub lens: Lens,
    /// Which platform run the Steelman reinforced, as an index into the
    /// search's precomputed runs. One charge per level, so at most one.
    pub steel: Option<usize>,
    /// Seconds since the player (re)started, for the time-based rules.
    pub time: f32,
}

/// Coarse key for the visited set. Two states with the same key are treated
/// as equivalent; the plan itself always uses exact positions.
fn key(state: &State) -> (i32, i32, i32, bool, bool, Option<usize>) {
    (
        (state.position.x / 3.0).round() as i32,
        (state.position.y / 3.0).round() as i32,
        (state.player.velocity.y / 60.0).round() as i32,
        state.player.on_ground,
        state.lens == Lens::First,
        state.steel,
    )
}

/// The level's grid, and one copy per platform run the Steelman could
/// reinforce, so a state only stores which copy it is in.
struct Grids {
    plain: LevelGrid,
    /// Each lens-only platform run (first cell, all cells) and the grid with
    /// that run turned to steel.
    steeled: Vec<((usize, usize), LevelGrid)>,
}

impl Grids {
    fn new(grid: &LevelGrid, steel: bool) -> Grids {
        let mut steeled = Vec::new();
        if steel {
            for row in 0..grid.height {
                let mut col = 0;
                while col < grid.width {
                    let cell = grid.cells[row][col];
                    if !matches!(cell, Cell::LensOnly(_)) {
                        col += 1;
                        continue;
                    }
                    let first = col;
                    let mut copy = grid.clone();
                    while col < grid.width && grid.cells[row][col] == cell {
                        copy.cells[row][col] = Cell::Steel;
                        col += 1;
                    }
                    steeled.push(((first, row), copy));
                }
            }
        }
        Grids {
            plain: grid.clone(),
            steeled,
        }
    }

    fn get(&self, steel: Option<usize>) -> &LevelGrid {
        steel.map_or(&self.plain, |index| &self.steeled[index].1)
    }
}

/// Applies one action. Returns `None` when the player fell out of the map,
/// or the action changes nothing (a Steelman with no target).
/// Sets `reached` if the goal was touched on any of the frames.
fn apply(
    grids: &Grids,
    problem: &Problem,
    state: &State,
    action: Action,
    reached: &mut bool,
) -> Option<State> {
    let mut next = state.clone();
    if action.steel {
        if next.steel.is_some() {
            return None;
        }
        // The same target the game would pick, mapped to its run.
        let target = steelman_target(grids.get(None), next.position, next.lens);
        let first = *target.first()?;
        next.steel = grids.steeled.iter().position(|(start, _)| *start == first);
        next.steel?;
    }
    let grid = grids.get(next.steel);
    for frame in 0..FRAMES_PER_ACTION {
        let first = frame == 0;
        if first && action.shift {
            // A refused shift changes nothing, as in the game.
            if let Some(lens) = try_shift(grid, next.position, next.lens) {
                next.lens = lens;
            }
        }
        let input = MoveInput {
            direction: action.direction,
            jump: first && action.jump,
        };
        step(
            &mut next.position,
            &mut next.player,
            input,
            grid,
            next.lens,
            &problem.physics,
            problem.delta,
        );
        next.time += problem.delta;
        if next.position.y < grid.bottom() {
            return None;
        }
        let rules = &problem.rules;
        if rules
            .rising
            .is_some_and(|rising| rising.catches(grid, next.time, next.position))
            || rules.time_limit.is_some_and(|limit| next.time > limit)
        {
            return None;
        }
        if touches_goal(grid, next.position) {
            *reached = true;
            return Some(next);
        }
    }
    Some(next)
}

/// A visited state with the action that led to it, to rebuild the plan.
struct Visit {
    state: State,
    came_from: Option<(usize, Action)>,
    depth: usize,
}

struct Node {
    score: i64,
    index: usize,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.score == other.score
    }
}
impl Eq for Node {}
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Node {
    // `BinaryHeap` is a max-heap: a lower score must compare as greater.
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.score.cmp(&self.score)
    }
}

/// Finds a plan from `start` to the goal using what `options` allows, or
/// `None` if the search space is exhausted.
pub fn solve(problem: &Problem, start: State, options: Options) -> Option<Vec<Action>> {
    // A copy with straw removed: a route must not depend on straw.
    let mut grid = problem.grid.clone();
    for cell in grid.cells.iter_mut().flatten() {
        if *cell == Cell::Straw {
            *cell = Cell::Empty;
        }
    }
    let goal = grid.find(Cell::Goal).expect("validated at startup");
    let grids = Grids::new(&grid, options.steel);

    let mut actions = Vec::new();
    for direction in [1, 0, -1] {
        for jump in [false, true] {
            for shift in [false, options.shift] {
                let action = Action {
                    direction,
                    jump,
                    shift,
                    steel: false,
                };
                if !actions.contains(&action) {
                    actions.push(action);
                }
            }
        }
    }
    if options.steel {
        actions.push(Action {
            direction: 0,
            jump: false,
            shift: false,
            steel: true,
        });
    }

    // Visits are stored once; the heap holds indices into them.
    let mut states = vec![Visit {
        state: start.clone(),
        came_from: None,
        depth: 0,
    }];
    let mut visited = HashSet::new();
    visited.insert(key(&start));
    let mut heap = BinaryHeap::new();
    heap.push(Node { score: 0, index: 0 });

    while let Some(Node { index, .. }) = heap.pop() {
        let depth = states[index].depth;
        for &action in &actions {
            let mut reached = false;
            let Some(next) = apply(&grids, problem, &states[index].state, action, &mut reached)
            else {
                continue;
            };
            if reached {
                let mut plan = vec![action];
                let mut at = index;
                while let Some((parent, step)) = states[at].came_from {
                    plan.push(step);
                    at = parent;
                }
                plan.reverse();
                return Some(plan);
            }
            if !visited.insert(key(&next)) {
                continue;
            }
            // Greedy towards the goal, with a small cost per step so the
            // search does not wander forever.
            let distance = next.position.distance(goal);
            let score = (distance * 4.0) as i64 + depth as i64 * 8;
            states.push(Visit {
                state: next,
                came_from: Some((index, action)),
                depth: depth + 1,
            });
            heap.push(Node {
                score,
                index: states.len() - 1,
            });
        }
        if states.len() > 400_000 {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Options = Options {
        shift: true,
        steel: true,
    };

    fn problem(grid: LevelGrid) -> Problem {
        Problem {
            grid,
            physics: Physics::default(),
            rules: Rules::default(),
            delta: 1.0 / 60.0,
        }
    }

    fn start(grid: &LevelGrid) -> State {
        State {
            position: grid.find(Cell::Start).unwrap(),
            player: Player::default(),
            lens: Lens::First,
            steel: None,
            time: 0.0,
        }
    }

    #[test]
    fn solves_a_flat_walk() {
        let grid = LevelGrid::parse(&["P...G".to_string(), "#####".to_string()]).unwrap();
        let plan = solve(&problem(grid.clone()), start(&grid), ALL).expect("a plan");
        assert!(plan.iter().all(|a| a.direction >= 0));
    }

    #[test]
    fn reports_an_impossible_level() {
        // The goal sits behind a wall far taller than any jump.
        let mut map = vec!["......#..".to_string(); 8];
        map.push("P.....#.G".to_string());
        map.push("#########".to_string());
        let grid = LevelGrid::parse(&map).unwrap();
        assert!(solve(&problem(grid.clone()), start(&grid), ALL).is_none());
    }
}
