use crate::overall::bid::Bid;
use crate::overall::bop2_inquiry_data::{
    AttackInquiryData, BidInquiryData, CurrentAuctionItemsInquiryData, ItemsInquiryData,
    UseItemInquiryData,
};
use my_feature_core::feature::FeatureId;
use my_feature_core::feature::inquiry::Inquiry;

pub struct BoP2Inquiries {}

impl BoP2Inquiries {
    pub fn inquiry_string_current_auction_items() -> &'static str {
        "currentAuctionItems"
    }

    pub fn inquiry_string_bid_to_moderator() -> &'static str {
        "bidToModerator"
    }

    pub fn inquiry_string_bid_to_auction() -> &'static str {
        "bidToAuction"
    }

    pub fn inquiry_string_status_has_items() -> &'static str {
        "statusHasItems"
    }

    pub fn inquiry_string_use_item_to_moderator() -> &'static str {
        "useItemToModerator"
    }

    pub fn inquiry_string_use_item_to_feature() -> &'static str {
        "useItemToFeature"
    }

    pub fn inquiry_string_use_item_to_status() -> &'static str {
        "useItemToStatus"
    }

    pub fn inquiry_string_attack_to_moderator() -> &'static str {
        "attackToModerator"
    }

    pub fn create_inquiry_current_auction_items(
        own_feature_id: FeatureId,
        auction_feature_id: FeatureId,
    ) -> Inquiry {
        Inquiry::new(
            own_feature_id,
            auction_feature_id,
            Self::inquiry_string_current_auction_items().to_owned(),
            CurrentAuctionItemsInquiryData::new_boxed(),
        )
    }

    pub fn create_inquiry_bid_to_moderator(
        own_feature_id: FeatureId,
        moderator_feature_id: FeatureId,
        bid: Bid,
    ) -> Inquiry {
        Inquiry::new(
            own_feature_id,
            moderator_feature_id,
            Self::inquiry_string_bid_to_moderator().to_owned(),
            BidInquiryData::new_boxed(bid),
        )
    }

    pub fn create_inquiry_bid_to_auction(
        moderator_feature_id: FeatureId,
        auction_feature_id: FeatureId,
        bid: &Bid,
    ) -> Inquiry {
        Inquiry::new(
            moderator_feature_id,
            auction_feature_id,
            Self::inquiry_string_bid_to_auction().to_owned(),
            BidInquiryData::new_boxed(bid.clone()),
        )
    }

    pub fn create_inquiry_status_has_items(
        own_feature_id: FeatureId,
        status_feature_id: FeatureId,
    ) -> Inquiry {
        Inquiry::new(
            own_feature_id,
            status_feature_id,
            Self::inquiry_string_status_has_items().to_owned(),
            ItemsInquiryData::new_boxed(),
        )
    }

    pub fn create_inquiry_use_item_to_moderator(
        own_feature_id: FeatureId,
        moderator_feature_id: FeatureId,
        original_feature_id: FeatureId,
        vec_input: Vec<usize>,
    ) -> Inquiry {
        Inquiry::new(
            own_feature_id,
            moderator_feature_id,
            Self::inquiry_string_use_item_to_moderator().to_owned(),
            UseItemInquiryData::new_boxed(original_feature_id, vec_input),
        )
    }

    pub fn create_inquiry_use_item_to_feature(
        own_feature_id: FeatureId,
        use_item_feature_id: FeatureId,
        original_feature_id: FeatureId,
        vec_input: Vec<usize>,
    ) -> Inquiry {
        Inquiry::new(
            own_feature_id,
            use_item_feature_id,
            Self::inquiry_string_use_item_to_feature().to_owned(),
            UseItemInquiryData::new_boxed(original_feature_id, vec_input),
        )
    }

    pub fn create_inquiry_use_item_to_status(
        own_feature_id: FeatureId,
        original_feature_id: FeatureId,
        vec_input: Vec<usize>,
    ) -> Inquiry {
        Inquiry::new(
            own_feature_id,
            original_feature_id,
            Self::inquiry_string_use_item_to_status().to_owned(),
            UseItemInquiryData::new_boxed(original_feature_id, vec_input),
        )
    }

    pub fn create_inquiry_attack_to_moderator(
        own_feature_id: FeatureId,
        moderator_feature_id: FeatureId,
        vec_input: Vec<usize>,
    ) -> Inquiry {
        Inquiry::new(
            own_feature_id,
            moderator_feature_id,
            Self::inquiry_string_attack_to_moderator().to_owned(),
            AttackInquiryData::new_boxed(own_feature_id, vec_input),
        )
    }

    pub fn inquiry_is_current_auction_items(inquiry: &Inquiry) -> bool {
        inquiry.get_inquiry_string() == Self::inquiry_string_current_auction_items()
    }

    pub fn inquiry_is_bid_to_moderator(inquiry: &Inquiry) -> bool {
        inquiry.get_inquiry_string() == Self::inquiry_string_bid_to_moderator()
    }

    pub fn inquiry_is_bid_to_auction(inquiry: &Inquiry) -> bool {
        inquiry.get_inquiry_string() == Self::inquiry_string_bid_to_auction()
    }

    pub fn inquiry_is_status_has_items(inquiry: &Inquiry) -> bool {
        inquiry.get_inquiry_string() == Self::inquiry_string_status_has_items()
    }

    pub fn inquiry_is_use_item_to_moderator(inquiry: &Inquiry) -> bool {
        inquiry.get_inquiry_string() == Self::inquiry_string_use_item_to_moderator()
    }

    pub fn inquiry_is_use_item_to_feature(inquiry: &Inquiry) -> bool {
        inquiry.get_inquiry_string() == Self::inquiry_string_use_item_to_feature()
    }

    pub fn inquiry_is_use_item_to_status(inquiry: &Inquiry) -> bool {
        inquiry.get_inquiry_string() == Self::inquiry_string_use_item_to_status()
    }

    pub fn inquiry_is_attack_to_moderator(inquiry: &Inquiry) -> bool {
        inquiry.get_inquiry_string() == Self::inquiry_string_attack_to_moderator()
    }
}
