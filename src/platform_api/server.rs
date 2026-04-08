
// use dioxus::prelude::*;
use super::PlatformApi;

struct ServerPlatformApi;

pub fn new_api() -> Box<dyn PlatformApi + 'static> {
    Box::new(ServerPlatformApi::new())
}

impl ServerPlatformApi {
    pub fn new() -> Self {
        Self 
    }
}

impl PlatformApi for ServerPlatformApi {

    // fn _begin_anim(&self, _ev : Event<MountedData>) {
    // }
}


