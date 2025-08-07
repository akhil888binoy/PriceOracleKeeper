use chrono::{Datelike, NaiveDate, NaiveTime, Utc, Weekday};
use chrono_tz::America::New_York;
use std::collections::HashMap;
use once_cell::sync::Lazy;

#[derive(Debug, Clone)]
pub struct MarketHours {
    pub open: NaiveTime,
    pub close: NaiveTime,
    pub working_days: Vec<Weekday>,
    pub timezone: chrono_tz::Tz, // Use chrono-tz crate
}

#[derive(Debug)]
pub struct MarketSchedule {
    pub forex: MarketHours,
    pub commodities: MarketHours,
    pub stocks: MarketHours,
    pub crypto: MarketHours,
    // Add more asset classes as needed
}

impl MarketSchedule {
    pub fn new() -> Self {
        MarketSchedule {
                forex: MarketHours {
                open: NaiveTime::from_hms_opt(17, 0, 0).unwrap(),  // 5 PM ET Sunday
                close: NaiveTime::from_hms_opt(17, 0, 0).unwrap(), // 5 PM ET Friday
                working_days: vec![
                    Weekday::Sun, // Forex opens Sunday
                    Weekday::Mon,
                    Weekday::Tue,
                    Weekday::Wed,
                    Weekday::Thu,
                    Weekday::Fri,
                ],
                timezone: New_York, // Use New York as reference for Forex open/close
            },

            commodities: MarketHours {
                open: NaiveTime::from_hms_opt(0, 0, 0).unwrap(),  // Midnight UTC
                close: NaiveTime::from_hms_opt(23, 59, 59).unwrap(), // 11:59 PM UTC
                working_days: vec![
                    Weekday::Mon,
                    Weekday::Tue,
                    Weekday::Wed,
                    Weekday::Thu,
                    Weekday::Fri,
                ],
                timezone: chrono_tz::America::New_York,
            },
            stocks: MarketHours {
                open: NaiveTime::from_hms_opt(14, 30, 0).unwrap(),  // 9:30 AM EST
                close: NaiveTime::from_hms_opt(21, 0, 0).unwrap(),  // 4:00 PM EST
                working_days: vec![
                    Weekday::Mon,
                    Weekday::Tue,
                    Weekday::Wed,
                    Weekday::Thu,
                    Weekday::Fri,
                ],
                timezone: chrono_tz::America::New_York,
            },
            crypto: MarketHours {
                open: NaiveTime::from_hms_opt(0, 0, 0).unwrap(),  // Midnight UTC
                close: NaiveTime::from_hms_opt(23, 59, 59).unwrap(), // 11:59 PM UTC
                working_days: vec![
                    Weekday::Mon,
                    Weekday::Tue,
                    Weekday::Wed,
                    Weekday::Thu,
                    Weekday::Fri,
                    Weekday::Sat,
                    Weekday::Sun,
                ],
                timezone: chrono_tz::UTC,
            },
        }
    }
}


static HOLIDAYS: Lazy<HashMap<&'static str, Vec<NaiveDate>>> = Lazy::new(|| {
    let mut m = HashMap::new();

    // U.S. Stock Market Holidays 2025
    m.insert("stocks", vec![
        NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),  // New Year's Day
        NaiveDate::from_ymd_opt(2025, 1, 9).unwrap(),  // National Day of Mourning (Jimmy Carter)
        NaiveDate::from_ymd_opt(2025, 1, 20).unwrap(), // Martin Luther King Jr. Day
        NaiveDate::from_ymd_opt(2025, 2, 17).unwrap(), // Presidents' Day
        NaiveDate::from_ymd_opt(2025, 4, 18).unwrap(), // Good Friday
        NaiveDate::from_ymd_opt(2025, 5, 26).unwrap(), // Memorial Day
        NaiveDate::from_ymd_opt(2025, 6, 19).unwrap(), // Juneteenth National Independence Day
        NaiveDate::from_ymd_opt(2025, 7, 4).unwrap(),  // Independence Day
        NaiveDate::from_ymd_opt(2025, 9, 1).unwrap(),  // Labor Day
        NaiveDate::from_ymd_opt(2025, 11, 27).unwrap(),// Thanksgiving Day
        NaiveDate::from_ymd_opt(2025, 12, 25).unwrap(),// Christmas Day
    ]);

    // Forex Market Holidays 2025 (U.S. impact only)
    m.insert("forex", vec![
        NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),  // New Year's Day
        NaiveDate::from_ymd_opt(2025, 1, 20).unwrap(), // Martin Luther King Jr. Day
        NaiveDate::from_ymd_opt(2025, 2, 17).unwrap(), // Presidents' Day
        NaiveDate::from_ymd_opt(2025, 4, 18).unwrap(), // Good Friday
        NaiveDate::from_ymd_opt(2025, 5, 26).unwrap(), // Memorial Day
        NaiveDate::from_ymd_opt(2025, 6, 19).unwrap(), // Juneteenth National Independence Day
        NaiveDate::from_ymd_opt(2025, 7, 4).unwrap(),  // Independence Day
        NaiveDate::from_ymd_opt(2025, 9, 1).unwrap(),  // Labor Day
        NaiveDate::from_ymd_opt(2025, 11, 27).unwrap(),// Thanksgiving Day
        NaiveDate::from_ymd_opt(2025, 12, 25).unwrap(),// Christmas Day
    ]);

    m
});

