use crate::overall::all_settings::BoP2AllSettings;
use my_feature_core::feature_error::FeatureError;
use my_feature_tools::setting_manager::SettingManager;
use my_feature_wasm_tools::features::title::feature_setting::TitleFeatureSetting;

pub struct BoP2SettingManager {
    bop2_all_settings: BoP2AllSettings,
}

impl BoP2SettingManager {
    pub fn get_settings(&self) -> &BoP2AllSettings {
        &self.bop2_all_settings
    }
}
impl SettingManager for BoP2SettingManager {
    fn setting_to_yaml(&self) -> Result<String, FeatureError> {
        Ok(
            yaml_serde::to_string(&self.bop2_all_settings).map_err(|err| {
                FeatureError::new(
                    module_path!(),
                    line!(),
                    format!("yaml_serde::to_string failed: {:?}", err),
                )
            })?,
        )
    }

    fn new_from_yaml(yaml: String) -> Result<Self, FeatureError> {
        Ok(BoP2SettingManager {
            bop2_all_settings: yaml_serde::from_str(yaml.as_str()).map_err(|err| {
                FeatureError::new(
                    module_path!(),
                    line!(),
                    format!("yaml_serde::from_str failed: {:?}", err),
                )
            })?,
        })
    }
}
