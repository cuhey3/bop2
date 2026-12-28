use crate::battle::status::battle_status_common::BattleStatusCommon;
use crate::battle::virtuality::item_inner::TargetType;
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::bop2_inquiries::BoP2Inquiries;
use crate::overall::bop2_inquiry_data::{AttackInquiryData, UseItemInquiryData};
use my_feature_core::Order;
use my_feature_core::common_phase::CommonPhase;
use my_feature_core::feature::feature_command::FeatureCommand;
use my_feature_core::feature::inquiry::Inquiry;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput, FeatureSignature};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use wasm_bindgen_test::console_log;

pub struct UseItemFeature {
    phase: CommonPhase,
    common: FeatureCommon,
    status_common: BattleStatusCommon,
}

impl UseItemFeature {
    pub fn new(feature_id: FeatureId) -> Result<Self, FeatureError> {
        Ok(Self {
            phase: CommonPhase::StartUp,
            common: FeatureCommon::new(feature_id),
            status_common: BattleStatusCommon::new(),
        })
    }

    pub fn get_signature_static() -> &'static str {
        "UseItemFeature"
    }
}

impl Feature for UseItemFeature {
    fn get_orders(&mut self) -> Result<(Vec<Order>, bool), FeatureError> {
        if let Some(send_task) = self.common.consume_send_task() {
            return Ok(send_task);
        }
        match self.phase {
            CommonPhase::StartUp | CommonPhase::Updated => {
                self.phase = CommonPhase::Ready;
                Ok((vec![], false))
            }
            CommonPhase::Ready => Ok((vec![], false)),
        }
    }

    fn input(&mut self, input: &FeatureInput) -> Result<(), FeatureError> {
        unreachable!()
    }

    fn get_feature_id(&self) -> FeatureId {
        self.common.get_feature_id()
    }

    fn get_feature_signature(&self) -> Result<FeatureSignature, FeatureError> {
        Ok(Self::get_signature_static())
    }

    fn receive_command(&mut self, feature_command: &FeatureCommand) -> Result<bool, FeatureError> {
        if self
            .status_common
            .receive_command_notify_status_inner(feature_command)?
        {
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn receive_inquiry(&mut self, inquiry: &mut Inquiry) -> Result<(), FeatureError> {
        if BoP2Inquiries::inquiry_is_use_item_to_feature(inquiry) {
            let data = inquiry.get_mut_inquiry_data2::<UseItemInquiryData>()?;
            let input_feature_id = *data.get_input_feature_id();
            // vec![use_flag, item_index, target_index]
            let vec_input = data.get_vec_input().clone();
            if vec_input[0] == 0 {
                // アイテム不使用
                data.set_is_valid(true);
            } else
            // if vec_input[0] == 1
            {
                let item_inners = self
                    .status_common
                    .get_status_inner_by_feature_id(&input_feature_id)?
                    .get_item_inners();
                let item = item_inners.get(vec_input[1]).ok_or_else(|| {
                    FeatureError::new(
                        module_path!(),
                        line!(),
                        format!(
                            "{}: item_inners length does not enough, input: {} len: {}",
                            Self::get_signature_static(),
                            vec_input[1],
                            item_inners.len()
                        ),
                    )
                })?;
                match item.get_target_type() {
                    TargetType::Nothing => {
                        self.common.add_send_command(
                            BoP2Commands::create_command_effect_to_status(
                                input_feature_id,
                                item.get_effects().clone(),
                            ),
                        );
                        data.set_is_valid(true);
                    }
                    TargetType::LivingEnemy => {
                        let target_index = self
                            .status_common
                            .get_status_index_from_living_enemy_indexes(
                                &input_feature_id,
                                vec_input[2],
                            )?;
                        let target_feature_id = self
                            .status_common
                            .get_feature_id_by_status_index(target_index)?;
                        self.common.add_send_command(
                            BoP2Commands::create_command_effect_to_status(
                                *target_feature_id,
                                item.get_effects().clone(),
                            ),
                        );
                        console_log!("target_index: {}", target_index);
                        console_log!("target_feature_id: {}", target_feature_id);
                        data.set_is_valid(true);
                    }
                }
                self.common
                    .add_send_command(BoP2Commands::create_command_consume_item(
                        input_feature_id,
                        vec_input[1],
                    ));
            }
        }

        Ok(())
    }
}
