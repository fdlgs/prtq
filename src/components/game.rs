use crate::{
    components::{ Board, CellAnimation, CellOffset, CellPosition, CellState, ChipColor, ChipId, ChipPosition, ChipOffset, ChipPlace, common::{CELL_SIZE, I_SIZE, J_SIZE, TOT_CHIPS }
    },
    views::{GameInit, GameSize},
};
use dioxus::{ prelude::*};

use std::{
    sync::{Mutex, OnceLock, }
};
use strum::{EnumCount, IntoEnumIterator};

const SRC_POS: ChipPosition = ChipPosition::new(3, 2, 0);

const GAME_CSS: Asset = asset!("/assets/styling/game.css");
pub struct ChipSets([[ChipPlace; TOT_CHIPS]; ChipColor::COUNT]);

impl ChipSets {
    fn new() -> Self {
        Self ( ChipColor::iter().map(|_color| 
            (0..TOT_CHIPS).map(|_| ChipPlace::default()).collect::<Vec<ChipPlace>>().try_into().expect("CHIPSETS generates [ChipPlace; TOT_CHIPS]"))
            .collect::<Vec<[ChipPlace; TOT_CHIPS]>>().try_into().expect("CHIPSETS generates [[ChipPlace; TOT_CHIPS]; ChipColor::COUNT]"))
    }
    pub fn put_one_in_play(&mut self, color :ChipColor) -> Option<ChipId> {
        let chipset = self.0[color as usize].as_mut();
        //  n is the index of first chip at home.
        if let Some(n) = chipset.iter().position(|place| *place == ChipPlace::Home) {
            chipset[n] = ChipPlace::InPlay;
            Some(ChipId::new( color, n))
        }
        else {
            None
        }
    }
    pub fn _tautology(&mut self) {
        let x = self.0[0][0];
        let y = self.0[0][1];
        let z = self.0[0][2];
        self.0[0][0] = x;
        self.0[0][1] = y;
        self.0[0][2] = z;
    }

}

#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub struct LegalDst {
    off: CellOffset,
    pos: CellPosition,
    k: usize, 
}

static CYCLE_1000: OnceLock<Mutex<std::iter::Cycle<std::ops::Range<i32>>>> = OnceLock::new();
const IJ_SEQUENCE_SIZE: usize = I_SIZE * J_SIZE;
static CELL_POSITION_SEQUENCE: OnceLock<[CellPosition; IJ_SEQUENCE_SIZE]> = OnceLock::new();
const CELL_OFFSET_RNG1_SIZE: usize = 6;
static CELL_OFFSET_RNG1_SEQUENCE: OnceLock<[CellOffset; CELL_OFFSET_RNG1_SIZE]> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    game_size: GameSize,
    /// 5 x 5 Array ( i , j ) of Signal of Option of CellState
    /// 
    /// Option::None reflects coordinates of the array which don't hold sites of CellState according 
    /// to the maps defined for `Scene::of2()` & `Scene::of3()` players.
    cells: [[Signal<Option<CellState>>;J_SIZE];I_SIZE],
}
// pub type FreshScene = Signal<Option<Scene>>;

impl Scene {
    /// Generates 1_000 successive values between 0.000_000 and 0.000_999 meant to be added
    /// to the .dur attribute of SvgAnimationElement of Cell {} components so to force 
    /// change in there passed CellState and triggers reactions.
    fn next_sub_milli_dur() -> f32 {
        match CYCLE_1000.get_or_init(|| Mutex::new((0..1_000).cycle())).lock() {
            Ok(mut cycle_1000 ) => match cycle_1000.next() {
                Some(i) => (i as f32) * 0.000_001,
                None => 0.,
            },
            Err(e) => {
                debug!("UNable to get lock on CYCLE_1000 Mutex: [{e:?}]");
                0.
            }
        }
    }

