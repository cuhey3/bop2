pub mod attack_virtual;
pub mod auction_virtual;
pub mod battle_status_inner;
pub mod item_inner;
pub mod moderator_virtual;
pub mod turn_end_virtual;
pub mod use_item_virtual;
use crate::battle::virtuality::battle_status_inner::BattleStatusInner;

#[derive(Clone)]
pub struct InitiativeInner {
    player_index_ordered: Vec<usize>,
    next_initiative: Vec<usize>,
    update_flag: bool,
}

pub struct InputConvert {
    is_number_to_vec: bool,
    input_vec: Vec<usize>,
    input_number: usize,
    result_vec: Vec<usize>,
    result_number: usize,
    is_success: bool,
}

impl InputConvert {
    pub fn new_to_vec(input_number: usize) -> InputConvert {
        InputConvert {
            is_number_to_vec: true,
            input_vec: vec![],
            input_number,
            result_vec: vec![],
            result_number: 0,
            is_success: false,
        }
    }

    pub fn new_to_number(input_vec: Vec<usize>) -> InputConvert {
        InputConvert {
            is_number_to_vec: false,
            input_vec,
            input_number: 0,
            result_vec: vec![],
            result_number: 0,
            is_success: false,
        }
    }

    pub fn is_number_to_vec(&self) -> bool {
        self.is_number_to_vec
    }

    pub fn get_mut_input_number(&mut self) -> &mut usize {
        &mut self.input_number
    }

    pub fn get_mut_input_vec(&mut self) -> &mut Vec<usize> {
        &mut self.input_vec
    }
    pub fn get_result_vec(&self) -> &Vec<usize> {
        &self.result_vec
    }

    pub fn set_result_vec(&mut self, result_vec: Vec<usize>) {
        self.result_vec = result_vec;
    }

    pub fn get_mut_result_number(&mut self) -> &mut usize {
        &mut self.result_number
    }
    pub fn get_result_number(&self) -> usize {
        self.result_number
    }

    pub fn set_result_number(&mut self, result_number: usize) {
        self.result_number = result_number;
    }

    pub fn is_success(&self) -> bool {
        self.is_success
    }

    pub fn set_is_success(&mut self, success: bool) {
        self.is_success = success;
    }
}

impl InitiativeInner {
    pub fn new(player_len: usize) -> Self {
        InitiativeInner {
            player_index_ordered: (0..player_len).collect(),
            next_initiative: (0..player_len).collect(),
            update_flag: false,
        }
    }

    pub fn update_on_phase_end(&mut self) {
        if self.update_flag {
            println!(
                "player_index_orderd(before update) {:?}",
                self.player_index_ordered
            );
            self.player_index_ordered = self.next_initiative.clone();
            println!(
                "player_index_orderd(after update) {:?}",
                self.player_index_ordered
            );
            self.update_flag = false;
        }
    }

    pub fn get_player_index(&self, initiative_position: usize) -> usize {
        self.player_index_ordered[initiative_position]
    }
}

pub trait Virtual {
    fn get_legal_move_number(
        &mut self,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> usize;

    fn virtual_input(
        &mut self,
        _move_number: usize,
        _initiative_position: usize,
        _status_index: usize,
        _turn_number: usize,
        _initiative_inner: &mut InitiativeInner,
        _status_list: &mut Vec<BattleStatusInner>,
    ) -> bool {
        unreachable!()
    }

    fn convert_input(
        &mut self,
        input_convert: &mut InputConvert,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    );

    fn virtual_vec_input(
        &mut self,
        _vec_input: Vec<usize>,
        _initiative_position: usize,
        _status_index: usize,
        _turn_number: usize,
        _initiative_inner: &mut InitiativeInner,
        _status_list: &mut Vec<BattleStatusInner>,
    ) -> bool {
        unreachable!()
    }
}
