use crate::battle::features::battle_init::ModeratorArg;
use crate::battle::moderator::virtuality::ModeratorVirtual;
use crate::battle::status::battle_status_common::BattleStatusCommon;
use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::battle::virtuality::{InputConvert, Virtual};
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::bop2_inquiries::BoP2Inquiries;
use crate::overall::bop2_inquiry_data::{AttackInquiryData, BidInquiryData, UseItemInquiryData};
use crate::overall::item::{Effect, Item};
use my_feature_core::Order;
use my_feature_core::feature::feature_command::FeatureCommand;
use my_feature_core::feature::inquiry::Inquiry;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput, FeatureSignature};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::element_feature_commands::ElementFeatureCommands;
use rand::SeedableRng;
use rand::prelude::SmallRng;
use wasm_bindgen_test::console_log;

enum ModeratorPhase {
    StartUp,
    Moderate,
    WaitInput,
    WaitUpdate,
}
pub struct ModeratorFeature {
    phase: ModeratorPhase,
    common: FeatureCommon,
    auction_feature_id: FeatureId,
    use_item_feature_id: FeatureId,
    moderator_virtual: ModeratorVirtual,
    status_feature_ids: Vec<FeatureId>,
    status_inner_list: Vec<BattleStatusInner>,
    index_is_cpu_player: Vec<bool>,
    items: Vec<Item>,
    rng: SmallRng,
    notified_turn_number: usize,
    notified_initiative: Vec<usize>,
    notified_phase_str: String,
}

impl ModeratorFeature {
    pub fn new(
        feature_id: FeatureId,
        auction_feature_id: FeatureId,
        use_item_feature_id: FeatureId,
        status_feature_ids: Vec<FeatureId>,
        status_inner_list: Vec<BattleStatusInner>,
        moderator_arg: ModeratorArg,
        items: Vec<Item>,
    ) -> Result<Self, FeatureError> {
        let player_number = moderator_arg.get_player_number();
        let mut index_is_cpu_player = if moderator_arg.has_cpu() {
            vec![true; player_number]
        } else {
            vec![false; player_number]
        };
        let seed = moderator_arg.get_seed();
        index_is_cpu_player[0] = false;
        Ok(ModeratorFeature {
            phase: ModeratorPhase::StartUp,
            common: FeatureCommon::new(feature_id),
            moderator_virtual: ModeratorVirtual::new(
                moderator_arg.get_player_number(),
                items.clone(),
            ),
            items,
            auction_feature_id,
            use_item_feature_id,
            status_feature_ids,
            status_inner_list,
            index_is_cpu_player,
            rng: SmallRng::seed_from_u64(seed),
            notified_turn_number: 0,
            notified_initiative: vec![],
            notified_phase_str: "".to_owned(),
        })
    }

    pub fn get_signature_static() -> &'static str {
        "ModeratorFeature"
    }

    pub fn get_current_input_status_index(&mut self) -> usize {
        let (_, status_index) = self
            .moderator_virtual
            .get_legal_move_number_wrapper(&mut self.status_inner_list);
        status_index
    }

    pub fn notify_phase_str(&mut self) {
        let phase_str = self.moderator_virtual.get_phase_str();
        if phase_str != self.notified_phase_str {
            self.notify_and_update_notified("phase_str");
        }
    }

    pub fn notify_turn_number(&mut self) {
        // TODO
        // pop() する関係で phase_str を先に送信している
        self.notify_phase_str();
        let current_turn_number = self.moderator_virtual.get_turn_number();
        if current_turn_number != self.notified_turn_number {
            self.notify_and_update_notified("turn_number");
        }
    }

    pub fn notify_initiative(&mut self) {
        let current_initiative = self.moderator_virtual.get_initiative_inner();
        if current_initiative != &self.notified_initiative {
            self.notify_and_update_notified("initiative")
        }
    }

    pub fn notify_and_update_notified(&mut self, notify_kind: &str) {
        let current_initiative = self.moderator_virtual.get_initiative_inner();
        let current_turn_number = self.moderator_virtual.get_turn_number();
        let phase_str = self.moderator_virtual.get_phase_str();
        match notify_kind {
            "turn_number" => {
                self.common
                    .add_send_command(BoP2Commands::create_command_notify_turn_number(
                        current_turn_number,
                        current_initiative.clone(),
                        phase_str.to_owned(),
                    ));
                self.notified_turn_number = current_turn_number;
            }
            "initiative" => {
                self.common
                    .add_send_command(BoP2Commands::create_command_notify_initiative(
                        current_turn_number,
                        current_initiative.clone(),
                        phase_str.to_owned(),
                    ));
                self.notified_initiative = current_initiative.clone();
            }
            "phase_str" => {
                self.common
                    .add_send_command(BoP2Commands::create_command_notify_phase(
                        current_turn_number,
                        current_initiative.clone(),
                        phase_str.to_owned(),
                    ));
                self.notified_phase_str = phase_str;
            }
            _ => {}
        }
    }
}

