use dioxus::prelude::*;
use super::PlatformApi;

struct DesktopPlatformApi;

pub fn new_api() -> Box<dyn PlatformApi + 'static> {
    Box::new(DesktopPlatformApi::new())
}

impl DesktopPlatformApi {
    pub fn new() -> Self {
        Self 
    }
}

impl PlatformApi for DesktopPlatformApi {

    // fn _begin_anim(&self, ev : Event<MountedData>) {
    // }

}


