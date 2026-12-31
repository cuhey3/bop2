use crate::battle::auction::feature::AuctionFeature;
use crate::battle::moderator::feature::ModeratorFeature;
use crate::battle::status::feature::BattleStatusFeature;
use crate::battle::use_item::feature::UseItemFeature;
use crate::battle::virtuality::initiative_inner::InitiativeInner;
use crate::overall::bop2_command_data::BattleInitCommandData;
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::item::Item;
use my_feature_core::Order;
use my_feature_core::feature::feature_command::FeatureCommand;
use my_feature_core::feature::inquiry::Inquiry;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput, FeatureSignature};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use my_feature_tools::common_feature_commands::CommonFeatureCommands;
use my_feature_tools::common_inquiries::CommonInquiries;
use my_feature_tools::common_inquiry_data::CreateFeatureIdInquiryData;
use rand::prelude::{SliceRandom, SmallRng};
use rand::{RngCore, SeedableRng};
use wasm_bindgen_test::console_log;

#[derive(Clone)]
pub struct ModeratorArg {
    has_cpu: bool,
    player_number: usize,
    seed: u64,
}

impl ModeratorArg {
    pub fn new(has_cpu: bool, player_number: usize, seed: u64) -> Self {
        Self {
            has_cpu,
            player_number,
            seed,
        }
    }

    pub fn has_cpu(&self) -> bool {
        self.has_cpu
    }

    pub fn get_player_number(&self) -> usize {
        self.player_number
    }

    pub fn get_seed(&self) -> u64 {
        self.seed
    }
}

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
    moderator_arg: Option<ModeratorArg>,
    rng: SmallRng,
}

pub enum BattleInitPhase {
    StartUp,
    Ready,
    ReadyToStart,
    Updated,
}
impl BattleInitFeature {
    pub fn new(feature_id: FeatureId, feature_management_feature_id: FeatureId, seed: u64) -> Self {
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
            moderator_arg: None,
            rng: SmallRng::seed_from_u64(seed),
        }
    }

    pub fn get_signature_static() -> &'static str {
        "BattleInitFeature"
    }

    pub fn battle_status_feature_init_logic(&mut self) -> Result<(Vec<Order>, bool), FeatureError> {
        let player_number = self.moderator_arg.as_ref().unwrap().get_player_number();
        // BattleStatus × n + Auction + UseItem + Moderator で n + 3 の処理が必要
        let required_count = player_number + 3;
        if !self.active_created_feature_ids.is_empty() {
            let clone = self.active_created_feature_ids.clone();
            self.active_created_feature_ids.clear();
            console_log!("removing ids {:?}", clone);
            self.phase = BattleInitPhase::StartUp;
            Ok((
                vec![Order::SendCommand(
                    CommonFeatureCommands::create_command_remove_feature_by_ids(clone),
                )],
                true,
            ))
        } else if self.registering_feature_ids.is_empty() {
            console_log!("creating {} ids", required_count);
            let mut orders = vec![];
            for i in 0..required_count {
                orders.push(Order::Inquiry(
                    CommonInquiries::create_inquiry_create_feature_id(
                        self.get_feature_id(),
                        self.feature_management_feature_id,
                    ),
                ));
            }
            Ok((orders, true))
        } else if self.registering_battle_status_features.is_empty() {
            if self.registering_feature_ids.len() != required_count {
                return Err(FeatureError::new(
                    module_path!(),
                    line!(),
                    format!(
                        "{}: battle_init_logic, ids len is not {}",
                        Self::get_signature_static(),
                        required_count
                    ),
                ));
            }
            // 上で長さ確認しているから unwrap() ok
            let auction_feature_id = self.registering_feature_ids.pop().unwrap();
            let use_item_feature_id = self.registering_feature_ids.pop().unwrap();
            let moderator_feature_id = self.registering_feature_ids.pop().unwrap();

            let status_feature_ids = self.registering_feature_ids.clone();
            let mut registering_battle_status_features = vec![];
            self.registering_feature_ids
                .iter()
                .enumerate()
                .for_each(|(i, feature_id)| {
                    registering_battle_status_features.push(BattleStatusFeature::new(
                        *feature_id,
                        i == 0,
                        i,
                    ))
                });
            self.registering_feature_ids.clear();
            self.registering_battle_status_features = registering_battle_status_features;
            console_log!("auction_feature_id {:?}", auction_feature_id);
            console_log!("use_item_feature_id {:?}", use_item_feature_id);
            console_log!("moderator_feature_id {:?}", moderator_feature_id);
            console_log!("status_feature_ids {:?}", status_feature_ids);
            let status_inner_list = self
                .registering_battle_status_features
                .iter()
                .map(|feature| feature.get_status_inner())
                .collect();
            let mut rng = SmallRng::seed_from_u64(self.moderator_arg.as_ref().unwrap().get_seed());
            let mut items = Item::get_items_8_for_dev();
            items.shuffle(&mut rng);
            items = items.iter().take(4).map(|item| item.clone()).collect();
            self.registering_auction_feature = Some(AuctionFeature::new(
                auction_feature_id,
                2,
                items.clone(),
                InitiativeInner::new(2),
            )?);
            self.registering_use_item_feature = Some(UseItemFeature::new(use_item_feature_id)?);

            self.registering_moderator_feature = Some(ModeratorFeature::new(
                moderator_feature_id,
                auction_feature_id,
                use_item_feature_id,
                status_feature_ids,
                status_inner_list,
                self.moderator_arg.as_ref().unwrap().clone(),
                items.clone(),
            )?);

            let mut orders = vec![];
            for _ in 0..required_count {
                orders.push(Order::SendCommand(
                    CommonFeatureCommands::create_command_feature_management_feature_register(
                        &self.get_feature_id(),
                    ),
                ));
            }
            Ok((orders, true))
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
            let data = feature_command
                .get_command_data()
                .downcast_ref::<BattleInitCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            if data.get_same_seed() && self.moderator_arg.is_some() {
                let seed = self.moderator_arg.as_ref().unwrap().get_seed();
                self.moderator_arg = Some(ModeratorArg::new(
                    data.has_cpu(),
                    data.get_player_number(),
                    seed,
                ));
            } else {
                self.moderator_arg = Some(ModeratorArg::new(
                    data.has_cpu(),
                    data.get_player_number(),
                    self.rng.next_u64(),
                ));
            }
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
            let data = inquiry.get_mut_inquiry_data2::<CreateFeatureIdInquiryData>()?;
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
