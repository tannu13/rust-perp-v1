use std::collections::{BTreeMap, HashMap};

use chrono::{DateTime, Utc};
use rust_decimal::{Decimal, dec};
use serde::{Deserialize, Serialize};

type UserId = String;
type MarketId = String;
type OrderId = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PositionType {
    Long,
    Short,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExitType {
    Manual,
    Liquidated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderStatus {
    pending,
    open,
    partial_filled,
    filled,
    cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collateral {
    pub available: String,
    pub locked: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub market_id: MarketId,
    pub position_type: PositionType,
    pub qty: Decimal,
    pub margin: Decimal,
    pub liquidation_price: Decimal,
    pub pnl: Option<Decimal>,
    pub average_price: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosedPosition {
    pub exit_type: ExitType,

    #[serde(flatten)]
    pub position: Position,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub user_id: UserId,
    pub collateral: Collateral,
    pub positions: Vec<Position>,
    pub closed_positions: Vec<ClosedPosition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenOrder {
    user_id: UserId,
    qty: Decimal,
    filled_qty: Decimal,
    order_id: OrderId,
    status: OrderStatus,
    margin: Decimal,
    market_id: MarketId,
    position_type: PositionType,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bid {
    available_qty: Decimal,
    open_orders: Vec<OpenOrder>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Orderbook {
    bids: BTreeMap<Decimal, Bid>,
    asks: BTreeMap<Decimal, Bid>,
    last_traded_price: Decimal,
    index_price: Decimal,
    allowed_leverage: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderbooksContainer {
    pub markets: HashMap<MarketId, Orderbook>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fill {
    maker: Decimal,
    taker: Decimal,
    market: MarketId,
    qty: Decimal,
    price: Decimal,
    long: Decimal,
    short: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SupportedAsset {
    SOL,
    ETH,
    BTC,
}

#[derive(Debug)]
pub struct Store {
    orderbooks: OrderbooksContainer,
    users: Vec<User>,
    fills: Vec<Fill>,
    total_system_deposits: Decimal,
    supported_assets: HashMap<SupportedAsset, String>,
}

pub fn create_exchange_store() -> Store {
    return Store {
        orderbooks: OrderbooksContainer {
            markets: HashMap::from([
                (
                    String::from("e3289213-372c-44d2-8cc8-2a6eb55b11b1"),
                    Orderbook {
                        bids: BTreeMap::new(),
                        asks: BTreeMap::new(),
                        allowed_leverage: dec!(40),
                        last_traded_price: dec!(-1),
                        index_price: dec!(100),
                    },
                ),
                (
                    String::from("13931aa2-9054-4e34-ac0f-4a8afad48226"),
                    Orderbook {
                        bids: BTreeMap::new(),
                        asks: BTreeMap::new(),
                        allowed_leverage: dec!(40),
                        last_traded_price: dec!(-1),
                        index_price: dec!(100),
                    },
                ),
                (
                    String::from("e59931c4-c54a-435f-8c57-382fa60fca58"),
                    Orderbook {
                        bids: BTreeMap::new(),
                        asks: BTreeMap::new(),
                        allowed_leverage: dec!(40),
                        last_traded_price: dec!(-1),
                        index_price: dec!(100),
                    },
                ),
            ]),
        },
        users: vec![],
        fills: vec![],
        total_system_deposits: dec!(0),
        supported_assets: HashMap::from([
            (
                SupportedAsset::SOL,
                String::from("e3289213-372c-44d2-8cc8-2a6eb55b11b1"),
            ),
            (
                SupportedAsset::ETH,
                String::from("13931aa2-9054-4e34-ac0f-4a8afad48226"),
            ),
            (
                SupportedAsset::BTC,
                String::from("e59931c4-c54a-435f-8c57-382fa60fca58"),
            ),
        ]),
    };
}
