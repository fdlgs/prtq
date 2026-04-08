//! The platform_api module contains the PlatformApi trait and SigPlatformApi type, plus the implementation for 
//! all platforms available in dioxus.

mod api;
pub use api::PlatformApi;
// pub use api::SigPlatformApi;

#[cfg(feature = "web")] 
mod web;
#[cfg(feature = "web")] 
pub use web::new_api;

#[cfg(feature = "desktop")] 
mod desktop;
#[cfg(feature = "desktop")] 
pub use desktop::new_api;


#[cfg(feature = "server")]
mod server;
#[cfg(feature = "server")]
pub use server::new_api;
