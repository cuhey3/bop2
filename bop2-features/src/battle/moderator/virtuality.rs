use crate::battle::auction::virtuality::AuctionVirtual;
use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::battle::use_item::virtuality::UseItemVirtual;
use crate::battle::virtuality::attack_virtual::AttackVirtual;
use crate::battle::virtuality::initiative_inner::InitiativeInner;
use crate::battle::virtuality::turn_end_virtual::TurnEndVirtual;
use crate::battle::virtuality::{InputConvert, Virtual};
use crate::overall::item::Item;
use wasm_bindgen_test::console_log;

#[derive(Clone)]
pub struct ModeratorVirtual {
    last_initiative_position: usize,
    phase: ModeratorVirtualPhase,
    initiative_inner: InitiativeInner,
    initiative_position: usize,
    turn_number: usize,
    auction_virtual: AuctionVirtual,
    attack_virtual: AttackVirtual,
    use_item_virtual: UseItemVirtual,
    turn_end_virtual: TurnEndVirtual,
}

impl ModeratorVirtual {
    pub fn new(player_len: usize, items: Vec<Item>) -> ModeratorVirtual {
        let item_inner = items
            .into_iter()
            .map(|item| item.into())
            .collect::<Vec<_>>();
        ModeratorVirtual {
            last_initiative_position: player_len - 1,
            phase: ModeratorVirtualPhase::Auction,
            initiative_inner: InitiativeInner::new(player_len),
            initiative_position: 0,
            turn_number: 1,
            auction_virtual: AuctionVirtual::new(player_len, item_inner),
            attack_virtual: AttackVirtual::new(player_len),
            use_item_virtual: UseItemVirtual::new(player_len),
            turn_end_virtual: TurnEndVirtual::new(player_len),
        }
    }

    pub fn get_turn_number(&self) -> usize {
        self.turn_number
    }

