use std::error::Error;

use crate::api::{self, types::GetDocContentFormat};
use crate::out_println;
use crate::output::OutputConfig;

pub async fn run(
    id: &str,
    content_format: GetDocContentFormat,
    client: &api::Client,
    out: &OutputConfig,
) -> Result<(), Box<dyn Error>> {
    let doc_id: uuid::Uuid = id
        .parse()
        .map_err(|e| format!("Invalid document UUID: {e}"))?;

    if out.is_dry_run() {
        return out.dry_run_request::<()>(
            "GET",
            &format!("/api/v3/documents/{doc_id}?content_format={content_format}"),
            None,
        );
    }

    let doc = client
        .get_doc()
        .doc_public_id(doc_id)
        .content_format(content_format)
        .send()
        .await
        .map_err(|e| {
            format!(
                "Failed to get document: {}",
                crate::api::format_api_error(&e)
            )
        })?;

    if out.is_machine_readable() {
        let json = serde_json::to_string_pretty(&*doc)?;
        out.write_str(format_args!("{json}"))?;
        return Ok(());
    }

    if out.is_quiet() {
        out_println!(out, "{}", doc.id);
        return Ok(());
    }

    if let Some(template) = out.format_template() {
        out_println!(out, "{}", crate::output::format_template(template, &*doc)?);
        return Ok(());
    }

    let title = doc.title.as_deref().unwrap_or("(untitled)");
    out_println!(out, "{} - {}", doc.id, title);
    out_println!(out, "  Archived:  {}", doc.archived);
    out_println!(out, "  Created:   {}", doc.created_at);
    out_println!(out, "  Updated:   {}", doc.updated_at);
    let content = match content_format {
        GetDocContentFormat::Markdown => &doc.content_markdown,
        GetDocContentFormat::Html => &doc.content_html,
    };
    if let Some(content) = content {
        out_println!(out, "");
        out_println!(out, "{content}");
    }

    Ok(())
}
