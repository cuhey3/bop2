use crate::battle::auction::drawable_data::AuctionWindowDrawableData;
use crate::battle::auction::drawer::AuctionWindowDrawer;
use crate::battle::auction::window_impl::AuctionWindowImpl;
use crate::battle::drawers::svg_header::SvgHeaderDrawer;
use crate::battle::features::battle_init::BattleInitFeature;
use crate::battle::features::cpu::CpuFeature;
use crate::battle::menu::drawable_data::BattleMenuDrawableData;
use crate::battle::menu::drawer::BattleMenuDrawer;
use crate::battle::menu::window_impl::BattleMenuWindowImpl;
use crate::battle::overview::drawable_data::BattleOverviewDrawableData;
use crate::battle::overview::drawer::BattleOverviewDrawer;
use crate::battle::overview::feature::BattleOverviewFeature;
use crate::battle::status::drawable_data::BattleStatusDrawableData;
use crate::battle::status::drawer::BattleStatusDrawer;
use crate::battle::use_item::drawable_data::UseItemDrawableData;
use crate::battle::use_item::drawer::UseItemDrawer;
use crate::battle::use_item::window_impl::UseItemWindowImpl;
use crate::overall::setting_manager::BoP2SettingManager;
use my_feature_core::Order;
use my_feature_core::drawer::drawable_data::{DrawableData, DrawableSignature};
use my_feature_core::element_animation::ElementAnimation;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput};
use my_feature_core::feature_error::FeatureError;
use my_feature_tools::features::feature_management::FeatureManagementFeature;
use my_feature_tools::features::management::interaction_management::InteractionManagementFeature;
use my_feature_tools::features::management::scene_management::SceneManagementFeature;
use my_feature_tools::features::management::scene_management::drawable_data::SceneManagementDrawableData;
use my_feature_tools::setting_manager::SettingManager;
use my_feature_wasm_tools::animation_drawer::AnimationDrawer;
use my_feature_wasm_tools::animation_drawer::fade_in_out::FadeInOutAnimationDrawer;
use my_feature_wasm_tools::animation_drawer::flash::FlashAnimationDrawer;
use my_feature_wasm_tools::element_drawer::ElementDrawer;
use my_feature_wasm_tools::element_manager::ElementManager;
use my_feature_wasm_tools::features::field_camera::FieldCameraFeature;
use my_feature_wasm_tools::features::field_camera::drawable_data::FieldCameraDrawableData;
use my_feature_wasm_tools::features::field_camera::drawer::FieldCameraDrawer;
use my_feature_wasm_tools::features::management::animation_management::AnimationManagementFeature;
use my_feature_wasm_tools::features::management::scene_management::drawer::SceneManagementDrawer;
use my_feature_wasm_tools::features::notify::NotifyFeature;
use my_feature_wasm_tools::features::notify::drawable_data::NotifyDrawableData;
use my_feature_wasm_tools::features::notify::drawer::NotifyDrawer;
use my_feature_wasm_tools::features::player_character::PlayerCharacterFeature;
use my_feature_wasm_tools::features::player_character::drawable_data::PlayerCharacterDrawableData;
use my_feature_wasm_tools::features::player_character::drawer::PlayerCharacterDrawer;
use my_feature_wasm_tools::features::svg_header::SvgHeaderFeature;
use my_feature_wasm_tools::features::svg_header::drawable_data::SvgHeaderDrawableData;
use my_feature_wasm_tools::features::title::TitleFeature;
use my_feature_wasm_tools::features::title::drawable_data::TitleDrawableData;
use my_feature_wasm_tools::features::title::drawer::TitleDrawer;
use my_feature_wasm_tools::js_value_from_error;
use my_feature_wasm_tools::window_common::drawer::WindowCommonDrawer;
use my_feature_wasm_tools::window_common::window_impl::dialog_window::DialogWindowFeatureImpl;
use rand::prelude::SmallRng;
use rand::{RngCore, SeedableRng};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen_test::console_log;

#[wasm_bindgen]
pub struct BoP2 {
    feature_management_feature: FeatureManagementFeature,
    current_animation_drawer: Option<Box<dyn AnimationDrawer>>,
    setting_manager: BoP2SettingManager,
    rng: SmallRng,
}

