//! Maps that are made by the game, always the same for the same seed.
//!
//! ```
//! use rnkit_game_generate::{Dice, Plan, Rooms};
//! let plan = Plan::rooms(7, [48, 32], Rooms::default()).unwrap();
//! assert!(plan.is_open(plan.start) && plan.is_open(plan.end));
//! let mut dice = Dice::new(7);
//! let treasure = plan.spots(&mut dice, 5, 6);
//! assert!(treasure.iter().all(|cell| plan.is_open(*cell)));
//! ```
mod dice;
mod plan;
pub use dice::Dice;
pub use plan::{Caves, Plan, Room, Rooms};
