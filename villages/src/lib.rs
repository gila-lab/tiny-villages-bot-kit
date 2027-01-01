//! The rules of Tiny Villages for 2 to 6 players, with or without monuments.
//!
//! [`State`] is one moment of a game. It knows what the player to move may do ([`State::legal_actions`]), what happens
//! when they do it ([`State::apply`]), and what a town is worth ([`State::score`]). A bot can clone it as often as it likes to
//! try moves out:
//!
//! ```
//! use villages::*;
//!
//! let mut rng = Rng::new(1);
//! let table = Table { players: 3, monuments: true };
//! let mut game = State::new(&Deal::random(table, &mut rng));
//! while !game.is_over() {
//!     let action = *rng.pick(&game.legal_actions());
//!     game.apply(action);
//! }
//! println!("The winner is seat {}", game.ranking()[0]);
//! ```
//!
//! Nothing here is random after the deal, and the only secret is which monuments the others keep.

mod cards;
mod rng;
mod scoring;
mod state;
mod town;

pub use cards::*;
pub use rng::Rng;
pub use scoring::*;
pub use state::*;
pub use town::*;
