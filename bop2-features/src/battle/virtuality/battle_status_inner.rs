use crate::battle::virtuality::item_inner::ItemInner;

#[derive(Clone, Debug)]
pub struct BattleStatusInner {
    gold: usize,
    gain: usize,
    items: Vec<ItemInner>,
    hp: usize,
    max_hp: usize,
    atk: usize,
    def: usize,
}

impl BattleStatusInner {
    pub fn new() -> Self {
        Self {
            gold: 5,
            gain: 3,
            items: vec![],
            hp: 50,
            max_hp: 50,
            atk: 10,
            def: 10,
        }
    }

    pub fn is_lose(&self) -> bool {
        self.hp == 0
    }

    pub fn get_gold(&self) -> usize {
        self.gold
    }

    pub fn get_atk(&self) -> usize {
        self.atk
    }

    pub fn get_def(&self) -> usize {
        self.def
    }

    pub fn get_hp(&self) -> usize {
        self.hp
    }

    pub fn set_atk(&mut self, atk: usize) {
        self.atk = atk;
    }

    pub fn set_def(&mut self, def: usize) {
        self.def = def;
    }

    pub fn set_hp(&mut self, hp: usize) {
        self.hp = hp;
    }

    pub fn set_max_hp(&mut self, max_hp: usize) {
        self.max_hp = max_hp;
    }

    pub fn get_max_hp(&self) -> usize {
        self.max_hp
    }

    pub fn add_gold(&mut self, amount: usize) {
        self.gold += amount;
    }
    pub fn subtract_gold(&mut self, amount: usize) {
        self.gold -= amount;
    }

    pub fn gain(&mut self) {
        self.gold += self.gain;
    }

    pub fn get_item_inners(&self) -> &Vec<ItemInner> {
        &self.items
    }

    pub fn get_mut_item_inners(&mut self) -> &mut Vec<ItemInner> {
        &mut self.items
    }

    pub fn add_item_inner(&mut self, item: ItemInner) {
        self.items.push(item);
    }

    pub fn add_hp(&mut self, amount: usize) {
        self.hp += amount;
        self.hp = self.hp.min(self.max_hp);
    }
    pub fn subtract_hp(&mut self, amount: usize) {
        if self.hp < amount {
            self.hp = 0;
        } else {
            self.hp -= amount;
        }
    }

    pub fn add_atk(&mut self, amount: usize) {
        self.atk += amount;
    }

    pub fn subtract_atk(&mut self, amount: usize) {
        if self.atk < amount {
            self.atk = 0;
        } else {
            self.atk -= amount;
        }
    }

    pub fn add_def(&mut self, amount: usize) {
        self.def += amount;
    }

    pub fn subtract_def(&mut self, amount: usize) {
        if self.def < amount {
            self.def = 0;
        } else {
            self.def -= amount;
        }
    }

    pub fn add_max_hp(&mut self, amount: usize) {
        self.max_hp += amount;
    }

    pub fn subtract_max_hp(&mut self, amount: usize) {
        if self.max_hp < amount {
            self.max_hp = 0;
        } else {
            self.max_hp -= amount;
        }
        self.hp = self.max_hp.min(self.hp);
    }

    pub fn living_enemy_index_list(
        status_index: usize,
        battle_status_inner_list: &Vec<BattleStatusInner>,
    ) -> Vec<usize> {
        battle_status_inner_list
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

    pub fn calc_damage(&self, target_status: &BattleStatusInner) -> usize {
        if self.atk <= target_status.def {
            1
        } else {
            self.atk - target_status.def
        }
    }
    pub fn can_beat_this_attack(&self, other_status: &BattleStatusInner) -> bool {
        let damage = self.calc_damage(other_status);
        other_status.hp <= damage
    }

    pub fn damage(&mut self, damage: usize) {
        if self.hp <= damage {
            self.hp = 0;
        } else {
            self.hp -= damage;
        }
    }

    pub fn no_attack_gain(&mut self) {
        self.gold += 1;
    }
}
