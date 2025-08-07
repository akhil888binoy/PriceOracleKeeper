use crate::utils::helpersutils::{
    BINANCE_KEYS, BINANCE_SYMBOL_MAP, BYBIT_KEYS, BYBIT_SYMBOL_MAP, GATE_KEYS, GATE_SYMBOL_MAP, KUCOIN_KEYS, MEXC_KEYS, MEXC_SYMBOL_MAP, PRICES_MAPPINGS, PYTH_ID, PYTH_ID_TO_TOKEN_MAPPING, SUPPORTED_TOKENS, SYMBOL_TO_ADDRESS_MAPPING, SYMBOL_TO_DECIMAL_MAPPING
};


use crate::configs::envconfig::{CHAINID_MAP, ENV};

use crate::utils::responseinterfaceutils::{
    BybitPriceResponse,
    BinancePriceResponse, GatePriceResponse, KucoinPriceResponse, MEXCPriceResponse, ParclDetails, ParclIdResponse, ParclResponse, PriceData, PythResponse, SocketResponse0, SocketResponse1
}; 
use chrono::Utc;
use crate::entity::{prelude::*, *};
use reqwest::Client;
use sea_orm::entity::prelude::*;
use sea_orm::{DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use std::collections::HashMap;
extern crate rand;
use num_bigint::BigInt;
use rand::Rng; 
use tokio_tungstenite::tungstenite::protocol::Message;
use futures::{StreamExt, SinkExt}; 
use log::error;
use tokio_tungstenite::connect_async;
use tokio::time::{interval, Duration};
use super::helpersutils::{KRAKEN_KEYS, KRAKEN_SYMBOL_MAP, KUCOIN_SYMBOL_MAP};
use super::interfaceutils::AssetPricingInfo2;
use super::responseinterfaceutils::KrakenResponse;
use tokio;
use futures::future::join_all;
use std::future::Future;
use std::pin::Pin;
use crate::utils::market_hours::{get_asset_class, is_market_open};


const PRICE_DECIMALS: usize = 4;
const PRECISION: i32 = 10;

// pub async fn getMonadPriceKuru()-> Option<f64>{
//     let request = match "wss://ws.testnet.kuru.io/socket.io/?marketAddress=0xd3af145f1aa1a471b5f0f62c52cf8fcdc9ab55d3&EIO=4&transport=websocket".into_client_request(){
//         Ok(data)=>data,
//         Err(e)=>{
//             panic!("Error : {}", e);
           
//         }
//     };
//     let (ws_stream, response) = match connect_async(request).await{
//         Ok(res)=>res,
//         Err(e)=>{
//             panic!("Error : {}",e);
//         }
//     };
//     let (mut write, mut read) = ws_stream.split();

    
//     match write.send(Message::text(String::from("40"))).await{
//         Ok(res)=>res,
//         Err(e)=> {
//             panic!("Error : {}",e);
//         }
//     };

//     let mut ping_interval = interval(Duration::from_secs(25));
//     let mut ping_interval_ms = 25000;
//     let mut monadprice = 0.0;

//     while let Some(msg) = read.next().await{
//         match msg {
//             Ok(Message::Text(text))=>{
//                 let data = text.to_string();

//                 if data.starts_with("0") {
//                     let config: SocketResponse0 = match serde_json::from_str(&data[1..]){
//                         Ok(res)=>res,
//                         Err(e)=>{
//                             panic!("Error : {}",e);
//                             continue
//                         }
//                     };
//                     if let Some(interval_ms) = config.pingInterval {
//                         ping_interval_ms = interval_ms;
//                         ping_interval = interval(Duration::from_millis(ping_interval_ms));
//                     }  
//                     continue
//                 }else if data == "2" {
//                     match write.send(Message::text(String::from("3"))).await{
//                         Ok(res)=> res ,
//                         Err(e)=>{
//                             panic!("Error : {}",e);
//                             continue
//                         }
//                     };
//                     continue
//                 }else if data.starts_with("42[\"Price\"") {
//                     let pricedata: SocketResponse1 = match serde_json::from_str(&data[11..data.len()-1]){
//                         Ok(res)=>res,
//                         Err(e)=>{
//                             panic!("Error : {}",e);
//                         }
//                     };
//                     monadprice = pricedata.price;
//                 }else {
//                     continue
//                 }
//             },
//             Ok(Message::Close(_)) => return None,
//             Ok(_) => (),
//             Err(e) => {
//                 panic!("Error processing message: {}", e);
//             }
//         }
//         tokio::select! {
//             _ = ping_interval.tick() => {
//                 write.send(Message::text("2")).await.unwrap();
//             }
//             else => continue,
//         }    
//     }
//     eprintln!("Monad Price : {}", monadprice);
//     Some(monadprice)
// }

pub async fn getBeanExchangePrices()-> Option<f64> {
    let client = reqwest::Client::new();

    let response =  match client.get("https://linea-api-devnet2.bean.exchange/prices/tickers")
                                        .send()   
                                        .await{
                                            Ok(res)=>res,
                                            Err(e)=> {
                                                eprintln!("Error : Cannot get prices from bean {}",e) ;
                                                return None;
                                            }
                                        };

                            let response_data: Vec<PriceData> = match response.json().await{
                                Ok(data)=> data,
                                Err(e)=> {
                                    eprintln!("Error : PriceData {}", e);
                                    return None; 
                                }
                            };

                            let wmon_ticker = match response_data.iter().find(|t| t.token_symbol == "WMON"){
                                Some(data)=> data,
                                None => {
                                    eprintln!("Error : Respone doesnt have WMON");
                                    return None; 
                                }
                            };

                            let price_value = match wmon_ticker.price.parse::<f64>() {
                                Ok(res) => res,
                                Err(e) => {
                                    tracing::error!("Error parsing price: {}", e);
                                    std::process::exit(1);
                                }
                            };
                            
                            let decimals = match wmon_ticker.decission {
                                Some(res) => res,
                                None => {
                                    tracing::error!("No data for decission");
                                    std::process::exit(1);
                                }
                            };
                            
                            let price = price_value / 10f64.powi(decimals);
                            Some(price)
}


pub async fn getAverageMonadPrice()->Result<f64, Box<dyn std::error::Error>>{

    let beanPrice =  getBeanExchangePrices().await.unwrap_or(0.0);
    // let kuruPrice = getMonadPriceKuru().await.unwrap_or(0.0); 
    let activePrices = [beanPrice];
    let sumPrices: f64 = activePrices.iter().sum();
    let mean = sumPrices / activePrices.len().to_string().parse::<f64>().unwrap();

    let finalMean = (mean * 100.0).round() / 100.0;

    if finalMean == 0.0 {
        tracing::error!("Monad price is 0.0");
    }
    Ok(finalMean)
}
pub fn get_pyth_price_url() -> String {
    let mut pyth_url = String::from("https://hermes.pyth.network/v2/updates/price/latest?");
    let pyth_ids = match PYTH_ID.get(&ENV.NETWORK) {
        Some(ids) => ids,
        None => return pyth_url,
    };

    for (i, id) in pyth_ids.iter().enumerate() {
        if i > 0 {
            pyth_url.push('&');
        }
        pyth_url.push_str(&format!("ids[]={}", id.to_string()));
    }

    pyth_url
}


pub async fn getBinancePrices()-> Option<HashMap<String ,f64>>{
    let client = reqwest::Client::new();
    
    let response = match client
        .get("https://api4.binance.com/api/v3/ticker/price")
        .send()
        .await
    {
        Ok(res) => res,
        Err(e) => {
            eprintln!("Failed to fetch from Binance API: {}", e);
            return None; 
        }
    };


    let response_data: Vec<BinancePriceResponse> = match response.json().await{
        Ok(data)=> data,
        Err(e)=> {
            eprintln!("Error : BinancePriceResponse {}", e);
            return None; 
        }
    };   

    let keys = match BINANCE_KEYS.get(&ENV.NETWORK){
        Some(data) => data,
        None => {
            eprintln!("Failed to get BINANCE_KEYS");
            return None; 
        }
    };

    let symbolMap = match BINANCE_SYMBOL_MAP.get(&ENV.NETWORK){
        Some(data)=>data,
        None => {
            eprintln!("Failed to get BINANCE_SYMBOL_MAP");
            return None; 
        }
    };

    let pricesData : Vec<_> = response_data.iter().filter(|t| keys.contains(&t.symbol.as_str())).collect();
    let mut  result = HashMap::new();

    for item in pricesData {
        if symbolMap.get(item.symbol.as_str()).unwrap() == &"BTC" {
            result.insert("WBTC".to_string(), item.price.clone());
        }
        else if symbolMap.get(item.symbol.as_str()).unwrap() == &"ETH" {
            result.insert("WETH".to_string(), item.price.clone());
        }
        else {
            result.insert(symbolMap.get(item.symbol.as_str()).unwrap().to_string() , item.price.clone());
        }
    }
    // println!("Binance Result : {:?}", result);
    Some(result)

}


pub async fn getKucoinPrices()-> Option<HashMap<String , f64>>{

    let client = reqwest::Client::new();
    let response = match client.get("https://api.kucoin.com/api/v1/market/allTickers")
                                        .send()
                                        .await{
                                            Ok(res)=>res ,
                                            Err(e) => {
                                                eprintln!("Error: Cannot fetch kucoin api: {}", e);
                                                return None;
                                            }
                                        };

    let response_data: KucoinPriceResponse = match response.json().await{
        Ok(data)=> data,
            Err(e)=> {
                eprintln!("Error : KucoinPriceResponse {}",e);
                return None; 
            }
        };
        let keys = match KUCOIN_KEYS.get(&ENV.NETWORK){
            Some(data)=>data,
            None => {
                eprintln!("Failed to get KUCOIN_KEYS");
                return None; 
            }
        };
        let pricesData: Vec<_> = response_data.data.ticker.iter().filter(|t| keys.contains(&t.symbol.as_str())).collect();
        
        let symbolMap = match KUCOIN_SYMBOL_MAP.get(&ENV.NETWORK){
            Some(data)=>data,
            None => {
                eprintln!("Failed to get KUCOIN_SYMBOL_MAP");
                return None; 
            }
        };

        let mut  result = HashMap::new();

        for item in pricesData {
            if symbolMap.get(item.symbol.as_str()).unwrap() == &"BTC" {
                result.insert("WBTC".to_string(), (item.buy.unwrap() + item.sell.unwrap())  / 2.0);
            }
            else if symbolMap.get(item.symbol.as_str()).unwrap() == &"ETH" {
                result.insert("WETH".to_string(), (item.buy.unwrap() + item.sell.unwrap())  / 2.0);
            }
            else {
                result.insert(symbolMap.get(item.symbol.as_str()).unwrap().to_string() , (item.buy.unwrap()  + item.sell.unwrap()) / 2.0);
            }
        }
    
        // println!("Kucoin Result : {:?}", result);
        Some(result) 


}

pub async fn getMEXCprices()->Option< HashMap<String , f64>>{

    let client = reqwest::Client::new();
    
    let response = match client
        .get("https://api.mexc.com/api/v3/ticker/price")
        .send()
        .await
    {
        Ok(res) => res,
        Err(e) => {
            eprintln!("Failed to fetch from MEXC API: {}", e);
            return None; 
        }
    };


    let response_data: Vec<MEXCPriceResponse> = match response.json().await{
        Ok(data)=> data,
        Err(e)=> {
            eprintln!(" Error : MEXCPriceResponse {}", e);
            return None; 
        }
    };

    let keys = match MEXC_KEYS.get(&ENV.NETWORK){
        Some(data) => data,
        None => {
            eprintln!("Failed to get MEXC_KEYS");
            return None; 
        }
    };

    let symbolMap = match MEXC_SYMBOL_MAP.get(&ENV.NETWORK){
        Some(data)=>data,
        None => {
            eprintln!("Failed to get MEXC_SYMBOL_MAP");
            return None; 
        }
    };

    let pricesData : Vec<_> = response_data.iter().filter(|t| keys.contains(&t.symbol.as_str())).collect();
    let mut  result = HashMap::new();

    for item in pricesData {
        if symbolMap.get(item.symbol.as_str()).unwrap() == &"BTC" {
            result.insert("WBTC".to_string(), item.price.clone());
        }
        else if symbolMap.get(item.symbol.as_str()).unwrap() == &"ETH" {
            result.insert("WETH".to_string(), item.price.clone());
        }
        else {
            result.insert(symbolMap.get(item.symbol.as_str()).unwrap().to_string() , item.price.clone());
        }
    }
    // println!("MEXC Result : {:?}", result);
    Some(result)
}


pub async fn getGatePrices()->Option< HashMap<String , f64>>{

    let client = reqwest::Client::new();
    
    let response = match client
        .get("https://api.gateio.ws/api/v4/spot/tickers")
        .send()
        .await
    {
        Ok(res) => res,
        Err(e) => {
            eprintln!("Failed to fetch from Gate API: {}", e);
            return None; 
        }
    };


    let response_data: Vec<GatePriceResponse> = match response.json().await{
        Ok(data)=> data,
        Err(e)=> {
            eprintln!("Cannot fetch response {}" , e);
            return None;
        }
    };

    let keys = match GATE_KEYS.get(&ENV.NETWORK){
        Some(data) => data,
        None => {
            eprintln!("Cannot get GATE_KEYS");
            return None;
        }
    };

    let symbolMap = match GATE_SYMBOL_MAP.get(&ENV.NETWORK){
        Some(data)=>data,
        None => {
            eprintln!("Cannot get GATE_SYMBOL_MAP");
            return None;
        }
    };

    let pricesData : Vec<_> = response_data.iter().filter(|t| keys.contains(&t.currency_pair.as_str())).collect();
    let mut  result = HashMap::new();

    for item in pricesData {
        if symbolMap.get(item.currency_pair.as_str()).unwrap() == &"BTC" {
            result.insert("WBTC".to_string(), item.last.clone());
        }
        else if symbolMap.get(item.currency_pair.as_str()).unwrap() == &"ETH" {
            result.insert("WETH".to_string(), item.last.clone());
        }
        else {
            result.insert(symbolMap.get(item.currency_pair.as_str()).unwrap().to_string() , item.last.clone());
        }
    }

    // println!("Gate Result : {:?}", result);
    Some(result)
}


pub async fn getBybitPrices()-> Option< HashMap<String , f64>>{

    let client = reqwest::Client::new();
    
    let response = match client
        .get("https://api.bybit.com/v5/market/tickers?category=spot")
        .send()
        .await
    {
        Ok(res) => res,
        Err(e) => {
            eprintln!("Failed to fetch from Bybit API: {}", e);
            return None; 
        }
    };


    let raw_data: BybitPriceResponse = match response.json().await{
        Ok(data)=> data,
        Err(e)=> {
            eprintln!("Erro : Cannot fetch response {}",e);
            return None;
        }
    };

   let  response_data = raw_data.result.list;

    let keys = match BYBIT_KEYS.get(&ENV.NETWORK){
        Some(data) => data,
        None => {
            eprintln!("Cannot fetch response BYBIT_KEYS");
            return None;
        }
    };

    let symbolMap = match BYBIT_SYMBOL_MAP.get(&ENV.NETWORK){
        Some(data)=>data,
        None => {
            eprintln!("Cannot fetch response BYBIT_SYMBOL_MAP");
            return None;
        }
    };

    let pricesData : Vec<_> = response_data.iter().filter(|t| keys.contains(&t.symbol.as_str())).collect();
    let mut  result = HashMap::new();

    for item in pricesData {
        if symbolMap.get(item.symbol.as_str()).unwrap() == &"BTC" {
            result.insert("WBTC".to_string(), item.lastPrice.clone());
        }
        else if symbolMap.get(item.symbol.as_str()).unwrap() == &"ETH" {
            result.insert("WETH".to_string(), item.lastPrice.clone());
        }
        else {
            result.insert(symbolMap.get(item.symbol.as_str()).unwrap().to_string() , item.lastPrice.clone());
        }
    }

    // println!("Bybit Result : {:?}", result);
    Some(result)
}



pub async fn getKrakenPrices()-> Option<HashMap<String ,f64>>{

    let client = reqwest::Client::new();
     
    let response = match client
        .get("https://api.kraken.com/0/public/Ticker")
        .send()
        .await
    {
        Ok(res) => res,
        Err(e) => {
            eprintln!("Failed to fetch from Kraken API: {}", e);
            return None; 
        }
    };


    let raw_data: KrakenResponse = match response.json().await{
        Ok(data)=> data,
        Err(e)=> {
            eprintln!("Cannot fetch response {}" , e);
            return None;
        }
    }; 
    let krakenData = raw_data.result;

    let keys  = match KRAKEN_KEYS.get(&ENV.NETWORK){
        Some(data) => data,
        None => {
            eprintln!("Cannot  get KRAKEN_KEYS ");
            return None;
        }
    };

    let symbolMap = match KRAKEN_SYMBOL_MAP.get(&ENV.NETWORK){
        Some(data)=>data,
        None => {
            eprintln!("Cannot get KRAKEN_SYMBOL_MAP ");
            return None;
        }
    };

    let mut pricesData = HashMap::new();

    for key in keys.iter(){
        pricesData.insert(symbolMap.get(key).unwrap().to_string(), krakenData.get(key.clone()).unwrap().c[0].clone());
    }
    let mut result = HashMap::new();

    for (symbol , price ) in pricesData{
        if symbol == "BTC".to_string(){
            result.insert("WBTC".to_string(), price.parse::<f64>().unwrap());
        }
        else if symbol == "ETH".to_string(){
            result.insert("WETH".to_string(), price.parse::<f64>().unwrap());
        }
        else{
            result.insert(symbol,price.parse::<f64>().unwrap());
        }
    }
    // println!("Kraken result : {:?}", result);
    Some(result)

}


pub async fn get_pyth_prices() -> Option<HashMap<String, f64>> {
    let mut result: HashMap<String, f64> = HashMap::new();

    let pyth_id_to_token_mapping = match PYTH_ID_TO_TOKEN_MAPPING.get(&ENV.NETWORK) {
        Some(ids) => ids,
        None => {
            eprintln!("Cannot get PYTH_ID_TO_TOKEN_MAPPING ");
            return None;
        },
    };

    let client = reqwest::Client::new();
    let response = match client.get(get_pyth_price_url()).send().await{
        Ok(res) => res,
        Err(e) => {
            eprintln!("Error : Cannot fetch pyth prices {}",e);
            return None;
        }
    };

    

    let response_data: PythResponse = match response.json().await{
        Ok(data)=> data,
        Err(e)=>{
            eprintln!("Cannot fetch response {}" , e);
            return None;
        }
    }; 


    for price_data in response_data.parsed.iter() {
        if let Some(token) = pyth_id_to_token_mapping.get(&*price_data.id) {
            let adjusted_price = (price_data.price.price.parse::<f64>().unwrap())
                * (10f64).powi(price_data.price.expo);
            result.insert(token.to_string(), adjusted_price);

            if token.to_string() == "BTC" {
                result.insert(
                    "WBTC".to_string(),
                    price_data.price.price.parse::<f64>().unwrap() / 10f64.powi(8),
                );
            }
            if token.to_string() == "ETH" {
                result.insert(
                    "WETH".to_string(),
                    price_data.price.price.parse::<f64>().unwrap() / 10f64.powi(8),
                );
            }
        }
    }
    // println!("Pyth Result : {:?}", result);

    Some(result)
}

pub async fn fetch_all_parcl_ids() -> Result<Vec<i64>, Box<dyn std::error::Error>> {
    let url = "https://parcl-api.com/v1/metadata/parcl-ids";
    let client = reqwest::Client::new();

    let response = client
        .get(url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36")
        .header("Origin", "https://app.parcl.co")
        .header("Referer", "https://app.parcl.co/")
        .send()
        .await?;

    if response.status() != reqwest::StatusCode::OK {
        eprintln!(
            "Failed to retrieve data. Status code: {}",
            response.status()
        );
        return Err("Failed to retrieve data".into());
    }

    let response_data: ParclIdResponse = response.json().await?;
    Ok(response_data.ids)
}

#[derive(serde::Serialize)]
pub struct Param {
    pub id: String,
}

pub async fn fetch_parcl_details(
    parcl_ids: Vec<String>,
) -> Result<HashMap<String, ParclDetails>, Box<dyn std::error::Error>> {
    let url = "https://parcl-api.com/v1/real-estate-data/parcl-info";
    let client = reqwest::Client::new();
    let mut parcl_map: HashMap<String, ParclDetails> = HashMap::new();

    for parcl_id in parcl_ids {
        let params = Param {
            id: parcl_id.clone(),
        };

        let response = client
            .get(url)
            .query(&params)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36")
            .header("Origin", "https://app.parcl.co")
            .header("Referer", "https://app.parcl.co/")
            .send()
            .await?;

        if response.status() != reqwest::StatusCode::OK {
            eprintln!(
                "Failed to retrieve data for Parcel ID {}. Status code: {}",
                parcl_id,
                response.status()
            );
            continue;
        }

        let response_data: ParclResponse = response.json().await?;
        let parcl_details = ParclDetails {
            parcl_id: parcl_id.clone(),
            name: response_data.info.name,
            current_price: response_data.info.current_price.to_string(),
        };

        parcl_map.insert(parcl_id, parcl_details);
    }

    Ok(parcl_map)
}

type BoxedFuture<'a> = Pin<Box<dyn Future<Output = Option<HashMap<String, f64>>> + Send + 'a>>;

fn collect_futures<'a>() -> Vec<BoxedFuture<'a>> {
    let binance = getBinancePrices(); 
    let kucoin = getKucoinPrices();   
    let mexc = getMEXCprices();
    let gate = getGatePrices();
    let bybit = getBybitPrices();
    let kraken = getKrakenPrices();
    let pyth = get_pyth_prices();
    
    vec![
        Box::pin(binance), 
        Box::pin(kucoin),
        Box::pin(mexc),
        Box::pin(gate),
        Box::pin(bybit),
        Box::pin(kraken),
        Box::pin(pyth),

    ]
}

pub async fn gathertokenprices() -> Result<HashMap<String, Vec<f64>>, Box<dyn std::error::Error>> {

    let results = join_all(collect_futures()).await;

    let responses: Vec<HashMap<String, f64>> = results.into_iter().flatten().collect();


    // println!("Raw response : {:?}", rawresponse);


    let mut prices: HashMap<String, Vec<f64>> = match PRICES_MAPPINGS.get(ENV.NETWORK.as_str()) {
        Some(map) => map
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(), // Convert keys to `String`
        None => {
            eprintln!("No price mappings found for network: {}", ENV.NETWORK);
            return Err("Network not found".into());
        }
    };

    for response  in responses{
        for (key , value ) in response {
            let key_str = key.to_string(); 
            if let Some(vec) = prices.get_mut(&key_str) {
                    vec.push(value);
            }
        }
    }

    let monadPrice = match getAverageMonadPrice().await{
        Ok(data) =>data,
        Err(e)=> panic!("Cannot get average monad price : {}",e) 
    };

    if let Some(vec) = prices.get_mut("MON"){
        vec.push(monadPrice);
    }
    if let Some(vec) = prices.get_mut("WMON"){
        vec.push(monadPrice);
    }
    Ok(prices)
}

pub async fn get_token_prices() -> Result<HashMap<String, f64>, Box<dyn std::error::Error>> {
    let prices = match gathertokenprices().await {
        Ok(data) => data,
        Err(e) => {
            panic!("Error getting exchange prices: {}", e);
        }
    };

    let mut rng = rand::rng();
    let mut result: HashMap<String, f64> = HashMap::new();

    for (key, token_prices) in prices {
        let mut token_prices = token_prices.clone();

        if token_prices.len() > 2 {
            token_prices.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            token_prices.pop();
            token_prices.remove(0);
        }

        let mut price_sum: f64 = 0.0;
        let mut weight_sum: u32 = 0;

        for price in &token_prices {
            let weight = rng.random_range(10..20);
            weight_sum += weight;
            price_sum += price * weight as f64;
        }

        if price_sum == 0.0 {
            println!("Token skipped: {}", key);
            continue;
        }

        if is_market_open(&key) {
            result.insert(key.clone(), price_sum / weight_sum as f64);
            }
        
    }

    Ok(result)
}


pub async fn gettokenpricesfromdb(db: &DatabaseConnection) -> Result<HashMap<&str, f32>, DbErr> {
    let mut grouped_tokens = HashMap::new();
    let mut result = HashMap::new();
    let mut supportedfinaltokens = Vec::new();

    let supportedtokens = match SUPPORTED_TOKENS.get(&ENV.NETWORK) {
        Some(data) => data.clone(),
        None => panic!("Error : Cannot get tokens"),
    };


    // let supportedrealestatetokens = vec![
    //     "CLT", "DEN", "MIA", "TPA", "MIAB", "NYC", "LAX", "SAN", "SOLB", "SFO", "LAS", "PIT",
    //     "PHL", "AUS", "DFW", "IAH", "ATL", "SEA", "PHX", "CHI", "BOS", "PDX", "WDC", "BKN", "USA",
    //     "PARIS", "LCY", "CHIR", "DENR", "USDR",
    // ];


    for token in supportedtokens {
            supportedfinaltokens.push(token);
    }
    let mut token_addresses = Vec::new();

    for token_symbol in supportedfinaltokens.clone() {
        let tokenaddress = match SYMBOL_TO_ADDRESS_MAPPING.get(token_symbol) {
            Some(data) => data,
            None => panic!("Error : Cannot get address"),
        };
        token_addresses.push(tokenaddress.to_string());
    }

    // let mut real_estate_token_address = Vec::new();

    // if ENV.NETWORK == "bitlayer_testnet".to_string() {
    //     for token_symbol in supportedrealestatetokens.clone() {
    //         let realestatetoken = match SYMBOL_TO_ADDRESS_MAPPING.get(token_symbol) {
    //             Some(data) => data,
    //             None => panic!("Error : Cannot get token symbol"),
    //         };
    //         real_estate_token_address.push(realestatetoken.to_string());
    //     }
    // }
    let chainid = match CHAINID_MAP.get(&ENV.NETWORK) {
        Some(data) => data,
        None => panic!("Error : Cannot get chainid"),
    };

    // Get regular token prices (1m period)
    let tokens_data = PriceCandle::find()
        .filter(price_candle::Column::Token.is_in(token_addresses.clone()))
        .filter(price_candle::Column::Period.eq("1m"))
        .filter(price_candle::Column::ChainId.eq(chainid.clone()))
        .order_by_desc(price_candle::Column::Timestamp)
        .all(db)
        .await;

    // Group by token and get latest close price
    let tokens_data = match tokens_data {
        Ok(data) => data,
        Err(_) => panic!("Error : Cannot get data from DB"),
    };

    for candle in tokens_data {
        grouped_tokens
            .entry(candle.token.clone()) // Use token as key
            .or_insert(candle.close); // Store just the close price
    }

    // Map to token symbols
    for (token_addr, close) in grouped_tokens {
        if let Some(index) = token_addresses.iter().position(|x| x == &token_addr) {
            if let Some(token_symbol) = supportedfinaltokens.get(index) {
                result.insert(*token_symbol, close);
            }
        }
    }

    // // Get real estate token prices (1d period)
    // let realestatedata = PriceCandle::find()
    //     .filter(price_candle::Column::Token.is_in(real_estate_token_address.clone()))
    //     .filter(price_candle::Column::Period.eq("1d"))
    //     .filter(price_candle::Column::ChainId.eq(chainid.clone()))
    //     .order_by_desc(price_candle::Column::Timestamp)
    //     .all(db)
    //     .await;

    // let real_estate_data = match realestatedata {
    //     Ok(data) => data,
    //     Err(_) => panic!("Error: Cannot get data form DB"),
    // };

    // Group by token and get latest close price
    // let mut grouped_real_estate = HashMap::new();

    // for candle in real_estate_data {
    //     grouped_real_estate
    //         .entry(candle.token.clone())
    //         .or_insert(candle.close);
    // }

    // Map to token symbols
    // for (token_addr, close) in grouped_real_estate {
    //     if let Some(index) = real_estate_token_address.iter().position(|x| x == &token_addr) {
    //             result.insert(token_symbol, close);
    //     }
    // }

    Ok(result)
}

pub async fn calculate_price_decimals(price: f32) -> Option<usize> {
    if price > 1.0 {
        return Some(PRICE_DECIMALS);
    } else {
        let price_string = price.to_string();

        if let Some(starting_index_exponential) = price_string.find("e") {
            let exponent_char = price_string.chars().nth(starting_index_exponential + 2)?;

            let exponent_digit = exponent_char.to_digit(10)? as usize;

            Some(exponent_digit - 1 + PRICE_DECIMALS)
        } else if let Some(starting_index) = price_string.find(".") {
            let mut trailing_zeroes = 0;
            for c in price_string[starting_index + 1..].chars() {
                match c {
                    '0' => trailing_zeroes += 1,
                    _ => break,
                }
            }

            Some(trailing_zeroes + PRICE_DECIMALS)
        } else {
            return Some(0);
        }
    }
}

pub async fn get_token_prices_filtered(db: &DatabaseConnection) -> Vec<AssetPricingInfo2> {
    let token_prices = match gettokenpricesfromdb(db).await {
        Ok(data) => data,
        Err(_) => panic!("Error : Cannot get token prices form DB"),
    };

    let mut token_prices_array = Vec::new();

    let timestamp = Utc::now().timestamp_millis();

    for (token, price) in token_prices {
        let asset_price: i64 = (price as f64 * 10f64.powi(PRECISION)).round() as i64;

        
        let asset_price_bigint = BigInt::from(asset_price);
        let asset_decimals = match SYMBOL_TO_DECIMAL_MAPPING.get(token) {
            Some(&decimals) => decimals,
            None => panic!("Error: Asset not found in mapping"),
        }; 

        let power = asset_decimals as i32 - PRECISION as i32;
        let scale_factor = BigInt::from(10).pow(power as u32);

        let token_price = asset_price_bigint * scale_factor;

        let asset_class = get_asset_class(token);

        let token_prices_filtered = AssetPricingInfo2 {
            tokenAddress: SYMBOL_TO_ADDRESS_MAPPING.get(token).unwrap().to_string(),
            tokenSymbol: token.to_string(),
            minPrice: Some(token_price.to_string()),
            maxPrice: Some(token_price.to_string()),
            updatedAt: timestamp,   
            priceDecimals: calculate_price_decimals(price).await.unwrap() as f32,
            asset_class : asset_class.to_string(),
        };

        token_prices_array.push(token_prices_filtered);
    }
    token_prices_array
}