impl Feature for ModeratorFeature {
    fn get_orders(&mut self) -> Result<(Vec<Order>, bool), FeatureError> {
        if let Some(send_task) = self.common.consume_send_task() {
            return Ok(send_task);
        }

        match self.phase {
            ModeratorPhase::StartUp => {
                self.phase = ModeratorPhase::Moderate;
                Ok((
                    vec![Order::SendCommand(
                        BoP2Commands::create_command_notify_status_inner(
                            self.status_feature_ids.clone(),
                            self.status_inner_list.clone(),
                            self.index_is_cpu_player.clone(),
                        ),
                    )],
                    true,
                ))
            }
            ModeratorPhase::Moderate => {
                let (move_number, status_index) = self
                    .moderator_virtual
                    .get_legal_move_number_wrapper(&mut self.status_inner_list);

                self.notify_turn_number();

                if self.index_is_cpu_player[status_index] {
                    let (_, _, _, mut moves) = dig_one(
                        &mut self.moderator_virtual,
                        &mut self.status_inner_list,
                        2,
                        0,
                    );
                    let input_number = moves.pop().unwrap().1;

                    let mut input_convert = InputConvert::new_to_vec(input_number);
                    self.moderator_virtual.convert_input(
                        &mut input_convert,
                        status_index,
                        &mut self.status_inner_list,
                    );
                    console_log!("convert_input {:?}", input_convert.get_result_vec().clone());
                    self.phase = ModeratorPhase::WaitInput;
                    Ok((
                        vec![Order::SendCommand(
                            BoP2Commands::create_command_detour_cpu_vec_input(
                                self.status_feature_ids[status_index],
                                status_index,
                                self.moderator_virtual.get_phase_str().to_owned(),
                                input_convert.get_result_vec().clone(),
                            ),
                        )],
                        true,
                    ))
                } else {
                    self.phase = ModeratorPhase::WaitInput;
                    Ok((
                        vec![Order::SendCommand(
                            BoP2Commands::create_command_request_battle_input(
                                self.status_feature_ids[status_index],
                                self.moderator_virtual.get_phase_str(),
                            ),
                        )],
                        true,
                    ))
                }
            }
            ModeratorPhase::WaitInput | ModeratorPhase::WaitUpdate => Ok((vec![], false)),
        }
    }

    fn input(&mut self, input: &FeatureInput) -> Result<(), FeatureError> {
        Ok(())
    }

    fn get_feature_id(&self) -> FeatureId {
        self.common.get_feature_id()
    }

    fn get_feature_signature(&self) -> Result<FeatureSignature, FeatureError> {
        Ok(Self::get_signature_static())
    }

