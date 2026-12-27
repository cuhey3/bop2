use my_feature_wasm_tools::drawer_common::{DrawerCommon, SvgTag};
use my_feature_wasm_tools::element_drawer::ElementDrawer;
use std::any::Any;
use wasm_bindgen::JsValue;

pub struct SvgHeaderDrawer {}

impl SvgHeaderDrawer {
    pub fn new(parent_id: &str) -> Result<Self, JsValue> {
        let drawer_common = DrawerCommon::new()?;
        let drawer_common = DrawerCommon::new()?;

        let parent_element = drawer_common.query_selector(format!("#{}", parent_id).as_str())?;

        let svg_header_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(&parent_element)?
            .build();

        svg_header_element_g.raw_ref().set_inner_html(
            r#"    <defs>
        <filter id="rect-shadow">
            <feDropShadow dx="2" dy="2" stdDeviation="0.2" />
        </filter>
    </defs>"#,
        );
        Ok(Self {})
    }
}

impl ElementDrawer for SvgHeaderDrawer {
    fn draw(&mut self, _data: Box<dyn Any + 'static>) -> Result<(), JsValue> {
        Ok(())
    }
}
