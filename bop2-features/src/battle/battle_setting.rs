use my_feature_core::feature::feature_command::FeatureCommand;
use crate::overall::item::Item;
pub enum ListingType {
    Default,
}

pub enum BattleRule {
    Default,
}
pub enum TimeControlType {
    NoLimit,
    Min10,
    Custom,
}
pub struct BattleSetting {
    battle_rule: BattleRule,
    time_control_type: TimeControlType,
    listing_type: ListingType,
    listing_resources: Vec<Item>,
    // TODO
    // 具体的な FeatureCommand ではなく、
    // BattleResultFeature にもうちょっと委ねる形で設定化する
    win_event: Vec<FeatureCommand>,
    lose_event: Vec<FeatureCommand>,
}
