use crate::battle::auction::drawable_data::AuctionWindowDrawableData;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::drawer_common::{DrawerCommon, ElementWrapper, SvgTag};
use my_feature_wasm_tools::element_drawer::ElementDrawer;
use my_feature_wasm_tools::js_value_from_error;
use std::any::Any;
use wasm_bindgen::JsValue;
use wasm_bindgen_test::console_log;

pub struct AuctionWindowDrawer {
    menu_top_element_g: ElementWrapper,
    cursor_element_g: ElementWrapper,
    current_bid_amount_elements: Vec<ElementWrapper>,
    current_auction_label_elements: Vec<ElementWrapper>,
    current_price_elements: Vec<ElementWrapper>,
}

impl AuctionWindowDrawer {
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
            .width(700.0)?
            .height(400)?
            .build();

        let mut current_bid_amount_elements = vec![];
        let mut current_auction_label_elements = vec![];
        let mut current_price_elements = vec![];
        let offset_x = 250;
        let diff_x = 200;
        for i in 0..3 {
            drawer_common
                .svg_element_by_tag_name(SvgTag::Rect)?
                .parent(bid_top_element_g.raw_ref())?
                .fill("green")?
                .x(offset_x + diff_x * i)?
                .y(290)?
                .width(100.0)?
                .height(100)?
                .build();

            current_auction_label_elements.push(
                drawer_common
                    .svg_element_by_tag_name(SvgTag::Text)?
                    .parent(bid_top_element_g.raw_ref())?
                    .fill("black")?
                    .x(offset_x + diff_x * i + 5)?
                    .y(310)?
                    .font_size(18)?
                    .build(),
            );

            let current_price_element = drawer_common
                .svg_element_by_tag_name(SvgTag::Text)?
                .parent(bid_top_element_g.raw_ref())?
                .text("現在価格: 0")?
                .fill("black")?
                .x(offset_x + diff_x * i + 5)?
                .y(430)?
                .font_size(18)?
                .build();

            current_price_elements.push(current_price_element);
            drawer_common
                .svg_element_by_tag_name(SvgTag::Text)?
                .parent(bid_top_element_g.raw_ref())?
                .text("プレイヤー A")?
                .fill("black")?
                .x(offset_x + diff_x * i)?
                .y(455)?
                .font_size(16)?;

            let text = drawer_common
                .svg_element_by_tag_name(SvgTag::Text)?
                .parent(bid_top_element_g.raw_ref())?
                .text("1")?
                .fill("black")?
                // end にすると右揃え
                .attribute("text-anchor", "end")?
                .x(offset_x + diff_x * i + 78)?
                .y(520)?
                .font_size(28)?
                .build();

            current_bid_amount_elements.push(text);

            // let bounding = text.raw_ref().get_bounding_client_rect();
            // let center = bounding.left() + bounding.width() / 2.0;
            // console_log!("orig: {} x: {} y: {} width: {:?} center: {:?} left: {:?} right: {:?}", offset_x + diff_x * i + 38, bounding.x(), bounding.y(), bounding.width(), center, bounding.left(), bounding.right());
        }

        let cursor_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(bid_top_element_g.raw_ref())?
            .build();

