use std::error::Error;

use clap::{Args, Subcommand};
use uuid::Uuid;

use crate::api::{self, types};
use crate::out_println;
use crate::output::{OutputConfig, format_template};

const STATUSES: [&str; 4] = ["On Track", "At Risk", "Off Track", "No Health"];

#[derive(Args)]
pub struct HealthArgs {
    #[command(subcommand)]
    action: HealthAction,
}

#[derive(Args)]
#[group(required = true, multiple = false)]
struct TargetArgs {
    /// The epic ID
    #[arg(long)]
    epic_id: Option<i64>,

    /// The objective ID
    #[arg(long)]
    objective_id: Option<i64>,
}

#[derive(Subcommand)]
enum HealthAction {
    /// Get the current health status
    Get(TargetArgs),
    /// List health records, newest first
    History(TargetArgs),
    /// Add a new health record
    Create {
        #[command(flatten)]
        target: TargetArgs,
        /// Health status
        #[arg(long, value_parser = STATUSES)]
        status: String,
        /// Note explaining the status
        #[arg(long)]
        text: Option<String>,
    },
    /// Edit an existing record without adding a history entry
    Update {
        /// Health record UUID from get or history
        #[arg(long)]
        id: Uuid,
        /// New health status
        #[arg(long, value_parser = STATUSES, required_unless_present = "text")]
        status: Option<String>,
        /// Replace the note
        #[arg(long)]
        text: Option<String>,
    },
}

enum Target {
    Epic(i64),
    Objective(i64),
}

impl TargetArgs {
    fn resolve(&self) -> Result<Target, &'static str> {
        match (self.epic_id, self.objective_id) {
            (Some(id), None) => Ok(Target::Epic(id)),
            (None, Some(id)) => Ok(Target::Objective(id)),
            _ => Err("Specify exactly one of --epic-id and --objective-id"),
        }
    }
}

impl Target {
    fn path(&self) -> String {
        match self {
            Self::Epic(id) => format!("/api/v3/epics/{id}/health"),
            Self::Objective(id) => format!("/api/v3/objectives/{id}/health"),
        }
    }
}

pub async fn run(
    args: &HealthArgs,
    client: &api::Client,
    out: &OutputConfig,
) -> Result<(), Box<dyn Error>> {
    let record = match &args.action {
        HealthAction::Get(target) => {
            let target = target.resolve()?;
            if out.is_dry_run() {
                return out.dry_run_request::<()>("GET", &target.path(), None);
            }
            match target {
                Target::Epic(id) => client.get_epic_health().epic_public_id(id).send().await,
                Target::Objective(id) => {
                    client
                        .get_objective_health()
                        .objective_public_id(id)
                        .send()
                        .await
                }
            }
        }
        HealthAction::History(target) => {
            let target = target.resolve()?;
            if out.is_dry_run() {
                return out.dry_run_request::<()>(
                    "GET",
                    &format!("{}-history", target.path()),
                    None,
                );
            }
            let records = match target {
                Target::Epic(id) => client.list_epic_healths().epic_public_id(id).send().await,
                Target::Objective(id) => {
                    client
                        .list_objective_healths()
                        .objective_public_id(id)
                        .send()
                        .await
                }
            }
            .map_err(|e| {
                format!(
                    "Failed to list health history: {}",
                    api::format_api_error(&e)
                )
            })?;
            if out.is_machine_readable() {
                return out.writeln(format_args!("{}", serde_json::to_string_pretty(&*records)?));
            }
            if records.is_empty() && !out.is_quiet() && !out.is_format() {
                out_println!(out, "No health records found");
            }
            for record in records.iter() {
                print_record(record, out)?;
            }
            return Ok(());
        }
        HealthAction::Create {
            target,
            status,
            text,
        } => {
            let target = target.resolve()?;
            match target {
                Target::Epic(id) => {
                    let body = types::CreateEpicHealth {
                        status: status.parse()?,
                        text: text.clone(),
                    };
                    if out.is_dry_run() {
                        return out.dry_run_request("POST", &target.path(), Some(&body));
                    }
                    client
                        .create_epic_health()
                        .epic_public_id(id)
                        .body(body)
                        .send()
                        .await
                }
                Target::Objective(id) => {
                    let body = types::CreateObjectiveHealth {
                        status: status.parse()?,
                        text: text.clone(),
                    };
                    if out.is_dry_run() {
                        return out.dry_run_request("POST", &target.path(), Some(&body));
                    }
                    client
                        .create_objective_health()
                        .objective_public_id(id)
                        .body(body)
                        .send()
                        .await
                }
            }
        }
        HealthAction::Update { id, status, text } => {
            let body = types::UpdateHealth {
                status: status.as_deref().map(str::parse).transpose()?,
                text: text.clone(),
            };
            if out.is_dry_run() {
                return out.dry_run_request("PUT", &format!("/api/v3/health/{id}"), Some(&body));
            }
            client
                .update_health()
                .health_public_id(*id)
                .body(body)
                .send()
                .await
        }
    }
    .map_err(|e| format!("Health request failed: {}", api::format_api_error(&e)))?;
    print_record(&record, out)
}

fn print_record(record: &types::Health, out: &OutputConfig) -> Result<(), Box<dyn Error>> {
    if out.is_machine_readable() {
        out_println!(out, "{}", serde_json::to_string_pretty(record)?);
    } else if out.is_quiet() {
        if let Some(id) = record.id {
            out_println!(out, "{id}");
        }
    } else if let Some(template) = out.format_template() {
        out_println!(out, "{}", format_template(template, record)?);
    } else {
        let mut line = record.status.to_string();
        if let Some(date) = record.created_at {
            line.push_str(&format!("  {}", date.format("%Y-%m-%d %H:%M UTC")));
        }
        if let Some(id) = record.id {
            line.push_str(&format!("  {id}"));
        }
        out_println!(out, "{line}");
        if let Some(text) = &record.text {
            out_println!(out, "  {text}");
        }
    }
    Ok(())
}
