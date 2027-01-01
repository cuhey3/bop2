use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::overall::bid::Bid;
use crate::overall::item::{Effect, Item};
use my_feature_core::feature::FeatureId;
use my_feature_core::feature::feature_command::CommandData;
use std::any::Any;

#[derive(Clone)]
pub struct RequestBattleInputCommandData {
    feature_id: FeatureId,
    phase_signature: String,
}

impl RequestBattleInputCommandData {
    pub fn new_boxed(feature_id: FeatureId, phase_signature: String) -> Box<Self> {
        Box::new(RequestBattleInputCommandData {
            feature_id,
            phase_signature,
        })
    }

    pub fn get_feature_id(&self) -> FeatureId {
        self.feature_id
    }

    pub fn get_phase_signature(&self) -> &str {
        &self.phase_signature
    }
}

pub struct CurrentAuctionItemsCommandData {
    items: Vec<Item>,
    listing_indexes: Vec<usize>,
    current_valid_bids: Vec<Bid>,
}

impl CurrentAuctionItemsCommandData {
    pub fn new_boxed(
        items: Vec<Item>,
        listing_indexes: Vec<usize>,
        current_valid_bids: Vec<Bid>,
    ) -> Box<Self> {
        Box::new(Self {
            items,
            listing_indexes,
            current_valid_bids,
        })
    }

    pub fn get_items(&self) -> &Vec<Item> {
        &self.items
    }

    pub fn get_listing_indexes(&self) -> &Vec<usize> {
        &self.listing_indexes
    }

    pub fn get_current_valid_bids(&self) -> &Vec<Bid> {
        &self.current_valid_bids
    }
}

pub struct SendItemCommandData {
    item: Item,
}

impl SendItemCommandData {
    pub fn new_boxed(item: Item) -> Box<Self> {
        Box::new(Self { item })
    }

    pub fn get_item(&self) -> &Item {
        &self.item
    }
}

pub struct StatusInnerCommandData {
    status_ids: Vec<FeatureId>,
    status_inner_list: Vec<BattleStatusInner>,
    index_is_cpu_player: Vec<bool>,
}

impl StatusInnerCommandData {
    pub fn new_boxed(
        status_ids: Vec<FeatureId>,
        status_inner_list: Vec<BattleStatusInner>,
        index_is_cpu_player: Vec<bool>,
    ) -> Box<Self> {
        Box::new(Self {
            status_ids,
            status_inner_list,
            index_is_cpu_player,
        })
    }

    pub fn get_status_ids(&self) -> &Vec<FeatureId> {
        &self.status_ids
    }

    pub fn get_status_inner_list(&self) -> &Vec<BattleStatusInner> {
        &self.status_inner_list
    }

    pub fn get_index_is_cpu_player(&self) -> &Vec<bool> {
        &self.index_is_cpu_player
    }
}

pub struct EffectsCommandData {
    effects: Vec<Effect>,
}

impl EffectsCommandData {
    pub fn new_boxed(effects: Vec<Effect>) -> Box<Self> {
        Box::new(Self { effects })
    }

    pub fn get_effects(&self) -> &Vec<Effect> {
        &self.effects
    }
}

pub struct ConsumeItemCommandData {
    index: usize,
}

impl ConsumeItemCommandData {
    pub fn new_boxed(index: usize) -> Box<Self> {
        Box::new(Self { index })
    }

    pub fn get_index(&self) -> usize {
        self.index
    }
}

pub struct BattleInitCommandData {
    has_cpu: bool,
    player_number: usize,
    same_seed: bool,
}

impl BattleInitCommandData {
    pub fn new_boxed(has_cpu: bool, player_number: usize, same_seed: bool) -> Box<Self> {
        Box::new(BattleInitCommandData {
            has_cpu,
            player_number,
            same_seed,
        })
    }

    pub fn has_cpu(&self) -> bool {
        self.has_cpu
    }

    pub fn get_player_number(&self) -> usize {
        self.player_number
    }

    pub fn get_same_seed(&self) -> bool {
        self.same_seed
    }
}

pub struct CpuVecInputCommandData {
    feature_id: FeatureId,
    status_index: usize,
    phase_string: String,
    vec_input: Vec<usize>,
}

impl CpuVecInputCommandData {
    pub fn new_boxed(
        feature_id: FeatureId,
        status_index: usize,
        phase_string: String,
        vec_input: Vec<usize>,
    ) -> Box<Self> {
        Box::new(CpuVecInputCommandData {
            feature_id,
            status_index,
            phase_string,
            vec_input,
        })
    }

    pub fn get_feature_id(&self) -> FeatureId {
        self.feature_id
    }

    pub fn get_status_index(&self) -> usize {
        self.status_index
    }

    pub fn get_phase_string(&self) -> &str {
        &self.phase_string
    }

    pub fn get_vec_input(&self) -> &Vec<usize> {
        &self.vec_input
    }
}

pub struct TurnInfoCommandData {
    turn_number: usize,
    initiative: Vec<usize>,
    phase_str: String,
}

impl TurnInfoCommandData {
    pub fn new_boxed(turn_number: usize, initiative: Vec<usize>, phase_str: String) -> Box<Self> {
        Box::new(TurnInfoCommandData {
            turn_number,
            initiative,
            phase_str,
        })
    }

    pub fn get_turn_number(&self) -> usize {
        self.turn_number
    }

    pub fn get_initiative(&self) -> &Vec<usize> {
        &self.initiative
    }

    pub fn get_phase_str(&self) -> &str {
        &self.phase_str
    }
}

impl CommandData for RequestBattleInputCommandData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandData for CurrentAuctionItemsCommandData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandData for SendItemCommandData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandData for StatusInnerCommandData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandData for EffectsCommandData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandData for ConsumeItemCommandData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandData for BattleInitCommandData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandData for CpuVecInputCommandData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl CommandData for TurnInfoCommandData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}
