use crate::battle::features::drawable_data::battle_overview::BattleOverviewDrawableData;
use crate::battle::window_impl::drawable_data::battle_menu::BattleMenuDrawableData;
use my_feature_core::drawer::Drawer;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::drawer_common::{DrawerCommon, ElementWrapper, SvgTag};
use my_feature_wasm_tools::element_drawer::ElementDrawer;
use my_feature_wasm_tools::js_value_from_error;
use std::any::Any;
use wasm_bindgen::JsValue;
use web_sys::Element;

pub struct BattleMenuDrawer {
    menu_top_element_g: ElementWrapper,
    cursor_element_g: ElementWrapper,
}

impl BattleMenuDrawer {
    pub fn new(parent_id: &str) -> Result<Self, JsValue> {
        let drawer_common = DrawerCommon::new()?;

        let parent_element = drawer_common.query_selector(format!("#{}", parent_id).as_str())?;

        let menu_top_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(&parent_element)?
            .opacity(0.0)?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .fill("gray")?
            .x(650)?
            .y(650)?
            .width(350)?
            .height(150)?
            .parent(menu_top_element_g.raw_ref())?
            .build();

        let offset_x = 710;
        let diff_x = 180;
        let offset_y = 705;
        let diff_y = 70;

        drawer_common
            .svg_element_by_tag_name(SvgTag::Text)?
            .parent(menu_top_element_g.raw_ref())?
            .text("入札")?
            .x(offset_x)?
            .y(offset_y)?
            .fill("black")?
            .font_size(30)?;

        drawer_common
            .svg_element_by_tag_name(SvgTag::Text)?
            .parent(menu_top_element_g.raw_ref())?
            .text("情報")?
            .x(offset_x + diff_x)?
            .y(offset_y)?
            .fill("black")?
            .font_size(30)?;

        drawer_common
            .svg_element_by_tag_name(SvgTag::Text)?
            .parent(menu_top_element_g.raw_ref())?
            // 本来はヘルプ
            .text("アイテム")?
            .x(offset_x)?
            .y(offset_y + diff_y)?
            .fill("black")?
            .font_size(30)?;

        drawer_common
            .svg_element_by_tag_name(SvgTag::Text)?
            .parent(menu_top_element_g.raw_ref())?
            .text("降参")?
            .x(offset_x + diff_x)?
            .y(offset_y + diff_y)?
            .fill("black")?
            .font_size(30)?;

        let cursor_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(menu_top_element_g.raw_ref())?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Polygon)?
            .parent(cursor_element_g.raw_ref())?
            .points("682,682 702,695 682,708")?
            .fill("yellow")?
            .build();

        Ok(BattleMenuDrawer {
            menu_top_element_g,
            cursor_element_g,
        })
    }
}

impl ElementDrawer for BattleMenuDrawer {
    fn draw(&mut self, data: Box<dyn Any + 'static>) -> Result<(), JsValue> {
        let data = data.downcast::<BattleMenuDrawableData>().map_err(|_| {
            js_value_from_error(FeatureError::new(
                module_path!(),
                line!(),
                "downcast failed: BattleMenuDrawableData".to_owned(),
            ))
        })?;
        self.cursor_element_g.transform(
            format!(
                "translate({}, {})",
                data.get_cursor_x() * 180,
                data.get_cursor_y() * 70
            )
            .as_str(),
        )?;
        self.menu_top_element_g
            .opacity(if data.is_open() { 1.0 } else { 0.0 })?;
        Ok(())
    }
}
