pub mod attack_virtual;
pub mod initiative_inner;
pub mod item_inner;
pub mod turn_end_virtual;

use crate::battle::status::battle_status_inner::BattleStatusInner;
use initiative_inner::InitiativeInner;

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