    pub fn cell_position_sequence() -> &'static [CellPosition; IJ_SEQUENCE_SIZE]  {
        CELL_POSITION_SEQUENCE.get_or_init(||
        (0..J_SIZE)
            .rev().flat_map(|j| 
            [0usize, 4usize, 1usize, 3usize, 2usize].iter()
                .map(move |&i| CellPosition::new(i, j)))
            .collect::<Vec<CellPosition>>().try_into().expect("CELL_POSITION_SEQUENCE generates [CellPosition; IJ_SEQUENCE_SIZE]"))
    }
    pub fn cell_offset_rng1_sequence() -> &'static [CellOffset; CELL_OFFSET_RNG1_SIZE]  {
        CELL_OFFSET_RNG1_SEQUENCE.get_or_init(||
        [(1,0),(0,1),(-1,1),(-1,0),(0,-1),(1,-1)]
            .map(move |(di, dj)| CellOffset::new(di, dj)))
    }

    pub fn game_size(&self) -> GameSize {
        self.game_size
    }
    pub fn sig_op_cell_state(&self, pos: &CellPosition) -> Signal<Option<CellState>> {
        self.cells[pos.i()][pos.j()]
    }
    pub fn len_of(&self, pos: &CellPosition) -> Option<usize> {
        // let sig = self.cells[pos.i][pos.j].read();
        self.cells[pos.i()][pos.j()].read().as_ref()
            .map(|cell_state| cell_state.len())
    }

    fn of_2(colors : [ChipColor; 2], chipsets: &mut ChipSets) -> Self {
        Self {
            game_size : GameSize::Of2, 
            cells :  [
                [   Signal::new(None),  // (0, 0)
                    Signal::new(None),  // (0, 1)
                    Signal::new(None),  // (0, 2)
                    Signal::new(None),  // (0, 3)
                    Signal::new(None),  // (0, 4)
                ],
                [   Signal::new(None),  // (1, 0)
                    Signal::new(Some(CellState::initial_home(colors[0], chipsets))),
                    Signal::new(Some(CellState::default())),
                    Signal::new(Some(CellState::small_rj(chipsets))),
                    Signal::new(None),  // (1, 4)
                ],
                [   Signal::new(None),  // (2, 0)
                    Signal::new(Some(CellState::big_bj(chipsets))),
                    Signal::new(Some(CellState::big_brj(chipsets))),
                    Signal::new(Some(CellState::big_brw(chipsets))),
                    Signal::new(None),  // (2, 4)
                ],
                [   Signal::new(None),  // (3, 0)   
                    Signal::new(Some(CellState::default())),
                    Signal::new(Some(CellState::default())),
                    Signal::new(Some(CellState::initial_home( colors[1], chipsets))),
                    Signal::new(None),  // (3, 4)
                ],
                [   Signal::new(None),  // (4, 0)
                    Signal::new(None),  // (4, 1)
                    Signal::new(None),  // (4, 2)
                    Signal::new(None),  // (4, 3)
                    Signal::new(None),  // (4, 4)
                ],
            ],
        }
    }

    fn of_3(colors : [ChipColor; 3], chipsets: &mut ChipSets) -> Self {
        Self {
            game_size : GameSize::Of3, 
            cells :  [
                [   Signal::new(None),  //  (0, 0)
                    Signal::new(None),  //  (0, 1)
                    Signal::new(None),  //  (0, 2)
                    Signal::new(Some(CellState::default())),
                    Signal::new(None),  //  (0, 4)
                ],
                [   Signal::new(None),  //  (1, 0)
                    Signal::new(Some(CellState::initial_home(colors[0], chipsets))),
                    Signal::new(Some(CellState::default())),
                    Signal::new(Some(CellState::default())),
                    Signal::new(Some(CellState::initial_home(colors[1], chipsets))),
                ],
                [   Signal::new(None),  //  (2, 0)
                    Signal::new(Some(CellState::big_bj(chipsets))),
                    Signal::new(Some(CellState::big_brj(chipsets))),
                    Signal::new(Some(CellState::big_brw(chipsets))),
                    Signal::new(None)   //  (2, 4)
                ],
                [   Signal::new(Some(CellState::default())),
                    Signal::new(Some(CellState::default())),
                    Signal::new(Some(CellState::default())),
                    Signal::new(Some(CellState::small_rj(chipsets))),
                    Signal::new(None)   //  (3, 4)
                ],
                [   Signal::new(None),  //  (4, 0)
                    Signal::new(Some(CellState::initial_home(colors[2], chipsets))),
                    Signal::new(None),  //  (4, 2)
                    Signal::new(None),  //  (4, 3)
                    Signal::new(None),  //  (4, 4)
                ],
            ],
        }
    }

    fn approve_rng1_dst_candidate<F:Fn(&CellState)->Option<usize> + Clone>(&self, pos:&CellPosition, filter_map:F) -> Vec<LegalDst> {
        Self::cell_offset_rng1_sequence().iter()
            .filter_map(|off| 
                pos.add(off)
                    .and_then(|pos| (*self.sig_op_cell_state(&pos).read()).as_ref()
                        .and_then(filter_map.clone())
                            .map(|k| LegalDst { off:*off, pos, k})))
                            .collect()
    }

    fn rotate(&mut self, positive: bool) {

        let game_size = self.game_size;
        let sub_milli_dur = Self::next_sub_milli_dur();
        //  First copy content of current cells
        let mut copy1_of_cells: [[Option<CellState>; 5]; 5] = [[None;J_SIZE]; I_SIZE];
        for (i, js) in self.cells.iter().enumerate() {
            for (j, signl) in js.iter().enumerate() {
                copy1_of_cells[i][j] = *signl.read();   //  Copy occurs here.
            }
        }
       
        let rotation: [[Option<(usize, usize)>; J_SIZE]; I_SIZE] = match game_size {
            GameSize::Of2 | GameSize::Of3 => match positive {
                false => [
                        [ None,        None,        None,        Some((1,1)), None       ],
                        [ None,        Some((3,0)), Some((2,1)), Some((1,2)), Some((0,3))],
                        [ None,        Some((3,1)), Some((2,2)), Some((1,3)), None       ],
                        [ Some((4,1)), Some((3,2)), Some((2,3)), Some((1,4)), None       ],
                        [ None,        Some((3,3)), None,        None,        None       ],
                    ],
                true =>  [
                        [ None,        None,        None,        Some((1,4)), None       ],
                        [ None,        Some((0,3)), Some((1,3)), Some((2,3)), Some((3,3))],
                        [ None,        Some((1,2)), Some((2,2)), Some((3,2)), None       ],
                        [ Some((1,1)), Some((2,1)), Some((3,1)), Some((4,1)), None       ],
                        [ None,        Some((3,0)), None,        None,        None       ],
                    ]
            },
        };
        //  Then copy _into_ original Signal of self.cells, from the (modified if Some(Cellrotated) 1st copy of cells,
        //  in the order of original cell_position_sequence() rendering, so that the `Board` itself is not re-rendered, 
        //  only the `Cell`s. 
        //  The two copies ensure the `CellState`s are preserved, even in circular swaps (of any dimension).
        for pos in Self::cell_position_sequence() {
            self.sig_op_cell_state(pos).set(match rotation[pos.i()][pos.j()] { None => None,
                Some((i1, j1)) => copy1_of_cells[i1][j1].as_mut()
                    .map(|copy1_of_cell| *copy1_of_cell.add_anim( CellAnimation::Rotation { sub_milli_dur, positive }))});
        }

    }

    fn is_not_full_then<F>(&mut self, pos: &CellPosition, mut to_do: F)
        where F: FnMut(&mut CellState, usize)
    {
        if pos.is_within_scene() {
            let mut first_free_index= CELL_SIZE;
            let mut cell = self.sig_op_cell_state(pos); 

            if cell.read().is_some_and(|cell_state| cell_state.len_into(|len| first_free_index = len) < CELL_SIZE) {
                cell.with_mut(|op_cell_state|{
                    if let Some(cell_state) = op_cell_state {
                        to_do(cell_state, first_free_index);
                    }
                })
            }
        }
    }
    
    fn add_chip_from_home_to(&mut self, pos: &CellPosition, color:ChipColor, chipsets: &mut ChipSets) {
        self.is_not_full_then(pos, 
            |cell_state, first_free_index| 
                cell_state.add_chip_from_home_at(first_free_index, color, Self::next_sub_milli_dur(), chipsets));
    }

    fn splice(&mut self, dst:&LegalDst, src_pos:&ChipPosition, src_dk:usize) {
        let LegalDst { pos:dst_pos, off:dst_off, k:dst_k_start } = dst; 
        let src_k_start = src_pos.k();
        let src_k_range = src_k_start .. src_k_start + src_dk;
        let sub_milli_dur = Self::next_sub_milli_dur();
        let mut src_sig_op_cell_state = self.sig_op_cell_state(src_pos.cell_pos());
        {
            let src_op_cell_state = src_sig_op_cell_state.read();
        
            self.sig_op_cell_state(dst_pos).with_mut(|dst_op_cell_state|
                
                if let Some(dst_cell_state) = dst_op_cell_state  
                && let Some(src_cell_state) = src_op_cell_state.as_ref() {

                    dst_cell_state.splice_chips_in_from(
                        src_cell_state.chip_slice(src_k_range.clone()), 
                        *dst_k_start, 
                        sub_milli_dur, ChipOffset::from_cell_off(dst_off, (*dst_k_start as i32) - (src_k_start as i32)) 
                    );
                }
            );
        }   //  drop read-only src_op_cell_state to take a new one to write.

        src_sig_op_cell_state.with_mut(|src_op_cell_state|
            if let Some(src_cell_state) = src_op_cell_state {
                    src_cell_state.cut_chips(src_k_range, sub_milli_dur);
            }
        );
    }

    fn _tautology(&mut self, chipsets: &mut ChipSets) {
        let gs = self.game_size;
        self.game_size = GameSize::Of2;
        self.game_size = gs;
        chipsets._tautology();
    }

    pub fn snow(&mut self, mut chipsets:Signal<ChipSets>) {
        chipsets.with_mut(|chipsets| {
            self.add_chip_from_home_to(SRC_POS.cell_pos(), ChipColor::Blue, chipsets);   //  add in place
        });

    }
    pub fn move_to(&mut self) {
        let src_pos = &SRC_POS;
        let legal_dsts = self.approve_rng1_dst_candidate(src_pos.cell_pos(), |candidate_cell| 
            if candidate_cell.is_empty() { Some(0)} else {None}
        );  //  todo: also test for Color Bases.

        if ! legal_dsts.is_empty() {
            let selected_dst =  &legal_dsts[0];
            debug!("moving {src_pos:?} to {selected_dst:?}");
            self.splice(selected_dst, src_pos, CELL_SIZE);
        }
    }
    pub fn mitosis(&mut self) {
        
        let src_cell_pos = SRC_POS.cell_pos();
        if let Some(len) = self.len_of(src_cell_pos) {

            let legal_dsts = self.approve_rng1_dst_candidate(src_cell_pos, |candidate_cell| 
                if candidate_cell.is_empty() { Some(0)} else {None}
            );  //  todo: also test for Color Bases.

            if ! legal_dsts.is_empty() {
                let selected_dst =  &legal_dsts[0];
                let src_pos = &ChipPosition::from_cell(src_cell_pos,  len - len/2);
                debug!("mitosing {src_pos:?} to {selected_dst:?}");
                self.splice(selected_dst, src_pos, CELL_SIZE-src_pos.k());
            }
        } 

    }

    pub fn fuse(&mut self) {
        let src_cell_pos = SRC_POS.cell_pos();
        if let Some(src_len) = self.len_of(src_cell_pos) {

            let legal_dsts = self.approve_rng1_dst_candidate(src_cell_pos, |candidate_cell| {
                let dst_len = candidate_cell.len();
                if 0 < dst_len  && dst_len <= CELL_SIZE-src_len { Some(dst_len)} else {None}
        });  //  todo: also test for Color Bases.

            if ! legal_dsts.is_empty() {
                let selected_dst =  &legal_dsts[0];
                let src_pos = &ChipPosition::from_cell(src_cell_pos, 0);
                debug!("fusing {src_pos:?} to {selected_dst:?}");
                self.splice(selected_dst, src_pos, src_len);
            }
        } 
    }

    pub fn inject(&mut self) {
        todo!("Add implementation for inject()");
    }

    pub fn envelope(&mut self) {
        todo!("Add implementation for envelope()");
    }

    pub fn consume(&mut self) {
        todo!("Add implementation for consume()");
    }

}

