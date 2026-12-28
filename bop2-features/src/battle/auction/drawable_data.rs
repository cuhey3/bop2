use crate::overall::bid::Bid;
use crate::overall::item::Item;
use my_feature_core::drawer::drawable_data::{DrawableData, DrawableSignature};
use my_feature_core::feature_error::FeatureError;
use std::any::Any;

pub struct AuctionWindowDrawableData {
    is_open: bool,
    cursor_x: usize,
    cursor_y: usize,
    current_bid_amounts: Vec<usize>,
    current_auction_items: Vec<Item>,
    current_listing_indexes: Vec<usize>,
    current_valid_bids: Vec<Bid>,
}

impl AuctionWindowDrawableData {
    pub fn new(
        is_open: bool,
        cursor_x: usize,
        cursor_y: usize,
        current_bid_amounts: Vec<usize>,
        current_auction_items: Vec<Item>,
        current_listing_indexes: Vec<usize>,
        current_valid_bids: Vec<Bid>,
    ) -> Self {
        AuctionWindowDrawableData {
            is_open,
            cursor_x,
            cursor_y,
            current_bid_amounts,
            current_auction_items,
            current_listing_indexes,
            current_valid_bids,
        }
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn get_cursor_x(&self) -> usize {
        self.cursor_x
    }

    pub fn get_cursor_y(&self) -> usize {
        self.cursor_y
    }

    pub fn get_current_bid_amounts(&self) -> &Vec<usize> {
        &self.current_bid_amounts
    }

    pub fn get_drawable_signature() -> DrawableSignature {
        "AuctionWindowDrawableData"
    }

    pub fn get_current_auction_items(&self) -> &Vec<Item> {
        &self.current_auction_items
    }

    pub fn get_current_listing_indexes(&self) -> &Vec<usize> {
        &self.current_listing_indexes
    }

    pub fn get_current_valid_bids(&self) -> &Vec<Bid> {
        &self.current_valid_bids
    }
}

impl DrawableData for AuctionWindowDrawableData {
    fn get_drawable_signature(&self) -> Result<DrawableSignature, FeatureError> {
        Ok(Self::get_drawable_signature())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
