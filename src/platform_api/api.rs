// use dioxus::prelude::*;

pub trait PlatformApi {
    
    // fn _begin_anim(&self, ev : Event<MountedData>);

    // fn read_local_storage(&self, key:&str) -> Result<String, String>;
    // fn write_local_storage<>(&self, key:&str, value:&str) -> Result<(), String>;
    // fn click_on_el_with_id(&self, id:&str);
    // fn remove_class_from_element_with_id(&self, id:&str);
    // fn add_class_from_element_with_id(&self, id:&str, class:&str) -> bool;

    // Usage : is_screen_width_less_than("700px")
    
    // fn is_screen_width_below(&self, width: &str) -> bool;
    // fn on_screen_width_below(&self, width:&str, change: Box<dyn FnMut(bool)> );
}

pub type _SigPlatformApi = dioxus::signals::Signal<Box<dyn PlatformApi + 'static>>;

