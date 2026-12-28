use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::battle::virtuality::item_inner::TargetType;
use crate::overall::bop2_command_data::StatusInnerCommandData;
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::bop2_inquiries::BoP2Inquiries;
use crate::overall::bop2_inquiry_data::UseItemInquiryData;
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
    status_ids: Vec<FeatureId>,
    status_inner_list: Vec<BattleStatusInner>,
    common: FeatureCommon,
}

impl UseItemFeature {
    pub fn new(feature_id: FeatureId) -> Result<Self, FeatureError> {
        Ok(Self {
            phase: CommonPhase::StartUp,
            status_ids: vec![],
            status_inner_list: vec![],
            common: FeatureCommon::new(feature_id),
        })
    }

    pub fn get_signature_static() -> &'static str {
        "UseItemFeature"
    }

    pub fn feature_id_to_status_index(
        &self,
        feature_id: &FeatureId,
    ) -> Result<usize, FeatureError> {
        self.status_ids
            .iter()
            .position(|id| id == feature_id)
            .ok_or_else(|| {
                FeatureError::new(
                    module_path!(),
                    line!(),
                    format!(
                        "{}: feature_id_to_status_index failed, id: {} not found in {:?}",
                        Self::get_signature_static(),
                        feature_id,
                        self.status_ids
                    ),
                )
            })
    }

    pub fn get_living_enemy_indexes(&self, own_feature_id: &FeatureId) -> Vec<usize> {
        self.status_ids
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
        if BoP2Commands::command_is_notify_status_inner(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<StatusInnerCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            self.status_ids = data.get_status_ids().clone();
            self.status_inner_list = data.get_status_inner_list().clone();
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn receive_inquiry(&mut self, inquiry: &mut Inquiry) -> Result<(), FeatureError> {
        if BoP2Inquiries::inquiry_is_use_item_to_feature(inquiry) {
            let data = inquiry
                .get_mut_inquiry_data()
                .downcast_mut::<UseItemInquiryData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            let input_feature_id = *data.get_input_feature_id();
            // vec![use_flag, item_index, target_index]
            let vec_input = data.get_vec_input().clone();
            if vec_input[0] == 0 {
                // アイテム不使用
                data.set_is_valid(true);
            } else
            // if vec_input[0] == 1
            {
                let status_index = self.feature_id_to_status_index(&input_feature_id)?;
                let item_inners = self.status_inner_list.get(status_index).ok_or_else(|| {
                    FeatureError::new(
                        module_path!(),
                        line!(),
                        format!(
                            "{}: self.status_inner_list length does not enough, input: {} len: {} ",
                            Self::get_signature_static(),
                            status_index,
                            self.status_inner_list.len()
                        ),
                    )
                })?.get_item_inners();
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
                        let living_enemy_indexes = self.get_living_enemy_indexes(&input_feature_id);
                        let target_index = living_enemy_indexes.get(vec_input[2]).ok_or_else(||
                            FeatureError::new(
                                module_path!(),
                                line!(),
                                format!("{}: living_enemy_indexes length does not enough, input: {} len: {}", Self::get_signature_static(), vec_input[2], living_enemy_indexes.len()),
                            )
                        )?;
                        // status_inner_list と長さが同じなので、さすがにミスらないはず
                        let target_feature_id = self.status_ids[*target_index];
                        self.common.add_send_command(
                            BoP2Commands::create_command_effect_to_status(
                                target_feature_id,
                                item.get_effects().clone(),
                            ),
                        );
                        console_log!("living enemy indexes: {:?}", living_enemy_indexes);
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
                // if data.is_valid() {
                //     self.common.add_inquiry(BoP2Inquiries::create_inquiry_use_item_to_status(
                //         self.get_feature_id(),
                //         input_feature_id,
                //         vec_input
                //     ))
                // }
            }
        }

        Ok(())
    }
}
