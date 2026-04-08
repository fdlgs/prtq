
use dioxus::prelude::*;
use crate::components::{ Game, ChipColor, };

const METAGAME_CSS: Asset = asset!("/assets/styling/metagame.css");


#[derive(Debug, Clone, Default, PartialEq, Copy)]
pub enum GameSize {
    #[default]
    Of2,
    Of3,
    // Of4,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub name: String,
    pub color: ChipColor
}

#[derive(Debug, Clone, PartialEq)]
pub enum GameInit {
    Of2([Player;2]),
    Of3([Player;3]),
    // Of4([Player;4]),
}

impl GameInit {
    pub fn game_size(&self) -> GameSize {
        match *self {
            Self::Of2(_) => GameSize::Of2,
            Self::Of3(_) => GameSize::Of3,
        }
    }
}

#[component]
pub fn MetaGame() -> Element {
    let mut player1 = use_signal(|| Player { name:"J1".to_owned(), color:ChipColor::Blue});
    let mut player2 = use_signal(|| Player { name:"J2".to_owned(), color:ChipColor::Yellow});
    let mut player3 = use_signal(|| Player { name:"J3".to_owned(), color:ChipColor::Red});

    let mut op_game_init = use_signal(|| None::<GameInit>);

    let maybe_game = use_memo(move || match op_game_init() {
        None => rsx! {},
        Some(game_init) => rsx! {
            Game { game_init }
        },
    });

    let mut start_game = move |ev:Event<MouseData>, game_size: GameSize| {
        ev.stop_propagation();
        ev.prevent_default();
        match game_size {
            GameSize::Of2 => {
                op_game_init.set(None::<GameInit>); // Destroy Game
                op_game_init.set(Some(GameInit::Of2([player1(), player2()]))); // Create new Game
            },
            GameSize::Of3 => {
                op_game_init.set(None::<GameInit>); // Destroy Game
                op_game_init.set(Some(GameInit::Of3([player1(), player2(), player3()]))); // Create new Game
            },
        }
    };
    
    rsx ! {
        document::Link { rel: "stylesheet", href: METAGAME_CSS }
        document::Title { "Proteique" }

        div {
            class: "meta_input",
            class: if op_game_init().is_some() { "no_display" },
            "Start game of"
            input {
                r#type: "button",
                value: "2 players ⏎",
                autofocus: true,
                onclick: move |ev| { start_game(ev, GameSize::Of2) },
            }
            input {
                r#type: "button",
                value: "3 players ⏎",
                onclick: move |ev| { start_game(ev, GameSize::Of3) },
            }
            " : "
            input {
                r#type: "text",
                id: "player_1",
                class: "player_name",
                // class: "player_1",
                autocomplete: "off",
                // maxlength: 8,
                size: 10,
                value: "{player1.read().name}",
                onchange: move |evt| {
                    player1.with_mut(|p| p.name = evt.value());
                    debug!("In onchange of input[text]: player1: {:?}", player1);
                },
            }
            input {
                r#type: "text",
                id: "player_2",
                class: "player_name",
                // class: "player_2",
                autocomplete: "off",
                // maxlength: 8,
                size: 10,
                value: "{player2.read().name}",
                onchange: move |evt| {
                    player2.with_mut(|p| p.name = evt.value());
                    debug!("In onchange of input[text]: player2: {:?}", player2);
                },
            }
            input {
                r#type: "text",
                id: "player_3",
                class: "player_name",
                // class: "player_3",
                autocomplete: "off",
                // maxlength: 8,
                size: 10,
                value: "{player3.read().name}",
                onchange: move |evt| {
                    player3.with_mut(|p| p.name = evt.value());
                    debug!("In onchange of input[text]: player3: {:?}", player3);
                },
            }
        }
        {maybe_game}
    }
}

