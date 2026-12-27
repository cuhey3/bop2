use crate::battle::features::moderator::ModeratorFeature;
use crate::battle::virtuality::battle_status_inner::BattleStatusInner;
use crate::battle::virtuality::item_inner::TargetType;
use crate::battle::window_impl::drawable_data::use_item::UseItemDrawableData;
use crate::overall::bop2_command_data::StatusInnerCommandData;
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::bop2_inquiries::BoP2Inquiries;
use crate::overall::bop2_inquiry_data::ItemsInquiryData;
use crate::overall::item::Item;
use my_feature_core::drawer::drawable_data::{DrawableData, DrawableSignature};
use my_feature_core::feature::feature_command::{CommandArg, FeatureCommand};
use my_feature_core::feature::inquiry::Inquiry;
use my_feature_core::feature::{Feature, FeatureId};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use my_feature_tools::common_command_data::FeatureIdCommandData;
use my_feature_wasm_tools::element_command_data::DialogResponseCommandData;
use my_feature_wasm_tools::element_feature_commands::ElementFeatureCommands;
use my_feature_wasm_tools::window_common::cursor_common::CursorCommon;
use my_feature_wasm_tools::window_common::phase::WindowCommonPhase;
use my_feature_wasm_tools::window_common::window_feature_inner::WindowFeatureInner;
use my_feature_wasm_tools::window_common::window_outer_feature::WindowOuterFeature;
use wasm_bindgen_test::console_log;

pub struct UseItemWindowImpl {
    phase: WindowCommonPhase,
    common: FeatureCommon,
    cursor_common: CursorCommon,
    input_request_feature_id: Option<FeatureId>,
    items: Vec<Item>,
    items_consumed: Vec<bool>,
    confirming_use_item: Vec<usize>,
    status_inner_list: Vec<BattleStatusInner>,
    status_ids: Vec<FeatureId>,
    current_moderator_feature_id: Option<FeatureId>,
}

impl UseItemWindowImpl {
    pub fn new(feature_id: FeatureId) -> Self {
        UseItemWindowImpl {
            phase: WindowCommonPhase::StartUp,
            common: FeatureCommon::new(feature_id),
            cursor_common: CursorCommon::new(4, 0, Some((3, 2))),
            input_request_feature_id: None,
            items: vec![],
            items_consumed: vec![],
            confirming_use_item: vec![],
            status_inner_list: vec![],
            status_ids: vec![],
            current_moderator_feature_id: None,
        }
    }
    pub fn create_feature(feature_id: FeatureId) -> Box<dyn Feature> {
        let window_feature = Self::new(feature_id);
        Box::new(WindowOuterFeature::new(Box::new(window_feature)))
    }

    pub fn get_drawable_signature() -> DrawableSignature {
        "UseItemWindowDrawableData"
    }

    pub fn get_living_enemy_indexes(&self) -> Vec<usize> {
        let own_feature_id = self.input_request_feature_id.unwrap();
        self.status_ids
            .iter()
            .enumerate()
            .filter_map(|(index, id)| {
                if id != &own_feature_id && !self.status_inner_list[index].is_lose() {
                    Some(index)
                } else {
                    None
                }
            })
            .collect()
    }
}

impl WindowFeatureInner for UseItemWindowImpl {
    fn on_create_drawable_data_logic(&mut self) -> Box<dyn DrawableData> {
        Box::new(UseItemDrawableData::new(
            matches!(
                self.phase,
                WindowCommonPhase::InputReadyWithWindowIsOpen(true)
            ),
            self.cursor_common.get_position_x(),
            self.cursor_common.get_position_y(),
            self.items.clone(),
            self.items_consumed.clone(),
        ))
    }

    fn on_set_id_additional_logic(&mut self, signature: &'static str, feature_id: FeatureId) {
        if signature == ModeratorFeature::get_signature_static() {
            console_log!("moderator created with {}", feature_id);
            self.current_moderator_feature_id = Some(feature_id);
        }
    }

