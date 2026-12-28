use crate::battle::status::battle_status_inner::BattleStatusInner;
use crate::battle::virtuality::initiative_inner::InitiativeInner;
use crate::battle::virtuality::item_inner::ItemInner;
use crate::battle::virtuality::{InputConvert, Virtual};
use crate::overall::bid::Bid;
use wasm_bindgen_test::console_log;

#[derive(Clone)]
pub struct AuctionCommon {
    current_auction_listing_indexes: Vec<usize>,
    player_len: usize,
    all_listing_indexes: Vec<usize>,
    current_len: usize,
}

impl AuctionCommon {
    pub fn new(player_len: usize, items_len: usize) -> Self {
        let mut current_auction_listing_indexes = vec![];
        let mut all_listing_indexes = (0..items_len).collect::<Vec<_>>();
        all_listing_indexes.drain(0..player_len + 1).for_each(|i| {
            current_auction_listing_indexes.push(i);
        });
        AuctionCommon {
            current_len: current_auction_listing_indexes.len(),
            current_auction_listing_indexes,
            player_len,
            all_listing_indexes,
        }
    }

    pub fn get_current_auction_listing_indexes(&self) -> &Vec<usize> {
        &self.current_auction_listing_indexes
    }

    pub fn get_player_len(&self) -> usize {
        self.player_len
    }

    pub fn get_all_listing_indexes(&self) -> &Vec<usize> {
        &self.all_listing_indexes
    }

    pub fn get_current_len(&self) -> usize {
        self.current_len
    }
    pub fn update_listing_index(&mut self, winning_listing_indexes: &Vec<usize>) {
        self.current_auction_listing_indexes
            .retain(|listing_index| !winning_listing_indexes.contains(listing_index));
        self.all_listing_indexes
            .drain(0..self.player_len.min(self.get_all_listing_indexes().len()))
            .for_each(|listing_index| {
                self.current_auction_listing_indexes.push(listing_index);
            });
        self.current_len = self.get_current_auction_listing_indexes().len();
    }
}

#[derive(Clone)]
pub struct AuctionVirtual {
    ordered_listing_items: Vec<Option<ItemInner>>,
    // player_len: usize,
    // current_auction_listing_indexes: Vec<usize>,
    // all_listing_indexes: Vec<usize>,
    // current_len: usize,
    // 現在の最高入札
    // 表示用
    // Bid のたびに入れ替える
    current_valid_bids: Vec<Bid>,
    player_current_bid_amounts: Vec<Option<usize>>,
    memo_max_waiting_player_gold: usize,
    memo_has_current_valid_bid: bool,
    memo_valid_bid_max_amount: usize,
    common: AuctionCommon,
}

impl AuctionVirtual {
    pub fn new(player_len: usize, ordered_listing_items: Vec<ItemInner>) -> Self {
        // let mut current_auction_listing_indexes = vec![];
        // let mut all_listing_indexes = (0..ordered_listing_items.len()).collect::<Vec<_>>();
        // all_listing_indexes.drain(0..player_len + 1).for_each(|i| {
        //     current_auction_listing_indexes.push(i);
        // });
        Self {
            common: AuctionCommon::new(player_len, ordered_listing_items.len()),
            // player_len,
            ordered_listing_items: ordered_listing_items.into_iter().map(Some).collect(),
            // current_len: current_auction_listing_indexes.len(),
            // current_auction_listing_indexes,
            // all_listing_indexes,
            current_valid_bids: vec![],
            player_current_bid_amounts: vec![None; player_len],
            memo_max_waiting_player_gold: 0,
            memo_has_current_valid_bid: false,
            memo_valid_bid_max_amount: 0,
        }
    }

    pub fn has_listing_items(&self) -> bool {
        !self.common.current_auction_listing_indexes.is_empty()
    }

