use crate::battle::overview::drawable_data::BattleOverviewDrawableData;
use my_feature_core::element_animation::{AnimationData, ElementAnimation};
use my_feature_core::feature::FeatureId;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::animation_common::AnimationCommon;
use my_feature_wasm_tools::drawer_common::{DrawerCommon, ElementWrapper, SvgTag};
use my_feature_wasm_tools::element_drawer::ElementDrawer;
use my_feature_wasm_tools::js_value_from_error;
use std::any::Any;
use wasm_bindgen::JsValue;

pub enum BattleOverviewAnimatableKeys {
    ShowTurnNumber,
}

impl BattleOverviewAnimatableKeys {
    pub fn get_signature(&self) -> &'static str {
        match self {
            BattleOverviewAnimatableKeys::ShowTurnNumber => "show_turn_number",
        }
    }
}
pub struct BattleOverviewAnimation {}

impl BattleOverviewAnimation {
    pub fn create_animation_show_turn_number(
        feature_id: FeatureId,
        delay: u64,
        turn_number: usize,
    ) -> ElementAnimation {
        ElementAnimation::new(
            feature_id,
            BattleOverviewAnimatableKeys::ShowTurnNumber
                .get_signature()
                .to_owned(),
            delay,
            Box::new(ShowTurnNumberAnimationData::new(turn_number)),
        )
    }
}

pub struct ShowTurnNumberAnimationData {
    turn_number: usize,
    total_msecs: u64,
}

impl ShowTurnNumberAnimationData {
    pub fn new(turn_number: usize) -> Self {
        ShowTurnNumberAnimationData {
            turn_number,
            total_msecs: 2000,
        }
    }

    pub fn get_turn_number(&self) -> usize {
        self.turn_number
    }
}

impl AnimationData for ShowTurnNumberAnimationData {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn get_total_msecs(&self) -> Result<u64, FeatureError> {
        Ok(self.total_msecs)
    }
}

pub struct BattleOverviewDrawer {
    overview_top_element_g: ElementWrapper,
    drawer_common: DrawerCommon,
    animation_common: AnimationCommon,
}

impl BattleOverviewDrawer {
    pub fn new(parent_id: &str) -> Result<Self, JsValue> {
        let drawer_common = DrawerCommon::new()?;
        let mut animation_common = Default::default();

        let parent_element = drawer_common.query_selector(format!("#{}", parent_id).as_str())?;

        let overview_top_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(&parent_element)?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(&parent_element)?
            .id("battle-status")?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .fill("silver")?
            .parent(overview_top_element_g.raw_ref())?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Text)?
            .parent(overview_top_element_g.raw_ref())?
            .text("Battle Overview")?
            .x(10)?
            .y(40)?
            .fill("black")?
            .font_size(30)?;

        let main_window_element = drawer_common.query_selector("#main-window")?;
        let turn_animation_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(&main_window_element)?
            .id("turn-animation")?
            .opacity(0.0)?
            .transform("translate(-50, 0)")?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(turn_animation_element_g.raw_ref())?
            .width(1100.0)?
            .height(80)?
            .y(400)?
            .fill("blue")?;

        drawer_common
            .svg_element_by_tag_name(SvgTag::Text)?
            .parent(turn_animation_element_g.raw_ref())?
            .text("ターン")?
            .y(450)?
            .font_size(30)?
            .fill("white")?;

        turn_animation_element_g.animatable(
            BattleOverviewAnimatableKeys::ShowTurnNumber.get_signature(),
            &mut animation_common,
        )?;

        Ok(BattleOverviewDrawer {
            overview_top_element_g,
            animation_common,
            drawer_common,
        })
    }
}

impl ElementDrawer for BattleOverviewDrawer {
    fn draw(&mut self, data: Box<dyn Any + 'static>) -> Result<(), JsValue> {
        let data = data.downcast::<BattleOverviewDrawableData>().map_err(|_| {
            js_value_from_error(FeatureError::new(
                module_path!(),
                line!(),
                "downcast failed: BattleOverviewDrawableData".to_owned(),
            ))
        })?;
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
            if BattleOverviewAnimatableKeys::ShowTurnNumber.get_signature() == element_signature {
                let text_element = animation_wrapper
                    .get_element_wrapper()
                    .raw_ref()
                    .query_selector("text")?
                    .unwrap();
                let opacity = if progress == 0.0 {
                    let data = animation_wrapper
                        .get_animation()
                        .get_data::<ShowTurnNumberAnimationData>()
                        .map_err(js_value_from_error)?;
                    text_element.set_text_content(Some(
                        format!("ターン{}", data.get_turn_number()).as_str(),
                    ));
                    0.0
                } else if progress < 0.25 {
                    text_element
                        .set_attribute("x", format!("{}", progress * 1000.0 * 2.0).as_str())?;
                    progress * 4.0
                } else if progress > 0.75 {
                    text_element.set_attribute(
                        "x",
                        format!("{}", (progress - 0.5) * 1000.0 * 2.0).as_str(),
                    )?;
                    4.0 - progress * 4.0
                } else {
                    1.0
                };
                animation_wrapper.get_element_wrapper().opacity(opacity)?;
            }
        }
        self.animation_common.remove_all_completed();
        Ok(self.animation_common.has_any_animation())
    }
}
