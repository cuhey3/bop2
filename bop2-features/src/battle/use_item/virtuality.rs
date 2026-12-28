use crate::battle::status::battle_status_common::BattleStatusCommon;
use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::battle::virtuality::initiative_inner::InitiativeInner;
use crate::battle::virtuality::item_inner::TargetType;
use crate::battle::virtuality::{InputConvert, Virtual};
use wasm_bindgen_test::console_log;

#[derive(Clone)]
pub struct UseItemVirtual {
    last_initiative_position: usize,
}

impl UseItemVirtual {
    pub fn new(player_len: usize) -> Self {
        Self {
            last_initiative_position: player_len - 1,
        }
    }

    pub fn has_can_use_items(&self, status_list: &Vec<BattleStatusInner>) -> bool {
        status_list.iter().any(|battle_status_inner| {
            battle_status_inner
                .get_item_inners()
                .iter()
                .any(|item_inner| !item_inner.is_used())
        })
    }

    pub fn get_legal_move_number_common_logic(
        &mut self,
        count_mode: bool,
        mut input_convert: Option<&mut InputConvert>,
        mut input_move_number: usize,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> usize {
        let mut move_count = 0;
        let item_inners = status_list[status_index].get_item_inners();
        let mut to_use_item_index = None;
        let mut has_can_use_item = false;
        for (item_index, item_inner) in item_inners.iter().enumerate() {
            if item_inner.is_used() {
                continue;
            }
            if !has_can_use_item {
                has_can_use_item = true;
                if count_mode {
                    move_count += 1;
                } else {
                    if input_convert.is_none() {
                        if input_move_number == 0 {
                            break;
                        }
                    } else {
                        let input_convert = input_convert.as_mut().unwrap();
                        // input_move_number を vec![use_flag, item_index, amount] に変換を試みる
                        if input_convert.is_number_to_vec() {
                            let input_move_number = input_convert.get_mut_input_number();
                            if *input_move_number == 0 {
                                input_convert.set_result_vec(vec![0, 0, 0]);
                                input_convert.set_is_success(true);
                                return 0;
                            } else {
                                *input_move_number -= 1;
                            }
                        } else {
                            // vec![item_index, amount] を input_move_number に変換を試みる
                            let input_vec = input_convert.get_mut_input_vec();
                            if input_vec[0] == 0 {
                                input_convert.set_is_success(true);
                                return 0;
                            } else {
                                let result_number = input_convert.get_mut_result_number();
                                *result_number += 1;
                            }
                        }
                    }
                }
            }
            match item_inner.get_target_type() {
                TargetType::Nothing => {
                    if count_mode {
                        move_count += 1;
                    } else {
                        if input_convert.is_none() {
                            if input_move_number == 0 {
                                to_use_item_index = Some(item_index);
                                break;
                            } else {
                                input_move_number -= 1;
                            }
                        } else {
                            let input_convert = input_convert.as_mut().unwrap();
                            // input_move_number を vec![item_index, amount] に変換を試みる
                            if input_convert.is_number_to_vec() {
                                let input_move_number = input_convert.get_mut_input_number();
                                if *input_move_number == 0 {
                                    input_convert.set_result_vec(vec![1, item_index, 0]);
                                    input_convert.set_is_success(true);
                                    return 0;
                                } else {
                                    *input_move_number -= 1;
                                }
                            } else {
                                // vec![item_index, amount] を input_move_number に変換を試みる
                                let input_vec = input_convert.get_mut_input_vec();
                                if input_vec[1] == item_index {
                                    input_convert.set_is_success(true);
                                    return 0;
                                } else {
                                    let result_number = input_convert.get_mut_result_number();
                                    *result_number += 1;
                                }
                            }
                        }
                    }
                }
                TargetType::LivingEnemy => {
                    let living_enemy_status_indexes =
                        BattleStatusCommon::get_living_enemy_indexes_static(
                            status_index,
                            status_list,
                        );
                    if count_mode {
                        move_count += living_enemy_status_indexes.len();
                    } else {
                        if input_convert.is_none() {
                            if input_move_number < living_enemy_status_indexes.len() {
                                to_use_item_index = Some(item_index);
                                break;
                            } else {
                                input_move_number -= living_enemy_status_indexes.len();
                            }
                        } else {
                            let input_convert = input_convert.as_mut().unwrap();
                            // input_move_number を vec![item_index, target_index] に変換を試みる
                            if input_convert.is_number_to_vec() {
                                let input_move_number = input_convert.get_mut_input_number();
                                if *input_move_number < living_enemy_status_indexes.len() {
                                    let target_index = *input_move_number;
                                    input_convert.set_result_vec(vec![1, item_index, target_index]);
                                    input_convert.set_is_success(true);
                                    return 0;
                                } else {
                                    *input_move_number -= living_enemy_status_indexes.len();
                                }
                            } else {
                                // vec![item_index, target_index] を input_move_number に変換を試みる
                                let input_vec = input_convert.get_mut_input_vec();
                                if input_vec[1] == item_index {
                                    let target_index = input_vec[2];
                                    let result_number = input_convert.get_mut_result_number();
                                    *result_number += target_index;
                                    input_convert.set_is_success(true);
                                    return 0;
                                } else {
                                    let result_number = input_convert.get_mut_result_number();
                                    *result_number += living_enemy_status_indexes.len();
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(item_index) = to_use_item_index {
            let to_use_item_inner =
                &mut status_list[status_index].get_mut_item_inners()[item_index];
            to_use_item_inner.set_used();
            println!(
                "player{} use item {:?} to {}",
                status_index, to_use_item_inner, input_move_number
            );
            to_use_item_inner.clone().input_item_move_number(
                input_move_number,
                status_index,
                status_list,
            );
            println!("status list updated\n {:#?}", status_list);
        } else {
            println!("item use skipped");
        }
        move_count
    }
}

impl Virtual for UseItemVirtual {
    fn get_legal_move_number(
        &mut self,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> usize {
        if status_list[status_index].is_lose() {
            return 0;
        }
        self.get_legal_move_number_common_logic(true, None, 0, status_index, status_list)
    }

    fn virtual_input(
        &mut self,
        move_number: usize,
        initiative_position: usize,
        status_index: usize,
        turn_number: usize,
        initiative_inner: &mut InitiativeInner,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> bool {
        if status_list[status_index].is_lose() {
            return initiative_position == self.last_initiative_position;
        }
        let _ = self.get_legal_move_number_common_logic(
            false,
            None,
            move_number,
            status_index,
            status_list,
        );
        initiative_position == self.last_initiative_position
    }

    fn convert_input(
        &mut self,
        input_convert: &mut InputConvert,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) {
        self.get_legal_move_number_common_logic(
            false,
            Some(input_convert),
            0,
            status_index,
            status_list,
        );
    }

    // 形式 vec![use_flag, item_index, target_index]
    fn virtual_vec_input(
        &mut self,
        vec_input: Vec<usize>,
        initiative_position: usize,
        status_index: usize,
        _turn_number: usize,
        _initiative_inner: &mut InitiativeInner,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> bool {
        console_log!("use_item virtual vec input start 1: {:?}", vec_input);
        let phase_end = initiative_position == self.last_initiative_position;
        let use_flag = vec_input[0];
        if use_flag == 0 {
            return phase_end;
        }
        console_log!("use_item virtual vec input start 2");
        let item_index = vec_input[1];
        let target_index = vec_input[2];
        let to_use_item_inner = &mut status_list[status_index].get_mut_item_inners()[item_index];
        console_log!("use_item virtual vec input start 3");
        to_use_item_inner.set_used();
        println!(
            "player{} use item {:?} to {}",
            status_index, to_use_item_inner, target_index
        );
        to_use_item_inner
            .clone()
            .input_item_move_number(target_index, status_index, status_list);
        println!("status list updated\n {:#?}", status_list);

        phase_end
    }
}
