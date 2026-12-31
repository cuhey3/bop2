use crate::battle::status::animation::{AdjustHpBarAnimationData, BattleStatusAnimatableKeys};
use crate::battle::status::drawable_data::BattleStatusDrawableData;
use my_feature_core::element_animation::{AnimationData, ElementAnimation};
use my_feature_core::feature::FeatureId;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::animation_common::AnimationCommon;
use my_feature_wasm_tools::drawer_common::{DrawerCommon, ElementWrapper, SvgTag};
use my_feature_wasm_tools::element_drawer::ElementDrawer;
use my_feature_wasm_tools::js_value_from_error;
use std::any::Any;
use wasm_bindgen::JsValue;

pub struct BattleStatusDrawer {
    drawer_common: DrawerCommon,
    animation_common: AnimationCommon,
    battle_status_top_element_g: ElementWrapper,
    battle_status_window_element_g: ElementWrapper,
    character_element_text: ElementWrapper,
    feature_id: Option<FeatureId>,
    max_hp_bar_element_rect: ElementWrapper,
    hp_bar_element_rect: ElementWrapper,
    atk_bar_element_rect: ElementWrapper,
    def_bar_element_rect: ElementWrapper,
    gold_bar_element_rect: ElementWrapper,
}

impl BattleStatusDrawer {
    pub fn new(parent_id: &str) -> Result<Self, JsValue> {
        let drawer_common = DrawerCommon::new()?;
        let mut animation_common = AnimationCommon::new();

        let parent_element = drawer_common.query_selector(format!("#{}", parent_id).as_str())?;

        let battle_status_top_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(&parent_element)?
            .build();

        let character_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(battle_status_top_element_g.raw_ref())?
            .animatable(
                BattleStatusAnimatableKeys::BlinkOnDamage.get_signature(),
                &mut animation_common,
            )?
            .build();

        let character_element_text = drawer_common
            .svg_element_by_tag_name(SvgTag::Text)?
            .font_size(120)?
            .parent(character_element_g.raw_ref())?
            .text("🟡")?
            .font_size(200)?
            .x(100)?
            .y(700)?
            .build();

        let battle_status_window_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(battle_status_top_element_g.raw_ref())?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(210.0)?
            .height(240)?
            .y(240)?
            .fill("#ddd")?;

        let bar_height = 20;
        let bar_margin = 20;
        let max_hp_bar_element_rect = drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(85.0)?
            .x(20)?
            .height(bar_height)?
            .y(260)?
            .attribute("filter", "url(#rect-shadow)")?
            .fill("black")?
            .build();

        let hp_bar_element_rect = drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(60.0)?
            .x(20)?
            .height(bar_height)?
            .y(260)?
            .attribute("filter", "url(#rect-shadow)")?
            .animatable(
                BattleStatusAnimatableKeys::AdjustHpBar.get_signature(),
                &mut animation_common,
            )?
            .fill("green")?
            .build();

        let atk_bar_element_rect = drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(40.0)?
            .x(20)?
            .height(bar_height)?
            .y(300)?
            .attribute("filter", "url(#rect-shadow)")?
            .fill("red")?
            .build();

        let def_bar_element_rect = drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(30.0)?
            .x(20)?
            .height(bar_height)?
            .y(340)?
            .attribute("filter", "url(#rect-shadow)")?
            .fill("blue")?
            .build();

        let gold_bar_element_rect = drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(40.0)?
            .x(20)?
            .height(bar_height)?
            .y(380)?
            .attribute("filter", "url(#rect-shadow)")?
            .fill("gold")?
            .build();

        Ok(BattleStatusDrawer {
            drawer_common,
            animation_common,
            battle_status_top_element_g,
            battle_status_window_element_g,
            character_element_text,
            feature_id: None,
            max_hp_bar_element_rect,
            hp_bar_element_rect,
            atk_bar_element_rect,
            def_bar_element_rect,
            gold_bar_element_rect,
        })
    }

