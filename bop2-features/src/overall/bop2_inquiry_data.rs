use crate::overall::bid::Bid;
use crate::overall::item::Item;
use my_feature_core::feature::FeatureId;
use my_feature_core::feature::inquiry::InquiryData;
use std::any::Any;

pub struct CurrentAuctionItemsInquiryData {
    items: Vec<Item>,
    listing_indexes: Vec<usize>,
    current_valid_bids: Vec<Bid>,
}

impl CurrentAuctionItemsInquiryData {
    pub fn new_boxed() -> Box<Self> {
        Box::new(Self {
            items: vec![],
            listing_indexes: vec![],
            current_valid_bids: vec![],
        })
    }

    pub fn get_items(&self) -> &Vec<Item> {
        &self.items
    }

    pub fn set_items(&mut self, items: Vec<Item>) {
        self.items = items;
    }

    pub fn set_listing_indexes(&mut self, listing_indexes: Vec<usize>) {
        self.listing_indexes = listing_indexes;
    }

    pub fn get_listing_indexes(&self) -> &Vec<usize> {
        &self.listing_indexes
    }

    pub fn get_current_valid_bids(&self) -> &Vec<Bid> {
        &self.current_valid_bids
    }

    pub fn set_current_valid_bids(&mut self, valid_bids: Vec<Bid>) {
        self.current_valid_bids = valid_bids;
    }
}

pub struct BidInquiryData {
    bid: Bid,
    is_current_auction_fulfilled: bool,
    is_valid: bool,
    is_fulfilled: bool,
    valid_bids: Vec<Bid>,
}

impl BidInquiryData {
    pub fn new_boxed(bid: Bid) -> Box<Self> {
        Box::new(BidInquiryData {
            bid,
            is_current_auction_fulfilled: false,
            is_valid: false,
            is_fulfilled: false,
            valid_bids: vec![],
        })
    }

    pub fn get_bid(&self) -> &Bid {
        &self.bid
    }

    pub fn get_mut_bid(&mut self) -> &mut Bid {
        &mut self.bid
    }

    pub fn is_valid(&self) -> bool {
        self.is_valid
    }

    pub fn set_is_valid(&mut self, is_valid: bool) {
        self.is_valid = is_valid;
    }

    pub fn is_current_auction_fulfilled(&self) -> bool {
        self.is_current_auction_fulfilled
    }

    pub fn set_is_current_auction_fulfilled(&mut self, is_valid: bool) {
        self.is_current_auction_fulfilled = is_valid;
    }

    pub fn is_fulfilled(&self) -> bool {
        self.is_fulfilled
    }

    pub fn set_is_fulfilled(&mut self, is_valid: bool) {
        self.is_fulfilled = is_valid;
    }

    pub fn get_valid_bids(&self) -> &Vec<Bid> {
        &self.valid_bids
    }

    pub fn set_valid_bids(&mut self, valid_bids: Vec<Bid>) {
        self.valid_bids = valid_bids;
    }
}

pub struct ItemsInquiryData {
    items: Vec<Item>,
    items_consumed: Vec<bool>,
}

impl ItemsInquiryData {
    pub fn new_boxed() -> Box<Self> {
        Box::new(ItemsInquiryData {
            items: vec![],
            items_consumed: vec![],
        })
    }

    pub fn get_items(&self) -> &Vec<Item> {
        &self.items
    }

    pub fn set_items(&mut self, items: Vec<Item>) {
        self.items = items;
    }

    pub fn get_items_consumed(&self) -> &Vec<bool> {
        &self.items_consumed
    }

    pub fn set_items_consumed(&mut self, items_consumed: Vec<bool>) {
        self.items_consumed = items_consumed;
    }
}

pub struct UseItemInquiryData {
    input_feature_id: FeatureId,
    vec_input: Vec<usize>,
    is_valid: bool,
}

impl UseItemInquiryData {
    pub fn new_boxed(input_feature_id: FeatureId, vec_input: Vec<usize>) -> Box<Self> {
        Box::new(UseItemInquiryData {
            input_feature_id,
            vec_input,
            is_valid: false,
        })
    }

    pub fn get_input_feature_id(&self) -> &FeatureId {
        &self.input_feature_id
    }

    pub fn get_vec_input(&self) -> &Vec<usize> {
        &self.vec_input
    }

    pub fn set_is_valid(&mut self, is_valid: bool) {
        self.is_valid = is_valid;
    }

    pub fn is_valid(&self) -> bool {
        self.is_valid
    }
}

pub struct AttackInquiryData {
    input_feature_id: FeatureId,
    vec_input: Vec<usize>,
    is_valid: bool,
}

impl AttackInquiryData {
    pub fn new_boxed(input_feature_id: FeatureId, vec_input: Vec<usize>) -> Box<Self> {
        Box::new(AttackInquiryData {
            input_feature_id,
            vec_input,
            is_valid: false,
        })
    }

    pub fn get_input_feature_id(&self) -> &FeatureId {
        &self.input_feature_id
    }

    pub fn get_vec_input(&self) -> &Vec<usize> {
        &self.vec_input
    }
}

impl InquiryData for CurrentAuctionItemsInquiryData {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

impl InquiryData for BidInquiryData {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

impl InquiryData for ItemsInquiryData {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

impl InquiryData for UseItemInquiryData {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

impl InquiryData for AttackInquiryData {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