    pub fn get_legal_move_number_common_logic(
        &mut self,
        count_mode: bool,
        mut input_convert: Option<&mut InputConvert>,
        mut input_move_number: usize,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> (usize, Option<Bid>) {
        if self.player_current_bid_amounts[status_index].is_some() {
            return (0, None);
        }
        println!(
            "start input: {}, count_mode: {}",
            input_move_number, count_mode
        );
        let mut move_count = 0;

        // println!("player_current_bid_amounts {:?}", self.player_current_bid_amounts);
        let player_gold = status_list[status_index].get_gold();
        if count_mode {
            self.memo_max_waiting_player_gold = self
                .player_current_bid_amounts
                .iter()
                .enumerate()
                .filter_map(|(i, has_valid_bid)| {
                    if has_valid_bid.is_none() && status_index != i {
                        Some(status_list[i].get_gold())
                    } else {
                        None
                    }
                })
                .max()
                .unwrap_or(1);

            // println!("memo_max_waiting_player_gold: {}", self.memo_max_waiting_player_gold);
            self.memo_has_current_valid_bid = !self.current_valid_bids.is_empty();

            self.memo_valid_bid_max_amount = self
                .current_valid_bids
                .iter()
                .map(|bid| bid.get_amount())
                .max()
                .unwrap_or(1);
        }

        for i in 0..self.common.get_current_len() {
            let listing_index = self.common.current_auction_listing_indexes[i];
            let min_bid_amount;
            let max_bid_amount;
            if let Some(bid) = self
                .current_valid_bids
                .iter()
                .find(|bid| bid.get_listing_index() == listing_index)
            {
                // すでに入札があるアイテムの場合
                let already_bid_amount = bid.get_amount();

                // 入札可能最小価格の 現在価格 +2 を、プレイヤーの持ち金が上回る場合、このアイテムに対する合法手は 0
                // そうでない場合は、1 以上の合法手が存在する
                min_bid_amount = already_bid_amount + 2;
                if min_bid_amount > player_gold {
                    continue;
                }
                // 自分の後に入札が可能な最大の金額は「まだ有効入札を持たないプレイヤーの持ち金の最大」「当該アイテムを入札しているプレイヤーの持ち金の最大」の大きい方
                let max_biddable_amount_another_player = self
                    .memo_max_waiting_player_gold
                    .max(status_list[bid.get_player_index()].get_gold());
                // ただし、釣り上げるには +2 が必要なため、 -1 で足りる
                max_bid_amount = player_gold
                    .min(max_biddable_amount_another_player - 1)
                    .max(min_bid_amount);
                println!("{} min_bid_amount: {}", listing_index, min_bid_amount);
                println!("{} max_bid_amount: {}", listing_index, max_bid_amount);
            } else {
                // まだ入札がないアイテムの場合
                // 最小入札価格は自明
                // プレイヤーは TurnEnd 処理で最低 1 は Gold を手にしているとする
                min_bid_amount = 1;
                // 最大入札価格は [待っているプレイヤーの持ち金の最大] -1
                max_bid_amount = player_gold
                    .min(self.memo_max_waiting_player_gold - 1)
                    .max(min_bid_amount);

                println!("{} min_bid_amount: {}", listing_index, min_bid_amount);
                println!("{} max_bid_amount: {}", listing_index, max_bid_amount);
            };

            let move_number = max_bid_amount - min_bid_amount + 1;
            if count_mode {
                move_count += move_number;
            } else {
                if input_convert.is_none() {
                    if input_move_number < move_number {
                        let amount = min_bid_amount + input_move_number;
                        return (
                            move_number,
                            Some(Bid::new(listing_index, 0, status_index, amount)),
                        );
                    } else {
                        input_move_number -= move_number;
                    }
                } else {
                    let input_convert = input_convert.as_mut().unwrap();
                    // input_move_number を vec![listing_index, amount] に変換を試みる
                    if input_convert.is_number_to_vec() {
                        let input_move_number = input_convert.get_mut_input_number();
                        if *input_move_number < move_number {
                            let amount = min_bid_amount + *input_move_number;
                            input_convert.set_result_vec(vec![listing_index, amount]);
                            input_convert.set_is_success(true);
                            return (0, None);
                        } else {
                            *input_move_number -= move_number;
                        }
                    } else {
                        // vec![listing_index, amount] を input_move_number に変換を試みる
                        let input_vec = input_convert.get_mut_input_vec();
                        if listing_index == input_vec[0] && max_bid_amount >= input_vec[1] {
                            let diff = input_vec[1] - min_bid_amount;
                            let result_number = input_convert.get_mut_result_number();
                            *result_number += diff;
                            input_convert.set_is_success(true);
                            return (0, None);
                        } else {
                            let result_number = input_convert.get_mut_result_number();
                            // println!("1a result number: {}", result_number);
                            *result_number += move_number;
                            // println!("1b result number: {}", result_number);
                        }
                    }
                }
            }

            // 共通処理
            if self.memo_has_current_valid_bid {
                // 追加で、イニシアチブを取りに行くために、[有効入札の最大金額] +1 に入札可能とする
                if max_bid_amount < self.memo_valid_bid_max_amount
                    && self.memo_valid_bid_max_amount < player_gold
                {
                    println!(
                        "additional_bid_amount 1: {}",
                        self.memo_valid_bid_max_amount + 1
                    );
                    if count_mode {
                        move_count += 1;
                    } else {
                        if input_convert.is_none() {
                            if input_move_number == 0 {
                                return (
                                    move_number,
                                    Some(Bid::new(
                                        listing_index,
                                        0,
                                        status_index,
                                        self.memo_valid_bid_max_amount + 1,
                                    )),
                                );
                            } else {
                                input_move_number -= 1;
                            }
                        } else {
                            let input_convert = input_convert.as_mut().unwrap();
                            // input_move_number を vec![listing_index, amount] に変換を試みる
                            if input_convert.is_number_to_vec() {
                                let input_move_number = input_convert.get_mut_input_number();
                                if *input_move_number == 0 {
                                    input_convert.set_result_vec(vec![
                                        listing_index,
                                        self.memo_valid_bid_max_amount + 1,
                                    ]);
                                    input_convert.set_is_success(true);
                                    return (0, None);
                                } else {
                                    *input_move_number -= 1;
                                }
                            } else {
                                // vec![listing_index, amount] を input_move_number に変換を試みる
                                let input_vec = input_convert.get_mut_input_vec();
                                if listing_index == input_vec[0]
                                    && self.memo_valid_bid_max_amount + 1 == input_vec[1]
                                {
                                    input_convert.set_is_success(true);
                                    return (0, None);
                                } else {
                                    let result_number = input_convert.get_mut_result_number();
                                    // println!("2a result number: {}", result_number);
                                    *result_number += 1;
                                    // println!("2b result number: {}", result_number);
                                }
                            }
                        }
                    }
                }
                // さらに追加で、イニシアチブを取りにいくために、[待っているプレイヤーの持ち金の最大] が [有効入札の最大金額] よりも大きい時、
                // この +1 に入札可能とする
                if max_bid_amount < self.memo_max_waiting_player_gold
                    && self.memo_valid_bid_max_amount < self.memo_max_waiting_player_gold
                    && self.memo_max_waiting_player_gold < player_gold
                {
                    println!(
                        "additional_bid_amount 2: {}",
                        self.memo_max_waiting_player_gold + 1
                    );
                    if count_mode {
                        move_count += 1;
                    } else {
                        if input_convert.is_none() {
                            if input_move_number == 0 {
                                return (
                                    move_number,
                                    Some(Bid::new(
                                        listing_index,
                                        0,
                                        status_index,
                                        self.memo_max_waiting_player_gold + 1,
                                    )),
                                );
                            } else {
                                input_move_number -= 1;
                            }
                        } else {
                            let input_convert = input_convert.as_mut().unwrap();
                            if input_convert.is_number_to_vec() {
                                // input_move_number を vec![listing_index, amount] に変換を試みる
                                let input_move_number = input_convert.get_mut_input_number();
                                if *input_move_number == 0 {
                                    input_convert.set_result_vec(vec![
                                        listing_index,
                                        self.memo_max_waiting_player_gold + 1,
                                    ]);
                                    input_convert.set_is_success(true);
                                    return (0, None);
                                } else {
                                    *input_move_number -= 1;
                                }
                            } else {
                                // vec![listing_index, amount] を input_move_number に変換を試みる
                                let input_vec = input_convert.get_mut_input_vec();
                                if listing_index == input_vec[0]
                                    && self.memo_max_waiting_player_gold + 1 == input_vec[1]
                                {
                                    input_convert.set_is_success(true);
                                    return (0, None);
                                } else {
                                    let result_number = input_convert.get_mut_result_number();
                                    // println!("3a result number: {}", result_number);
                                    *result_number += 1;
                                    // println!("3b result number: {}", result_number);
                                }
                            }
                        }
                    }
                }
            } else {
                // 有効入札がまだない場合でも、イニシアチブを取りにいくために、[待っているプレイヤーの持ち金の最大] +1 の入札を可能とする
                if max_bid_amount < self.memo_max_waiting_player_gold
                    && self.memo_max_waiting_player_gold < player_gold
                {
                    println!(
                        "additional_bid_amount 2: {}",
                        self.memo_max_waiting_player_gold + 1
                    );
                    if count_mode {
                        move_count += 1;
                    } else {
                        if input_convert.is_none() {
                            if input_move_number == 0 {
                                return (
                                    move_number,
                                    Some(Bid::new(
                                        listing_index,
                                        0,
                                        status_index,
                                        self.memo_max_waiting_player_gold + 1,
                                    )),
                                );
                            } else {
                                input_move_number -= 1;
                            }
                        } else {
                            let input_convert = input_convert.as_mut().unwrap();
                            if input_convert.is_number_to_vec() {
                                // input_move_number を vec![listing_index, amount] に変換を試みる
                                let input_move_number = input_convert.get_mut_input_number();
                                if *input_move_number == 0 {
                                    input_convert.set_result_vec(vec![
                                        listing_index,
                                        self.memo_max_waiting_player_gold + 1,
                                    ]);
                                    input_convert.set_is_success(true);
                                    return (0, None);
                                } else {
                                    *input_move_number -= 1;
                                }
                            } else {
                                // vec![listing_index, amount] を input_move_number に変換を試みる
                                let input_vec = input_convert.get_mut_input_vec();
                                if listing_index == input_vec[0]
                                    && self.memo_max_waiting_player_gold + 1 == input_vec[1]
                                {
                                    input_convert.set_is_success(true);
                                    return (0, None);
                                } else {
                                    let result_number = input_convert.get_mut_result_number();
                                    // println!("4a result number: {}", result_number);
                                    *result_number += 1;
                                    // println!("4b result number: {}", result_number);
                                }
                            }
                        }
                    }
                }
            }
        }

        (move_count, None)
    }

    pub fn update_initiative(&mut self, initiative_inner: &mut InitiativeInner) {
        console_log!(
            "player_current_bid_amounts {:?}",
            self.player_current_bid_amounts
        );
        console_log!(
            "next initiative {:?}",
            initiative_inner.get_next_initiative()
        );
        let mut next_initiative = initiative_inner.get_player_index_ordered().clone();
        next_initiative.reverse();
        next_initiative.sort_by(|a, b| {
            self.player_current_bid_amounts[*b]
                .unwrap()
                .cmp(&self.player_current_bid_amounts[*a].unwrap())
        });
        initiative_inner.set_next_initiative(next_initiative);
        println!(
            "initiative changed from {:?} to {:?}",
            initiative_inner.get_player_index_ordered(),
            initiative_inner.get_next_initiative()
        );
    }

    pub fn phase_end_logic(
        &mut self,
        initiative_inner: &mut InitiativeInner,
        status_list: &mut Vec<BattleStatusInner>,
    ) {
        console_log!("auction virtual phase_end_logic 1");
        self.update_initiative(initiative_inner);
        console_log!("auction virtual phase_end_logic 2");
        println!(
            "old listing indexes: {:?}",
            self.common.get_current_auction_listing_indexes()
        );

        let bid_listing_indexes = self
            .current_valid_bids
            .iter()
            .map(|bid| {
                let amount = bid.get_amount();
                let player_index = bid.get_player_index();
                status_list[player_index].subtract_gold(amount);
                let bid_listing_index = bid.get_listing_index();
                println!("add item done");
                status_list[player_index].add_item_inner(
                    self.ordered_listing_items[bid_listing_index]
                        .take()
                        .unwrap(),
                );
                println!(
                    "player {} use {}, gain 3, current gold: {}",
                    player_index,
                    amount,
                    status_list[player_index].get_gold()
                );
                bid_listing_index
            })
            .collect::<Vec<_>>();

        self.common.update_listing_index(&bid_listing_indexes);
        self.player_current_bid_amounts = vec![None; self.common.get_player_len()];
        self.current_valid_bids.clear();

        println!(
            "cleared listing indexes: {:?}",
            self.common.get_current_auction_listing_indexes()
        );
        println!(
            "new listing indexes: {:?}",
            self.common.get_current_auction_listing_indexes()
        );
    }

    pub fn bid_entry_logic(&mut self, bid: Bid) {
        self.current_valid_bids.retain(|exist_bid| {
            if exist_bid.get_listing_index() == bid.get_listing_index() {
                self.player_current_bid_amounts[exist_bid.get_player_index()] = None;
                false
            } else {
                true
            }
        });
        self.player_current_bid_amounts[bid.get_player_index()] = Some(bid.get_amount());
        self.current_valid_bids.push(bid);
    }
}

impl Virtual for AuctionVirtual {
    fn get_legal_move_number(
        &mut self,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> usize {
        if status_list[status_index].is_lose() {
            return 0;
        }
        self.get_legal_move_number_common_logic(true, None, 0, status_index, status_list)
            .0
    }

    fn virtual_input(
        &mut self,
        input_move_number: usize,
        _initiative_position: usize,
        status_index: usize,
        _turn_number: usize,
        initiative_inner: &mut InitiativeInner,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> bool {
        let Some(bid) = self
            .get_legal_move_number_common_logic(
                false,
                None,
                input_move_number,
                status_index,
                status_list,
            )
            .1
        else {
            return false;
        };
        println!("{:?}", bid);
        self.bid_entry_logic(bid);

        let phase_end = self.current_valid_bids.len() == self.common.get_player_len();
        if phase_end {
            self.phase_end_logic(initiative_inner, status_list);
        }
        phase_end
    }

    fn convert_input(
        &mut self,
        input_convert: &mut InputConvert,
        status_index: usize,
        status_list: &mut Vec<BattleStatusInner>,
    ) {
        self.get_legal_move_number_common_logic(
            false,
            Some(input_convert),
            0,
            status_index,
            status_list,
        );
    }

    fn virtual_vec_input(
        &mut self,
        vec_input: Vec<usize>,
        _initiative_position: usize,
        status_index: usize,
        _turn_number: usize,
        initiative_inner: &mut InitiativeInner,
        status_list: &mut Vec<BattleStatusInner>,
    ) -> bool {
        console_log!("auction virtual virtual_vec_input");

        let bid = Bid::new(vec_input[0], 0, status_index, vec_input[1]);
        let bid_amount = bid.get_amount();
        self.bid_entry_logic(bid);

        let phase_end = self.current_valid_bids.len() == self.common.get_player_len();
        console_log!("auction virtual virtual_vec_input 2");

        if phase_end {
            self.phase_end_logic(initiative_inner, status_list);
        }

        phase_end
    }
}
