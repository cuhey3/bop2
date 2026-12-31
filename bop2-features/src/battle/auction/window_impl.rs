use crate::battle::auction::drawable_data::AuctionWindowDrawableData;
use crate::battle::auction::feature::AuctionFeature;
use crate::battle::moderator::feature::ModeratorFeature;
use crate::battle::status::battle_status_common::BattleStatusCommon;
use crate::overall::bid::Bid;
use crate::overall::bop2_command_data::CurrentAuctionItemsCommandData;
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::bop2_inquiries::BoP2Inquiries;
use crate::overall::bop2_inquiry_data::{BidInquiryData, CurrentAuctionItemsInquiryData};
use crate::overall::item::Item;
use my_feature_core::drawer::drawable_data::{DrawableData, DrawableSignature};
use my_feature_core::feature::feature_command::{CommandArg, FeatureCommand};
use my_feature_core::feature::inquiry::Inquiry;
use my_feature_core::feature::{Feature, FeatureId};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use my_feature_tools::common_command_data::FeatureIdCommandData;
use my_feature_wasm_tools::element_command_data::{DialogResponseCommandData, MessagesCommandData};
use my_feature_wasm_tools::element_feature_commands::ElementFeatureCommands;
use my_feature_wasm_tools::window_common::cursor_common::CursorCommon;
use my_feature_wasm_tools::window_common::phase::WindowCommonPhase;
use my_feature_wasm_tools::window_common::window_feature_inner::WindowFeatureInner;
use my_feature_wasm_tools::window_common::window_outer_feature::WindowOuterFeature;
use wasm_bindgen_test::console_log;

pub struct AuctionWindowImpl {
    phase: WindowCommonPhase,
    common: FeatureCommon,
    cursor_common: CursorCommon,
    current_bid_amounts: Vec<usize>,
    current_bid_min_amounts: Vec<usize>,
    current_auction_feature_id: Option<FeatureId>,
    current_moderator_feature_id: Option<FeatureId>,
    current_auction_items: Vec<Item>,
    current_listing_indexes: Vec<usize>,
    current_valid_bids: Vec<Bid>,
    to_show_messages: Option<Vec<String>>,
    confirming_bid: Option<Bid>,
    auction_is_finished: bool,
    request_input_feature_id: Option<FeatureId>,
    status_common: BattleStatusCommon,
}

impl AuctionWindowImpl {
    pub fn new(feature_id: FeatureId) -> Self {
        AuctionWindowImpl {
            phase: WindowCommonPhase::StartUp,
            common: FeatureCommon::new(feature_id),
            cursor_common: CursorCommon::new(4, 0, Some((3, 1))),
            current_bid_amounts: vec![1; 3],
            current_bid_min_amounts: vec![1; 3],
            current_auction_feature_id: None,
            current_moderator_feature_id: None,
            current_auction_items: vec![],
            current_listing_indexes: vec![],
            current_valid_bids: vec![],
            to_show_messages: None,
            confirming_bid: None,
            auction_is_finished: false,
            request_input_feature_id: None,
            status_common: BattleStatusCommon::new(),
        }
    }
    pub fn create_feature(feature_id: FeatureId) -> Box<dyn Feature> {
        let window_feature = Self::new(feature_id);
        Box::new(WindowOuterFeature::new(Box::new(window_feature)))
    }

    pub fn get_drawable_signature() -> DrawableSignature {
        AuctionWindowDrawableData::get_drawable_signature()
    }

    pub fn update_current_bid_amounts(&mut self) {
        for (input_index, listing_index) in self.current_listing_indexes.iter().enumerate() {
            if let Some(bid) = self
                .current_valid_bids
                .iter()
                .find(|bid| bid.get_listing_index() == *listing_index)
            {
                self.current_bid_amounts[input_index] = bid.get_amount() + 2;
            } else {
                self.current_bid_amounts[input_index] = 1;
            };
            self.current_bid_min_amounts = self.current_bid_amounts.clone();
        }
    }
}

