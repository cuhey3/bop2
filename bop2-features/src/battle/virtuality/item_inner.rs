use crate::battle::virtuality::battle_status_inner::BattleStatusInner;
use crate::overall::item::{Effect, Item};

#[derive(Debug, Clone)]
pub enum TargetType {
    LivingEnemy,
    Nothing,
}

#[derive(Debug, Clone)]
pub struct ItemInner {
    effects: Vec<Effect>,
    target_type: TargetType,
    is_used: bool,
}

impl ItemInner {
    pub fn get_target_type(&self) -> &TargetType {
        &self.target_type
    }

    pub fn get_effects(&self) -> &Vec<Effect> {
        &self.effects
    }

    pub fn is_used(&self) -> bool {
        self.is_used
    }

    pub fn set_used(&mut self) {
        self.is_used = true
    }
    // item ごとに割り振られた move_number を処理する
    // たとえば:
    //   元々の move_number は 3だが、
    //   ここに来るまでに他のアイテムの合法手カウントで減算されて 1 になっている
    //   このアイテムは TargetType::LivingEnemy だから生きている敵を前から順に数えて2番目が攻撃対象
    // ...というような処理をする
    pub fn input_item_move_number(
        &self,
        item_move_number: usize,
        player_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) {
        match self.target_type {
            TargetType::Nothing => {
                self.effects
                    .iter()
                    .for_each(|effect| effect.effect(player_index, 0, status_list));
            }
            TargetType::LivingEnemy => {
                let living_enemy_status_indexes =
                    BattleStatusInner::living_enemy_index_list(player_index, status_list);
                let target_index = living_enemy_status_indexes[item_move_number];
                self.effects.iter().for_each(|effect| {
                    effect.effect(player_index, target_index, status_list);
                })
            }
        }
    }
}
impl From<Item> for ItemInner {
    fn from(item: Item) -> Self {
        ItemInner {
            effects: item.get_effects().clone(),
            target_type: item.get_target_type().clone(),
            is_used: false,
        }
    }
}
