use dioxus::{ prelude::* };
use crate::{
    components::{
        Scene, ChipSets, Chip, ChipColor, ChipId, ChipPosition, ChipOffset,
        common::{ANIM_DUR, BOARD_X_MARGIN, BOARD_Y_MARGIN, CELL_SIZE, I_SIZE, J_SIZE, J_MAX, 
            CELLBASE_Y_SPACING, CELLBASE_X_SPACING, CELLBASE_X_HALF_SPACING, CHIP_Y_CLEARANCE}
    },
    views::{
        GameSize,
    },
};
use const_format::concatcp;
use std::{
    ops::{Range, Neg, },
};

const CELL_CSS: Asset = asset!("/assets/styling/cell.css");
const CELLBASE_X_OFFSET: i32 = 12_000; 
const CELLBASE_Y_OFFSET: i32 = 18_095; 
const CELLBASE_X_RADIUS: i32 = 11_880;
const CELLBASE_Y_RADIUS: i32 = 6_000;
const CELLBASE_X_ROT_ANIM_VALUES: &str = concatcp!(CELLBASE_X_RADIUS/2, ";", CELLBASE_X_RADIUS);
const CELLBASE_Y_ROT_ANIM_VALUES: &str = concatcp!(CELLBASE_Y_RADIUS/2, ";", CELLBASE_Y_RADIUS);
const CELLBASE_X_TRANS_ANIM_VALUES: &str = concatcp!("0;0;", CELLBASE_X_RADIUS/5, ";", 2*CELLBASE_X_RADIUS/5, ";", 3*CELLBASE_X_RADIUS/5, ";", 4*CELLBASE_X_RADIUS/5, ";", CELLBASE_X_RADIUS);
const CELLBASE_Y_TRANS_ANIM_VALUES: &str = concatcp!("0;0;", CELLBASE_Y_RADIUS/5, ";", 2*CELLBASE_Y_RADIUS/5, ";", 3*CELLBASE_Y_RADIUS/5, ";", 4*CELLBASE_Y_RADIUS/5, ";", CELLBASE_Y_RADIUS);
const _AFTER_ANIM_DUR_IN_MILLI: u64 = (ANIM_DUR*1_000.) as u64 + 1;   //  1 milli is larger than the max 999 µs added by dur_micro
const SCENE_I_RANGE: Range<usize> = 0..I_SIZE;
const SCENE_J_RANGE: Range<usize> = 0..J_SIZE;

#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub struct CellPosition {
    i: usize,
    j: usize,
}

impl CellPosition {
    pub const fn new(i: usize, j: usize) -> Self {
        Self {
            i,
            j,
        }
    }

    pub const fn i(&self) -> usize {
        self.i
    }

    pub const fn j(&self) -> usize {
        self.j
    }

    pub fn is_within_scene(&self) -> bool {
        SCENE_I_RANGE.contains(&self.i) && SCENE_J_RANGE.contains(&self.j)
    }

    pub fn id(&self) -> String {
        format!("{}_{}", self.i, self.j)
    }

    pub const fn x(&self) -> i32 {
        CELLBASE_X_OFFSET + BOARD_X_MARGIN + (self.i as i32) * CELLBASE_X_SPACING +  (self.j as i32) * CELLBASE_X_HALF_SPACING
    }

    pub const fn y(&self) -> i32 {
        CELLBASE_Y_OFFSET + BOARD_Y_MARGIN + ((J_MAX as i32) - (self.j as i32)) * CELLBASE_Y_SPACING
    }

    pub const fn chip_pos(&self, k:usize) -> ChipPosition {
        ChipPosition::new(self.i, self.j, k )
    }

