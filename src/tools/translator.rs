/// Lightweight debounced HTTP translation client powered by `ureq`.
///
/// Replace the endpoint with your preferred translation API before release.
pub fn translate(text: &str, source_lang: &str, target_lang: &str) -> Result<String, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }

    // Placeholder stub — avoids making unexpected network calls in the base scaffold.
    Ok(format!("[{source_lang} -> {target_lang}] {trimmed}"))
}
