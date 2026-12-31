use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::battle::virtuality::item_inner::TargetType;

pub type ItemSignature = String;

#[derive(Debug, Clone)]
pub enum EffectType {
    Damage(usize),
    Heal(usize),
    StatusUp(StatusKind, usize),
    StatusDown(StatusKind, usize),
    Balance(Vec<StatusKind>, usize),
    Gain(usize),
}

#[derive(Debug, Clone)]
pub enum StatusKind {
    Atk,
    Def,
    MaxHp,
}

#[derive(Debug, Clone)]
pub struct Effect {
    effect_type: EffectType,
}

impl Effect {
    pub fn gain(amount: usize) -> Effect {
        Effect {
            effect_type: EffectType::Gain(amount),
        }
    }

    pub fn damage(amount: usize) -> Effect {
        Effect {
            effect_type: EffectType::Damage(amount),
        }
    }

    pub fn get_effect_type(&self) -> &EffectType {
        &self.effect_type
    }

    pub fn effect(
        &self,
        player_index: usize,
        target_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) {
        match &self.effect_type {
            EffectType::Damage(amount) => {
                status_list[target_index].subtract_hp(*amount);
            }
            EffectType::Heal(amount) => {
                status_list[player_index].add_hp(*amount);
            }
            EffectType::StatusUp(kind, amount) => match kind {
                StatusKind::Atk => {
                    status_list[player_index].add_atk(*amount);
                }
                StatusKind::Def => {
                    status_list[player_index].add_def(*amount);
                }
                StatusKind::MaxHp => {
                    status_list[player_index].add_max_hp(*amount);
                }
            },
            EffectType::StatusDown(kind, amount) => match kind {
                StatusKind::Atk => {
                    status_list[target_index].subtract_atk(*amount);
                }
                StatusKind::Def => {
                    status_list[target_index].subtract_def(*amount);
                }
                StatusKind::MaxHp => {
                    status_list[target_index].subtract_max_hp(*amount);
                }
            },
            EffectType::Balance(kinds, amount) => {
                let balanced_value = kinds
                    .iter()
                    .map(|kind| match kind {
                        StatusKind::Atk => status_list[player_index].get_atk(),
                        StatusKind::Def => status_list[player_index].get_def(),
                        StatusKind::MaxHp => status_list[player_index].get_max_hp(),
                    })
                    .max()
                    .unwrap()
                    + amount;
                kinds.iter().for_each(|kind| match kind {
                    StatusKind::Atk => {
                        status_list[player_index].set_atk(balanced_value);
                    }
                    StatusKind::Def => {
                        status_list[player_index].set_def(balanced_value);
                    }
                    StatusKind::MaxHp => {
                        status_list[player_index].set_max_hp(balanced_value);
                    }
                })
            }
            EffectType::Gain(amount) => {
                status_list[player_index].add_gold(*amount);
            }
        }
    }

    pub fn effect_to_status_inner(&self, status_inner: &mut BattleStatusInner) {
        match &self.effect_type {
            EffectType::Damage(amount) => {
                status_inner.subtract_hp(*amount);
            }
            EffectType::Heal(amount) => {
                status_inner.add_hp(*amount);
            }
            EffectType::StatusUp(kind, amount) => match kind {
                StatusKind::Atk => {
                    status_inner.add_atk(*amount);
                }
                StatusKind::Def => {
                    status_inner.add_def(*amount);
                }
                StatusKind::MaxHp => {
                    status_inner.add_max_hp(*amount);
                }
            },
            EffectType::StatusDown(kind, amount) => match kind {
                StatusKind::Atk => {
                    status_inner.subtract_atk(*amount);
                }
                StatusKind::Def => {
                    status_inner.subtract_def(*amount);
                }
                StatusKind::MaxHp => {
                    status_inner.subtract_max_hp(*amount);
                }
            },
            EffectType::Balance(kinds, amount) => {
                let balanced_value = kinds
                    .iter()
                    .map(|kind| match kind {
                        StatusKind::Atk => status_inner.get_atk(),
                        StatusKind::Def => status_inner.get_def(),
                        StatusKind::MaxHp => status_inner.get_max_hp(),
                    })
                    .max()
                    .unwrap()
                    + amount;
                kinds.iter().for_each(|kind| match kind {
                    StatusKind::Atk => {
                        status_inner.set_atk(balanced_value);
                    }
                    StatusKind::Def => {
                        status_inner.set_def(balanced_value);
                    }
                    StatusKind::MaxHp => {
                        status_inner.set_max_hp(balanced_value);
                    }
                })
            }
            EffectType::Gain(amount) => {
                status_inner.add_gold(*amount);
            }
        }
    }
}

