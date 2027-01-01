use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::overall::bid::Bid;
use crate::overall::bop2_command_data::{
    BattleInitCommandData, ConsumeItemCommandData, CpuVecInputCommandData,
    CurrentAuctionItemsCommandData, EffectsCommandData, RequestBattleInputCommandData,
    SendItemCommandData, StatusInnerCommandData, TurnInfoCommandData,
};
use crate::overall::item::{Effect, Item};
use my_feature_core::feature::FeatureId;
use my_feature_core::feature::feature_command::{FeatureCommand, NoData};

pub struct BoP2Commands {}

impl BoP2Commands {
    pub fn command_string_battle_init() -> &'static str {
        "battleInit"
    }

    pub fn command_string_battle_start() -> &'static str {
        "battleStart"
    }

    pub fn command_string_request_battle_input() -> &'static str {
        "requestBattleInput"
    }

    pub fn command_string_notify_current_auction_items() -> &'static str {
        "notifyCurrentAuctionItems"
    }

    pub fn command_string_menu_start_input() -> &'static str {
        "menuStartInput"
    }

    pub fn command_string_auction_send_item() -> &'static str {
        "auctionSendItem"
    }

    pub fn command_string_notify_status_inner() -> &'static str {
        "notifyStatusInner"
    }

    pub fn command_string_effect_to_status() -> &'static str {
        "effectToStatus"
    }

    pub fn command_string_consume_item() -> &'static str {
        "consumeItem"
    }

    pub fn command_string_detour_cpu_vec_input() -> &'static str {
        "detourCpuVecInput"
    }

    pub fn command_string_notify_turn_number() -> &'static str {
        "notifyTurnNumber"
    }

    pub fn command_string_notify_initiative() -> &'static str {
        "notifyInitiative"
    }

    pub fn command_string_notify_phase() -> &'static str {
        "notifyPhase"
    }

    pub fn create_command_battle_init(same_seed: bool, player_number: usize) -> FeatureCommand {
        FeatureCommand::new(
            None,
            Self::command_string_battle_init().to_owned(),
            BattleInitCommandData::new_boxed(true, player_number, same_seed),
        )
    }

    pub fn create_command_battle_start() -> FeatureCommand {
        FeatureCommand::new(
            None,
            Self::command_string_battle_start().to_owned(),
            NoData::boxed(),
        )
    }

    pub fn create_command_request_battle_input(
        feature_id: FeatureId,
        phase_signature: String,
    ) -> FeatureCommand {
        FeatureCommand::new(
            Some(feature_id),
            Self::command_string_request_battle_input().to_owned(),
            RequestBattleInputCommandData::new_boxed(feature_id, phase_signature),
        )
    }

    pub fn create_command_notify_current_auction_items(
        current_items: Vec<Item>,
        listing_indexes: Vec<usize>,
        valid_bids: Vec<Bid>,
    ) -> FeatureCommand {
        FeatureCommand::new(
            None,
            Self::command_string_notify_current_auction_items().to_owned(),
            CurrentAuctionItemsCommandData::new_boxed(current_items, listing_indexes, valid_bids),
        )
    }

    pub fn create_command_menu_start_input(data: RequestBattleInputCommandData) -> FeatureCommand {
        FeatureCommand::new(
            None,
            Self::command_string_menu_start_input().to_owned(),
            Box::new(data),
        )
    }

    pub fn create_command_auction_send_item(feature_id: FeatureId, item: Item) -> FeatureCommand {
        FeatureCommand::new(
            Some(feature_id),
            Self::command_string_auction_send_item().to_owned(),
            SendItemCommandData::new_boxed(item),
        )
    }

    pub fn create_command_notify_status_inner(
        status_ids: Vec<FeatureId>,
        status_inner_list: Vec<BattleStatusInner>,
        index_is_cpu_player: Vec<bool>,
    ) -> FeatureCommand {
        FeatureCommand::new(
            None,
            Self::command_string_notify_status_inner().to_owned(),
            StatusInnerCommandData::new_boxed(status_ids, status_inner_list, index_is_cpu_player),
        )
    }

    pub fn create_command_effect_to_status(
        status_feature_id: FeatureId,
        effects: Vec<Effect>,
    ) -> FeatureCommand {
        FeatureCommand::new(
            Some(status_feature_id),
            Self::command_string_effect_to_status().to_owned(),
            EffectsCommandData::new_boxed(effects),
        )
    }

    pub fn create_command_consume_item(feature_id: FeatureId, item_index: usize) -> FeatureCommand {
        FeatureCommand::new(
            Some(feature_id),
            Self::command_string_consume_item().to_owned(),
            ConsumeItemCommandData::new_boxed(item_index),
        )
    }

    pub fn create_command_detour_cpu_vec_input(
        feature_id: FeatureId,
        status_index: usize,
        phase_string: String,
        vec_input: Vec<usize>,
    ) -> FeatureCommand {
        FeatureCommand::new(
            None,
            Self::command_string_detour_cpu_vec_input().to_owned(),
            CpuVecInputCommandData::new_boxed(feature_id, status_index, phase_string, vec_input),
        )
    }

    pub fn create_command_notify_turn_number(
        turn_number: usize,
        initiative: Vec<usize>,
        phase_str: String,
    ) -> FeatureCommand {
        FeatureCommand::new(
            None,
            Self::command_string_notify_turn_number().to_owned(),
            TurnInfoCommandData::new_boxed(turn_number, initiative, phase_str),
        )
    }

    pub fn create_command_notify_initiative(
        turn_number: usize,
        initiative: Vec<usize>,
        phase_str: String,
    ) -> FeatureCommand {
        FeatureCommand::new(
            None,
            Self::command_string_notify_initiative().to_owned(),
            TurnInfoCommandData::new_boxed(turn_number, initiative, phase_str),
        )
    }

    pub fn create_command_notify_phase(
        turn_number: usize,
        initiative: Vec<usize>,
        phase_str: String,
    ) -> FeatureCommand {
        FeatureCommand::new(
            None,
            Self::command_string_notify_phase().to_owned(),
            TurnInfoCommandData::new_boxed(turn_number, initiative, phase_str),
        )
    }

    pub fn command_is_battle_init(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_battle_init()
    }

    pub fn command_is_battle_start(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_battle_start()
    }

    pub fn command_is_request_battle_input(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_request_battle_input()
    }

    pub fn command_is_notify_current_auction_items(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_notify_current_auction_items()
    }

    pub fn command_is_menu_start_input(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_menu_start_input()
    }

    pub fn command_is_auction_send_item(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_auction_send_item()
    }

    pub fn command_is_notify_status_inner(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_notify_status_inner()
    }

    pub fn command_is_effect_to_status(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_effect_to_status()
    }

    pub fn command_is_consume_item(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_consume_item()
    }

    pub fn command_is_detour_cpu_vec_input(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_detour_cpu_vec_input()
    }

    pub fn command_is_notify_turn_number(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_notify_turn_number()
    }

    pub fn command_is_notify_initiative(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_notify_initiative()
    }

    pub fn command_is_notify_phase(feature_command: &FeatureCommand) -> bool {
        feature_command.get_command_string() == Self::command_string_notify_phase()
    }
}
