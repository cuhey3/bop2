use crate::battle::overview::drawable_data::BattleOverviewDrawableData;
use crate::battle::overview::drawer::BattleOverviewAnimation;
use crate::overall::bop2_command_data::TurnInfoCommandData;
use crate::overall::bop2_commands::BoP2Commands;
use my_feature_core::Order;
use my_feature_core::common_phase::CommonPhase;
use my_feature_core::feature::feature_command::{CommandArg, FeatureCommand};
use my_feature_core::feature::{Feature, FeatureId, FeatureInput, FeatureSignature};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::element_command_data::DialogResponseCommandData;
use my_feature_wasm_tools::element_feature_commands::ElementFeatureCommands;

pub struct BattleOverviewFeature {
    phase: CommonPhase,
    common: FeatureCommon,
    battle_menu_feature_id: FeatureId,
}

impl BattleOverviewFeature {
    pub fn new(feature_id: FeatureId, battle_menu_feature_id: FeatureId) -> Self {
        BattleOverviewFeature {
            phase: CommonPhase::StartUp,
            common: FeatureCommon::new(feature_id),
            battle_menu_feature_id,
        }
    }

    pub fn get_signature_static() -> &'static str {
        "BattleOverviewFeature"
    }
}
impl Feature for BattleOverviewFeature {
    fn get_orders(&mut self) -> Result<(Vec<Order>, bool), FeatureError> {
        if let Some(send_task) = self.common.consume_send_task() {
            return Ok(send_task);
        }
        match self.phase {
            CommonPhase::StartUp | CommonPhase::Updated => {
                self.phase = CommonPhase::Ready;
                Ok((
                    vec![Order::draw(
                        self.get_feature_id(),
                        Box::new(BattleOverviewDrawableData::new()),
                    )],
                    true,
                ))
            }
            CommonPhase::Ready => Ok((vec![], false)),
        }
    }

    fn input(&mut self, input: &FeatureInput) -> Result<(), FeatureError> {
        let str_value =
            input.try_get_str_value(format!("{}: input", Self::get_signature_static()))?;

        if str_value == "a" {
            self.common
                .add_send_command(ElementFeatureCommands::create_command_init_dialog(
                    0,
                    &self.get_feature_id(),
                    true,
                    true,
                    vec![
                        "CPU対戦を開始します。".to_owned(),
                        "乱数を変更しますか？".to_owned(),
                    ],
                    vec!["はい".to_owned(), "いいえ".to_owned()],
                    vec![
                        CommandArg::String("y".to_owned()),
                        CommandArg::String("n".to_owned()),
                    ],
                ));
        }
        Ok(())
    }

    fn get_feature_id(&self) -> FeatureId {
        self.common.get_feature_id()
    }

    fn get_feature_signature(&self) -> Result<FeatureSignature, FeatureError> {
        Ok(Self::get_signature_static())
    }

    fn receive_command(&mut self, feature_command: &FeatureCommand) -> Result<bool, FeatureError> {
        if ElementFeatureCommands::command_is_response_from_dialog(feature_command) {
            let data = feature_command.get_command_data::<DialogResponseCommandData>()?;
            if let CommandArg::String(s) = data.get_command_arg() {
                self.common
                    .add_send_command(ElementFeatureCommands::create_command_open_window(
                        self.battle_menu_feature_id,
                    ));
                self.common
                    .add_send_command(BoP2Commands::create_command_battle_init(s == "n", 2))
            }
            Ok(true)
        } else if BoP2Commands::command_is_notify_turn_number(feature_command) {
            let data = feature_command.get_command_data::<TurnInfoCommandData>()?;
            self.common
                .add_to_return_orders(vec![Order::ElementAnimations(vec![
                    BattleOverviewAnimation::create_animation_show_turn_number(
                        self.get_feature_id(),
                        0,
                        data.get_turn_number(),
                    ),
                ])]);
            return Ok(true);
        } else {
            Ok(false)
        }
    }
}
