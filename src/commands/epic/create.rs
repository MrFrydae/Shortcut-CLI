use std::error::Error;
use std::path::Path;

use clap::Args;

use crate::api;
use crate::commands::member;
use crate::output::OutputConfig;

use super::helpers::{resolve_epic_state_id, resolve_owners};

#[derive(Args)]
pub struct CreateArgs {
    /// Launch interactive wizard to fill in fields
    #[arg(long, short = 'i')]
    pub interactive: bool,

    /// The epic's name
    #[arg(long, required_unless_present = "interactive")]
    pub name: Option<String>,

    /// The epic's description
    #[arg(long)]
    pub description: Option<String>,

    /// The epic state name or ID (e.g. "to do" or 500000010)
    #[arg(long)]
    pub state: Option<String>,

    /// The epic's deadline (RFC 3339 format, e.g. 2025-12-31T00:00:00Z)
    #[arg(long)]
    pub deadline: Option<String>,

    /// Effort estimate (small, medium, large, xlarge)
    #[arg(long)]
    pub size: Option<api::types::CreateEpicSize>,

    /// Owner(s) by @mention_name or UUID (comma-separated)
    #[arg(long, value_delimiter = ',')]
    pub owners: Vec<String>,

    /// Team(s) (group) by @mention_name or UUID (comma-separated)
    #[arg(long = "group-id", value_delimiter = ',')]
    pub group_ids: Vec<String>,

    /// Label names (comma-separated)
    #[arg(long, value_delimiter = ',')]
    pub labels: Vec<String>,

    /// Objective IDs (comma-separated)
    #[arg(long, value_delimiter = ',')]
    pub objective_ids: Vec<i64>,

    /// Follower(s) by @mention_name or UUID (comma-separated)
    #[arg(long, value_delimiter = ',')]
    pub followers: Vec<String>,

    /// Requested-by member (@mention_name or UUID)
    #[arg(long)]
    pub requested_by: Option<String>,
}

pub async fn run(
    args: &CreateArgs,
    client: &api::Client,
    cache_dir: &Path,
    out: &OutputConfig,
) -> Result<(), Box<dyn Error>> {
    let name = args
        .name
        .as_ref()
        .ok_or("Name is required")?
        .parse::<api::types::CreateEpicName>()
        .map_err(|e| format!("Invalid name: {e}"))?;

    let description = args
        .description
        .as_ref()
        .map(|d| d.parse::<api::types::CreateEpicDescription>())
        .transpose()
        .map_err(|e| format!("Invalid description: {e}"))?;

    let deadline = args
        .deadline
        .as_ref()
        .map(|d| chrono::DateTime::parse_from_rfc3339(d).map(|dt| dt.with_timezone(&chrono::Utc)))
        .transpose()
        .map_err(|e| format!("Invalid deadline: {e}"))?;

    let owner_ids = resolve_owners(&args.owners, client, cache_dir).await?;
    let follower_ids = resolve_owners(&args.followers, client, cache_dir).await?;

    let requested_by_id = match &args.requested_by {
        Some(val) => Some(member::resolve_member_id(val, client, cache_dir).await?),
        None => None,
    };

    let resolved_state_id = match &args.state {
        Some(val) => Some(resolve_epic_state_id(val, client, cache_dir).await?),
        None => None,
    };

    let resolved_group_ids = {
        let mut ids = Vec::with_capacity(args.group_ids.len());
        for g in &args.group_ids {
            ids.push(
                crate::commands::group::helpers::resolve_group_id(g, client, cache_dir).await?,
            );
        }
        ids
    };

    let labels: Vec<api::types::CreateLabelParams> = args
        .labels
        .iter()
        .map(|n| -> Result<_, String> {
            Ok(api::types::CreateLabelParams {
                name: n.parse().map_err(|e| format!("Invalid label name: {e}"))?,
                color: None,
                description: None,
                external_id: None,
            })
        })
        .collect::<Result<_, _>>()?;

    let body: api::types::CreateEpic = api::types::CreateEpic::builder()
        .name(name)
        .description(description)
        .deadline(deadline)
        .size(args.size)
        .epic_state_id(resolved_state_id)
        .owner_ids(owner_ids)
        .follower_ids(follower_ids)
        .requested_by_id(requested_by_id)
        .labels(labels)
        .group_ids(resolved_group_ids)
        .objective_ids(args.objective_ids.clone())
        .try_into()?;

    if out.is_dry_run() {
        return out.dry_run_request("POST", "/api/v3/epics", Some(&body));
    }

    let epic = client.create_epic().body(body).send().await.map_err(|e| {
        format!(
            "Failed to create epic: {}",
            crate::api::format_api_error(&e)
        )
    })?;

    super::helpers::print_write_result(&epic, "Created", out)
}
