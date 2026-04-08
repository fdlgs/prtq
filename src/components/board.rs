use crate::{
    components::{ Scene, Cell, 
        common::{ CELLBASE_X_SPACING, CELLBASE_Y_SPACING},
    },
    views::{GameSize, },
};

use dioxus::{ prelude::*};


const BOARD_CSS: Asset = asset!("/assets/styling/board.css");



#[component]
pub fn Board(game_size: GameSize) -> Element {

    let view_box_of2 = use_hook(||format!("0 0 {} {}",92400+CELLBASE_X_SPACING, 50640+2*CELLBASE_Y_SPACING));
    let view_box_of3 = use_hook(||format!("0 0 {} {}",92400+CELLBASE_X_SPACING, 50640+2*CELLBASE_Y_SPACING));
  
    //  The Cells rendering never changes relative to their position_sequence
    //  It's the CellState at these CellPosition that changes.
    //  The scene cell_state is shared via use_context()
    let cells = use_memo(move || Scene::cell_position_sequence()
        .map(|pos| rsx! {
            Fragment { key: "{pos.id()}",
                //  the scene cell_state is shared via use_context()
                Cell { pos }
            }
        })
    );

    rsx! {
        document::Link { rel: "stylesheet", href: BOARD_CSS }

        div { id: "board",

            // h3 { "Proteique Board" }
            div { class: "board",
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    view_box: if game_size == GameSize::Of2 { view_box_of2 } else if game_size == GameSize::Of3 { view_box_of3 },
                    width: "905",
                    height: "633",
                    fill: "none",

                    rect {
                        id: "backboard",
                        x: "0",
                        y: "0",
                        width: "100%",
                        height: "100%",
                    }

                    //  The Cells rendering never changes relative to their position_sequence
                    //  It's the CellState at these CellPosition that changes.
                    //  The scene cell_state is shared via use_context()
                    {
                        let the_cells = cells();
                        let clls = the_cells.iter();
                        rsx! {
                            {clls}
                        }
                    }
                }
            }
        }
    }
}

