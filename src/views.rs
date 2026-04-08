//! The views module contains the components for all Layouts and Routes for our app. Each layout and route in our [`Route`]
//! enum will render one of these components.
//!
//!
//! The [`Prtq`] and [`Dioxus`] components will be rendered when the current route is [`Route::Prtq`] or [`Route::Dioxus`] respectively.
//!
//!
//! The [`Navbar`] component will be rendered on all pages of our app since every page is under the layout. The layout defines
//! a common wrapper around all child routes.

mod dioxus;
pub use dioxus::Dioxus;

mod navbar;
pub use navbar::Navbar;

mod metagame;
pub use metagame::MetaGame;
pub use metagame::GameSize;
pub use metagame::GameInit;