#[derive(Clone)]
pub struct Item {
    label: String,
    signature: ItemSignature,
    effects: Vec<Effect>,
    description1: String,
    description2: String,
    target_type: TargetType,
}

impl Item {
    pub fn get_label(&self) -> &str {
        &self.label
    }

    pub fn get_effects(&self) -> &Vec<Effect> {
        &self.effects
    }

    pub fn get_signature(&self) -> &str {
        &self.signature
    }

    pub fn get_description1(&self) -> &str {
        &self.description1
    }

    pub fn get_description2(&self) -> &str {
        &self.description2
    }

    pub fn get_target_type(&self) -> &TargetType {
        &self.target_type
    }

    pub fn get_items_3_for_dev() -> Vec<Item> {
        vec![
            Item {
                label: "ロングソード".to_string(),
                signature: "longSword".to_string(),
                effects: vec![Effect {
                    effect_type: EffectType::StatusUp(StatusKind::Atk, 10),
                }],
                description1: "自身のATK+10".to_string(),
                description2: "".to_string(),
                target_type: TargetType::Nothing,
            },
            Item {
                label: "レザーアーマー".to_string(),
                signature: "leatherArmour".to_string(),
                effects: vec![Effect {
                    effect_type: EffectType::StatusUp(StatusKind::Def, 5),
                }],
                description1: "自身のDEF+5".to_string(),
                description2: "".to_string(),
                target_type: TargetType::Nothing,
            },
            Item {
                label: "キュア".to_string(),
                signature: "cure".to_string(),
                effects: vec![Effect {
                    effect_type: EffectType::Heal(20),
                }],
                description1: "自身のHPを20回復".to_string(),
                description2: "".to_string(),
                target_type: TargetType::Nothing,
            },
        ]
    }
    pub fn get_items_4_for_dev() -> Vec<Item> {
        let mut items = Self::get_items_3_for_dev();
        items.push(Item {
            label: "マジックボルト".to_string(),
            signature: "magicBolt".to_string(),
            effects: vec![Effect {
                effect_type: EffectType::Damage(15),
            }],
            description1: "一人に15ダメージ".to_string(),
            description2: "".to_string(),
            target_type: TargetType::LivingEnemy,
        });
        items
    }
    pub fn get_items_6_for_dev() -> Vec<Item> {
        let mut items = Self::get_items_4_for_dev();
        items.push(Item {
            label: "バランス".to_string(),
            signature: "balance".to_string(),
            effects: vec![Effect {
                effect_type: EffectType::Balance(vec![StatusKind::Atk, StatusKind::Def], 1),
            }],
            description1: "自身のATK,DEFを高い方に合わせさらに+1".to_string(),
            description2: "".to_string(),
            target_type: TargetType::Nothing,
        });
        items.push(Item {
            label: "ビルドアップ".to_string(),
            signature: "buildUp".to_string(),
            effects: vec![
                Effect {
                    effect_type: EffectType::StatusUp(StatusKind::MaxHp, 10),
                },
                Effect {
                    effect_type: EffectType::Heal(10),
                },
            ],
            description1: "自身のMaxHP+10,HP+10".to_string(),
            description2: "".to_string(),
            target_type: TargetType::Nothing,
        });
        items
    }

    pub fn get_items_8_for_dev() -> Vec<Item> {
        let mut items = Self::get_items_6_for_dev();
        items.push(Item {
            label: "ダガー".to_string(),
            signature: "dagger".to_string(),
            effects: vec![Effect {
                effect_type: EffectType::StatusUp(StatusKind::Atk, 5),
            }],
            description1: "自身のATK+5".to_string(),
            description2: "".to_string(),
            target_type: TargetType::Nothing,
        });
        items.push(Item {
            label: "チェインメイル".to_string(),
            signature: "chainMail".to_string(),
            effects: vec![Effect {
                effect_type: EffectType::StatusUp(StatusKind::Def, 10),
            }],
            description1: "自身のDEF+10".to_string(),
            description2: "".to_string(),
            target_type: TargetType::Nothing,
        });
        items
    }
}
