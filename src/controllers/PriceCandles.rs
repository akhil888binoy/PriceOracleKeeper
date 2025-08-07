use crate::utils::helpersutils::{
    SUPPORTED_PERIODS,
    SUPPORTED_TOKENS,
    SYMBOL_TO_ADDRESS_MAPPING
};

use crate::configs::envconfig::{CHAINID_MAP , ENV};
use crate::utils::market_hours::{get_asset_class, is_market_open};
use crate::DbConnection;
use rocket::{get, State};
use rocket::response::status::BadRequest;
use sea_orm::entity::prelude::*;
use sea_orm::{EntityTrait, QueryFilter};
use sea_orm::*;
use serde_json::json;
use rocket::serde::{json::Json, Deserialize};
use crate::entity::{prelude::*, *};



const MAX_LIMIT : u32 = 1000;

#[derive(Deserialize)]
pub struct ParamData{
    pub period : String,
    pub token_symbol:String,
    pub limit : String
}

#[get("/candles?<period>&<tokenSymbol>&<limit>")]
pub async fn get_price_candles(
    period: String,
    tokenSymbol: String,
    limit: Option<u32>,
    db: &State<DbConnection>
) -> Result<Json<JsonValue>, BadRequest<Json<JsonValue>>> {
    // Validate period
    let supported_periods = SUPPORTED_PERIODS.clone();
    if !supported_periods.contains(&period.as_str()) {
        return Err(BadRequest(Json(json!({
            "error": format!("Unsupported period. Supported: {:?}", supported_periods)
        }))));
    }

    // Validate token
    let supported_tokens = match SUPPORTED_TOKENS.get(&ENV.NETWORK) {
        Some(data) => data.clone(),
        None => return Err(BadRequest(Json(json!({"error": "Could not get supported tokens"})))),
    };

    if !supported_tokens.contains(&tokenSymbol.as_str()) {
        return Err(BadRequest(Json(json!({
            "error": format!("Unsupported token. Supported: {:?}", supported_tokens)
        }))));
    }

    // Get token address
    let token_address = match SYMBOL_TO_ADDRESS_MAPPING.get(&tokenSymbol) {
        Some(data) => data,
        None => return Err(BadRequest(Json(json!({"error": "Token address not found"})))),
    };

    // Process limit
    let limit = limit.unwrap_or(MAX_LIMIT).min(MAX_LIMIT);

    // Get chain ID
    let chainid = match CHAINID_MAP.get(&ENV.NETWORK) {
        Some(data) => data,
        None => return Err(BadRequest(Json(json!({"error": "Could not get chain ID"})))),
    };

    let market_open = is_market_open(&tokenSymbol);
    let asset_class = get_asset_class(&tokenSymbol);

    // Query database
    let candles_data = PriceCandle::find()
        .filter(price_candle::Column::Token.eq(token_address))
        .filter(price_candle::Column::Period.eq(period.as_str())) // Fixed: use the period parameter
        .filter(price_candle::Column::ChainId.eq(chainid.clone()))
        .order_by_desc(price_candle::Column::Timestamp)
        .limit(limit as u64)
        .all(&db.0)
        .await;

    match candles_data {
        Ok(candles) => {
            let formatted = candles.iter()
                .map(|c| json!([c.timestamp, c.open, c.high, c.low, c.close]))
                .collect::<Vec<_>>();

            Ok(Json(json!({ 
                "period": period,
                "market_open": market_open,
                "asset_class": asset_class,
                "candles": formatted 
            })))
            
        },
        Err(e) => Err(BadRequest(Json(json!({"error": format!("DB error: {:?}", e)}))))
    }
}