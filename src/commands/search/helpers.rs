use std::error::Error;
use std::fmt::Display;

use crate::api;
use crate::out_println;
use crate::output::{OutputConfig, format_template};

/// Responses contain a path and query, but the request takes only the cursor.
/// Never follow the supplied URL or forward unrelated parameters.
pub(super) fn next_token(value: &str) -> Result<String, String> {
    if value.trim().is_empty() {
        return Err("--next cannot be empty".into());
    }
    if !value.starts_with('?')
        && !value.starts_with("/api/")
        && !value.starts_with("api/v3/")
        && !value.contains("://")
    {
        return Ok(value.to_owned());
    }

    let url = reqwest::Url::parse(api::BASE_URL)
        .and_then(|base| base.join(value))
        .map_err(|e| format!("Invalid --next URL: {e}"))?;
    let mut tokens = url.query_pairs().filter(|(key, _)| key == "next");
    match (tokens.next(), tokens.next()) {
        (Some((_, token)), None) if !token.trim().is_empty() => Ok(token.into_owned()),
        _ => Err("Expected exactly one non-empty next parameter in --next URL".into()),
    }
}

pub(super) fn print_pagination(
    count: usize,
    total: i64,
    next: Option<&str>,
    out: &OutputConfig,
) -> Result<(), Box<dyn Error>> {
    if count == 0 {
        return Ok(());
    }
    let mut summary = format!("\nShowing {count} of {total} results.");
    if let Some(next) = next.filter(|v| !v.is_empty()) {
        let token = next_token(next)?.replace('\'', "'\\''");
        summary.push_str(&format!(" Use --next '{token}' for more."));
    }
    out.writeln(format_args!("{summary}"))
}

pub(super) fn print_rows<T: serde::Serialize, I: Display>(
    items: &[T],
    id: impl Fn(&T) -> I,
    out: &OutputConfig,
) -> Result<(), Box<dyn Error>> {
    for item in items {
        if let Some(template) = out.format_template() {
            out_println!(out, "{}", format_template(template, item)?);
        } else {
            out_println!(out, "{}", id(item));
        }
    }
    Ok(())
}
