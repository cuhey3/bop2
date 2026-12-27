use my_feature_core::drawer::drawable_data::{DrawableData, DrawableSignature};
use my_feature_core::feature_error::FeatureError;
use std::any::Any;

pub struct BattleOverviewDrawableData {}

impl BattleOverviewDrawableData {
    pub fn new() -> Self {
        BattleOverviewDrawableData {}
    }

    pub fn get_drawable_signature() -> DrawableSignature {
        "BattleOverviewDrawableData"
    }
}

impl DrawableData for BattleOverviewDrawableData {
    fn get_drawable_signature(&self) -> Result<DrawableSignature, FeatureError> {
        Ok(Self::get_drawable_signature())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