    pub fn feature_id_to_element_id(feature_id: FeatureId) -> String {
        format!("battle-status-{}", feature_id)
    }
}

impl ElementDrawer for BattleStatusDrawer {
    fn draw(&mut self, data: Box<dyn Any + 'static>) -> Result<(), JsValue> {
        let data = data.downcast::<BattleStatusDrawableData>().map_err(|_| {
            js_value_from_error(FeatureError::new(
                module_path!(),
                line!(),
                "downcast failed: BattleStatusDrawableData".to_owned(),
            ))
        })?;
        if data.is_own() {
            self.battle_status_window_element_g
                .transform("translate(80, 0)")?
        } else {
            self.character_element_text
                .text("🥺")?
                .font_size(160)?
                .x(760)?
                .y(200)?;
            self.battle_status_window_element_g
                .transform("translate(710, 0)")?
        };
        let inner = data.get_battle_status_inner();
        self.max_hp_bar_element_rect
            .width((inner.get_max_hp() * 2) as f64)?;
        self.hp_bar_element_rect
            .width((inner.get_hp() * 2) as f64)?;
        self.atk_bar_element_rect
            .width((inner.get_atk() * 5) as f64)?;
        self.def_bar_element_rect
            .width((inner.get_def() * 5) as f64)?;
        self.gold_bar_element_rect
            .width((inner.get_gold() * 5) as f64)?;
        if self.feature_id.is_none() {
            let feature_id = data.get_feature_id();
            self.feature_id = Some(feature_id);
            self.battle_status_top_element_g
                .id(Self::feature_id_to_element_id(feature_id).as_str())?;
        }

        Ok(())
    }

    fn remove_drawer(&mut self) -> Result<(), JsValue> {
        let Some(feature_id) = self.feature_id else {
            return Err(js_value_from_error(FeatureError::new(
                module_path!(),
                line!(),
                "remove_drawer failed, feature_id not set".to_owned(),
            )));
        };
        let to_remove_element_id = Self::feature_id_to_element_id(feature_id);
        let Some(to_remove_element) = self
            .drawer_common
            .document()
            .query_selector(format!("#{}", Self::feature_id_to_element_id(feature_id)).as_str())?
        else {
            return Err(js_value_from_error(FeatureError::new(
                module_path!(),
                line!(),
                format!(
                    "remove_drawer failed, to remove element not found by id: {}",
                    to_remove_element_id
                ),
            )));
        };
        to_remove_element.remove();
        Ok(())
    }

    fn add_animation(&mut self, element_animation: ElementAnimation) -> Result<(), JsValue> {
        self.animation_common.add_animation(element_animation)
    }

    fn has_any_animations(&self) -> bool {
        self.animation_common.has_any_animation()
    }

    fn draw_animation(&mut self, current_time_msecs: u64) -> Result<bool, JsValue> {
        for animation_wrapper in self.animation_common.get_mut_animations() {
            let element_signature = animation_wrapper
                .get_animation()
                .get_element_signature()
                .to_owned();
            let progress = animation_wrapper.get_animation_progress(current_time_msecs)?;
            if BattleStatusAnimatableKeys::AdjustHpBar.get_signature() == element_signature {
                let data = animation_wrapper
                    .get_animation()
                    .get_data::<AdjustHpBarAnimationData>()
                    .map_err(js_value_from_error)?;
                let current_hp = data.get_current_hp_from_progress(progress);
                animation_wrapper
                    .get_element_wrapper()
                    .width(current_hp * 2.0)?;
            } else if BattleStatusAnimatableKeys::BlinkOnDamage.get_signature() == element_signature
            {
                match progress {
                    // progress 0.2 間隔で点滅（最初と最後は間隔が短い）
                    0.0..0.1 | 0.3..0.5 | 0.7..0.9 => {
                        animation_wrapper.get_element_wrapper().opacity(0.0)?
                    }
                    _ => animation_wrapper.get_element_wrapper().opacity(1.0)?,
                };
            }
        }
        self.animation_common.remove_all_completed();
        Ok(self.animation_common.has_any_animation())
    }
}