impl WindowFeatureInner for AuctionWindowImpl {
    fn on_opening_additional_logic(&mut self) -> Result<(), FeatureError> {
        if self.to_show_messages.is_some() {
            self.common
                .add_send_command(ElementFeatureCommands::create_command_init_dialog(
                    0,
                    &self.common.get_feature_id(),
                    false,
                    false,
                    self.to_show_messages.take().unwrap(),
                    vec![],
                    vec![],
                ));
        }
        Ok(())
    }

    fn on_create_drawable_data_logic(&mut self) -> Box<dyn DrawableData> {
        Box::new(AuctionWindowDrawableData::new(
            matches!(
                self.phase,
                WindowCommonPhase::InputReadyWithWindowIsOpen(true)
            ),
            self.cursor_common.get_position_x(),
            self.cursor_common.get_position_y(),
            self.current_bid_amounts.clone(),
            self.current_auction_items.clone(),
            self.current_listing_indexes.clone(),
            self.current_valid_bids.clone(),
        ))
    }

    fn on_set_id_additional_logic(&mut self, signature: &'static str, feature_id: FeatureId) {
        if signature == AuctionFeature::get_signature_static() {
            console_log!("auction created with {}", feature_id);
            self.current_auction_feature_id = Some(feature_id);
            self.common
                .add_inquiry(BoP2Inquiries::create_inquiry_current_auction_items(
                    self.common.get_feature_id(),
                    feature_id,
                ));
        } else if signature == ModeratorFeature::get_signature_static() {
            console_log!("moderator created with {}", feature_id);
            self.current_moderator_feature_id = Some(feature_id);
        }
    }

    fn on_input_cursor_moved_logic(&mut self, key: &'static str) {
        match key {
            "ArrowUp" => {
                let index = self.cursor_common.get_position_x();
                let status_inner = self
                    .status_common
                    .get_status_inner_by_feature_id(&self.request_input_feature_id.unwrap())
                    .unwrap();
                if self.current_bid_amounts[index] < status_inner.get_gold() {
                    self.current_bid_amounts[index] += 1;
                }
            }
            "ArrowDown" => {
                let index = self.cursor_common.get_position_x();
                if self.current_bid_amounts[index] > self.current_bid_min_amounts[index] {
                    self.current_bid_amounts[index] -= 1;
                }
            }
            "ArrowLeft" | "ArrowRight" => {
                if let Some(item) = &self
                    .current_auction_items
                    .get(self.cursor_common.get_position_x())
                {
                    self.common.add_send_command(
                        ElementFeatureCommands::create_command_open_notify(
                            format!("{}:", item.get_label()).as_str(),
                            item.get_description1(),
                        ),
                    );
                }
            }
            _ => {}
        }
    }