    fn on_input_decide_logic(&mut self) {
        let input_index = self.cursor_common.get_position_x();
        if self.items.len() == input_index {
            // vec![use_flag, item_index, target_index]
            self.confirming_use_item = vec![0, 0, 0];
            self.common
                .add_send_command(ElementFeatureCommands::create_command_init_dialog(
                    0,
                    &self.common.get_feature_id(),
                    true,
                    true,
                    vec![
                        "アイテム使用をスキップします。".to_owned(),
                        "よろしいですか？".to_owned(),
                    ],
                    vec!["はい".to_owned(), "いいえ".to_owned()],
                    vec![
                        CommandArg::String("y".to_owned()),
                        CommandArg::String("n".to_owned()),
                    ],
                ))
        } else if self.items_consumed[input_index] {
            self.common
                .add_send_command(ElementFeatureCommands::create_command_init_dialog(
                    0,
                    &self.common.get_feature_id(),
                    false,
                    false,
                    vec!["そのアイテムは使用済みです。".to_owned()],
                    vec![],
                    vec![],
                ))
        } else {
            self.confirming_use_item = vec![1, input_index, 0];
            let item = self.items.get(input_index).unwrap();
            match item.get_target_type() {
                TargetType::Nothing => self.common.add_send_command(
                    ElementFeatureCommands::create_command_init_dialog(
                        0,
                        &self.common.get_feature_id(),
                        true,
                        true,
                        vec![
                            format!("{} を使用します。", item.get_label()),
                            "よろしいですか？".to_owned(),
                        ],
                        vec!["はい".to_owned(), "いいえ".to_owned()],
                        vec![
                            CommandArg::String("y".to_owned()),
                            CommandArg::String("n".to_owned()),
                        ],
                    ),
                ),
                TargetType::LivingEnemy => {
                    let living_enemy_indexes = self.get_living_enemy_indexes();
                    let dialog_labels = living_enemy_indexes
                        .iter()
                        .map(|index| format!("{}人目", index + 1).to_owned())
                        .collect();
                    let dialog_args = living_enemy_indexes
                        .iter()
                        .enumerate()
                        .map(|(move_number, _)| CommandArg::Usize(move_number))
                        .collect();

                    self.common.add_send_command(
                        ElementFeatureCommands::create_command_init_dialog(
                            1,
                            &self.common.get_feature_id(),
                            true,
                            true,
                            vec![
                                format!("{}:", item.get_label()),
                                "誰に使用しますか？".to_owned(),
                            ],
                            dialog_labels,
                            dialog_args,
                        ),
                    )
                }
            }
        }
    }

    fn on_receive_command_logic(
        &mut self,
        feature_command: &FeatureCommand,
    ) -> Result<bool, FeatureError> {
        if ElementFeatureCommands::command_is_open_window_with_feature_id(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<FeatureIdCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            self.input_request_feature_id = Some(data.get_feature_id());
            self.phase = WindowCommonPhase::DataRequiredOnOpening;
            self.common
                .add_inquiry(BoP2Inquiries::create_inquiry_status_has_items(
                    self.common.get_feature_id(),
                    data.get_feature_id(),
                ));
            return Ok(true);
        } else if BoP2Commands::command_is_notify_status_inner(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<StatusInnerCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            self.status_ids = data.get_status_ids().clone();
            self.status_inner_list = data.get_status_inner_list().clone();
        } else if ElementFeatureCommands::command_is_response_from_dialog(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<DialogResponseCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            match data.get_dialog_setting_number() {
                0 => {
                    let CommandArg::String(s) = data.get_command_arg() else {
                        return Err(FeatureError::new(
                            module_path!(),
                            line!(),
                            "invalid dialog input (y/n)".to_owned(),
                        ));
                    };
                    if s == "y" {
                        self.phase = WindowCommonPhase::Closing;
                        self.common.add_inquiry(
                            BoP2Inquiries::create_inquiry_use_item_to_moderator(
                                self.common.get_feature_id(),
                                self.current_moderator_feature_id.unwrap(),
                                self.input_request_feature_id.unwrap(),
                                self.confirming_use_item.clone(),
                            ),
                        )
                    }
                }
                1 => {
                    self.phase = WindowCommonPhase::Closing;
                    let CommandArg::Usize(target_index) = data.get_command_arg() else {
                        return Err(FeatureError::new(
                            module_path!(),
                            line!(),
                            "invalid dialog input (target_index)".to_owned(),
                        ));
                    };
                    self.confirming_use_item[2] = *target_index;
                    self.common
                        .add_inquiry(BoP2Inquiries::create_inquiry_use_item_to_moderator(
                            self.common.get_feature_id(),
                            self.current_moderator_feature_id.unwrap(),
                            self.input_request_feature_id.unwrap(),
                            self.confirming_use_item.clone(),
                        ));
                }
                _ => {}
            }
        }
        Ok(false)
    }

    fn on_receive_inquiry_logic(&mut self, inquiry: &mut Inquiry) -> Result<(), FeatureError> {
        if BoP2Inquiries::inquiry_is_status_has_items(inquiry) {
            let data = inquiry
                .get_mut_inquiry_data()
                .downcast_mut::<ItemsInquiryData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            self.items = data.get_items().clone();
            console_log!("get items len: {}", data.get_items().len());
            self.items_consumed = data.get_items_consumed().clone();
            self.cursor_common =
                CursorCommon::new(self.items.len() + 1, 0, Some((self.items.len() + 1, 1)));
            self.phase = WindowCommonPhase::Opening;
        }
        Ok(())
    }

    fn get_drawable_signature(&self) -> DrawableSignature {
        Self::get_drawable_signature()
    }

    fn get_mut_feature_common(&mut self) -> &mut FeatureCommon {
        &mut self.common
    }

    fn get_feature_common(&self) -> &FeatureCommon {
        &self.common
    }

    fn get_mut_cursor_common(&mut self) -> &mut CursorCommon {
        &mut self.cursor_common
    }

    fn get_phase(&self) -> &WindowCommonPhase {
        &self.phase
    }

    fn set_phase(&mut self, phase: WindowCommonPhase) {
        self.phase = phase;
    }
}
