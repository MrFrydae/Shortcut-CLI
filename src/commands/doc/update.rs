use std::error::Error;
use std::path::PathBuf;

use clap::Args;

use crate::api;
use crate::out_println;
use crate::output::OutputConfig;

#[derive(Args)]
#[command(arg_required_else_help = true)]
pub struct UpdateArgs {
    /// The document UUID
    #[arg(long)]
    pub id: String,

    /// The new title
    #[arg(long)]
    pub title: Option<String>,

    /// The new content (inline string)
    #[arg(long, conflicts_with = "content_file")]
    pub content: Option<String>,

    /// Read new content from a file
    #[arg(long)]
    pub content_file: Option<PathBuf>,

    /// Input format (default: markdown)
    #[arg(long, value_parser = ["markdown", "html"])]
    pub content_format: Option<String>,
}

pub async fn run(
    args: &UpdateArgs,
    client: &api::Client,
    out: &OutputConfig,
) -> Result<(), Box<dyn Error>> {
    let doc_id: uuid::Uuid = args
        .id
        .parse()
        .map_err(|e| format!("Invalid document UUID: {e}"))?;

    let content = if let Some(path) = &args.content_file {
        Some(
            std::fs::read_to_string(path)
                .map_err(|e| format!("Failed to read file '{}': {e}", path.display()))?,
        )
    } else {
        args.content.clone()
    };

    let title = args
        .title
        .as_ref()
        .map(|t| t.parse::<api::types::UpdateDocTitle>())
        .transpose()
        .map_err(|e| format!("Invalid title: {e}"))?;

    if title.is_none() && content.is_none() {
        return Err("Pass --title, --content, or --content-file to update a document".into());
    }
    let content_format = match args.content_format.as_deref() {
        Some(fmt) => Some(fmt.parse()?),
        None if content.is_some() => Some(api::types::UpdateDocContentFormat::Markdown),
        None => None,
    };
    let body = api::types::UpdateDoc {
        title,
        content,
        content_format,
    };
    if out.is_dry_run() {
        return out.dry_run_request("PUT", &format!("/api/v3/documents/{doc_id}"), Some(&body));
    }

    let doc = client
        .update_doc()
        .doc_public_id(doc_id)
        .body(body)
        .send()
        .await
        .map_err(|e| {
            format!(
                "Failed to update document: {}",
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

    let title = doc.title.as_deref().unwrap_or("(untitled)");
    out_println!(out, "Updated document {} - {}", doc.id, title);
    Ok(())
}
