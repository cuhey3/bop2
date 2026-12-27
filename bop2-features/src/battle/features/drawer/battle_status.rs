use crate::battle::features::drawable_data::battle_status::BattleStatusDrawableData;
use my_feature_core::drawer::Drawer;
use my_feature_core::drawer::drawable_data::DrawableData;
use my_feature_core::feature::FeatureId;
use my_feature_core::feature_error::FeatureError;
use my_feature_wasm_tools::drawer_common::{DrawerCommon, ElementWrapper, SvgTag};
use my_feature_wasm_tools::element_drawer::ElementDrawer;
use my_feature_wasm_tools::js_value_from_error;
use std::any::Any;
use wasm_bindgen::JsValue;

pub struct BattleStatusDrawer {
    drawer_common: DrawerCommon,
    battle_status_top_element_g: ElementWrapper,
    battle_status_window_element_g: ElementWrapper,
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

        let parent_element = drawer_common.query_selector(format!("#{}", parent_id).as_str())?;

        let battle_status_top_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(&parent_element)?
            .build();

        let battle_status_window_element_g = drawer_common
            .svg_element_by_tag_name(SvgTag::G)?
            .parent(battle_status_top_element_g.raw_ref())?
            .build();

        drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(210)?
            .height(240)?
            .y(240)?
            .fill("#ddd")?;

        let bar_height = 20;
        let bar_margin = 20;
        let max_hp_bar_element_rect = drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(85)?
            .x(20)?
            .height(bar_height)?
            .y(260)?
            .attribute("filter", "url(#rect-shadow)")?
            .fill("black")?
            .build();

        let hp_bar_element_rect = drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(60)?
            .x(20)?
            .height(bar_height)?
            .y(260)?
            .attribute("filter", "url(#rect-shadow)")?
            .fill("green")?
            .build();

        let atk_bar_element_rect = drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(40)?
            .x(20)?
            .height(bar_height)?
            .y(300)?
            .attribute("filter", "url(#rect-shadow)")?
            .fill("red")?
            .build();

        let def_bar_element_rect = drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(30)?
            .x(20)?
            .height(bar_height)?
            .y(340)?
            .attribute("filter", "url(#rect-shadow)")?
            .fill("blue")?
            .build();

        let gold_bar_element_rect = drawer_common
            .svg_element_by_tag_name(SvgTag::Rect)?
            .parent(battle_status_window_element_g.raw_ref())?
            .width(40)?
            .x(20)?
            .height(bar_height)?
            .y(380)?
            .attribute("filter", "url(#rect-shadow)")?
            .fill("gold")?
            .build();

        Ok(BattleStatusDrawer {
            drawer_common,
            battle_status_top_element_g,
            battle_status_window_element_g,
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
        let character = self
            .drawer_common
            .svg_element_by_tag_name(SvgTag::Text)?
            .font_size(120)?
            .parent(self.battle_status_top_element_g.raw_ref())?
            .build();
        if data.is_own() {
            character.text("🟡")?.font_size(200)?.x(100)?.y(700)?;
            self.battle_status_window_element_g
                .transform("translate(80, 0)")?
        } else {
            character.text("🥺")?.font_size(160)?.x(760)?.y(200)?;
            self.battle_status_window_element_g
                .transform("translate(710, 0)")?
        };
        let inner = data.get_battle_status_inner();
        self.max_hp_bar_element_rect.width(inner.get_max_hp() * 2)?;
        self.hp_bar_element_rect.width(inner.get_hp() * 2)?;
        self.atk_bar_element_rect.width(inner.get_atk() * 5)?;
        self.def_bar_element_rect.width(inner.get_def() * 5)?;
        self.gold_bar_element_rect.width(inner.get_gold() * 5)?;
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
}
