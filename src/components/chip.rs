use dioxus::prelude::*;
use crate::components::{CellPosition, CellOffset, 
    common::{CHIP_Y_SPACING, CHIP_HEIGHT}};
use std::{
    fmt,
    ops::Neg,
};
use strum_macros::{EnumCount, EnumIter};

const CHIP_WIDTH: i32 = 11_000;
const CHIP_HALF_WIDTH: i32 = CHIP_WIDTH / 2;
const CHIP_BASE_HALF_HEIGHT: i32 = 4620;

const CHIP_CSS: Asset = asset!("/assets/styling/chip.css");


#[derive(PartialEq, Clone, Copy, Debug, EnumCount, EnumIter)]
pub enum ChipColor {
    Black,
    Blue,
    Red,
    White,
    Yellow,
}

impl ChipColor {
    fn ui_color(&self) -> &str {
        match self {
            Self::Black => "black",
            Self::Blue => "dodgerblue",
            
            Self::Red => "red",
            Self::White => "snow",
            Self::Yellow => "yellow",
        }
    }
}
impl fmt::Display for ChipColor {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ChipColor::Black => write!(f, "black"),
            ChipColor::Blue => write!(f, "blue"),
            ChipColor::Red => write!(f, "red"),
            ChipColor::White => write!(f, "white"),
            ChipColor::Yellow => write!(f, "yellow"),
        }
    }
}

#[derive(PartialEq, Clone, Debug, Copy)]
pub struct ChipPosition {
    cell_pos: CellPosition,
    k: usize,
}

impl ChipPosition {
    pub const fn new(i: usize, j:usize, k:usize) -> Self {
        Self { cell_pos: CellPosition::new(i, j), k}
    }
    pub fn from_cell( cell_pos:&CellPosition, k:usize) -> Self {
        Self {
            cell_pos: *cell_pos,
            k,
        }
    }

    // pub fn i(&self) -> usize {
    //     self.i
    // }
    // pub fn j(&self) -> usize {
    //     self.j
    // }
    pub fn k(&self) -> usize {
        self.k
    }

    pub fn cell_pos(&self) -> &CellPosition {
        &self.cell_pos
    }

    pub fn x(&self) -> i32 {
        self.cell_pos.x() - CHIP_HALF_WIDTH
    }

    pub fn y(&self) -> i32 {
        self.cell_pos.y() - CHIP_BASE_HALF_HEIGHT - (self.k as i32) * CHIP_Y_SPACING
    }
}

#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub struct ChipOffset {
    pub cell_off: CellOffset,
    pub dk: i32,
}

impl Neg for ChipOffset {
    type Output= Self; 
    fn neg(self) -> Self::Output {
        Self {
            cell_off : -self.cell_off,
            dk : -self.dk,
        } 
    }
}

impl ChipOffset {
    // pub fn new(di: i32, dj:i32, dk:i32) -> Self {
    //     Self {di, dj, dk}
    // }
    pub fn from_cell_off( cell_off:&CellOffset, dk:i32) -> Self {
        Self {
            cell_off: *cell_off,
            dk,
        }
    }

    // pub fn di(&self) -> i32 {
    //     self.di
    // }
    // pub fn dj(&self) -> i32 {
    //     self.dj
    // }

    pub fn cell_off(&self) -> &CellOffset {
        &self.cell_off
    }

    pub fn dy(&self) -> i32 {
        self.cell_off.dy() + self.dz()
    }

    pub fn dz(&self) -> i32 {
        - self.dk * CHIP_Y_SPACING
    }
}


#[derive(PartialEq, Debug, Default, Copy, Clone)]
pub enum ChipPlace {
    #[default]
    Home,
    // Away,
    InPlay,
}

#[derive(PartialEq, Debug, Copy, Clone)]
pub struct ChipId {
    color: ChipColor,
    n: usize,
}

impl ChipId {
    pub fn key_of(color:ChipColor, n:usize ) -> String {
        format!("{color}{n}")
    }
    pub fn new(color: ChipColor, n: usize) -> Self {
        Self {
            color,
            n, 
        }
    }
    pub fn key(&self) -> String {
        Self::key_of(self.color, self.n)
    }
}



/// Echo component that demonstrates fullstack server functions.
#[component]
pub fn Chip(chip_id:ChipId, pos:ReadSignal<ChipPosition>) -> Element {

    let ChipId{color, ..} = use_hook(||chip_id);
    
    rsx! {
        document::Link { rel: "stylesheet", href: CHIP_CSS }

        svg {
            view_box: "0 0 200 135",
            width: "{CHIP_WIDTH}",
            height: "{CHIP_HEIGHT}",
            x: pos().x(),
            y: pos().y(),
            fill: color.ui_color(),
            rect {
                width: "197",
                height: "30",
                x: "1.5",
                y: "54",
                class: "edged",
            }
            ellipse {
                rx: "98.5",
                ry: "48.5",
                cx: "100",
                cy: "84",
                class: "edged",
            }
            rect {
                width: "195",
                height: "30",
                x: "2.5",
                y: "54",
            }
            ellipse {
                rx: "98.5",
                ry: "48.5",
                cx: "100",
                cy: "54",
                class: "edged",
            }

            rect {
                width: "137",
                height: "18",
                x: "31.5",
                y: "36",
                class: "edged",
            }
            ellipse {
                rx: "68.5",
                ry: "33.5",
                cx: "100",
                cy: "54",
                class: "edged",
            }
            rect {
                width: "135",
                height: "18",
                x: "32.5",
                y: "36",
            }
            ellipse {
                rx: "68.5",
                ry: "33",
                cx: "100",
                cy: "36",
                class: "edged",
            }
        }
    }
}


