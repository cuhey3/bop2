use my_feature_core::element_animation::{AnimationData, ElementAnimation};
use my_feature_core::feature::FeatureId;
use my_feature_core::feature_error::FeatureError;
use std::any::Any;

pub struct BattleStatusAnimation {}

impl BattleStatusAnimation {
    pub fn create_animation_adjust_hp_bar(
        feature_id: FeatureId,
        delay: u64,
        from_hp: usize,
        to_hp: usize,
    ) -> ElementAnimation {
        ElementAnimation::new(
            feature_id,
            BattleStatusAnimatableKeys::AdjustHpBar
                .get_signature()
                .to_owned(),
            delay,
            Box::new(AdjustHpBarAnimationData::new(from_hp, to_hp)),
        )
    }

    pub fn create_animation_blink_on_damage(feature_id: FeatureId, delay: u64) -> ElementAnimation {
        ElementAnimation::new(
            feature_id,
            BattleStatusAnimatableKeys::BlinkOnDamage
                .get_signature()
                .to_owned(),
            delay,
            Box::new(BlinkOnDamageAnimationData),
        )
    }
}
pub struct AdjustHpBarAnimationData {
    from_hp_f64: f64,
    to_hp_f64: f64,
    total_msecs: u64,
}

impl AdjustHpBarAnimationData {
    pub fn new(from_hp: usize, to_hp: usize) -> Self {
        Self {
            from_hp_f64: from_hp as f64,
            to_hp_f64: to_hp as f64,
            total_msecs: 300,
        }
    }

    pub fn get_current_hp_from_progress(&self, progress: f64) -> f64 {
        let diff = self.to_hp_f64 - self.from_hp_f64;
        diff * progress + self.from_hp_f64
    }
}

impl AnimationData for AdjustHpBarAnimationData {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn get_total_msecs(&self) -> Result<u64, FeatureError> {
        Ok(self.total_msecs)
    }
}

pub struct BlinkOnDamageAnimationData;

impl AnimationData for BlinkOnDamageAnimationData {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn get_total_msecs(&self) -> Result<u64, FeatureError> {
        Ok(300)
    }
}

pub enum BattleStatusAnimatableKeys {
    AdjustHpBar,
    BlinkOnDamage,
}

impl BattleStatusAnimatableKeys {
    pub fn get_signature(&self) -> &'static str {
        match self {
            BattleStatusAnimatableKeys::AdjustHpBar => "hp_bar",
            BattleStatusAnimatableKeys::BlinkOnDamage => "blink_on_damage",
        }
    }
}
