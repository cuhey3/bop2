use crate::battle::moderator::feature::ModeratorFeature;
use crate::battle::status::animation::{
    AdjustHpBarAnimationData, BattleStatusAnimatableKeys, BattleStatusAnimation,
    BlinkOnDamageAnimationData,
};
use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::battle::status::drawable_data::BattleStatusDrawableData;
use crate::battle::status::drawer::BattleStatusDrawer;
use crate::battle::virtuality::item_inner::TargetType;
use crate::overall::bop2_command_data::{
    ConsumeItemCommandData, EffectsCommandData, RequestBattleInputCommandData, SendItemCommandData,
};
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::bop2_inquiries::BoP2Inquiries;
use crate::overall::bop2_inquiry_data::{ItemsInquiryData, UseItemInquiryData};
use crate::overall::item::{EffectType, Item};
use my_feature_core::Order;
use my_feature_core::common_phase::CommonPhase;
use my_feature_core::element_animation::ElementAnimation;
use my_feature_core::feature::feature_command::FeatureCommand;
use my_feature_core::feature::inquiry::Inquiry;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput, FeatureSignature};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use wasm_bindgen_test::console_log;

pub struct BattleStatusFeature {
    phase: CommonPhase,
    common: FeatureCommon,
    battle_status_inner: BattleStatusInner,
    items: Vec<Item>,
    items_consumed: Vec<bool>,
    is_own: bool,
    status_index: usize,
}

impl BattleStatusFeature {
    pub fn new(feature_id: FeatureId, is_own: bool, status_index: usize) -> Self {
        BattleStatusFeature {
            phase: CommonPhase::StartUp,
            common: FeatureCommon::new(feature_id),
            battle_status_inner: BattleStatusInner::new(),
            items: vec![],
            items_consumed: vec![],
            is_own,
            status_index: 0,
        }
    }

    pub fn get_signature_static() -> &'static str {
        "BattleStatusFeature"
    }

    pub fn get_status_inner(&self) -> BattleStatusInner {
        self.battle_status_inner.clone()
    }
}
impl Feature for BattleStatusFeature {
    fn get_orders(&mut self) -> Result<(Vec<Order>, bool), FeatureError> {
        if let Some(send_task) = self.common.consume_send_task() {
            return Ok(send_task);
        }
        match self.phase {
            CommonPhase::StartUp | CommonPhase::Updated => {
                self.phase = CommonPhase::Ready;
                Ok((
                    vec![Order::Draw(
                        self.get_feature_id(),
                        Box::new(BattleStatusDrawableData::new(
                            self.get_feature_id(),
                            self.is_own,
                            self.battle_status_inner.clone(),
                        )),
                    )],
                    true,
                ))
            }
            CommonPhase::Ready => Ok((vec![], false)),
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
        if BoP2Commands::command_is_request_battle_input(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<RequestBattleInputCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            self.common
                .add_send_command(BoP2Commands::create_command_menu_start_input(data.clone()));
            Ok(true)
        } else if BoP2Commands::command_is_auction_send_item(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<SendItemCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            console_log!(
                "receive item {} {}",
                self.get_feature_id(),
                data.get_item().get_label()
            );
            self.items.push(data.get_item().clone());
            console_log!("items len: {}", self.items.len());
            self.items_consumed.push(false);
            Ok(true)
        } else if BoP2Commands::command_is_effect_to_status(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<EffectsCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            let effects = data.get_effects();
            for effect in effects {
                match effect.get_effect_type() {
                    EffectType::Damage(amount) => {
                        let from_hp = self.battle_status_inner.get_hp();
                        let to_hp = if amount > &from_hp {
                            0
                        } else {
                            from_hp - amount
                        };
                        self.common
                            .add_to_return_orders(vec![Order::ElementAnimations(vec![
                                BattleStatusAnimation::create_animation_adjust_hp_bar(
                                    self.get_feature_id(),
                                    200,
                                    from_hp,
                                    to_hp,
                                ),
                                BattleStatusAnimation::create_animation_blink_on_damage(
                                    self.get_feature_id(),
                                    0,
                                ),
                            ])])
                    }
                    EffectType::Heal(amount) => {}
                    _ => {}
                }
                effect.effect_to_status_inner(&mut self.battle_status_inner);
            }
            console_log!(
                "{} hp: {}",
                self.get_feature_id(),
                self.battle_status_inner.get_hp()
            );
            self.phase = CommonPhase::Updated;
            Ok(true)
        } else if BoP2Commands::command_is_consume_item(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<ConsumeItemCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            let item_index = data.get_index();
            self.items_consumed[item_index] = true;
            console_log!("item {} consumed", self.items[item_index].get_label());
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn receive_inquiry(&mut self, inquiry: &mut Inquiry) -> Result<(), FeatureError> {
        if BoP2Inquiries::inquiry_is_status_has_items(inquiry) {
            let data = inquiry.get_mut_inquiry_data2::<ItemsInquiryData>()?;
            data.set_items(self.items.clone());
            data.set_items_consumed(self.items_consumed.clone());
        }
        Ok(())
    }
}
