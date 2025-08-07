use controllers::IncentivesStip::get_dummy_data;
use controllers::PriceCandles::get_price_candles;
use controllers::PriceTickers::getPriceTickers;
use controllers::Prices24h::get_price24h;
use controllers::ReportUI::report_ui;
use jobs::index::run_price_submitter;
use rocket::{get, launch, routes, Build, Rocket};
use sea_orm::DatabaseConnection;
use std::env;
use dotenv::dotenv;
use sea_orm::*;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};
use tracing_appender::rolling;
use std::path::Path;


pub mod jobs;
pub mod utils;
pub mod configs;
pub mod assets;
pub mod data;
pub mod controllers;
pub mod entity;


use crate::configs::cors::make_cors;

pub struct DbConnection(pub DatabaseConnection);

#[get("/")]
fn hello() -> &'static str {
    "Monad Keeper"
}

async fn init_db() -> DbConnection {
    dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db = match Database::connect(&db_url)
        .await{
            Ok(res)=> res,
            Err(e)=> {
                tracing::error!("Db error : {}",e);
                std::process::exit(1);
            }   
        };

    DbConnection(db)
} 

#[rocket::main]
async fn main() -> Result<(), rocket::Error> {
    // Setup database
    let db = init_db().await;
    let db_clone = db.0.clone();

    // Configure Rocket
    let rocket = rocket::build()
        .attach(make_cors())
        .manage(db)
        .mount("/", routes![hello, get_dummy_data, report_ui])
        .mount("/prices", routes![get_price_candles, get_price24h, getPriceTickers]);

    // Run Rocket + background job concurrently
    tokio::select! {
        _ = async {
            if let Err(e) = run_price_submitter(db_clone).await {
                tracing::error!("FATAL: Background task failed: {:?}", e);
                std::process::exit(1);
            }
        } => {},
        _ = rocket.launch() => {},
    }

    Ok(())
}

