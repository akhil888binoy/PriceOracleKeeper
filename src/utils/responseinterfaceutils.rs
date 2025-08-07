use serde::{Deserialize, Serialize};
use serde::{Deserializer}; 




#[derive(Serialize, Deserialize, Debug)]
pub struct PythResponse {
    pub binary: Binary,
    pub parsed: Vec<Parsed>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Binary {
    pub encoding: String,
    pub data: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Parsed {
    pub id: String,
    pub price: Price,
    pub ema_price: EmaPrice,
    pub metadata: MetaData,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Price {
    pub price: String,
    pub conf: String,
    pub expo: i32,
    pub publish_time: u64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct EmaPrice {
    pub price: String,
    pub conf: String,
    pub expo: i64,
    pub publish_time: u64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MetaData {
    pub slot: u64,
    pub proof_available_time: u64,
    pub prev_publish_time: u64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ParclIdResponse {
    pub ids: Vec<i64>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ParclDetails {
    pub parcl_id: String,
    pub name: String,
    pub current_price: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ParclResponse {
    pub info: Info,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Info {
    pub parcl_id: i64,
    pub name: String,
    pub current_price: f64,
    pub price_history: Vec<PriceHistory>,
    pub currency: String,
    pub metric: String,
    pub price_feed_stats: PriceFeedStats,
    pub market: String,
    pub total_area: f64,
    pub total_pop: i64,
    pub median_age: i64,
    pub median_income: i64,
    pub state: String,
    pub financials: Financials,
    pub current_inventory: CurrentInventory,
    pub absorption_rate_history: Option<String>,
    pub sales_history: Vec<SalesHistory>,
    pub listings_history: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PriceHistory {
    pub price: f64,
    pub date: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PriceFeedStats {
    pub pct_change_1_day: f64,
    pub dollar_change_1_day: f64,
    pub pct_change_7_day: f64,
    pub dollar_change_7_day: f64,
    pub pct_change_30_day: f64,
    pub dollar_change_30_day: f64,
    pub pct_change_60_day: f64,
    pub dollar_change_60_day: f64,
    pub pct_change_90_day: f64,
    pub dollar_change_90_day: f64,
    pub pct_change_180_day: f64,
    pub dollar_change_180_day: f64,
    pub pct_change_365_day: f64,
    pub dollar_change_365_day: f64,
    pub high_52_wk: f64,
    pub low_52_wk: f64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Financials {
    pub sharpe_ratio: f64,
    pub annual_volatility: f64,
    pub beta: f64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CurrentInventory {
    pub condo: i64,
    pub townhouse: i64,
    pub total_units: i64,
    pub single_family: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SalesHistory {
    pub date: String,
    pub sales: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SocketResponse0{
    pub sid : String ,
    pub upgrades: Vec<String>,
    pub pingInterval : Option<u64>,
    pub pingTimeout : u64 ,
    pub maxPayload : u64
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SocketResponse1{
    pub marketAddress : String ,
    pub price : f64 
}


#[derive(Debug, Deserialize)]
pub struct PriceData {
    #[serde(rename = "pythPriceFeed")]
    pub pyth_price_feed: Option<String>,
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    #[serde(rename = "tokenSymbol")]
    pub token_symbol: String,
    #[serde(rename = "minPrice")]
    #[serde(deserialize_with = "deserialize_price")] 
    pub min_price: String,
    #[serde(rename = "maxPrice")]
    #[serde(deserialize_with = "deserialize_price")]
    pub max_price: String,  
    #[serde(rename = "updatedAt")]
    #[serde(deserialize_with = "deserialize_timestamp_simple")]
    pub updated_at: i64,
    #[serde(deserialize_with = "deserialize_price")]
    pub price: String, 
    pub confidence: Option<String>,
    pub expo: Option<i32>,
    #[serde(rename = "expo0")]
    pub expo_0: Option<i32>,
    pub decission: Option<i32>,  // Note: Typo in API response ("decission" instead of "decision")
    pub mode: String,
    pub beta: Option<bool>,
    #[serde(rename = "type")] 
    pub type_: Option<String>,
    #[serde(rename = "market_hours")]
    pub market_hours: Option<MarketHours>,
}

#[derive(Debug, Deserialize)]
pub struct MarketHours {
    #[serde(rename = "is_open")]
    pub is_open: bool,
    #[serde(rename = "next_open")]
    pub next_open: i64,
    #[serde(rename = "next_close")]
    pub next_close: i64,
}

fn deserialize_timestamp_simple<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrInt {
        String(String),
        Int(i64),
    }

    match StringOrInt::deserialize(deserializer)? {
        StringOrInt::String(s) => s.parse().map_err(serde::de::Error::custom),
        StringOrInt::Int(i) => Ok(i),
    }
}

fn deserialize_price<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrNumber {
        Str(String),
        Num(i64),
        Float(f64),
    }

    match StringOrNumber::deserialize(deserializer)? {
        StringOrNumber::Str(s) => Ok(s),
        StringOrNumber::Num(n) => Ok(n.to_string()),
        StringOrNumber::Float(f) => Ok(f.to_string()),
    }
}


#[derive(Serialize, Deserialize, Debug)]
pub struct BinancePriceResponse {
    pub symbol : String,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub price : f64
} 


#[derive(Serialize, Deserialize, Debug)]
pub struct MEXCPriceResponse {
    pub symbol : String,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub price : f64
} 

#[derive(Debug, Serialize, Deserialize)]
pub struct GatePriceResponse {
    pub currency_pair: String,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub last: f64,
    pub lowest_ask: Option<String>,
    pub highest_bid: Option<String>,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub change_percentage: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub change_utc0: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub change_utc8: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub base_volume: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub quote_volume: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub high_24h: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub low_24h: f64,
}


use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct KrakenResponse {
    pub error: Vec<String>,
    pub result: HashMap<String, KrakenTickerData>,
} 

#[derive(Debug, Serialize, Deserialize)]
pub struct KrakenTickerData {
    pub a: Vec<String>, // Ask [price, whole lot volume, lot volume]
    pub b: Vec<String>, // Bid [price, whole lot volume, lot volume]
    pub c: Vec<String>, // Last trade closed [price, lot volume]
    pub v: Vec<String>, // Volume [today, last 24 hours]
    pub p: Vec<String>, // Volume weighted average price [today, last 24 hours]
    pub t: Vec<u32>,    // Number of trades [today, last 24 hours]
    pub l: Vec<String>, // Low [today, last 24 hours]
    pub h: Vec<String>, // High [today, last 24 hours]
    pub o: String,      // Opening price
}


#[derive(Debug, Serialize, Deserialize)]
pub struct BybitPriceResponse {
    pub retCode: i32,
    pub retMsg: String,
    pub result: BybitResultData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BybitResultData {
    pub category: String,
    pub list: Vec<BybitMarketInfo>, 
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BybitMarketInfo {
    pub symbol: String,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub bid1Price: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub bid1Size: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub ask1Price: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub ask1Size: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub lastPrice: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub prevPrice24h: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub price24hPcnt: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub highPrice24h: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub lowPrice24h: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub turnover24h: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub volume24h: f64,
}



#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct KucoinPriceResponse{
    pub code : String ,
    pub data : KucoinData
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct KucoinData{
    pub time : u128,  
    pub ticker : Vec<KucoinPriceData>
}
  

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KucoinPriceData {
    pub symbol: String,
    pub symbolName: String,
    #[serde(deserialize_with = "de_opt_str_to_f64")]
    pub buy: Option<f64>,
    #[serde(deserialize_with = "de_opt_str_to_f64")]
    pub bestBidSize: Option<f64>,
    #[serde(deserialize_with = "de_opt_str_to_f64")]
    pub sell: Option<f64>,
    #[serde(deserialize_with = "de_opt_str_to_f64")]
    pub bestAskSize: Option<f64>,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub changeRate: f64,
    #[serde(deserialize_with = "de_opt_str_to_f64")]
    pub changePrice: Option<f64>,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub high: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub low: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub vol: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub volValue: f64,
    #[serde(deserialize_with = "de_opt_str_to_f64")]
    pub last: Option<f64>,
    #[serde(deserialize_with = "de_opt_str_to_f64")]
    pub averagePrice: Option<f64>,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub takerFeeRate: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub makerFeeRate: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub takerCoefficient: f64,
    #[serde(deserialize_with = "de_str_to_f64")]
    pub makerCoefficient: f64,
}

// For optional fields (nullable strings converted to Option<f64>)
fn de_opt_str_to_f64<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let opt: Option<&str> = Option::deserialize(deserializer)?;
    match opt {
        Some(s) => s.parse::<f64>().map(Some).map_err(serde::de::Error::custom),
        None => Ok(None),
    }
}

// For required string fields that must be converted to f64
fn de_str_to_f64<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let s: &str = Deserialize::deserialize(deserializer)?;
    s.parse::<f64>().map_err(serde::de::Error::custom)
}
