
//  Copyright (C) 2026 François Desloges
//  prtq scene composer
//
//  prtq is free software; you can redistribute it and/or modify
//  it under the terms of the GNU General Public License as published by
//  the Free Software Foundation, version 3 of the License only.
//
//  prtq is distributed in the hope that it will be useful, 
//  but WITHOUT ANY WARRANTY; without even the implied warranty of 
//  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the 
//  GNU General Public License for more details.



use dioxus::prelude::*;
use views::{MetaGame, Dioxus, Navbar};


mod components;
mod views;
mod platform_api;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Navbar)]
        #[route("/dioxus")]
        Dioxus {},

        #[route("/")]
        MetaGame {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {

    dioxus::launch(App);
}

#[component]
fn App() -> Element {

    use_context_provider(||Signal::new(platform_api::new_api()));

    rsx! {

        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        Router::<Route> {}
    }
}
