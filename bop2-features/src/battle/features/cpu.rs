use crate::battle::moderator::feature::ModeratorFeature;
use crate::overall::bid::Bid;
use crate::overall::bop2_command_data::CpuVecInputCommandData;
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::bop2_inquiries::BoP2Inquiries;
use my_feature_core::Order;
use my_feature_core::feature::feature_command::FeatureCommand;
use my_feature_core::feature::inquiry::Inquiry;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput, FeatureSignature};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::element_feature_commands::ElementFeatureCommands;

pub struct CpuFeature {
    common: FeatureCommon,
    current_moderator_feature_id: Option<FeatureId>,
}

impl CpuFeature {
    pub fn new(feature_id: FeatureId) -> Self {
        CpuFeature {
            common: FeatureCommon::new(feature_id),
            current_moderator_feature_id: None,
        }
    }
    pub fn get_signature_static() -> &'static str {
        "CpuFeature"
    }
}

impl Feature for CpuFeature {
    fn get_orders(&mut self) -> Result<(Vec<Order>, bool), FeatureError> {
        if let Some(send_task) = self.common.consume_send_task() {
            return Ok(send_task);
        }
        Ok((vec![], false))
    }

    fn input(&mut self, input: &FeatureInput) -> Result<(), FeatureError> {
        unreachable!()
    }

    fn get_feature_id(&self) -> FeatureId {
        self.common.get_feature_id()
    }

    fn set_feature_id(&mut self, signature: &'static str, feature_id: FeatureId) {
        if signature == ModeratorFeature::get_signature_static() {
            self.current_moderator_feature_id = Some(feature_id);
        }
    }

    fn get_feature_signature(&self) -> Result<FeatureSignature, FeatureError> {
        Ok(Self::get_signature_static())
    }

    fn receive_command(&mut self, feature_command: &FeatureCommand) -> Result<bool, FeatureError> {
        if BoP2Commands::command_is_detour_cpu_vec_input(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<CpuVecInputCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            let vec_input = data.get_vec_input();
            match data.get_phase_string() {
                "Auction" => {
                    let bid = Bid::new(
                        vec_input[0],
                        data.get_feature_id(),
                        data.get_status_index(),
                        vec_input[1],
                    );
                    self.common
                        .add_inquiry(BoP2Inquiries::create_inquiry_bid_to_moderator(
                            self.common.get_feature_id(),
                            self.current_moderator_feature_id.unwrap(),
                            bid,
                        ))
                }
                "UseItem" => {
                    self.common
                        .add_inquiry(BoP2Inquiries::create_inquiry_use_item_to_moderator(
                            self.common.get_feature_id(),
                            self.current_moderator_feature_id.unwrap(),
                            data.get_feature_id(),
                            vec_input.clone(),
                        ));
                }
                "Attack" => {
                    self.common
                        .add_inquiry(BoP2Inquiries::create_inquiry_attack_to_moderator(
                            data.get_feature_id(),
                            self.current_moderator_feature_id.unwrap(),
                            vec_input.clone(),
                        ))
                }
                _ => {}
            }
        }
        Ok(false)
    }

    fn receive_inquiry(&mut self, _inquiry: &mut Inquiry) -> Result<(), FeatureError> {
        Ok(())
    }
}
