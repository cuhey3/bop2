use my_feature_tools::features::management::scene_management::feature_setting::SceneManagementFeatureSetting;
use my_feature_wasm_tools::features::title::feature_setting::TitleFeatureSetting;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct BoP2AllSettings {
    title_feature_setting: TitleFeatureSetting,
    scene_management_feature_setting: SceneManagementFeatureSetting,
}

impl BoP2AllSettings {
    pub fn get_title_feature_setting(&self) -> &TitleFeatureSetting {
        &self.title_feature_setting
    }

    pub fn get_scene_management_feature_setting(&self) -> &SceneManagementFeatureSetting {
        &self.scene_management_feature_setting
    }
}