    pub fn add(&self, offset:&CellOffset) -> Option<Self> {
        let i = (self.i as i32) + offset.di;
        let j = (self.j as i32) + offset.dj;
        if (0..(I_SIZE as i32)).contains(&i) && (0..(J_SIZE as i32)).contains(&j) {
            Some(Self {
                i: i as usize,
                j: j as usize,
            })
        }
        else {
            None
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub struct CellOffset {
    di: i32,
    dj: i32,
}

impl CellOffset {
    pub fn new(di: i32, dj: i32) -> Self {
        Self {
            di,
            dj
        }
    }
    pub fn dx(&self) -> i32 {
        self.di * CELLBASE_X_SPACING  +  self.dj * CELLBASE_X_HALF_SPACING
    }
    pub fn dy(&self) -> i32 {
        - self.dj * CELLBASE_Y_SPACING
    }
}
impl Neg for CellOffset {
    type Output= Self; 
    fn neg(self) -> Self::Output {
        Self {
            di : -self.di,
            dj : -self.dj,
        } 
    }
}


#[derive(Debug, Clone, PartialEq, Copy)]
pub enum CellAnimation {
    Rotation { sub_milli_dur:f32, positive:bool, },
    Snow { sub_milli_dur:f32, mez_index: usize, },
    SpliceIn { sub_milli_dur:f32, mez_index: usize, hi_index: usize, off:ChipOffset},
    Cut { sub_milli_dur:f32, mez_index: usize },
}


#[derive(Debug, Copy, Clone, PartialEq)]
pub struct CellState {
    chips : [Option<ChipId>; CELL_SIZE],
    base_color : Option<ChipColor>,
    anim : Option<CellAnimation>,
}

impl Default for CellState {
    fn default() -> Self {
        Self {
            chips : [None; CELL_SIZE],
            base_color : None,
            anim: None,
            // anim: Some(CellAnimation::Rotation { dur_micro: 0., positive: true })
        }
    }
}

impl CellState {

    pub fn initial_home(color: ChipColor, chipsets: &mut ChipSets) -> Self {
        Self {
            chips : [chipsets.put_one_in_play(color), chipsets.put_one_in_play(color), chipsets.put_one_in_play(color), None, None, None, None , None ],
            base_color : Some(color),
            ..Default::default()
        }
    }

    pub fn big_bj(chipsets: &mut ChipSets) -> Self {
        Self {
            chips : [chipsets.put_one_in_play(ChipColor::Yellow), chipsets.put_one_in_play(ChipColor::Yellow), 
                    chipsets.put_one_in_play(ChipColor::Yellow), chipsets.put_one_in_play(ChipColor::Yellow), 
                    chipsets.put_one_in_play(ChipColor::Blue), chipsets.put_one_in_play(ChipColor::Blue), 
                    chipsets.put_one_in_play(ChipColor::Blue), chipsets.put_one_in_play(ChipColor::Blue)],
            ..Default::default()
        }
    }
    pub fn big_brw(chipsets: &mut ChipSets) -> Self {
        Self {
            chips : [chipsets.put_one_in_play(ChipColor::Blue), chipsets.put_one_in_play(ChipColor::Blue), 
                    chipsets.put_one_in_play(ChipColor::Red), chipsets.put_one_in_play(ChipColor::Red), 
                    chipsets.put_one_in_play(ChipColor::White), chipsets.put_one_in_play(ChipColor::White), 
                    chipsets.put_one_in_play(ChipColor::Black), chipsets.put_one_in_play(ChipColor::Black)],
            ..Default::default()
        }
    }
    pub fn big_brj(chipsets: &mut ChipSets) -> Self {
        Self {
            chips : [chipsets.put_one_in_play(ChipColor::Black), chipsets.put_one_in_play(ChipColor::Red), 
                    chipsets.put_one_in_play(ChipColor::White), chipsets.put_one_in_play(ChipColor::Yellow), 
                    chipsets.put_one_in_play(ChipColor::Yellow), chipsets.put_one_in_play(ChipColor::White), 
                    chipsets.put_one_in_play(ChipColor::Yellow), chipsets.put_one_in_play(ChipColor::White)],
            ..Default::default()
       }
    }
    pub fn small_rj(chipsets: &mut ChipSets) -> Self {
        Self {
            chips : [chipsets.put_one_in_play(ChipColor::Yellow), chipsets.put_one_in_play(ChipColor::Red), 
                    chipsets.put_one_in_play(ChipColor::Yellow), chipsets.put_one_in_play(ChipColor::Red), None, None, None, None,],
            ..Default::default()
        }
    }

    pub fn len(&self) -> usize {
        self.chips.iter().take_while(|&item| item.is_some()).count()
    }
    pub fn len_into<F:FnMut(usize)>(&self, mut set_len:F) -> usize {
        let len = self.len();
        set_len(len);
        len
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn mez_index(&self) -> usize {
        match self.anim {
            Some(CellAnimation::Cut { mez_index, ..}) |
            Some(CellAnimation::SpliceIn { mez_index, ..}) |
            Some(CellAnimation::Snow { mez_index, ..}) => mez_index,
            _ => self.hi_index()
        }
    }
    fn hi_index(&self) -> usize {
        match self.anim {
            // Some(CellAnimation::Cut { hi_index, ..}) |
            Some(CellAnimation::SpliceIn { hi_index, ..}) => hi_index,
            _ => CELL_SIZE
        }
    }

    // pub fn chips(&self) -> [Option<ChipId>;CELL_SIZE] {
    //     self.chips
    // }
    pub fn chip_slice(&self, rng:Range<usize>) -> &[Option<ChipId>] {
        &self.chips[rng]
    }
    pub fn add_chip_from_home_at(&mut self, index: usize, color: ChipColor, sub_milli_dur: f32, chipsets: &mut ChipSets) {
            self.chips[index] = chipsets.put_one_in_play(color);
            self.anim = Some(CellAnimation::Snow { sub_milli_dur, mez_index:index });
    }

    pub fn splice_chips_in_from(&mut self, src_op_chip_ids: &[Option<ChipId>], mez_index: usize, sub_milli_dur: f32, off:ChipOffset) {
        let mut hi_index = mez_index;
        debug!("in splice_chips_in_from({:?}, mez_index:{mez_index}, sub_milli_dur, {sub_milli_dur:?} off:{off:?}", src_op_chip_ids.to_vec(),);
        
        for src_op_chip_id in src_op_chip_ids.iter() {
            if hi_index >= CELL_SIZE {
                break;
            }
            self.chips[hi_index] = *src_op_chip_id; 
            hi_index += 1;
        }
        self.anim = Some(CellAnimation::SpliceIn { sub_milli_dur, mez_index, hi_index, off:-off});
    }
    pub fn cut_chips(&mut self, src_k_range:Range<usize>, sub_milli_dur: f32) {
        let Range { start, end } = src_k_range;
        let mut src_i = end;
        
        for dst_i in start..CELL_SIZE {
            self.chips[dst_i] = if src_i < CELL_SIZE { self.chips[src_i] } else { None };
            src_i += 1;
        
        }
        self.anim = Some(CellAnimation::Cut { sub_milli_dur, mez_index:start, })
    }

    pub fn add_anim(&mut self, anim: CellAnimation) -> &Self {
        self.anim = Some(anim);
        self
    }
}

#[derive(Default, PartialEq, Clone)]
struct CellUi{
    anim_whole: Option<Element>,
    mez_chip_group: Option<Element>,
    hi_chip_group: Option<Element>,
    anim_base: Option<Element>,
}

#[component]
pub fn Cell(pos: CellPosition) -> Element {

    let CellPosition {i, j} = pos;
    let cell_id = use_signal(|| pos.id());
    let anim_class = use_signal(|| format!("{}_anim", cell_id()));

    let scene = &use_context::<Scene>();
    let game_size = scene.game_size();

    let sig_op_cell_state = scene.sig_op_cell_state(&pos);
    let op_cell_rsx = use_memo(move || {
        match &sig_op_cell_state() {
            None => rsx!{},
            Some(cell_state) => {
        
                let mez_index =  cell_state.mez_index();
                let hi_index =  cell_state.hi_index();
                // debug!("In MaybeCell::Some {pos:?} : {:?}, (mez_index:{mez_index}, hi_index:{hi_index})", cell_state.anim);
                let base_color = cell_state.base_color.map(|base_color| match base_color {
                    ChipColor::Black  => "black_cellbase",
                    ChipColor::Blue   => "blue_cellbase",
                    ChipColor::Red    => "red_cellbase",
                    ChipColor::White  => "white_cellbase",
                    ChipColor::Yellow => "yellow_cellbase",
                });
                let chip_sequence = move |rng: Range<usize> | {
                    let Range { start, ..} = rng;
                    cell_state.chips[rng]
                        .iter()
                        .enumerate()
                        .map_while(move |(k, &chip_id)| 
                            chip_id.map(|chip_id | rsx! {
                                Fragment { key: "{chip_id.key()}",
                                    Chip {
                                        chip_id,
                                        pos: pos.chip_pos(start + k),
                                    }
                                }
                            }))
                        // .collect::<Vec<_>>()
                        // .iter()
                };
                let CellUi {anim_whole,mez_chip_group, hi_chip_group, anim_base} = match cell_state.anim {
                    None => CellUi { ..Default::default() },
                    Some(CellAnimation::Rotation {sub_milli_dur, positive, }) => CellUi { 
                        anim_whole : if (GameSize::Of2 == game_size || GameSize::Of3 == game_size) && (2,2) == (i, j) { 
                                None 
                            }
                            else { 
                                Some(rsx! {
                                    animateMotion {
                                        class: "{anim_class}",
                                        dur: ANIM_DUR + sub_milli_dur,
                                        path: {
                                            match (game_size, positive) {
                                                (GameSize::Of2 | GameSize::Of3, false) => {
                                                    match (i, j) {
                                                        // arc1n30
                                                        (3, 1) => "M 12000,-10392 a24000,12000 0 0,1 -12000, 10392",
                                                        // arc1n90
                                                        (2, 1) => "M 24000, 0     a24000,12000 0 0,1 -24000, 0",
                                                        // arc1n150
                                                        (1, 2) => "M 12000, 10392 a24000,12000 0 0,1 -12000,-10392",
                                                        // arc1n210
                                                        (1, 3) => "M-12000, 10392 a24000,12000 0 0,1  12000,-10392",
                                                        // arc1n270
                                                        (2, 3) => "M-24000, 0     a24000,12000 0 0,1  24000, 0",
                                                        // arc1n330
                                                        (3, 2) => "M-12000,-10392 a24000,12000 0 0,1  12000, 10392",

                                                        // arc1n0
                                                        (4, 1) => "M 0,    -20784 a36000,18000 0 0,1  0,     20784",
                                                        // arc1n60
                                                        (3, 0) => "M 36000,-10392 a36000,18000 0 0,1 -36000, 10392",
                                                        // arc1n120
                                                        (1, 1) => "M 36000, 10392 a36000,18000 0 0,1 -36000,-10392",
                                                        // arc1n180
                                                        (0, 3) => "M 0,     20784 a36000,18000 0 0,1  0,    -20784",
                                                        // arc1n240
                                                        (1, 4) => "M-36000, 10392 a36000,18000 0 0,1  36000,-10392",
                                                        // arc1n300
                                                        (3, 3) => "M-36000,-10392 a36000,18000 0 0,1  36000, 10392",

                                                        (_, _) => "",
                                                    }
                                                }
                                                (GameSize::Of2 | GameSize::Of3, true) => {
                                                    match (i, j) {
                                                        //  arc1p30
                                                        (2, 3) => "M 12000, 10392 a24000,12000 0 0,0 -12000,-10392",
                                                        //  arc1p90
                                                        (1, 3) => "M 24000, 0     a24000,12000 0 0,0 -24000, 0",
                                                        //  arc1p150
                                                        (1, 2) => "M 12000,-10392 a24000,12000 0 0,0 -12000, 10392",
                                                        //  arc1p210
                                                        (2, 1) => "M-12000,-10392 a24000,12000 0 0,0  12000, 10392",
                                                        //  arc1p270
                                                        (3, 1) => "M-24000, 0     a24000,12000 0 0,0  24000, 0",
                                                        //  arc1p330
                                                        (3, 2) => "M-12000, 10392 a24000,12000 0 0,0  12000,-10392",

                                                        // arc1p0
                                                        (3, 3) => "M 0,     20784 a36000,18000 0 0,0  0,    -20784",
                                                        // arc1n60
                                                        (1, 4) => "M 36000, 10392 a36000,18000 0 0,0 -36000,-10392",
                                                        // arc1n120
                                                        (0, 3) => "M 36000,-10392 a36000,18000 0 0,0 -36000, 10392",
                                                        // arc1n180
                                                        (1, 1) => "M 0,    -20784 a36000,18000 0 0,0  0,     20784",
                                                        // arc1n240
                                                        (3, 0) => "M-36000,-10392 a36000,18000 0 0,0  36000, 10392",
                                                        // arc1n300
                                                        (4, 1) => "M-36000, 10392 a36000,18000 0 0,0  36000,-10392",

                                                        (_, _) => "",
                                                    }
                                                }
                                            }
                                        },
                                    }
                                })
                            }, 
                        anim_base: Some(rsx!{
                            animate {
                                class: "{anim_class}",
                                attribute_name: "rx",
                                values: CELLBASE_X_ROT_ANIM_VALUES,
                                dur: ANIM_DUR + sub_milli_dur,
                            }
                            animate {
                                class: "{anim_class}",
                                attribute_name: "ry",
                                values: CELLBASE_Y_ROT_ANIM_VALUES,
                                dur: ANIM_DUR + sub_milli_dur,
                            }
                        }), 
                        ..Default::default() 
                    },
                    Some(CellAnimation::Snow { sub_milli_dur, .. }) => CellUi { 
                        mez_chip_group : Some(rsx! {
                            g {
                                id: "mez_{cell_id()}",
                                transform: "translate(0,0)",
                                {chip_sequence(mez_index..hi_index)}
                                // {chip_sequence(hi_index..CELL_SIZE).iter()}
                                animateTransform {
                                    class: "{anim_class}",
                                    attribute_name: "transform",
                                    r#type: "translate",
                                    from: "0 -{pos.chip_pos(mez_index).y()}",
                                    to: "0 0",
                                    begin: "0s",
                                    dur: ANIM_DUR + sub_milli_dur,
                                }
                            }
                        }), 
                        ..Default::default()
                    },
                    Some(CellAnimation::Cut { sub_milli_dur, .. }) => CellUi { 
                        mez_chip_group : Some(rsx! {
                            g {
                                id: "mez_{cell_id()}",
                                transform: "translate(0,0)",
                                {chip_sequence(mez_index..hi_index)}
                                animateTransform {
                                    class: "{anim_class}",
                                    attribute_name: "transform",
                                    r#type: "translate",
                                    from: "0 -{pos.chip_pos(mez_index).y()}",
                                    to: "0 0",
                                    begin: "0s",
                                    dur: ANIM_DUR + sub_milli_dur,
                                }
                            }
                        }), 
                        anim_base: Some(rsx!{
                            animate {
                                class: "{anim_class}",
                                attribute_name: "rx",
                                values: CELLBASE_X_TRANS_ANIM_VALUES,
                                dur: ANIM_DUR + sub_milli_dur,
                            }
                            animate {
                                class: "{anim_class}",
                                attribute_name: "ry",
                                values: CELLBASE_Y_TRANS_ANIM_VALUES,
                                dur: ANIM_DUR + sub_milli_dur,
                            }
                        }), 
                        ..Default::default()
                    },
                    Some(CellAnimation::SpliceIn { sub_milli_dur, off, .. }) => CellUi { 
                        mez_chip_group : {
                            let anim_dur = ANIM_DUR + sub_milli_dur;
                            let half_anim_dur  = anim_dur / 2.;
                            let third_anim_dur = anim_dur / 3.;
                            let sixth_anim_dur = anim_dur / 6.;
                            
                            let cell_off = off.cell_off();
                            let src_dx = cell_off.dx();
                            let src_dz = off.dz();
                            let dy0 = off.dy();
                            let (dy1, anim_dur0) = if src_dz > 0 { (dy0 - src_dz - CHIP_Y_CLEARANCE, third_anim_dur) } else { (dy0 - CHIP_Y_CLEARANCE, sixth_anim_dur) };
                            let (dy2, anim_dur2) = if src_dz > 0 { (-CHIP_Y_CLEARANCE, sixth_anim_dur) } else { (src_dz - CHIP_Y_CLEARANCE, third_anim_dur) };
                            Some(rsx! {
                                g {
                                    id: "mez_{cell_id()}",
                                    transform: "translate(0,0)",
                                    {chip_sequence(mez_index..hi_index)}
                                    animateTransform {
                                        id: "mez_{cell_id()}_anim0",
                                        class: "{anim_class}",
                                        attribute_name: "transform",
                                        r#type: "translate",
                                        from: "{src_dx} {dy0}",
                                        to: "{src_dx} {dy1}",
                                        begin: "0s",
                                        dur: "{anim_dur0}s",
                                    }
                                    animateTransform {
                                        id: "mez_{cell_id()}_anim1",
                                        attribute_name: "transform",
                                        r#type: "translate",
                                        from: "{src_dx} {dy1}",
                                        to: "0 {dy2}",
                                        begin: "mez_{cell_id()}_anim0.end",
                                        dur: "{half_anim_dur}s",
                                    }
                                    animateTransform {
                                        attribute_name: "transform",
                                        r#type: "translate",
                                        from: "0 {dy2}",
                                        to: "0 0",
                                        begin: "mez_{cell_id()}_anim1.end",
                                        dur: "{anim_dur2}s",
                                    }
                                }
                            }
                        )}, 
                        hi_chip_group : Some(rsx! {
                            g {
                                id: "hi_{cell_id()}",
                                transform: "translate(0,0)",
                                {chip_sequence(hi_index..CELL_SIZE)}
                                animateTransform {
                                    class: "{anim_class}",
                                    attribute_name: "transform",
                                    r#type: "translate",
                                    from: "0 -{pos.chip_pos(hi_index).y()}",
                                    to: "0 0",
                                    begin: "0s",
                                    dur: ANIM_DUR + sub_milli_dur,
                                }
                            }
                        }), 
                        anim_base: Some(rsx!{
                            animate {
                                class: "{anim_class}",
                                attribute_name: "rx",
                                values: CELLBASE_X_TRANS_ANIM_VALUES,
                                dur: ANIM_DUR + sub_milli_dur,
                            }
                            animate {
                                class: "{anim_class}",
                                attribute_name: "ry",
                                values: CELLBASE_Y_TRANS_ANIM_VALUES,
                                dur: ANIM_DUR + sub_milli_dur,
                            }
                        }), 
                        ..Default::default()
                    },
                    // _ => CellUi { ..Default::default() }
                };
                
                rsx!{
                    document::Link { rel: "stylesheet", href: CELL_CSS }

                    g { id: "whole_{cell_id()}",

                        ellipse {
                            class: "cellbase",
                            rx: 11880,
                            ry: 6000,
                            cx: pos.x(),
                            cy: pos.y(),
                            class: if let Some(color_class) = base_color { "{color_class}" },
                            {anim_base}
                        }
                        {chip_sequence(0..mez_index)}
                        {mez_chip_group}
                        {hi_chip_group}
                        {anim_whole}
                    }
                }
            }
        }
    });
    use_effect(move || {
        if let Some(cell_state) = &sig_op_cell_state()  &&  cell_state.anim.is_some() {
            // Spawn a future to handle the delay
            spawn(async move {
                let begin_el = format!("console.log('{}.beginElement()',Array.from(document.getElementsByClassName('{}'), (el) => el.beginElement())); return'27';",anim_class(),anim_class() );
                // debug!("eval-ing : {begin_el:?}" );
                let eval = document::eval(&begin_el);
                if let Err(e) = eval.await {
                    debug!("Error eval-ing  {}: {e:?}", anim_class());
                }
            });
        }
    });

    rsx!{
        {op_cell_rsx}
    }
}

