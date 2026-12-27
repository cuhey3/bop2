use crate::battle::virtuality::battle_status_inner::BattleStatusInner;
use my_feature_core::drawer::drawable_data::{DrawableData, DrawableSignature};
use my_feature_core::feature::FeatureId;
use my_feature_core::feature_error::FeatureError;
use std::any::Any;

pub struct BattleStatusDrawableData {
    feature_id: FeatureId,
    is_own: bool,
    battle_status_inner: BattleStatusInner,
}

impl BattleStatusDrawableData {
    pub fn new(
        feature_id: FeatureId,
        is_own: bool,
        battle_status_inner: BattleStatusInner,
    ) -> Self {
        BattleStatusDrawableData {
            feature_id,
            is_own,
            battle_status_inner,
        }
    }

    pub fn get_feature_id(&self) -> FeatureId {
        self.feature_id
    }

    pub fn is_own(&self) -> bool {
        self.is_own
    }

    pub fn get_battle_status_inner(&self) -> &BattleStatusInner {
        &self.battle_status_inner
    }

    pub fn get_drawable_signature() -> DrawableSignature {
        "BattleStatusDrawableData"
    }
}

impl DrawableData for BattleStatusDrawableData {
    fn get_drawable_signature(&self) -> Result<DrawableSignature, FeatureError> {
        Ok(Self::get_drawable_signature())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
