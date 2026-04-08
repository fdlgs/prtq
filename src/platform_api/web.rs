// use dioxus::web::WebEventExt;
// use wasm_bindgen::{
//     JsCast,
// };
// use web_sys::{
//     SvgAnimationElement,
// };

// use dioxus::prelude::*;
// use dioxus::logger::tracing::debug;

use super::PlatformApi;

struct WebPlatformApi {
    // window: Window,
    // document: Document,
}

pub fn new_api() -> Box<dyn PlatformApi + 'static> {
    Box::new(WebPlatformApi::new())
}

impl WebPlatformApi {
    pub fn new() -> Self {
        Self {
            // window : web_sys::window().expect("web_sys::window() should not be None in web context"),
            // document : web_sys::window().expect("web_sys::window() should not be None in web context")
            //     .document().expect("web_sys::window().expect().document() should not be None in web context")
        }
    }
    // fn get_into_element_by_id<T: wasm_bindgen::JsCast>(&self, id:&str, element_type_name:&str) -> Result<T, String> {
    //     match self.document.get_element_by_id(id) {
    //         Some(el)=> match el.dyn_into::<T>() {
    //             Ok(into_el) => Ok(into_el), 
    //             Err(e) => Err(format!("Error [{e:?}] trying to morph Element into {element_type_name}."))
    //         },
    //         _ => Err(format!("No Element with id={id:?} found."))
    //     }
    // }
}

impl PlatformApi for WebPlatformApi {

    // fn _begin_anim(&self, event : Event<MountedData>) {
    //     if let Some(element) = event.data.try_as_web_event() {
    //          match element.dyn_into::<SvgAnimationElement>() {
    //             Ok(svg_animation_element) => if let Err(e) = svg_animation_element.begin_element() {
    //                  debug!("in begin_anim() : Error on SvgAnimationElement.begin_element() : {e:?}");
    //             }
    //             Err(e) => debug!("in begin_anim() : Error [{e:?}] trying to morph Element into SvgAnimationElement."),
    //         }
    //     } else{ debug!("in begin_anim() : Unable to downcast event.data into an Element."); }
    // }

}


