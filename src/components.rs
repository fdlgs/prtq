//! The components module contains all shared components for our app. Components are the building blocks of dioxus apps.
//! They can be used to defined common UI elements like buttons, forms, and modals. In this template, we define a Hero
//! component and an Echo component for fullstack apps to be used in our app.

mod hero;
pub use hero::Hero;

mod echo;
pub use echo::Echo;

pub mod common;

mod chip;
pub use chip::Chip;
pub use chip::ChipColor;
pub use chip::ChipPosition;
pub use chip::ChipOffset;
pub use chip::ChipId;
pub use chip::ChipPlace;

mod cell;
pub use cell::Cell;
pub use cell::CellPosition;
pub use cell::CellOffset;
pub use cell::CellAnimation;
pub use cell::CellState;

mod game;
pub use game::ChipSets;
pub use game::Scene;
// pub use game::LegalDst;
pub use game::Game;

mod board;
pub use board::Board;
