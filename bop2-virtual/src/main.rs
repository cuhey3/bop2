use bop2_features::battle::virtuality::battle_status_inner::BattleStatusInner;
use bop2_features::battle::virtuality::moderator_virtual::ModeratorVirtual;
use bop2_features::battle::virtuality::{InputConvert, Virtual};
use bop2_features::overall::item::Item;
use rand::prelude::SmallRng;
use rand::{Rng, SeedableRng};

fn main() {
    // I am CPU ...
    // let mut moderator_virtual = ModeratorVirtual::new(3, Item::get_items_6_for_dev());
    let mut moderator_virtual = ModeratorVirtual::new(2, Item::get_items_4_for_dev());
    let mut status_inner = vec![
        BattleStatusInner::new(),
        BattleStatusInner::new(),
        // BattleStatusInner::new(),
    ];
    let mut rng = SmallRng::seed_from_u64(4);
    for i in 0..200 {
        // println!(
        //     "{}-{}: phase(before get legal) {}",
        //     moderator_virtual.get_turn_number(),
        //     i,
        //     moderator_virtual.get_phase_str()
        // );
        let (legal_move_number, player_index) =
            moderator_virtual.get_legal_move_number_wrapper(&mut status_inner);
        println!(
            "{}-{}: legal Player index: {} move_number: {}",
            moderator_virtual.get_turn_number(),
            i,
            player_index,
            legal_move_number
        );
        // println!(
        //     "{}-{}: phase(after get legal) {}",
        //     moderator_virtual.get_turn_number(),
        //     i,
        //     moderator_virtual.get_phase_str()
        // );
        // こうすることでシミュレータやり直しポイントを作る
        // let cloned = moderator_virtual.clone();
        let random_input_number = rng.random_range(0..legal_move_number);
        println!("random_input_number: {}", random_input_number);
        let mut input_convert = InputConvert::new_to_vec(random_input_number);
        moderator_virtual.convert_input(&mut input_convert, player_index, &mut status_inner);
        println!("is success {}", input_convert.is_success());
        let result_vec = input_convert.get_result_vec();
        println!(
            "number {} convert to vec: {:?}",
            random_input_number, result_vec
        );
        let mut input_convert = InputConvert::new_to_number(result_vec.clone());
        moderator_virtual.convert_input(&mut input_convert, player_index, &mut status_inner);
        println!(
            "vec {:?} convert to number: {}",
            result_vec,
            input_convert.get_result_number()
        );
        assert_eq!(input_convert.get_result_number(), random_input_number);
        let (has_winner, winner) =
            moderator_virtual.virtual_input_wrapper(random_input_number, &mut status_inner);
        println!(
            "T{}-{}({})",
            moderator_virtual.get_turn_number(),
            moderator_virtual.get_initiative_position(),
            moderator_virtual.get_phase_str(),
        );
        if has_winner {
            println!(
                "T{}-{}({}) winner: {}",
                moderator_virtual.get_turn_number(),
                moderator_virtual.get_initiative_position(),
                moderator_virtual.get_phase_str(),
                winner
            );
            println!("{:#?}", status_inner);
            break;
        }
        // println!(
        //     "{}-{}: phase(after input) {}",
        //     moderator_virtual.get_turn_number(),
        //     i,
        //     moderator_virtual.get_phase_str()
        // );
    }
}
