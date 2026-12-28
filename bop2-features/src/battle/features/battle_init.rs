use crate::battle::auction::feature::AuctionFeature;
use crate::battle::moderator::feature::ModeratorFeature;
use crate::battle::status::feature::BattleStatusFeature;
use crate::battle::use_item::feature::UseItemFeature;
use crate::battle::virtuality::initiative_inner::InitiativeInner;
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::item::Item;
use my_feature_core::Order;
use my_feature_core::common_phase::CommonPhase;
use my_feature_core::feature::feature_command::FeatureCommand;
use my_feature_core::feature::inquiry::Inquiry;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput, FeatureSignature};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use my_feature_tools::common_feature_commands::CommonFeatureCommands;
use my_feature_tools::common_inquiries::CommonInquiries;
use my_feature_tools::common_inquiry_data::CreateFeatureIdInquiryData;
use wasm_bindgen_test::console_log;

pub struct BattleInitFeature {
    phase: BattleInitPhase,
    common: FeatureCommon,
    feature_management_feature_id: FeatureId,
    active_created_feature_ids: Vec<FeatureId>,
    registering_feature_ids: Vec<FeatureId>,
    registering_battle_status_features: Vec<BattleStatusFeature>,
    registering_auction_feature: Option<AuctionFeature>,
    registering_use_item_feature: Option<UseItemFeature>,
    registering_moderator_feature: Option<ModeratorFeature>,
}

pub enum BattleInitPhase {
    StartUp,
    Ready,
    ReadyToStart,
    Updated,
}
impl BattleInitFeature {
    pub fn new(feature_id: FeatureId, feature_management_feature_id: FeatureId) -> Self {
        BattleInitFeature {
            phase: BattleInitPhase::Ready,
            common: FeatureCommon::new(feature_id),
            feature_management_feature_id,
            active_created_feature_ids: vec![],
            registering_feature_ids: vec![],
            registering_battle_status_features: vec![],
            registering_auction_feature: None,
            registering_use_item_feature: None,
            registering_moderator_feature: None,
        }
    }

