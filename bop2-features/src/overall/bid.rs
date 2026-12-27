use my_feature_core::feature::FeatureId;

#[derive(Clone, Debug)]
pub struct Bid {
    listing_index: usize,
    feature_id: FeatureId,
    player_index: usize,
    amount: usize,
}

impl Bid {
    pub fn new(
        listing_index: usize,
        feature_id: FeatureId,
        player_index: usize,
        amount: usize,
    ) -> Self {
        Bid {
            listing_index,
            feature_id,
            player_index,
            amount,
        }
    }

    pub fn get_listing_index(&self) -> usize {
        self.listing_index
    }

    pub fn get_feature_id(&self) -> FeatureId {
        self.feature_id
    }

    pub fn get_player_index(&self) -> usize {
        self.player_index
    }

    pub fn get_amount(&self) -> usize {
        self.amount
    }

    pub fn set_player_index(&mut self, player_index: usize) {
        self.player_index = player_index;
    }
}
