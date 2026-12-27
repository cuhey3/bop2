use crate::battle::features::moderator::ModeratorFeature;
use crate::battle::virtuality::battle_status_inner::BattleStatusInner;
use crate::battle::window_impl::drawable_data::battle_menu::BattleMenuDrawableData;
use crate::overall::bop2_command_data::{RequestBattleInputCommandData, StatusInnerCommandData};
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::bop2_inquiries::BoP2Inquiries;
use my_feature_core::drawer::drawable_data::{DrawableData, DrawableSignature};
use my_feature_core::feature::feature_command::{CommandArg, FeatureCommand};
use my_feature_core::feature::{Feature, FeatureId};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use my_feature_tools::common_feature_commands::CommonFeatureCommands;
use my_feature_wasm_tools::element_command_data::DialogResponseCommandData;
use my_feature_wasm_tools::element_feature_commands::ElementFeatureCommands;
use my_feature_wasm_tools::window_common::cursor_common::CursorCommon;
use my_feature_wasm_tools::window_common::phase::WindowCommonPhase;
use my_feature_wasm_tools::window_common::window_feature_inner::WindowFeatureInner;
use my_feature_wasm_tools::window_common::window_outer_feature::WindowOuterFeature;
use wasm_bindgen_test::console_log;

pub struct BattleMenuWindowImpl {
    phase: WindowCommonPhase,
    common: FeatureCommon,
    cursor_common: CursorCommon,
    bid_feature_id: FeatureId,
    use_item_feature_id: FeatureId,
    input_request_feature_id: Option<FeatureId>,
    status_ids: Vec<FeatureId>,
    status_inner_list: Vec<BattleStatusInner>,
    moderator_feature_id: Option<FeatureId>,
}

impl BattleMenuWindowImpl {
    pub fn new(
        feature_id: FeatureId,
        bid_feature_id: FeatureId,
        use_item_feature_id: FeatureId,
    ) -> Self {
        BattleMenuWindowImpl {
            phase: WindowCommonPhase::StartUp,
            common: FeatureCommon::new(feature_id),
            cursor_common: CursorCommon::new(4, 0, Some((2, 2))),
            bid_feature_id,
            use_item_feature_id,
            input_request_feature_id: None,
            status_ids: vec![],
            status_inner_list: vec![],
            moderator_feature_id: None,
        }
    }
    pub fn create_feature(
        feature_id: FeatureId,
        bid_feature_id: FeatureId,
        use_item_feature_id: FeatureId,
    ) -> Box<dyn Feature> {
        let window_feature = Self::new(feature_id, bid_feature_id, use_item_feature_id);
        Box::new(WindowOuterFeature::new(Box::new(window_feature)))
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
    pub fn get_drawable_signature() -> DrawableSignature {
        "BattleMenuWindowDrawableData"
    }
}

impl WindowFeatureInner for BattleMenuWindowImpl {
    fn on_create_drawable_data_logic(&mut self) -> Box<dyn DrawableData> {
        Box::new(BattleMenuDrawableData::new(
            matches!(
                self.phase,
                WindowCommonPhase::InputReadyWithWindowIsOpen(true)
            ),
            self.cursor_common.get_position_x(),
            self.cursor_common.get_position_y(),
        ))
    }