    pub fn get_signature_static() -> &'static str {
        "BattleInitFeature"
    }

    pub fn battle_status_feature_init_logic(&mut self) -> Result<(Vec<Order>, bool), FeatureError> {
        if !self.active_created_feature_ids.is_empty() {
            let clone = self.active_created_feature_ids.clone();
            self.active_created_feature_ids.clear();
            console_log!("removing ids {:?}", clone);
            Ok((
                vec![Order::SendCommand(
                    CommonFeatureCommands::create_command_remove_feature_by_ids(clone),
                )],
                true,
            ))
        } else if self.registering_feature_ids.is_empty() {
            // TODO
            // 対戦者数が 2 でハードコード
            // BattleStatus × 2 + Auction + UseItem + Moderator で 5つ必要
            Ok((
                vec![
                    Order::Inquiry(CommonInquiries::create_inquiry_create_feature_id(
                        self.get_feature_id(),
                        self.feature_management_feature_id,
                    )),
                    Order::Inquiry(CommonInquiries::create_inquiry_create_feature_id(
                        self.get_feature_id(),
                        self.feature_management_feature_id,
                    )),
                    Order::Inquiry(CommonInquiries::create_inquiry_create_feature_id(
                        self.get_feature_id(),
                        self.feature_management_feature_id,
                    )),
                    Order::Inquiry(CommonInquiries::create_inquiry_create_feature_id(
                        self.get_feature_id(),
                        self.feature_management_feature_id,
                    )),
                    Order::Inquiry(CommonInquiries::create_inquiry_create_feature_id(
                        self.get_feature_id(),
                        self.feature_management_feature_id,
                    )),
                ],
                true,
            ))
        } else if self.registering_battle_status_features.is_empty() {
            // TODO
            // 対戦者数が 2 でハードコード (+Auction + UseItem + Moderator で 5)
            if self.registering_feature_ids.len() != 5 {
                return Err(FeatureError::new(
                    module_path!(),
                    line!(),
                    format!(
                        "{}: battle_init_logic, ids len is not 5",
                        Self::get_signature_static()
                    ),
                ));
            }
            // 上で長さ確認しているから unwrap() ok
            let auction_feature_id = self.registering_feature_ids.pop().unwrap();
            let use_item_feature_id = self.registering_feature_ids.pop().unwrap();
            let moderator_feature_id = self.registering_feature_ids.pop().unwrap();
            let status_feature_ids = self.registering_feature_ids.clone();

            console_log!("auction_feature_id {:?}", auction_feature_id);
            console_log!("use_item_feature_id {:?}", use_item_feature_id);
            console_log!("moderator_feature_id {:?}", moderator_feature_id);
            console_log!("status_feature_ids {:?}", status_feature_ids);
            self.registering_battle_status_features
                .push(BattleStatusFeature::new(
                    // 上で長さ確認しているから unwrap() ok
                    self.registering_feature_ids.pop().unwrap(),
                    true,
                ));
            self.registering_battle_status_features
                .push(BattleStatusFeature::new(
                    // 上で長さ確認しているから unwrap() ok
                    self.registering_feature_ids.pop().unwrap(),
                    false,
                ));
            let status_inner_list = self
                .registering_battle_status_features
                .iter()
                .map(|feature| feature.get_status_inner())
                .collect();
            self.registering_auction_feature = Some(AuctionFeature::new(
                auction_feature_id,
                2,
                Item::get_items_4_for_dev(),
                InitiativeInner::new(2),
            )?);
            self.registering_use_item_feature = Some(UseItemFeature::new(use_item_feature_id)?);

            self.registering_moderator_feature = Some(ModeratorFeature::new(
                moderator_feature_id,
                auction_feature_id,
                use_item_feature_id,
                status_feature_ids,
                status_inner_list,
            )?);

            Ok((
                vec![
                    Order::SendCommand(
                        CommonFeatureCommands::create_command_feature_management_feature_register(
                            &self.get_feature_id(),
                        ),
                    ),
                    Order::SendCommand(
                        CommonFeatureCommands::create_command_feature_management_feature_register(
                            &self.get_feature_id(),
                        ),
                    ),
                    Order::SendCommand(
                        CommonFeatureCommands::create_command_feature_management_feature_register(
                            &self.get_feature_id(),
                        ),
                    ),
                    Order::SendCommand(
                        CommonFeatureCommands::create_command_feature_management_feature_register(
                            &self.get_feature_id(),
                        ),
                    ),
                    Order::SendCommand(
                        CommonFeatureCommands::create_command_feature_management_feature_register(
                            &self.get_feature_id(),
                        ),
                    ),
                ],
                true,
            ))
        } else {
            Ok((vec![], false))
        }
    }
}
impl Feature for BattleInitFeature {
    fn get_orders(&mut self) -> Result<(Vec<Order>, bool), FeatureError> {
        if let Some(send_task) = self.common.consume_send_task() {
            return Ok(send_task);
        }
        match self.phase {
            BattleInitPhase::StartUp | BattleInitPhase::Updated => {
                self.phase = BattleInitPhase::Ready;
                self.battle_status_feature_init_logic()
            }
            BattleInitPhase::Ready => Ok((vec![], false)),
            BattleInitPhase::ReadyToStart => {
                self.phase = BattleInitPhase::Ready;
                Ok((
                    vec![Order::SendCommand(
                        BoP2Commands::create_command_battle_start(),
                    )],
                    false,
                ))
            }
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
        if BoP2Commands::command_is_battle_init(feature_command) {
            console_log!("Battle init");
            self.phase = BattleInitPhase::StartUp;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn receive_inquiry(&mut self, inquiry: &mut Inquiry) -> Result<(), FeatureError> {
        if CommonInquiries::inquiry_is_create_feature_id(inquiry) {
            console_log!("created feature id");
            let data = inquiry
                .get_inquiry_data()
                .downcast_ref::<CreateFeatureIdInquiryData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_string())
                })?;
            let feature_id = data.get_feature_id();
            self.registering_feature_ids.push(feature_id);
            // TODO
            // 対戦者数が 2 でハードコード (+ Auction + UseItem + Moderator で合計 5)
            if self.registering_feature_ids.len() > 4 {
                self.phase = BattleInitPhase::Updated;
            }
        }
        Ok(())
    }

    fn get_created_feature(&mut self) -> Option<Box<dyn Feature>> {
        if let Some(feature) = self.registering_auction_feature.take() {
            console_log!("AuctionFeature created");
            self.active_created_feature_ids
                .push(feature.get_feature_id());
            return Some(Box::new(feature));
        }
        if let Some(feature) = self.registering_use_item_feature.take() {
            console_log!("UseItemFeature created");
            self.active_created_feature_ids
                .push(feature.get_feature_id());
            return Some(Box::new(feature));
        }
        if let Some(feature) = self.registering_moderator_feature.take() {
            console_log!("ModeratorFeature created");
            self.active_created_feature_ids
                .push(feature.get_feature_id());
            return Some(Box::new(feature));
        }
        // AuctionFeature がないにも関わらず BattleStatusFeature がないのは panic!()
        let Some(feature) = self.registering_battle_status_features.pop() else {
            panic!()
        };
        self.active_created_feature_ids
            .push(feature.get_feature_id());
        self.phase = BattleInitPhase::ReadyToStart;
        Some(Box::new(feature))
    }
}