    pub fn get_legal_move_number_wrapper(
        &mut self,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> (usize, usize) {
        loop {
            let status_index = self
                .initiative_inner
                .get_player_index(self.initiative_position);
            let number = self.get_legal_move_number(status_index, status_list);

            if number == 0 {
                // 合法手 0 状態で Winner がいることは想定していない
                self.virtual_input_wrapper(0, status_list);
            } else {
                console_log!(
                    "current initiative: {:?} of {}(status_index: {})",
                    self.initiative_inner.get_player_index_ordered(),
                    self.initiative_position,
                    status_index
                );
                return (number, status_index);
            }
        }
    }

    pub fn virtual_input_specific(
        &mut self,
        move_number: usize,
        initiative_position: usize,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> bool {
        match self.phase {
            ModeratorVirtualPhase::Auction => self.auction_virtual.virtual_input(
                move_number,
                initiative_position,
                status_index,
                self.turn_number,
                &mut self.initiative_inner,
                status_list,
            ),
            ModeratorVirtualPhase::UseItem => self.use_item_virtual.virtual_input(
                move_number,
                initiative_position,
                status_index,
                self.turn_number,
                &mut self.initiative_inner,
                status_list,
            ),
            ModeratorVirtualPhase::Attack => self.attack_virtual.virtual_input(
                move_number,
                initiative_position,
                status_index,
                self.turn_number,
                &mut self.initiative_inner,
                status_list,
            ),
            ModeratorVirtualPhase::TurnEnd => self.turn_end_virtual.virtual_input(
                move_number,
                initiative_position,
                status_index,
                self.turn_number,
                &mut self.initiative_inner,
                status_list,
            ),
        }
    }

    pub fn virtual_vec_input_specific(
        &mut self,
        vec_input: Vec<usize>,
        initiative_position: usize,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> bool {
        match self.phase {
            ModeratorVirtualPhase::Auction => self.auction_virtual.virtual_vec_input(
                vec_input,
                initiative_position,
                status_index,
                self.turn_number,
                &mut self.initiative_inner,
                status_list,
            ),
            ModeratorVirtualPhase::UseItem => self.use_item_virtual.virtual_vec_input(
                vec_input,
                initiative_position,
                status_index,
                self.turn_number,
                &mut self.initiative_inner,
                status_list,
            ),
            ModeratorVirtualPhase::Attack => self.attack_virtual.virtual_vec_input(
                vec_input,
                initiative_position,
                status_index,
                self.turn_number,
                &mut self.initiative_inner,
                status_list,
            ),
            ModeratorVirtualPhase::TurnEnd => self.turn_end_virtual.virtual_vec_input(
                vec_input,
                initiative_position,
                status_index,
                self.turn_number,
                &mut self.initiative_inner,
                status_list,
            ),
        }
    }

    pub fn virtual_input_wrapper(
        &mut self,
        move_number: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> (bool, usize) {
        let phase_end = self.virtual_input_specific(
            move_number,
            self.initiative_position,
            self.initiative_inner
                .get_player_index(self.initiative_position),
            status_list,
        );
        let winner_player_index = self.get_winner_by_hp(status_list);
        if let Some(winner_player_index) = winner_player_index {
            return (true, winner_player_index);
        }
        if phase_end {
            self.phase_end_logic(status_list);
        } else {
            self.phase_continue_logic();
        }
        self.while_turn_end_logic(status_list)
    }

    pub fn vec_input_wrapper(
        &mut self,
        vec_input: Vec<usize>,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> (bool, usize) {
        console_log!("moderator virtual vec input wrapper");
        let phase_end = self.virtual_vec_input_specific(
            vec_input,
            self.initiative_position,
            self.initiative_inner
                .get_player_index(self.initiative_position),
            status_list,
        );
        let winner_player_index = self.get_winner_by_hp(status_list);
        if let Some(winner_player_index) = winner_player_index {
            return (true, winner_player_index);
        }
        if phase_end {
            self.phase_end_logic(status_list);
        } else {
            self.phase_continue_logic();
        }
        self.while_turn_end_logic(status_list)
    }

    pub fn get_phase_str(&self) -> String {
        format!("{:?}", self.phase)
    }

    pub fn get_phase(&self) -> &ModeratorVirtualPhase {
        &self.phase
    }

    pub fn get_initiative_position(&self) -> usize {
        self.initiative_position
    }

    pub fn phase_end_logic(&mut self, status_list: &mut Vec<BattleStatusInner>) {
        // println!("phase end");
        match self.phase {
            ModeratorVirtualPhase::Auction => {
                // println!(
                //     "phase end auction: update_flag {}",
                //     self.initiative_inner.update_flag
                // );
                self.initiative_position = 0;
                self.initiative_inner.update_on_phase_end();
                if self.turn_number > 2 || !self.auction_virtual.has_listing_items() {
                    if self.use_item_virtual.has_can_use_items(status_list) {
                        self.phase = ModeratorVirtualPhase::UseItem;
                    } else {
                        self.phase = ModeratorVirtualPhase::Attack;
                    }
                } else {
                    self.phase = ModeratorVirtualPhase::TurnEnd;
                }
            }
            ModeratorVirtualPhase::UseItem => {
                self.phase = ModeratorVirtualPhase::Attack;
                self.initiative_position = 0;
                self.initiative_inner.update_on_phase_end();
            }
            ModeratorVirtualPhase::Attack => {
                self.phase = ModeratorVirtualPhase::TurnEnd;
                self.initiative_position = 0;
                self.initiative_inner.update_on_phase_end();
            }
            ModeratorVirtualPhase::TurnEnd => {
                self.turn_number += 1;
                if self.auction_virtual.has_listing_items() {
                    self.phase = ModeratorVirtualPhase::Auction;
                } else if self.use_item_virtual.has_can_use_items(status_list) {
                    self.phase = ModeratorVirtualPhase::UseItem;
                } else {
                    self.phase = ModeratorVirtualPhase::Attack;
                }
            }
        }
    }

    pub fn phase_continue_logic(&mut self) {
        if self.last_initiative_position == self.initiative_position {
            self.initiative_position = 0;
        } else {
            self.initiative_position += 1;
        }
    }

    pub fn get_winner_by_hp(&mut self, status_list: &mut Vec<BattleStatusInner>) -> Option<usize> {
        let mut winner_player_index = None;
        for player_index in self.initiative_inner.get_player_index_ordered().iter() {
            if !status_list[*player_index].is_lose() {
                if winner_player_index.is_some() {
                    winner_player_index = None;
                    break;
                }
                winner_player_index = Some(*player_index);
            }
        }
        winner_player_index
    }

    pub fn while_turn_end_logic(
        &mut self,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> (bool, usize) {
        while matches!(self.phase, ModeratorVirtualPhase::TurnEnd) {
            let (has_winner, winner_index) = self.virtual_input_wrapper(0, status_list);
            if has_winner {
                return (has_winner, winner_index);
            }
        }
        (false, 0)
    }
}

impl Virtual for ModeratorVirtual {
    fn get_legal_move_number(
        &mut self,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> usize {
        match self.phase {
            ModeratorVirtualPhase::Auction => self
                .auction_virtual
                .get_legal_move_number(status_index, status_list),
            ModeratorVirtualPhase::UseItem => self
                .use_item_virtual
                .get_legal_move_number(status_index, status_list),
            ModeratorVirtualPhase::Attack => self
                .attack_virtual
                .get_legal_move_number(status_index, status_list),
            ModeratorVirtualPhase::TurnEnd => 0,
        }
    }

    fn convert_input(
        &mut self,
        input_convert: &mut InputConvert,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) {
        match self.phase {
            ModeratorVirtualPhase::Auction => {
                self.auction_virtual
                    .convert_input(input_convert, status_index, status_list)
            }
            ModeratorVirtualPhase::UseItem => {
                self.use_item_virtual
                    .convert_input(input_convert, status_index, status_list)
            }
            ModeratorVirtualPhase::Attack => {
                self.attack_virtual
                    .convert_input(input_convert, status_index, status_list)
            }
            ModeratorVirtualPhase::TurnEnd => unreachable!(),
        }
    }
}

#[derive(Debug, Clone)]
enum ModeratorVirtualPhase {
    Auction,
    UseItem,
    Attack,
    TurnEnd,
}