    fn on_receive_command_logic(
        &mut self,
        feature_command: &FeatureCommand,
    ) -> Result<bool, FeatureError> {
        if ElementFeatureCommands::command_is_open_window(feature_command) {
            self.phase = WindowCommonPhase::Opening;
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
            return Ok(true);
        } else if BoP2Commands::command_is_menu_start_input(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<RequestBattleInputCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            // Menu が開いていなければ入力を取っておく（Escape で戻れるようにする）
            if !matches!(
                self.phase,
                WindowCommonPhase::InputReadyWithWindowIsOpen(true)
            ) {
                self.phase = WindowCommonPhase::Opening;
            }
            self.input_request_feature_id = Some(data.get_feature_id());
            match data.get_phase_signature() {
                "Auction" => {
                    self.common.add_send_command(
                        ElementFeatureCommands::create_command_open_window_with_feature_id(
                            self.bid_feature_id,
                            data.get_feature_id(),
                        ),
                    );
                    self.common.add_send_command(
                        ElementFeatureCommands::create_command_open_notify(
                            "入札フェーズ:",
                            "入札してください",
                        ),
                    );
                }
                "UseItem" => {
                    self.common.add_send_command(
                        ElementFeatureCommands::create_command_open_window_with_feature_id(
                            self.use_item_feature_id,
                            data.get_feature_id(),
                        ),
                    );
                    self.common.add_send_command(
                        ElementFeatureCommands::create_command_open_notify(
                            "アイテム使用フェーズ:",
                            "アイテムを使用するかスキップしてください",
                        ),
                    );
                }
                "Attack" => {
                    let living_enemy = self.get_living_enemy_indexes(&data.get_feature_id());
                    let mut living_enemy_labels = living_enemy
                        .iter()
                        .map(|index| format!("{}人目", index + 1))
                        .collect::<Vec<_>>();
                    living_enemy_labels.push("攻撃しない".to_owned());
                    let mut living_enemy_values = living_enemy
                        .iter()
                        .enumerate()
                        .map(|(index, _)| CommandArg::Usize(index))
                        .collect::<Vec<_>>();
                    living_enemy_values.push(CommandArg::Bool(false));
                    self.common.add_send_command(
                        ElementFeatureCommands::create_command_init_dialog(
                            0,
                            &self.common.get_feature_id(),
                            true,
                            false,
                            vec![
                                "攻撃フェーズ:".to_owned(),
                                "誰かを攻撃、または攻撃しない(+1Gold)".to_owned(),
                            ],
                            living_enemy_labels,
                            living_enemy_values,
                        ),
                    );
                }
                _ => {}
            }
        } else if ElementFeatureCommands::command_is_response_from_dialog(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<DialogResponseCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            console_log!("dialog from response {:?}", data.get_command_arg());
            let input_vec = match data.get_command_arg() {
                CommandArg::Bool(false) => vec![0, 0],
                CommandArg::Usize(index) => vec![1, *index],
                _ => {
                    return Err(FeatureError::new(
                        module_path!(),
                        line!(),
                        "invalid attack input".to_owned(),
                    ));
                }
            };
            console_log!("input_vec {:?}", input_vec);
            self.common
                .add_inquiry(BoP2Inquiries::create_inquiry_attack_to_moderator(
                    self.input_request_feature_id.unwrap(),
                    self.moderator_feature_id.unwrap(),
                    input_vec,
                ))
        }
        Ok(false)
    }

    fn on_input_escape_logic(&mut self) {
        // デフォルトの Closing をキャンセル
        self.phase = WindowCommonPhase::InputReadyWithWindowIsOpen(true)
    }
    fn on_input_decide_logic(&mut self) {
        match self.cursor_common.get_position() {
            0 => self.common.add_send_command(
                ElementFeatureCommands::create_command_open_window_with_feature_id(
                    self.bid_feature_id,
                    self.input_request_feature_id.unwrap(),
                ),
            ),
            1 => self.common.add_send_command(
                ElementFeatureCommands::create_command_open_window_with_feature_id(
                    self.use_item_feature_id,
                    self.input_request_feature_id.unwrap(),
                ),
            ),
            2 => self
                .common
                .add_send_command(ElementFeatureCommands::create_command_init_dialog(
                    0,
                    &self.get_feature_common().get_feature_id(),
                    false,
                    false,
                    vec!["この機能はまだ実装されていない…".to_owned()],
                    vec![],
                    vec![],
                )),
            3 => {
                self.common
                    .add_send_command(CommonFeatureCommands::create_command_change_scene(
                        "TitleScene",
                    ));
                self.phase = WindowCommonPhase::Closing;
            }
            _ => {}
        }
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

    fn on_set_id_additional_logic(&mut self, signature: &'static str, feature_id: FeatureId) {
        if signature == ModeratorFeature::get_signature_static() {
            self.moderator_feature_id = Some(feature_id);
        }
    }
}