#[macro_export]
macro_rules! stopped_ev_handler {
    ($scene_method:path $(, $arg:expr)* ) => (move |ev:Event<MouseData>| {
        ev.stop_propagation();
        ev.prevent_default();
        let scene = &mut use_context::<Scene>();
        $scene_method(scene $(, $arg)*);
    })
}


/// The Blog page component that will be rendered when the current route is `[Route::Blog]`
///
/// The component takes a `id` prop of type `i32` from the route enum. Whenever the id changes, the component function will be
/// re-run and the rendered HTML will be updated.
#[component]
pub fn Game(game_init: ReadSignal<GameInit>) -> Element {
    // debug!("std::mem::size_of::<Scene>() : {}", std::mem::size_of::<Scene>());

    
    let mut chipsets   = use_signal(ChipSets::new);
    use_context_provider(|| {
        let mut chipsets = chipsets.write();
        match game_init() {
            GameInit::Of2(players) => Scene::of_2([players[0].color, players[1].color], &mut chipsets),
            GameInit::Of3(players) => Scene::of_3([players[0].color, players[1].color, players[2].color], &mut chipsets),
        }
    });
    let game_size = use_memo(move|| game_init().game_size());
    

    rsx! {
        document::Link { rel: "stylesheet", href: GAME_CSS }
        div { class: "game",
            Board { game_size: game_size() }
            input {
                r#type: "button",
                value: "↪️",
                title: "Rotate the board counterclockwise",
                onclick: stopped_ev_handler!(Scene::rotate, true),
            }
            input {
                r#type: "button",
                value: "↩️",
                title: "Rotate the board clockwise",
                onclick: stopped_ev_handler!(Scene::rotate, false),
            }
            input {
                r#type: "button",
                value: "❄️",
                title: "Add a chip",
                onclick: stopped_ev_handler!(Scene::snow, chipsets),
            }
            input {
                r#type: "button",
                value: "➡️",
                title: "Move",
                onclick: stopped_ev_handler!(Scene::move_to),
            }
            input {
                r#type: "button",
                value: "💔",
                title: "Mitosis",
                onclick: stopped_ev_handler!(Scene::mitosis),
            }
            input {
                r#type: "button",
                value: "🫂",
                title: "Fuse",
                onclick: stopped_ev_handler!(Scene::fuse),
            }
            input {
                r#type: "button",
                value: "💉",
                title: "Inject",
                onclick: stopped_ev_handler!(Scene::inject),
            }
            input {
                r#type: "button",
                value: "📩",
                title: "Envelope",
                onclick: stopped_ev_handler!(Scene::envelope),
            }
            input {
                r#type: "button",
                value: "😋",
                title: "Consume",
                onclick: stopped_ev_handler!(Scene::consume),
            }
        
        }
    }
}