        let center_x = 300;
        let center_y = 509;
        let up_down_x_diff = 18;
        let up_down_y_diff = 27;
        let left_right_x_diff = 40;
        let left_right_x_top = 55;
        drawer_common
            .svg_element_by_tag_name(SvgTag::Polygon)?
            .parent(cursor_element_g.raw_ref())?
            .points(
                format!(
                    "{},496 {},509 {},522",
                    center_x + left_right_x_diff,
                    center_x + left_right_x_top,
                    center_x + left_right_x_diff
                )
                .as_str(),
            )?
            .fill("#FFFF66")?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Polygon)?
            .parent(cursor_element_g.raw_ref())?
            .points(
                format!(
                    "{},496 {},509 {},522",
                    center_x - left_right_x_diff,
                    center_x - left_right_x_top,
                    center_x - left_right_x_diff
                )
                .as_str(),
            )?
            .fill("#FFFF66")?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Polygon)?
            .parent(cursor_element_g.raw_ref())?
            .points(
                format!(
                    "{},{} {},{} {},{}",
                    center_x + up_down_x_diff,
                    center_y - up_down_y_diff,
                    center_x,
                    center_y - 40,
                    center_x - up_down_x_diff,
                    center_y - up_down_y_diff
                )
                .as_str(),
            )?
            .fill("#FFFF66")?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Polygon)?
            .parent(cursor_element_g.raw_ref())?
            .points(
                format!(
                    "{},{} {},{} {},{}",
                    center_x + up_down_x_diff,
                    center_y + up_down_y_diff,
                    center_x,
                    center_y + 40,
                    center_x - up_down_x_diff,
                    center_y + up_down_y_diff
                )
                .as_str(),
            )?
            .fill("#FFFF66")?
            .build();

        Ok(AuctionWindowDrawer {
            menu_top_element_g: bid_top_element_g,
            cursor_element_g,
            current_bid_amount_elements,
            current_price_elements,
            current_auction_label_elements,
        })
    }

    pub fn get_current_price(
        data: &AuctionWindowDrawableData,
        index: usize,
    ) -> Result<Option<usize>, FeatureError> {
        if data.get_current_listing_indexes().is_empty() {
            return Ok(None);
        }
        let listing_index = data
            .get_current_listing_indexes()
            .get(index)
            .ok_or_else(|| {
                FeatureError::new(
                    module_path!(),
                    line!(),
                    format!(
                        "get_current_listing_indexes failed, index {}, len: {}",
                        index,
                        data.get_current_listing_indexes().len()
                    ),
                )
            })?;

        Ok(data.get_current_valid_bids().iter().find_map(|bid| {
            if &bid.get_listing_index() == listing_index {
                Some(bid.get_amount())
            } else {
                None
            }
        }))
    }
}

impl ElementDrawer for AuctionWindowDrawer {
    fn draw(&mut self, data: Box<dyn Any + 'static>) -> Result<(), JsValue> {
        let data = data.downcast::<AuctionWindowDrawableData>().map_err(|_| {
            js_value_from_error(FeatureError::new(
                module_path!(),
                line!(),
                "downcast failed: BidDrawableData".to_owned(),
            ))
        })?;
        console_log!("draw start {:?}", data.get_current_listing_indexes());
        let current_bid_amounts = data.get_current_bid_amounts();
        for (index, wrapper) in self.current_bid_amount_elements.iter().enumerate() {
            let Some(amount) = current_bid_amounts.get(index) else {
                return Err(js_value_from_error(FeatureError::new(
                    module_path!(),
                    line!(),
                    format!(
                        "BidDrawer: amount not found, index: {} in current_bid_amounts: {:?}",
                        index, current_bid_amounts
                    ),
                )));
            };
            wrapper.text(format!("{}", amount).as_str())?;
        }
        let current_len = data.get_current_auction_items().len();
        for (index, wrapper) in self.current_auction_label_elements.iter().enumerate() {
            if index == current_len {
                wrapper.opacity(0.0)?;
            } else {
                wrapper.opacity(1.0)?;
            }
        }
        for (index, wrapper) in self.current_price_elements.iter().enumerate() {
            if index == current_len {
                wrapper.opacity(0.0)?;
            } else {
                wrapper.opacity(1.0)?;
            }
        }
        for (index, item) in data.get_current_auction_items().iter().enumerate() {
            console_log!(
                "index: {} in current_auction_items: {:?}",
                index,
                item.get_label()
            );
            let Some(wrapper) = self.current_price_elements.get(index) else {
                return Err(js_value_from_error(FeatureError::new(
                    module_path!(),
                    line!(),
                    format!(
                        "BidDrawer: element wrapper not found, index: {}, current_price_elements len: {:?}",
                        index,
                        self.current_auction_label_elements.len()
                    ),
                )));
            };
            let price = Self::get_current_price(&data, index).map_err(js_value_from_error)?;
            if let Some(price) = price {
                wrapper.text(format!("最高入札: {}", price).as_str())?;
            } else {
                wrapper.text("最高入札: -")?;
            };
            let Some(wrapper) = self.current_auction_label_elements.get(index) else {
                return Err(js_value_from_error(FeatureError::new(
                    module_path!(),
                    line!(),
                    format!(
                        "BidDrawer: element wrapper not found, index: {}, current_auction_labels len: {:?}",
                        index,
                        self.current_auction_label_elements.len()
                    ),
                )));
            };
            wrapper.text(item.get_label())?;
        }
        self.cursor_element_g.transform(
            format!(
                "translate({}, {})",
                data.get_cursor_x() * 200,
                data.get_cursor_y() * 70
            )
            .as_str(),
        )?;
        self.menu_top_element_g
            .opacity(if data.is_open() { 1.0 } else { 0.0 })?;
        Ok(())
    }
}
