use crate::battle::virtuality::battle_status_inner::BattleStatusInner;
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
}

impl StatusInnerCommandData {
    pub fn new_boxed(
        status_ids: Vec<FeatureId>,
        status_inner_list: Vec<BattleStatusInner>,
    ) -> Box<Self> {
        Box::new(Self {
            status_ids,
            status_inner_list,
        })
    }

    pub fn get_status_ids(&self) -> &Vec<FeatureId> {
        &self.status_ids
    }

    pub fn get_status_inner_list(&self) -> &Vec<BattleStatusInner> {
        &self.status_inner_list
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
