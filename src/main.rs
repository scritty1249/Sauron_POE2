pub mod objects;
pub mod api;
pub mod trade;

use api::{
    get_cxdata,
    send_push_notif
};
use objects::poe2::{ExchangeMarkets, League};
use objects::config::{read_cfg, AccessToken, Settings};
use trade::analyze;

#[derive(Debug, strum_macros::EnumString, strum_macros::VariantNames)]
#[strum(serialize_all="lowercase")]
enum TimestampHourOptions {
    Current,
    Previous,
    Next
}
fn get_epoch_s(timestamp_option: &TimestampHourOptions) -> u64 {
    let timestamp: f64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
    let timestamp: u64 = match timestamp_option {
        TimestampHourOptions::Previous => ((timestamp / 3600.0) - 1.0) as u64 * 3600,
        TimestampHourOptions::Current => ((timestamp / 3600.0) - 1.0) as u64 * 3600,
        TimestampHourOptions::Next => (timestamp / 3600.0).ceil() as u64 * 3600
    };
    return timestamp
}



pub fn pretty_time(epoch_seconds: u64) -> String {
    use chrono::{DateTime, Utc, Local, TimeZone};

    let dt_local: DateTime<Local> = Utc.timestamp_opt(epoch_seconds as i64, 0).unwrap().with_timezone(&Local);

    // Custom format
    let formatted_string_custom = dt_local.format("%A %B %e, %-l:%M %p (%Z %Y)").to_string();
    return formatted_string_custom
}


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Grab access tokens
    let cfg = read_cfg("./config.json")?;
    let AccessToken::Token(poe2_token) = cfg.poe2_token();
    let AccessToken::Token(push_token) = cfg.push_token();

    // Grab settings
    let settings: &Settings = cfg.settings();

    // Get hourly interval to build URL
    // From API docs:
    // "Note that the responses from this endpoint are purely historical and that there isn't any way to get data from the current hour"
    let timestamp: u64 = get_epoch_s(&TimestampHourOptions::Previous);
    
    println!("Timestamp set to: {}", pretty_time(timestamp));
    // Send request, process response
    let resp: ExchangeMarkets = get_cxdata(&poe2_token, &timestamp)?;

    // Do stuff
    
    let market = analyze::get_trade(League::get_latest(), "exalted".to_string(), "divine".to_string(), &resp.markets).unwrap();
    println!("{:#?}", market);
    println!("Average Ratio {:#?}", analyze::average_ratio(market.lowest_ratio.clone(), market.highest_ratio.clone())?);
    let data: String = format!("Average Ratio {:#?}", analyze::average_ratio(market.lowest_ratio.clone(), market.highest_ratio.clone())?);
    send_push_notif(&push_token,
        objects::pushover::MessageParameters {
            user: settings.user.to_string(),
            message: format!("Pricing Data\n{}", &data).to_string(),
            sound: settings.sound.to_owned(),
            title: Some(("SAURON_POE2 | ".to_owned() + &pretty_time(timestamp)).to_string())
        }
    )?;
    std::fs::write("./.test-output.json", serde_json::to_string_pretty(&resp).unwrap()).expect("Should be able to write");

    Ok(())
}
