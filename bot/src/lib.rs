//! Your bot. The site calls [`choose`] whenever it has something to decide.
//!
//! It starts out looking one step ahead: it does what makes its town look best right now. [`worth`] says how good a town looks.
//! Change anything you like, but keep the `gila_bot::export!` line and the first line of `choose`: the site needs those.

use villages::*;

gila_bot::export!(choose);

/// What a pattern is worth when all its cubes are there, in points. With half of them it is worth a quarter of this.
const PLAN: f32 = 1.0;
/// What an empty square is worth, in points.
const ROOM: f32 = 1.5;

/// Decide what to do. Return one of `game.legal_actions()`.
///
/// * `game`: the game as you know it. Clone it to try things out.
/// * `me`: your seat. `game.towns[me]` is your town.
/// * `rng`: random numbers, if you want any.
pub fn choose(game: &State, me: usize, _rng: &mut Rng) -> Action {
    let legal = game.legal_actions();
    match game.phase {
        // Of the two monuments, the one that needs fewer cubes.
        Phase::Keep => best(&legal, |action| match action {
            Action::Keep(Some(card)) => -(card.placements()[0].squares.count_ones() as f32),
            _ => f32::NEG_INFINITY,
        }),
        // The resource that I can place best.
        Phase::Name => best(&legal, |action| {
            let next = after(game, action);
            let places = next.legal_actions().into_iter().map(|place| worth(&after(&next, place), me));
            places.fold(f32::NEG_INFINITY, f32::max)
        }),
        _ => best(&legal, |action| worth(&after(game, action), me)),
    }
}

/// The action with the highest value.
fn best(legal: &[Action], value: impl Fn(Action) -> f32) -> Action {
    let values = legal.iter().map(|&action| (action, value(action)));
    values.reduce(|best, next| if next.1 > best.1 { next } else { best }).expect("there is always something to do").0
}

fn after(game: &State, action: Action) -> State {
    let mut next = game.clone();
    next.apply(action);
    next
}

/// Roughly how good my town is, in points.
fn worth(game: &State, me: usize) -> f32 {
    let town = &game.towns[me];
    let monument = town.monument.filter(|_| !town.monument_built);
    let plans = game.cards.into_iter().chain(monument).map(|card| progress(town, card).powi(2));
    game.score(me).total() as f32 + PLAN * plans.sum::<f32>() + ROOM * town.empty().count_ones() as f32
}

/// How much of a card's pattern is there, from 0 to 1, where it is nearest to done.
fn progress(town: &Town, card: Card) -> f32 {
    let empty = town.empty();
    let cubes = RESOURCES.map(|resource| town.cubes(resource));
    let done = card.placements().iter().map(|placement| {
        let there = placement.needs.iter().zip(cubes).fold(0, |set, (need, cubes)| set | need & cubes);
        // Something else is in the way?
        if placement.squares & !there & !empty != 0 {
            return 0.0;
        }
        there.count_ones() as f32 / placement.squares.count_ones() as f32
    });
    done.fold(0.0, f32::max)
}
