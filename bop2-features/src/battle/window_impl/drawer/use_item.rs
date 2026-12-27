use crate::battle::window_impl::drawable_data::use_item::UseItemDrawableData;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::drawer_common::{DrawerCommon, ElementWrapper, SvgTag};
use my_feature_wasm_tools::element_drawer::ElementDrawer;
use my_feature_wasm_tools::js_value_from_error;
use std::any::Any;
use wasm_bindgen::JsValue;

pub struct UseItemDrawer {
    menu_top_element_g: ElementWrapper,
    cursor_element_g: ElementWrapper,
    item_label_elements: Vec<ElementWrapper>,
    item_background_elements: Vec<ElementWrapper>,
}

impl UseItemDrawer {
    pub fn new(parent_id: &str) -> Result<Self, JsValue> {
        let drawer_common = DrawerCommon::new()?;

        let parent_element = drawer_common.query_selector(format!("#{}", parent_id).as_str())?;

        let bid_top_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(&parent_element)?
            .opacity(0.0)?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(bid_top_element_g.raw_ref())?
            .fill("gray")?
            .x(150)?
            .y(200)?
            .width(700)?
            .height(400)?
            .build();

        let mut item_label_elements = vec![];
        let mut item_background_elements = vec![];
        let offset_x = 250;
        let diff_x = 200;
        let offset_y = 250;
        let diff_y = 200;
        for j in 0..1 {
            for i in 0..3 {
                item_background_elements.push(
                    drawer_common
                        .svg_element_by_tag_name(SvgTag::Rect)?
                        .parent(bid_top_element_g.raw_ref())?
                        .fill("#333")?
                        .x(offset_x + diff_x * i)?
                        .y(offset_y + diff_y * j)?
                        .width(100)?
                        .height(100)?
                        .build(),
                );

                item_label_elements.push(
                    drawer_common
                        .svg_element_by_tag_name(SvgTag::Text)?
                        .parent(bid_top_element_g.raw_ref())?
                        .fill("black")?
                        .x(offset_x + diff_x * i + 5)?
                        .y(270)?
                        .font_size(18)?
                        .build(),
                );
            }
        }

        let cursor_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(bid_top_element_g.raw_ref())?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Polygon)?
            .parent(cursor_element_g.raw_ref())?
            .points("202,282 222,295 202,308")?
            .fill("yellow")?
            .build();

        Ok(UseItemDrawer {
            menu_top_element_g: bid_top_element_g,
            cursor_element_g,
            item_label_elements,
            item_background_elements,
        })
    }
}

impl ElementDrawer for UseItemDrawer {
    fn draw(&mut self, data: Box<dyn Any + 'static>) -> Result<(), JsValue> {
        let data = data.downcast::<UseItemDrawableData>().map_err(|_| {
            js_value_from_error(FeatureError::new(
                module_path!(),
                line!(),
                "downcast failed: UseItemDrawableData".to_owned(),
            ))
        })?;

        data.get_items()
            .iter()
            .enumerate()
            .try_for_each(|(index, item)| {
                if let Some(wrapper) = self.item_label_elements.get(index) {
                    wrapper.text(item.get_label())?;
                }
                Ok::<_, JsValue>(())
            })?;

        data.get_items_consumed()
            .iter()
            .enumerate()
            .try_for_each(|(index, is_consumed)| {
                if let Some(wrapper) = self.item_background_elements.get(index) {
                    let color = if *is_consumed { "#333" } else { "green" };
                    wrapper.fill(color)?;
                }
                Ok::<_, JsValue>(())
            })?;
        let wrapper = self
            .item_background_elements
            .get(data.get_items().len())
            .ok_or_else(|| {
                js_value_from_error(FeatureError::new(
                    module_path!(),
                    line!(),
                    "item_background_elements length does not enough".to_owned(),
                ))
            })?;
        wrapper.fill("green")?;

        let wrapper = self
            .item_label_elements
            .get(data.get_items().len())
            .ok_or_else(|| {
                js_value_from_error(FeatureError::new(
                    module_path!(),
                    line!(),
                    "item_label_elements length does not enough".to_owned(),
                ))
            })?;
        wrapper.text("スキップする")?;

        self.cursor_element_g.transform(
            format!(
                "translate({}, {})",
                data.get_cursor_x() * 200,
                data.get_cursor_y() * 200
            )
            .as_str(),
        )?;
        self.menu_top_element_g
            .opacity(if data.is_open() { 1.0 } else { 0.0 })?;
        Ok(())
    }
}