    fn receive_command(&mut self, feature_command: &FeatureCommand) -> Result<bool, FeatureError> {
        if BoP2Commands::command_is_battle_start(feature_command) {
            console_log!("battle start {}", self.status_feature_ids.len());
            Ok(true)
        } else if ElementFeatureCommands::command_is_response_from_dialog(feature_command) {
            self.phase = ModeratorPhase::Moderate;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn receive_inquiry(&mut self, inquiry: &mut Inquiry) -> Result<(), FeatureError> {
        if BoP2Inquiries::inquiry_is_bid_to_moderator(inquiry) {
            let data = inquiry.get_mut_inquiry_data::<BidInquiryData>()?;
            let bid = data.get_mut_bid();
            bid.set_player_index(self.get_current_input_status_index());
            self.phase = ModeratorPhase::WaitUpdate;
            self.common
                .add_inquiry(BoP2Inquiries::create_inquiry_bid_to_auction(
                    self.get_feature_id(),
                    self.auction_feature_id,
                    bid,
                ))
        } else if BoP2Inquiries::inquiry_is_bid_to_auction(inquiry) {
            let data = inquiry.get_mut_inquiry_data::<BidInquiryData>()?;
            if data.is_valid() {
                console_log!("data is valid");
                let bid = data.get_bid();
                self.moderator_virtual.vec_input_wrapper(
                    vec![bid.get_listing_index(), bid.get_amount()],
                    &mut self.status_inner_list,
                );
                self.common
                    .add_send_command(BoP2Commands::create_command_notify_status_inner(
                        self.status_feature_ids.clone(),
                        self.status_inner_list.clone(),
                        self.index_is_cpu_player.clone(),
                    ));
                let bid = data.get_bid();
                let status_index = self
                    .status_feature_ids
                    .iter()
                    .position(|id| &bid.get_feature_id() == id)
                    .unwrap();
                if data.is_fulfilled() {
                    let summary_text = data
                        .get_valid_bids()
                        .iter()
                        .map(|bid| {
                            format!(
                                "{}: {}({}Gold)",
                                self.items.get(bid.get_listing_index()).unwrap().get_label(),
                                if self.index_is_cpu_player[bid.get_player_index()] {
                                    "CPU"
                                } else {
                                    "あなた"
                                },
                                bid.get_amount()
                            )
                        })
                        .collect::<Vec<String>>()
                        .join(", ");
                    self.common.add_send_command(
                        ElementFeatureCommands::create_command_init_dialog(
                            0,
                            &self.get_feature_id(),
                            true,
                            false,
                            vec!["オークションが確定しました:".to_owned(), summary_text],
                            vec![],
                            vec![],
                        ),
                    );
                    self.notify_initiative();
                } else if self.index_is_cpu_player[status_index] {
                    let message = format!(
                        "CPUが {} に {} Goldで入札",
                        self.items[bid.get_listing_index()].get_label(),
                        bid.get_amount()
                    );
                    self.common.add_send_command(
                        ElementFeatureCommands::create_command_init_dialog(
                            0,
                            &self.get_feature_id(),
                            true,
                            false,
                            vec![message.to_owned()],
                            vec![],
                            vec![],
                        ),
                    );
                } else {
                    self.phase = ModeratorPhase::Moderate;
                }
            } else {
                panic!()
            }
        } else if BoP2Inquiries::inquiry_is_use_item_to_moderator(inquiry) {
            let data = inquiry.get_mut_inquiry_data::<UseItemInquiryData>()?;
            console_log!(
                "inquiry is use_item_to_moderator from {} {:?}",
                data.get_input_feature_id(),
                data.get_vec_input()
            );
            self.common
                .add_inquiry(BoP2Inquiries::create_inquiry_use_item_to_feature(
                    self.get_feature_id(),
                    self.use_item_feature_id,
                    *data.get_input_feature_id(),
                    data.get_vec_input().clone(),
                ));
        } else if BoP2Inquiries::inquiry_is_use_item_to_feature(inquiry) {
            let data = inquiry.get_mut_inquiry_data::<UseItemInquiryData>()?;
            console_log!("use item inquiry is valid: {:?}", data.is_valid());
            if data.is_valid() {
                self.moderator_virtual
                    .vec_input_wrapper(data.get_vec_input().clone(), &mut self.status_inner_list);
                self.common
                    .add_send_command(BoP2Commands::create_command_notify_status_inner(
                        self.status_feature_ids.clone(),
                        self.status_inner_list.clone(),
                        self.index_is_cpu_player.clone(),
                    ));
                self.phase = ModeratorPhase::Moderate;
            } else {
                panic!()
            }
        } else if BoP2Inquiries::inquiry_is_attack_to_moderator(inquiry) {
            let damage_text1;
            let damage_text2;

            let data = inquiry.get_mut_inquiry_data::<AttackInquiryData>()?;
            let input_feature_id = data.get_input_feature_id();
            let vec_input = data.get_vec_input().clone();
            console_log!("input_feature_id: {}", input_feature_id);
            console_log!("vec_input: {:?}", vec_input);
            let status_index = self
                .status_feature_ids
                .iter()
                .position(|id| data.get_input_feature_id() == id)
                .unwrap();
            let player_name = if self.index_is_cpu_player[status_index] {
                "CPU"
            } else {
                "あなた"
            };
            let opponent_name = if self.index_is_cpu_player[status_index] {
                "あなた"
            } else {
                "CPU"
            };
            if vec_input[0] == 0 {
                self.common
                    .add_send_command(BoP2Commands::create_command_effect_to_status(
                        *input_feature_id,
                        vec![Effect::gain(1)],
                    ));
                damage_text1 = format!("{} は誰も攻撃しなかった", player_name);
                damage_text2 = "1 Gold 獲得".to_owned();
            } else {
                let living_enemy_indexes =
                    BattleStatusCommon::get_living_enemy_indexes_by_feature_id_static(
                        input_feature_id,
                        &self.status_feature_ids,
                        &self.status_inner_list,
                    )?;
                let target_status_index = living_enemy_indexes.get(vec_input[1]).ok_or_else(||FeatureError::new(
                    module_path!(),
                    line!(),
                    format!("{}: living enemy indexes length does not enough, input: {}, len: {}", Self::get_signature_static(), vec_input[1], living_enemy_indexes.len()),
                ))?;
                let target_feature_id = self.status_feature_ids[*target_status_index];
                let own_status_index = self
                    .status_feature_ids
                    .iter()
                    .position(|id| id == input_feature_id)
                    .unwrap();
                let amount = self.status_inner_list[own_status_index]
                    .calc_damage(&self.status_inner_list[*target_status_index]);
                self.common
                    .add_send_command(BoP2Commands::create_command_effect_to_status(
                        target_feature_id,
                        vec![Effect::damage(amount)],
                    ));
                console_log!("damage to {} amount {}", target_status_index, amount);
                damage_text1 = format!("{} は {} を攻撃:", player_name, opponent_name);
                damage_text2 = format!("{} に {} のダメージ", opponent_name, amount);
            }
            let (has_winner, winner) = self
                .moderator_virtual
                .vec_input_wrapper(vec_input.clone(), &mut self.status_inner_list);
            if has_winner {
                self.common
                    .add_send_command(ElementFeatureCommands::create_command_open_notify(
                        format!("{}の勝利です", player_name).as_str(),
                        "",
                    ))
            } else {
                self.common
                    .add_send_command(ElementFeatureCommands::create_command_init_dialog(
                        0,
                        &self.get_feature_id(),
                        true,
                        false,
                        vec![damage_text1, damage_text2],
                        vec![],
                        vec![],
                    ));
            }
        }
        Ok(())
    }
}

fn dig_one(
    moderator_virtual: &mut ModeratorVirtual,
    status_inner: &mut Vec<BattleStatusInner>,
    player_len: usize,
    dig_depth: usize,
) -> (bool, usize, usize, Vec<(usize, usize)>) {
    let (legal_move_number, player_index) =
        moderator_virtual.get_legal_move_number_wrapper(status_inner);

    let mut most_depth_lose = 0;
    let mut most_depth_move = 0;
    let mut most_depth_winner = 0;
    let mut past_moves = vec![];
    for i in 0..legal_move_number {
        let mut moderator_virtual_cloned = moderator_virtual.clone();
        let mut status_inner_cloned = status_inner.clone();
        let (has_winner, winner) =
            moderator_virtual_cloned.virtual_input_wrapper(i, &mut status_inner_cloned);
        if has_winner {
            if winner == player_index {
                return (has_winner, winner, dig_depth, vec![(player_index, i)]);
            } else {
                if most_depth_lose < dig_depth {
                    most_depth_lose = dig_depth;
                    most_depth_move = i;
                }
                continue;
            }
        } else {
            if dig_depth > 32 {
                return (false, 0, dig_depth, vec![]);
            }
            let (has_winner, winner, dig_depth, mut p) = dig_one(
                &mut moderator_virtual_cloned,
                &mut status_inner_cloned,
                player_len,
                dig_depth + 1,
            );
            if has_winner {
                if winner == player_index {
                    past_moves = p;
                    past_moves.push((player_index, i));
                    return (has_winner, winner, dig_depth, past_moves);
                } else {
                    if most_depth_lose < dig_depth {
                        past_moves = p;
                        most_depth_lose = dig_depth;
                        most_depth_move = i;
                        most_depth_winner = winner;
                    }
                    continue;
                }
            }
        }
    }
    past_moves.push((player_index, most_depth_move));
    (true, most_depth_winner, most_depth_lose, past_moves)
}
