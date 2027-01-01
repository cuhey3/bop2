use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::overall::bop2_command_data::StatusInnerCommandData;
use crate::overall::bop2_commands::BoP2Commands;
use my_feature_core::feature::FeatureId;
use my_feature_core::feature::feature_command::FeatureCommand;
use my_feature_core::feature_error::FeatureError;
use std::collections::HashMap;

pub struct BattleStatusCommon {
    status_feature_ids: Vec<FeatureId>,
    status_inner_list: Vec<BattleStatusInner>,
    index_is_cpu_player: Vec<bool>,
    is_ready: bool,
    feature_id_is_cpu_player: HashMap<FeatureId, bool>,
}

impl BattleStatusCommon {
    pub fn new() -> Self {
        BattleStatusCommon {
            status_feature_ids: vec![],
            status_inner_list: vec![],
            index_is_cpu_player: vec![],
            is_ready: false,
            feature_id_is_cpu_player: Default::default(),
        }
    }

    pub fn get_living_enemy_indexes_by_feature_id_static(
        own_feature_id: &FeatureId,
        status_feature_ids: &Vec<FeatureId>,
        status_inner_list: &Vec<BattleStatusInner>,
    ) -> Result<Vec<usize>, FeatureError> {
        let status_index = status_feature_ids.iter().position(
            |&feature_id| &feature_id == own_feature_id).ok_or_else(||FeatureError::new(
            module_path!(),
            line!(),
            format!("BattleStatusCommon: get_living_enemy_indexes_static, feature_id to status_index failed: feature_id: {} feature_ids: {:?}",
                    own_feature_id, status_feature_ids),
        ))?;
        Ok(Self::get_living_enemy_indexes_static(
            status_index,
            status_inner_list,
        ))
    }

    pub fn get_living_enemy_indexes_static(
        status_index: usize,
        status_inner_list: &Vec<BattleStatusInner>,
    ) -> Vec<usize> {
        status_inner_list
            .iter()
            .enumerate()
            .filter_map(|(status_index_other, status)| {
                if status_index_other == status_index {
                    None
                } else if status.is_lose() {
                    None
                } else {
                    Some(status_index_other)
                }
            })
            .collect::<Vec<usize>>()
    }

    pub fn get_living_enemy_indexes(
        &self,
        own_feature_id: &FeatureId,
    ) -> Result<Vec<usize>, FeatureError> {
        self.check_ready("get_living_enemy_indexes")?;
        Self::get_living_enemy_indexes_by_feature_id_static(
            own_feature_id,
            &self.status_feature_ids,
            &self.status_inner_list,
        )
    }

    pub fn get_status_index_from_living_enemy_indexes(
        &self,
        own_feature_id: &FeatureId,
        living_enemy_index: usize,
    ) -> Result<usize, FeatureError> {
        self.check_ready("get_status_index_from_living_enemy_indexes")?;
        let living_enemy_indexes = self.get_living_enemy_indexes(own_feature_id)?;
        living_enemy_indexes.get(living_enemy_index).ok_or_else(
            || FeatureError::new(
                module_path!(),
                line!(),
                format!("BattleStatusCommon: living_enemy_indexes length does not enough, input: {} len: {}",
                        living_enemy_index, living_enemy_indexes.len()),
            )
        ).map(|index| *index)
    }

    pub fn receive_command_notify_status_inner(
        &mut self,
        feature_command: &FeatureCommand,
    ) -> Result<bool, FeatureError> {
        if BoP2Commands::command_is_notify_status_inner(feature_command) {
            let data = feature_command.get_command_data::<StatusInnerCommandData>()?;
            self.status_feature_ids = data.get_status_ids().clone();
            self.status_inner_list = data.get_status_inner_list().clone();
            self.index_is_cpu_player = data.get_index_is_cpu_player().clone();
            for i in 0..self.status_feature_ids.len() {
                let feature_id = self.status_feature_ids[i];
                let is_cpu = self.index_is_cpu_player[i];
                self.feature_id_is_cpu_player.insert(feature_id, is_cpu);
            }
            self.is_ready = true;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn get_status_feature_ids(&self) -> &Vec<FeatureId> {
        &self.status_feature_ids
    }

    pub fn get_status_inner_list(&self) -> &Vec<BattleStatusInner> {
        &self.status_inner_list
    }

    pub fn feature_id_to_status_index(
        &self,
        feature_id: &FeatureId,
    ) -> Result<usize, FeatureError> {
        self.check_ready("feature_id_to_status_index")?;
        self.get_status_feature_ids()
            .iter()
            .position(|id| id == feature_id)
            .ok_or_else(|| {
                FeatureError::new(
                    module_path!(),
                    line!(),
                    format!(
                        "BattleStatusCommon: feature_id_to_status_index failed, id: {} not found in {:?}",
                        feature_id,
                        self.get_status_feature_ids()
                    ),
                )
            })
    }

    pub fn get_status_inner_by_feature_id(
        &self,
        feature_id: &FeatureId,
    ) -> Result<&BattleStatusInner, FeatureError> {
        self.check_ready("get_status_inner_by_feature_id")?;
        let status_index = self.feature_id_to_status_index(&feature_id)?;
        self.status_inner_list.get(status_index).ok_or_else(|| {
            FeatureError::new(
                module_path!(),
                line!(),
                format!(
                    "BattleStatusCommon: self.status_inner_list length does not enough, input: {} len: {} ",
                    status_index,
                    self.status_inner_list.len()
                ),
            )
        })
    }

    pub fn get_feature_id_by_status_index(
        &self,
        status_index: usize,
    ) -> Result<&FeatureId, FeatureError> {
        self.check_ready("get_feature_id_by_status_index")?;
        self.status_feature_ids.get(status_index).ok_or_else(|| {
                FeatureError::new(
                    module_path!(),
                    line!(),
                    format!("BattleStatusCommon: status_feature_ids length does not enough, input: {} len: {}",
                            status_index, self.status_feature_ids.len()),
                )
        })
    }

    pub fn check_ready(&self, caused_by: &str) -> Result<(), FeatureError> {
        if !self.is_ready {
            Err(FeatureError::new(
                module_path!(),
                line!(),
                format!("BattleStatusCommon: not ready, caused_by: {}", caused_by),
            ))
        } else {
            Ok(())
        }
    }

    pub fn is_cpu_player(&self, feature_id: FeatureId) -> Result<bool, FeatureError> {
        self.feature_id_is_cpu_player
            .get(&feature_id)
            .map(|b| *b)
            .ok_or_else(|| {
                FeatureError::new(
                    module_path!(),
                    line!(),
                    format!("BattleStatusCommon: feature_id {} not found", feature_id),
                )
            })
    }
}
