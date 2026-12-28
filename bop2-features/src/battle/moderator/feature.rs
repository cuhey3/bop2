use crate::battle::auction::feature::AuctionFeature;
use crate::battle::moderator::virtuality::ModeratorVirtual;
use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::battle::status::feature::BattleStatusFeature;
use crate::battle::virtuality::{InputConvert, Virtual};
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::bop2_inquiries::BoP2Inquiries;
use crate::overall::bop2_inquiry_data::{AttackInquiryData, BidInquiryData, UseItemInquiryData};
use crate::overall::item::{Effect, Item};
use my_feature_core::Order;
use my_feature_core::common_phase::CommonPhase;
use my_feature_core::feature::feature_command::FeatureCommand;
use my_feature_core::feature::inquiry::Inquiry;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput, FeatureSignature};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::element_feature_commands::ElementFeatureCommands;
use wasm_bindgen_test::console_log;

enum ModeratorPhase {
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
}

impl ModeratorFeature {
    pub fn new(
        feature_id: FeatureId,
        auction_feature_id: FeatureId,
        use_item_feature_id: FeatureId,
        status_feature_ids: Vec<FeatureId>,
        status_inner_list: Vec<BattleStatusInner>,
    ) -> Result<Self, FeatureError> {
        Ok(ModeratorFeature {
            phase: ModeratorPhase::Moderate,
            common: FeatureCommon::new(feature_id),
            auction_feature_id,
            use_item_feature_id,
            moderator_virtual: ModeratorVirtual::new(2, Item::get_items_4_for_dev()),
            status_feature_ids,
            status_inner_list,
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

    pub fn get_living_enemy_indexes(&self, own_feature_id: &FeatureId) -> Vec<usize> {
        self.status_feature_ids
            .iter()
            .enumerate()
            .filter_map(|(index, id)| {
                if id != own_feature_id && !self.status_inner_list[index].is_lose() {
                    Some(index)
                } else {
                    None
                }
            })
            .collect()
    }
}
impl Feature for ModeratorFeature {
    fn get_orders(&mut self) -> Result<(Vec<Order>, bool), FeatureError> {
        if let Some(send_task) = self.common.consume_send_task() {
            return Ok(send_task);
        }

        match self.phase {
            ModeratorPhase::Moderate => {
                console_log!(
                    "virtual hp list: {:?}",
                    self.status_inner_list
                        .iter()
                        .map(|inner| inner.get_hp())
                        .collect::<Vec<_>>()
                );
                console_log!(
                    "virtual atk list: {:?}",
                    self.status_inner_list
                        .iter()
                        .map(|inner| inner.get_atk())
                        .collect::<Vec<_>>()
                );
                console_log!(
                    "virtual def list: {:?}",
                    self.status_inner_list
                        .iter()
                        .map(|inner| inner.get_def())
                        .collect::<Vec<_>>()
                );
                let (_, status_index) = self
                    .moderator_virtual
                    .get_legal_move_number_wrapper(&mut self.status_inner_list);

                console_log!(
                    "moderator request input to: {}",
                    self.status_feature_ids[status_index]
                );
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
        } else {
            Ok(false)
        }
    }

    fn receive_inquiry(&mut self, inquiry: &mut Inquiry) -> Result<(), FeatureError> {
        if BoP2Inquiries::inquiry_is_bid_to_moderator(inquiry) {
            let data = inquiry
                .get_mut_inquiry_data()
                .downcast_mut::<BidInquiryData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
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
            let data = inquiry
                .get_inquiry_data()
                .downcast_ref::<BidInquiryData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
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
                    ));
                self.phase = ModeratorPhase::Moderate;
            } else {
                panic!()
            }
            // console_log!("is valid {}", data.is_valid());
            // console_log!(
            //     "is current auction fulfilled: {}",
            //     data.is_current_auction_fulfilled()
            // );
        } else if BoP2Inquiries::inquiry_is_use_item_to_moderator(inquiry) {
            let data = inquiry
                .get_inquiry_data()
                .downcast_ref::<UseItemInquiryData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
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
            let data = inquiry
                .get_mut_inquiry_data()
                .downcast_mut::<UseItemInquiryData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            console_log!("use item inquiry is valid: {:?}", data.is_valid());
            if data.is_valid() {
                self.moderator_virtual
                    .vec_input_wrapper(data.get_vec_input().clone(), &mut self.status_inner_list);
                self.common
                    .add_send_command(BoP2Commands::create_command_notify_status_inner(
                        self.status_feature_ids.clone(),
                        self.status_inner_list.clone(),
                    ));
                self.phase = ModeratorPhase::Moderate;
            } else {
                panic!()
            }
        } else if BoP2Inquiries::inquiry_is_attack_to_moderator(inquiry) {
            let data = inquiry
                .get_mut_inquiry_data()
                .downcast_mut::<AttackInquiryData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            let input_feature_id = data.get_input_feature_id();
            let vec_input = data.get_vec_input().clone();
            console_log!("input_feature_id: {}", input_feature_id);
            console_log!("vec_input: {:?}", vec_input);
            if vec_input[0] == 0 {
                self.common
                    .add_send_command(BoP2Commands::create_command_effect_to_status(
                        *input_feature_id,
                        vec![Effect::gain(1)],
                    ));
            } else {
                let living_enemy_indexes = self.get_living_enemy_indexes(input_feature_id);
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
                let amount = self.status_inner_list[own_status_index].calc_damage(&self.status_inner_list[*target_status_index]);
                self.common
                    .add_send_command(BoP2Commands::create_command_effect_to_status(
                        target_feature_id,
                        vec![Effect::damage(amount)],
                    ));
                console_log!("damage to {} amount {}", target_status_index, amount)
            }
            let (has_winner, winner) = self
                .moderator_virtual
                .vec_input_wrapper(vec_input.clone(), &mut self.status_inner_list);
            if has_winner {
                self.common
                    .add_send_command(ElementFeatureCommands::create_command_open_notify(
                        format!("{}人目の勝利です", winner + 1).as_str(),
                        "",
                    ))
            } else {
                self.phase = ModeratorPhase::Moderate;
            }
        }
        Ok(())
    }
}
