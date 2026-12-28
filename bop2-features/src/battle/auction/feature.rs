use crate::battle::auction::virtuality::{AuctionCommon, AuctionVirtual};
use crate::battle::virtuality::initiative_inner::InitiativeInner;
use crate::overall::bid::Bid;
use crate::overall::bop2_commands::BoP2Commands;
use crate::overall::bop2_inquiries::BoP2Inquiries;
use crate::overall::bop2_inquiry_data::{BidInquiryData, CurrentAuctionItemsInquiryData};
use crate::overall::item::{Item, ItemSignature};
use my_feature_core::Order;
use my_feature_core::common_phase::CommonPhase;
use my_feature_core::feature::feature_command::FeatureCommand;
use my_feature_core::feature::inquiry::Inquiry;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput, FeatureSignature};
use my_feature_core::feature_common::FeatureCommon;
use my_feature_core::feature_error::FeatureError;
use wasm_bindgen_test::console_log;

pub struct AuctionFeature {
    phase: CommonPhase,
    common: FeatureCommon,
    all_listing_items: Vec<Item>,
    ordered_listing_items: Vec<Item>,
    current_auction_items: Vec<Item>,
    // 現在進行中の入札
    // Bid のたびに積み上げる
    current_bids: Vec<Bid>,
    // 現在の最高入札
    // 表示用
    // Bid のたびに入れ替える
    current_valid_bids: Vec<Bid>,
    // 入札履歴
    // Bid のたびに積み上げる
    bid_history: Vec<Bid>,
    // 落札履歴
    // 各プレイヤーが落札物を決定したタイミングで、
    // current_valid_bids から移してくる
    winning_bid_history: Vec<Bid>,
    auction_virtual: AuctionVirtual,
    auction_common: AuctionCommon,
}

impl AuctionFeature {
    pub fn new(
        feature_id: FeatureId,
        player_len: usize,
        all_listing_items: Vec<Item>,
        initiative_inner: InitiativeInner,
    ) -> Result<Self, FeatureError> {
        console_log!("Auction feature id {} created", feature_id);
        let items_inner = all_listing_items
            .iter()
            .map(|item| item.clone().into())
            .collect();
        // TODO
        // 本来は並べ替え操作が入る
        let ordered_listing_items = all_listing_items.clone();
        let auction_common = AuctionCommon::new(player_len, all_listing_items.len());
        let current_auction_items = auction_common
            .get_current_auction_listing_indexes()
            .iter()
            .map(|listing_index| ordered_listing_items.get(*listing_index).unwrap().clone())
            .collect::<Vec<_>>();
        Ok(AuctionFeature {
            phase: CommonPhase::StartUp,
            common: FeatureCommon::new(feature_id),
            auction_common,
            ordered_listing_items,
            all_listing_items,
            current_auction_items,
            current_bids: vec![],
            current_valid_bids: vec![],
            bid_history: vec![],
            winning_bid_history: vec![],
            auction_virtual: AuctionVirtual::new(player_len, items_inner),
        })
    }

    pub fn get_signature_static() -> &'static str {
        "AuctionFeature"
    }

    pub fn bid_entry_logic(&mut self, bid: &Bid) -> bool {
        console_log!(
            "bid info {} {} {}",
            bid.get_feature_id(),
            bid.get_listing_index(),
            bid.get_amount()
        );
        self.current_bids.push(bid.clone());
        self.current_valid_bids
            .retain(|exist_bid| exist_bid.get_listing_index() != bid.get_listing_index());
        self.current_valid_bids.push(bid.clone());
        true
    }

    pub fn current_auction_is_fulfilled(&self) -> bool {
        self.current_valid_bids.len() == self.auction_common.get_player_len()
    }

    pub fn on_fulfilled_logic(&mut self) {
        let bid_listing_indexes = self
            .current_valid_bids
            .iter()
            .map(|bid| {
                let amount = bid.get_amount();
                let player_index = bid.get_player_index();
                let feature_id = bid.get_feature_id();
                console_log!("send item {} {} {}", player_index, amount, feature_id);
                self.common
                    .add_send_command(BoP2Commands::create_command_auction_send_item(
                        feature_id,
                        self.ordered_listing_items
                            .get(bid.get_listing_index())
                            .unwrap()
                            .clone(),
                    ));
                bid.get_listing_index()
            })
            .collect::<Vec<_>>();
        self.auction_common
            .update_listing_index(&bid_listing_indexes);
        self.current_auction_items = self
            .auction_common
            .get_current_auction_listing_indexes()
            .iter()
            .map(|listing_index| {
                self.ordered_listing_items
                    .get(*listing_index)
                    .unwrap()
                    .clone()
            })
            .collect::<Vec<_>>();
        self.current_valid_bids.clear();
    }

    pub fn create_notify_auction_update_command(&mut self) -> FeatureCommand {
        BoP2Commands::create_command_notify_current_auction_items(
            self.current_auction_items.clone(),
            self.auction_common
                .get_current_auction_listing_indexes()
                .clone(),
            self.current_valid_bids.clone(),
        )
    }
}
impl Feature for AuctionFeature {
    fn get_orders(&mut self) -> Result<(Vec<Order>, bool), FeatureError> {
        if let Some(send_task) = self.common.consume_send_task() {
            return Ok(send_task);
        }
        match self.phase {
            CommonPhase::StartUp | CommonPhase::Updated => {
                self.phase = CommonPhase::Ready;
                Ok((
                    vec![Order::SendCommand(
                        self.create_notify_auction_update_command(),
                    )],
                    true,
                ))
            }
            CommonPhase::Ready => Ok((vec![], false)),
        }
    }

    fn input(&mut self, input: &FeatureInput) -> Result<(), FeatureError> {
        Ok(())
    }

    fn get_feature_id(&self) -> FeatureId {
        self.common.get_feature_id()
    }

    fn get_feature_signature(&self) -> Result<FeatureSignature, FeatureError> {
        Ok(Self::get_signature_static())
    }

    fn receive_command(&mut self, feature_command: &FeatureCommand) -> Result<bool, FeatureError> {
        Ok(false)
    }

    fn receive_inquiry(&mut self, inquiry: &mut Inquiry) -> Result<(), FeatureError> {
        if BoP2Inquiries::inquiry_is_current_auction_items(inquiry) {
            let data = inquiry
                .get_mut_inquiry_data()
                .downcast_mut::<CurrentAuctionItemsInquiryData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            data.set_items(self.current_auction_items.clone());
            data.set_listing_indexes(
                self.auction_common
                    .get_current_auction_listing_indexes()
                    .clone(),
            );
            data.set_current_valid_bids(self.current_valid_bids.clone());
        } else if BoP2Inquiries::inquiry_is_bid_to_auction(inquiry) {
            let data = inquiry
                .get_mut_inquiry_data()
                .downcast_mut::<BidInquiryData>()
                .ok_or_else(|| {
                    FeatureError::new(module_path!(), line!(), "downcast failed".to_owned())
                })?;
            let bid = data.get_bid();
            let result = self.bid_entry_logic(bid);
            if self.current_auction_is_fulfilled() {
                self.on_fulfilled_logic();
                let feature_command = self.create_notify_auction_update_command();
                self.common.add_send_command(feature_command)
            }
            data.set_is_valid(result);
            self.phase = CommonPhase::Updated;
        }
        Ok(())
    }
}