    fn on_input_decide_logic(&mut self) {
        let label = self
            .current_auction_items
            .get(self.cursor_common.get_position_x())
            .unwrap()
            .get_label();
        let amount = self.current_bid_amounts[self.cursor_common.get_position_x()];
        let status_inner = self
            .status_common
            .get_status_inner_by_feature_id(&self.request_input_feature_id.unwrap())
            .unwrap();
        if status_inner.get_gold() < amount {
            self.common
                .add_send_command(ElementFeatureCommands::create_command_init_dialog(
                    0,
                    &self.common.get_feature_id(),
                    false,
                    false,
                    vec!["所持金が不足しています。".to_owned()],
                    vec![],
                    vec![],
                ));
            return;
        }
        self.confirming_bid = Some(Bid::new(
            self.current_listing_indexes[self.cursor_common.get_position_x()],
            self.request_input_feature_id.unwrap(),
            0,
            self.current_bid_amounts[self.cursor_common.get_position_x()],
        ));

        self.common
            .add_send_command(ElementFeatureCommands::create_command_init_dialog(
                0,
                &self.common.get_feature_id(),
                true,
                true,
                vec![
                    format!("{} に {} Gold で入札します。", label, amount),
                    "よろしいですか？".to_owned(),
                ],
                vec!["はい".to_owned(), "いいえ".to_owned()],
                vec![
                    CommandArg::String("y".to_owned()),
                    CommandArg::String("n".to_owned()),
                ],
            ))
    }
    fn on_receive_command_logic(
        &mut self,
        feature_command: &FeatureCommand,
    ) -> Result<bool, FeatureError> {
        if self
            .status_common
            .receive_command_notify_status_inner(feature_command)?
        {
            return Ok(true);
        } else if ElementFeatureCommands::command_is_open_window_with_feature_id(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<FeatureIdCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            self.request_input_feature_id = Some(data.get_feature_id());
            if !self.auction_is_finished {
                self.phase = WindowCommonPhase::Opening;
            }
            return Ok(true);
        } else if ElementFeatureCommands::command_is_open_window_with_messages(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<MessagesCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            self.to_show_messages = Some(data.get_messages().clone());
            self.phase = WindowCommonPhase::Opening;
            return Ok(true);
        } else if ElementFeatureCommands::command_is_response_from_dialog(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<DialogResponseCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            let CommandArg::String(input) = data.get_command_arg() else {
                return Err(FeatureError::new(
                    module_path!(),
                    line!(),
                    "CommandArg is not string".to_owned(),
                ));
            };
            if input == "y" {
                let Some(current_moderator_feature_id) = self.current_moderator_feature_id else {
                    console_log!("current_moderator_feature_id is not ready");
                    panic!()
                };
                // TODO
                // ここを Inquiry にするのか SendCommand にするのかは決めかねている
                self.common
                    .add_inquiry(BoP2Inquiries::create_inquiry_bid_to_moderator(
                        self.common.get_feature_id(),
                        current_moderator_feature_id,
                        self.confirming_bid.take().unwrap(),
                    ))
            }
        } else if BoP2Commands::command_is_notify_current_auction_items(feature_command) {
            let data = feature_command
                .get_command_data()
                .downcast_ref::<CurrentAuctionItemsCommandData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            self.current_auction_items = data.get_items().clone();
            self.current_listing_indexes = data.get_listing_indexes().clone();
            self.current_valid_bids = data.get_current_valid_bids().clone();
            if self.current_listing_indexes.is_empty() {
                self.auction_is_finished = true;
                self.phase = WindowCommonPhase::Closing;
            } else {
                self.auction_is_finished = false;
                self.cursor_common = CursorCommon::new(
                    self.current_listing_indexes.len(),
                    1,
                    Some((self.current_listing_indexes.len(), 1)),
                );
                self.update_current_bid_amounts();
                self.phase = WindowCommonPhase::Updated;
            }
        }
        Ok(false)
    }
    fn on_receive_inquiry_logic(&mut self, inquiry: &mut Inquiry) -> Result<(), FeatureError> {
        if BoP2Inquiries::inquiry_is_current_auction_items(inquiry) {
            let data = inquiry.get_mut_inquiry_data2::<CurrentAuctionItemsInquiryData>()?;
            self.current_auction_items = data.get_items().clone();
            self.current_listing_indexes = data.get_listing_indexes().clone();
            self.current_valid_bids = data.get_current_valid_bids().clone();
        } else if BoP2Inquiries::inquiry_is_bid_to_moderator(inquiry) {
            // TODO
            // Inquiry の回答を受信しているが何もしていない
            let data = inquiry.get_mut_inquiry_data2::<BidInquiryData>()?;
        }
        Ok(())
    }

    fn get_drawable_signature(&self) -> DrawableSignature {
        Self::get_drawable_signature()
    }

    fn get_mut_feature_common(&mut self) -> &mut FeatureCommon {
        &mut self.common
    }

    fn get_feature_common(&self) -> &FeatureCommon {
        &self.common
    }

    fn get_mut_cursor_common(&mut self) -> &mut CursorCommon {
        &mut self.cursor_common
    }

    fn get_phase(&self) -> &WindowCommonPhase {
        &self.phase
    }

    fn set_phase(&mut self, phase: WindowCommonPhase) {
        self.phase = phase;
    }
}
