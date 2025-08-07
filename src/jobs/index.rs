

use crate::jobs::pricesubmitter::submit_prices;
use sea_orm::*;
use std::time::Duration;  
use chrono;             
use tokio;
use tokio::time::sleep;
use tracing::{error, info, warn};
use std::sync::Arc;

const PRICE_INTERVAL: Duration = Duration::from_secs(5);
const MAX_RETRIES: u32 = 3;
const RETRY_BACKOFF: Duration = Duration::from_secs(1);

pub async fn run_price_submitter(db: DatabaseConnection) -> Result<(), DbErr> {
    let db = Arc::new(db); // Thread-safe reference counting
    
    loop {
        let mut retries = 0;
        let result = loop {
            match submit_prices(&db).await {
                Ok(_) => break Ok(()),
                Err(e) if retries >= MAX_RETRIES => break Err(e),
                Err(e) => {
                    warn!("Price submit failed (attempt {}): {}", retries + 1, e);
                    retries += 1;
                    sleep(RETRY_BACKOFF * retries).await;
                }
            }
        };

        match result {
            Ok(_) => info!("Successfully submitted prices at {}", chrono::Local::now()),
            Err(e) => error!("Fatal error submitting prices: {}", e),
        }

        // Critical: Isolated sleep outside retry logic
        sleep(PRICE_INTERVAL).await;

        between_cycles_cleanup(&db).await;

        #[cfg(feature = "sqlx-postgres")]
        sqlx_pool_cleanup(&db).await;

        // Explicit cleanup between cycles
        tokio::task::yield_now().await;
    }
}



async fn between_cycles_cleanup(db: &DatabaseConnection) {
    // 1. Check connection health by executing a simple query
    if let Err(e) = db.execute_unprepared("SELECT 1").await {
        warn!("Database connection health check failed: {}", e);
    }

    // 2. Log memory statistics (Linux-specific)
    if cfg!(target_os = "linux") {
        if let Ok(usage) = get_memory_usage() {
            info!("Memory usage: {}MB resident", usage / 1024 / 1024);
        }
    }

    // 3. Force Tokio to reclaim resources
    tokio::task::consume_budget().await;
}

// For SQLx-based connection pools (if you're using SQLx directly)
#[cfg(feature = "sqlx-postgres")]
async fn sqlx_pool_cleanup(db: &DatabaseConnection) {
    use sqlx::PgConnection;
    
    if let Ok(raw_conn) = db.get_connection() {
        if let Some(pool) = raw_conn.downcast_ref::<sqlx::PgPool>() {
            let status = pool.status();
            debug!(
                "SQLx Pool Status: idle={}, active={}",
                status.idle,
                status.active
            );
        }
    }
}

fn get_memory_usage() -> Result<usize, std::io::Error> {
    // Read from /proc/self/statm
    // Format: total_size resident_size shared_size text_size lib_data_size ...
    let statm = std::fs::read_to_string("/proc/self/statm")?;
    
    statm.split_whitespace()
        .nth(1) // Get resident memory size (second field)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Failed to parse memory info"
        ))
}