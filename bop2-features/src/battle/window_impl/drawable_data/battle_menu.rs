use my_feature_core::drawer::drawable_data::{DrawableData, DrawableSignature};
use my_feature_core::feature_error::FeatureError;
use std::any::Any;

pub struct BattleMenuDrawableData {
    is_open: bool,
    cursor_x: usize,
    cursor_y: usize,
}

impl BattleMenuDrawableData {
    pub fn new(is_open: bool, cursor_x: usize, cursor_y: usize) -> Self {
        BattleMenuDrawableData {
            is_open,
            cursor_x,
            cursor_y,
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

    pub fn get_drawable_signature() -> DrawableSignature {
        "BattleMenuDrawableData"
    }
}

impl DrawableData for BattleMenuDrawableData {
    fn get_drawable_signature(&self) -> Result<DrawableSignature, FeatureError> {
        Ok(Self::get_drawable_signature())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
