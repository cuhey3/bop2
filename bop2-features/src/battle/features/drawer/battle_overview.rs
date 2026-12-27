use crate::battle::features::drawable_data::battle_overview::BattleOverviewDrawableData;
use my_feature_core::drawer::Drawer;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::drawer_common::{DrawerCommon, ElementWrapper, SvgTag};
use my_feature_wasm_tools::element_drawer::ElementDrawer;
use my_feature_wasm_tools::js_value_from_error;
use std::any::Any;
use wasm_bindgen::JsValue;

pub struct BattleOverviewDrawer {
    overview_top_element_g: ElementWrapper,
}

impl BattleOverviewDrawer {
    pub fn new(parent_id: &str) -> Result<Self, JsValue> {
        let drawer_common = DrawerCommon::new()?;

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

        Ok(BattleOverviewDrawer {
            overview_top_element_g,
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
}
