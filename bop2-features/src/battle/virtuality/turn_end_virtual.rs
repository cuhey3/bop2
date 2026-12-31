use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::battle::virtuality::initiative_inner::InitiativeInner;
use crate::battle::virtuality::{InputConvert, Virtual};

#[derive(Clone)]
pub struct TurnEndVirtual {
    last_initiative_position: usize,
}

impl TurnEndVirtual {
    pub fn new(player_len: usize) -> Self {
        Self {
            last_initiative_position: player_len - 1,
        }
    }
}

impl Virtual for TurnEndVirtual {
    fn get_legal_move_number(
        &mut self,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> usize {
        // 呼び出し側で固定で 0 を返す
        unreachable!()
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
        for status in status_list.iter_mut() {
            status.gain();
        }
        // println!("\nturn end\n");
        true
    }

    fn convert_input(
        &mut self,
        input_convert: &mut InputConvert,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) {
    }
}
