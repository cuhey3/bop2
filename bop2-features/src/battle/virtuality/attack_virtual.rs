use crate::battle::status::battle_status_common::BattleStatusCommon;
use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::battle::virtuality::initiative_inner::InitiativeInner;
use crate::battle::virtuality::{InputConvert, Virtual};

#[derive(Clone)]
pub struct AttackVirtual {
    last_initiative_position: usize,
    memo_living_enemy_status_indexes: Vec<usize>,
    memo_last_one_and_can_beat: bool,
}

impl AttackVirtual {
    pub fn new(player_len: usize) -> Self {
        Self {
            last_initiative_position: player_len - 1,
            memo_living_enemy_status_indexes: vec![],
            memo_last_one_and_can_beat: false,
        }
    }

    pub fn get_legal_move_number_common_logic(
        &mut self,
        count_mode: bool,
        mut input_convert: Option<&mut InputConvert>,
        input_move_number: usize,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> usize {
        if count_mode {
            self.memo_living_enemy_status_indexes =
                BattleStatusCommon::get_living_enemy_indexes_static(status_index, status_list);
            self.memo_last_one_and_can_beat = self.memo_living_enemy_status_indexes.len() == 1
                && status_list[status_index]
                    .can_beat_this_attack(&status_list[self.memo_living_enemy_status_indexes[0]]);
            if self.memo_last_one_and_can_beat {
                // 残りの 1 人に必ず攻撃するから 1 手しかない
                1
            } else {
                // 生きている敵の数 + 「(前回攻撃スキップしていないならば)攻撃しない」の選択肢がある
                self.memo_living_enemy_status_indexes.len()
                    + if status_list[status_index].can_skip_attack() {
                        1
                    } else {
                        0
                    }
            }
        } else {
            if input_convert.is_none() {
                if input_move_number == self.memo_living_enemy_status_indexes.len() {
                    println!("player {} no attack", status_index);
                    status_list[status_index].no_attack_gain();
                    status_list[status_index].set_can_skip_attack(false);
                } else {
                    let target_index = self.memo_living_enemy_status_indexes[input_move_number];
                    let damage = status_list[status_index].calc_damage(&status_list[target_index]);
                    status_list[target_index].damage(damage);
                    status_list[status_index].set_can_skip_attack(true);
                }
                0
            } else {
                let input_convert = input_convert.as_mut().unwrap();
                // input_move_number を vec![has_attack, target_index] に変換を試みる
                if input_convert.is_number_to_vec() {
                    let input_move_number = input_convert.get_mut_input_number();
                    if *input_move_number == self.memo_living_enemy_status_indexes.len() {
                        input_convert.set_result_vec(vec![0, 0]);
                        input_convert.set_is_success(true);
                        0
                    } else {
                        let target_index =
                            self.memo_living_enemy_status_indexes[*input_move_number];
                        input_convert.set_result_vec(vec![1, target_index]);
                        input_convert.set_is_success(true);
                        0
                    }
                } else {
                    // vec![has_attack, target_index] を input_move_number に変換を試みる
                    let input_vec = input_convert.get_mut_input_vec();
                    if input_vec[0] == 0 {
                        input_convert
                            .set_result_number(self.memo_living_enemy_status_indexes.len());
                        input_convert.set_is_success(true);
                        0
                    } else {
                        let target_index = input_vec[1];
                        let input_index = self
                            .memo_living_enemy_status_indexes
                            .iter()
                            .enumerate()
                            .find_map(|(input_index, status_index)| {
                                if status_index == &target_index {
                                    Some(input_index)
                                } else {
                                    None
                                }
                            })
                            .unwrap();
                        input_convert.set_result_number(input_index);
                        input_convert.set_is_success(true);
                        0
                    }
                }
            }
        }
    }
}

impl Virtual for AttackVirtual {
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
        let phase_is_end = initiative_position == self.last_initiative_position;
        if status_list[status_index].is_lose() {
            return phase_is_end;
        }
        let _ = self.get_legal_move_number_common_logic(
            false,
            None,
            move_number,
            status_index,
            status_list,
        );
        phase_is_end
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

    // vec![has_attack, target_index] 形式
    fn virtual_vec_input(
        &mut self,
        vec_input: Vec<usize>,
        initiative_position: usize,
        status_index: usize,
        _turn_number: usize,
        _initiative_inner: &mut InitiativeInner,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> bool {
        let phase_end = initiative_position == self.last_initiative_position;
        if status_list[status_index].is_lose() {
            return phase_end;
        }
        self.memo_living_enemy_status_indexes[vec_input[1]];
        let target_index = self.memo_living_enemy_status_indexes[vec_input[1]];
        if vec_input[0] == 0 {
            status_list[status_index].no_attack_gain();
            status_list[status_index].set_can_skip_attack(false);
        } else {
            let damage = status_list[status_index].calc_damage(&status_list[target_index]);
            status_list[target_index].damage(damage);
            status_list[status_index].set_can_skip_attack(true);
        }
        phase_end
    }
}
