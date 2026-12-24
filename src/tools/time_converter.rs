use chrono::Utc;
use chrono_tz::Tz;

/// Converts the current UTC time to a target IANA timezone offline.
pub fn convert_now(tz_name: &str) -> Result<String, String> {
    let tz: Tz = tz_name
        .parse()
        .map_err(|_| format!("Unknown timezone: {tz_name}"))?;
    let local = Utc::now().with_timezone(&tz);
    Ok(local.format("%Y-%m-%d %H:%M %Z").to_string())
}

/// Returns a compact UTC + IST summary for initial drawer display.
pub fn current_summary() -> String {
    let utc = Utc::now().format("%H:%M UTC").to_string();
    let ist = convert_now("Asia/Kolkata").unwrap_or_else(|_| "—".to_string());
    format!("{utc}  |  {ist}")
}
