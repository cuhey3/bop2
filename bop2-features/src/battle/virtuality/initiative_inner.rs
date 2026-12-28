#[derive(Clone)]
pub struct InitiativeInner {
    player_index_ordered: Vec<usize>,
    next_initiative: Vec<usize>,
    update_flag: bool,
}

impl InitiativeInner {
    pub fn get_player_index_ordered(&self) -> &Vec<usize> {
        &self.player_index_ordered
    }

    pub fn get_next_initiative(&self) -> &Vec<usize> {
        &self.next_initiative
    }

    pub fn set_next_initiative(&mut self, initiative: Vec<usize>) {
        self.next_initiative = initiative;
        self.update_flag = true;
    }
}

impl InitiativeInner {
    pub fn new(player_len: usize) -> Self {
        InitiativeInner {
            player_index_ordered: (0..player_len).collect(),
            next_initiative: (0..player_len).collect(),
            update_flag: false,
        }
    }

    pub fn update_on_phase_end(&mut self) {
        if self.update_flag {
            println!(
                "player_index_orderd(before update) {:?}",
                self.player_index_ordered
            );
            self.player_index_ordered = self.next_initiative.clone();
            println!(
                "player_index_orderd(after update) {:?}",
                self.player_index_ordered
            );
            self.update_flag = false;
        }
    }

    pub fn get_player_index(&self, initiative_position: usize) -> usize {
        self.player_index_ordered[initiative_position]
    }

    pub fn get_update_flag(&self) -> bool {
        self.update_flag
    }
}