#[wasm_bindgen]
impl BoP2 {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u64, raw_setting_yaml: String) -> Result<BoP2, JsValue> {
        let mut rng = SmallRng::seed_from_u64(seed);
        let fmf_seed = rng.next_u64();
        let feature_id = rng.next_u64();
        let feature_management_feature =
            FeatureManagementFeature::new(feature_id, SmallRng::seed_from_u64(fmf_seed));
        let setting_manager =
            BoP2SettingManager::new_from_yaml(raw_setting_yaml).map_err(js_value_from_error)?;
        console_log!(
            "{}",
            setting_manager
                .setting_to_yaml()
                .map_err(js_value_from_error)?
        );
        Ok(BoP2 {
            feature_management_feature,
            current_animation_drawer: None,
            setting_manager,
            rng,
        })
    }

    pub fn setup(&mut self) -> Result<(), JsValue> {
        let battle_init_seed = self.rng.next_u64();
        let fmf = &mut self.feature_management_feature;
        let fmf_id = fmf.get_feature_id();
        let mut id = || fmf.create_new_feature_id();
        let title_feature_id = id();
        let menu_feature_id = id();
        let field_feature_id = id();
        let battle_menu_feature_id = id();
        let bid_feature_id = id();
        let use_item_feature_id = id();
        let features: Vec<Box<dyn Feature>> = vec![
            Box::new(SceneManagementFeature::new(
                id(),
                self.setting_manager
                    .get_settings()
                    .get_scene_management_feature_setting()
                    .clone(),
            )),
            Box::new(SvgHeaderFeature::new(id())),
            Box::new(TitleFeature::new(
                title_feature_id,
                self.setting_manager
                    .get_settings()
                    .get_title_feature_setting()
                    .clone(),
            )),
            Box::new(FieldCameraFeature::new(id())),
            Box::new(PlayerCharacterFeature::new(
                id(),
                menu_feature_id,
                field_feature_id,
            )),
            Box::new(BattleOverviewFeature::new(id(), battle_menu_feature_id)),
            Box::new(CpuFeature::new(id())),
            Box::new(BattleInitFeature::new(id(), fmf_id, battle_init_seed)),
            Box::new(NotifyFeature::new(id())),
            BattleMenuWindowImpl::create_feature(
                battle_menu_feature_id,
                bid_feature_id,
                use_item_feature_id,
            ),
            AuctionWindowImpl::create_feature(bid_feature_id),
            UseItemWindowImpl::create_feature(use_item_feature_id),
            DialogWindowFeatureImpl::create_feature(id()),
            Box::new(AnimationManagementFeature::new(id())),
            Box::new(InteractionManagementFeature::new(id())),
        ];

        self.feature_management_feature
            .setup(features)
            .map_err(js_value_from_error)?;
        self.feature_management_feature
            .set_input_feature_id(title_feature_id);
        Ok(())
    }

    fn create_drawer_logic(
        &mut self,
        signature_str: DrawableSignature,
        feature_id: FeatureId,
        element_manager: &mut ElementManager,
    ) -> Result<(), JsValue> {
        console_log!("create_drawer_logic {}", signature_str);

        let title_scene_element_id = self
            .setting_manager
            .get_settings()
            .get_scene_management_feature_setting()
            .get_scene_setting_by_signature(&"TitleScene".to_owned())
            .map_err(js_value_from_error)?
            .get_element_id();

        let field_scene_element_id = self
            .setting_manager
            .get_settings()
            .get_scene_management_feature_setting()
            .get_scene_setting_by_signature(&"FieldScene".to_owned())
            .map_err(js_value_from_error)?
            .get_element_id();

        let battle_scene_element_id = self
            .setting_manager
            .get_settings()
            .get_scene_management_feature_setting()
            .get_scene_setting_by_signature(&"BattleScene".to_owned())
            .map_err(js_value_from_error)?
            .get_element_id();

        let scene_common_element_id = self
            .setting_manager
            .get_settings()
            .get_scene_management_feature_setting()
            .get_scene_setting_by_signature(&"SceneCommon".to_owned())
            .map_err(js_value_from_error)?
            .get_element_id();

        let field_camera_element_id = "field-camera";

        let drawer: Box<dyn ElementDrawer> =
            if FieldCameraDrawableData::get_drawable_signature() == signature_str {
                Box::new(FieldCameraDrawer::new(
                    field_scene_element_id,
                    field_camera_element_id,
                )?)
            } else if SceneManagementDrawableData::get_drawable_signature() == signature_str {
                Box::new(SceneManagementDrawer::new(
                    "#svg-root",
                    self.setting_manager
                        .get_settings()
                        .get_scene_management_feature_setting()
                        .clone(),
                )?)
            } else if SvgHeaderDrawableData::get_drawable_signature() == signature_str {
                Box::new(SvgHeaderDrawer::new(scene_common_element_id)?)
            } else if PlayerCharacterDrawableData::get_drawable_signature() == signature_str {
                Box::new(PlayerCharacterDrawer::new(field_camera_element_id)?)
            } else if TitleDrawableData::get_drawable_signature() == signature_str {
                Box::new(TitleDrawer::new(
                    title_scene_element_id,
                    self.setting_manager
                        .get_settings()
                        .get_title_feature_setting()
                        .clone(),
                )?)
            } else if BattleOverviewDrawableData::get_drawable_signature() == signature_str {
                Box::new(BattleOverviewDrawer::new(battle_scene_element_id)?)
            } else if BattleMenuDrawableData::get_drawable_signature() == signature_str {
                Box::new(BattleMenuDrawer::new(battle_scene_element_id)?)
            } else if BattleStatusDrawableData::get_drawable_signature() == signature_str {
                Box::new(BattleStatusDrawer::new("battle-status")?)
            } else if AuctionWindowDrawableData::get_drawable_signature() == signature_str {
                Box::new(AuctionWindowDrawer::new(battle_scene_element_id)?)
            } else if UseItemDrawableData::get_drawable_signature() == signature_str {
                Box::new(UseItemDrawer::new(battle_scene_element_id)?)
            } else if NotifyDrawableData::get_drawable_signature() == signature_str {
                Box::new(NotifyDrawer::new(battle_scene_element_id)?)
            } else if DialogWindowFeatureImpl::get_drawable_signature() == signature_str {
                Box::new(WindowCommonDrawer::new(
                    battle_scene_element_id,
                    DialogWindowFeatureImpl::get_layout(),
                )?)
            } else {
                return Err(js_value_from_error(FeatureError::new(
                    module_path!(),
                    line!(),
                    format!(
                        "Drawer constructor not found: signature_str: {}",
                        signature_str
                    ),
                )));
            };
        element_manager
            .get_mut_drawer_manager()
            .add_drawer(feature_id, drawer);
        Ok(())
    }

    fn draw_logic(
        &mut self,
        feature_id: FeatureId,
        drawable_data: Box<dyn DrawableData>,
        element_manager: &mut ElementManager,
    ) -> Result<(), JsValue> {
        if !element_manager
            .get_mut_drawer_manager()
            .has_drawer(feature_id)
        {
            let drawable_signature = drawable_data
                .get_drawable_signature()
                .map_err(js_value_from_error)?;
            self.create_drawer_logic(drawable_signature, feature_id, element_manager)?;
        }
        if let Some(drawer) = element_manager
            .get_mut_drawer_manager()
            .get_mut_drawer(feature_id)
        {
            drawer.draw(drawable_data)?;
        } else {
            return Err(js_value_from_error(FeatureError::new(
                module_path!(),
                line!(),
                format!("drawer not found, feature_id: {}", feature_id),
            )));
        };
        Ok(())
    }

    fn add_animation(
        &mut self,
        element_animation: ElementAnimation,
        element_manager: &mut ElementManager,
    ) -> Result<(), JsValue> {
        let feature_id = element_animation.get_feature_id();
        if let Some(drawer) = element_manager
            .get_mut_drawer_manager()
            .get_mut_drawer(feature_id)
        {
            drawer.add_animation(element_animation)?;
        } else {
            return Err(js_value_from_error(FeatureError::new(
                module_path!(),
                line!(),
                format!("drawer not found, feature_id: {}", feature_id),
            )));
        };
        Ok(())
    }

    pub fn set_external_order(
        &mut self,
        element_manager: &mut ElementManager,
    ) -> Result<bool, JsValue> {
        console_log!("");
        let has_external_order = false;
        'order: loop {
            let (orders, continue_flag) = self
                .feature_management_feature
                .get_orders()
                .map_err(js_value_from_error)?;
            for order in orders {
                match order {
                    Order::Draw(feature_id, drawable_data) => {
                        self.draw_logic(feature_id, drawable_data, element_manager)?
                    }
                    Order::Animation(signature) => {
                        if signature == "FadeIn" {
                            console_log!("FadeIn logic start");
                            self.current_animation_drawer =
                                Some(Box::new(FadeInOutAnimationDrawer::new(500, false)?));
                        } else if signature == "FadeOut" {
                            console_log!("FadeOut logic start");
                            self.current_animation_drawer =
                                Some(Box::new(FadeInOutAnimationDrawer::new(500, true)?));
                        } else if signature == "Flash" {
                            self.current_animation_drawer =
                                Some(Box::new(FlashAnimationDrawer::new(20, 80, 4)?));
                        }
                        return Ok(true);
                    }
                    Order::RemoveDrawer(feature_id) => {
                        if element_manager
                            .get_mut_drawer_manager()
                            .has_drawer(feature_id)
                        {
                            element_manager
                                .get_mut_drawer_manager()
                                .remove_drawer(feature_id)?;
                        }
                    }
                    Order::ElementAnimations(mut animations) => {
                        while let Some(animation) = animations.pop() {
                            self.add_animation(animation, element_manager)?;
                        }
                        return Ok(true);
                    }
                    _ => {}
                }
            }
            if !continue_flag {
                break 'order;
            }
        }
        Ok(has_external_order)
    }

    pub fn input(&mut self, key: &str) -> Result<(), JsValue> {
        console_log!("");
        console_log!("input: {}", key);
        self.feature_management_feature
            .input(&FeatureInput::new_from_string(key.to_owned()))
            .map_err(js_value_from_error)?;
        Ok(())
    }

    pub fn draw_animation(
        &mut self,
        timestamp: u64,
        element_manager: &mut ElementManager,
    ) -> Result<bool, JsValue> {
        let Some(animation_drawer) = self.current_animation_drawer.as_mut() else {
            return Ok(false);
        };
        animation_drawer.draw(timestamp)?;
        let has_any_animation = element_manager
            .get_mut_drawer_manager()
            .draw_all_animations(timestamp)?;
        Ok(animation_drawer.is_done() && !has_any_animation)
    }
}
