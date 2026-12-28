use crate::overall::item::Item;
use my_feature_core::drawer::drawable_data::{DrawableData, DrawableSignature};
use my_feature_core::feature_error::FeatureError;
use std::any::Any;

pub struct UseItemDrawableData {
    is_open: bool,
    cursor_x: usize,
    cursor_y: usize,
    items: Vec<Item>,
    items_consumed: Vec<bool>,
}

impl UseItemDrawableData {
    pub fn new(
        is_open: bool,
        cursor_x: usize,
        cursor_y: usize,
        items: Vec<Item>,
        items_consumed: Vec<bool>,
    ) -> Self {
        UseItemDrawableData {
            is_open,
            cursor_x,
            cursor_y,
            items,
            items_consumed,
        }
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn get_cursor_x(&self) -> usize {
        self.cursor_x
    }

    pub fn get_cursor_y(&self) -> usize {
        self.cursor_y
    }

    pub fn get_items(&self) -> &Vec<Item> {
        &self.items
    }

    pub fn get_items_consumed(&self) -> &Vec<bool> {
        &self.items_consumed
    }

    pub fn get_drawable_signature() -> DrawableSignature {
        "UseItemDrawableData"
    }
}

impl DrawableData for UseItemDrawableData {
    fn get_drawable_signature(&self) -> Result<DrawableSignature, FeatureError> {
        Ok(Self::get_drawable_signature())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