static SYMBOL_TO_ASSET_CLASS: Lazy<HashMap<&str, &str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    
    // Crypto
    m.insert("WBTC", "crypto");
    m.insert("WMON", "crypto");
    m.insert("MON", "crypto");
    m.insert("USDC", "crypto");
    
    // Stocks
    m.insert("AAPL", "stocks");
    m.insert("GOOGL", "stocks");
    m.insert("AMZN", "stocks");
    m.insert("MSFT", "stocks");
    m.insert("TSLA", "stocks");
    m.insert("META", "stocks");
    m.insert("NVDA", "stocks");
    
    // Commodities
    m.insert("XAG", "commodities");
    m.insert("XAU", "commodities");
    m.insert("WTIIM", "commodities");
    
    // Forex
    m.insert("EUR", "forex");
    m.insert("AUD", "forex");
    m.insert("GBP", "forex");
    m.insert("JPY", "forex");
    m.insert("CHF", "forex");
    
    m
});

pub fn is_market_holiday(asset_class: &str, date: NaiveDate) -> bool {
    HOLIDAYS.get(asset_class)
        .map_or(false, |holidays| holidays.contains(&date))
}

pub fn get_asset_class(symbol: &str) -> &str {
    SYMBOL_TO_ASSET_CLASS.get(symbol)
        .copied()
        .unwrap_or("crypto") 
}


pub fn is_market_open(symbol: &str) -> bool {
    let asset_class = get_asset_class(symbol);
    let schedule = MarketSchedule::new();
    
    let market_hours = match asset_class {
        "forex" => {
            let now = Utc::now().with_timezone(&New_York);
            let current_weekday = now.weekday();
            
            // Forex is closed all day Saturday and Sunday before 5PM ET
            if current_weekday == Weekday::Sat {
                return false;
            }
            if current_weekday == Weekday::Sun && now.time() < NaiveTime::from_hms_opt(17, 0, 0).unwrap() {
                return false;
            }
            
            // Forex closes Friday at 5PM ET
            if current_weekday == Weekday::Fri && now.time() >= NaiveTime::from_hms_opt(17, 0, 0).unwrap() {
                return false;
            }
            
            // Check holidays if within trading days
            let current_date = now.date_naive();
            if is_market_holiday(asset_class, current_date) {
                return false;
            }
            
            return true;
        },
        "commodities" => &schedule.commodities,
        "stocks" => &schedule.stocks,
        "crypto" => &schedule.crypto,
        _ => return true, // Default to open if asset class unknown
    };

    // Convert current time to market timezone
    let now = Utc::now().with_timezone(&market_hours.timezone);
    let current_date = now.date_naive();
    
    // Check if today is a holiday
    if is_market_holiday(asset_class, current_date) {
        return false;
    }

    // Check if today is a working day
    if !market_hours.working_days.contains(&now.weekday()) {
        return false;
    }

    // Check if within trading hours
    let current_time = now.time();
    current_time >= market_hours.open && current_time <= market_hours.close
}
