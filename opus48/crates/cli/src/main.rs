//! `go-jira-rs` CLI (docs/51-cli-spec.md). Calls core services directly.

use clap::{Parser, Subcommand};
use gjrs_core::domain::models::{IssueFilters, SyncProgress};
use gjrs_core::service::App;

mod output;

#[derive(Parser)]
#[command(
    name = "go-jira-rs",
    version,
    about = "Local-first Jira sync & analytics"
)]
struct Cli {
    /// Override the data root (see docs/23).
    #[arg(long, global = true)]
    data_dir: Option<String>,
    /// Debug-level logging.
    #[arg(short, long, global = true)]
    verbose: bool,
    /// Errors only.
    #[arg(short, long, global = true)]
    quiet: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Manage configuration.
    #[command(subcommand)]
    Config(ConfigCmd),
    /// Manage projects.
    #[command(subcommand)]
    Project(ProjectCmd),
    /// Sync data from Jira.
    #[command(subcommand)]
    Sync(SyncCmd),
    /// Browse issues.
    #[command(subcommand)]
    Issue(IssueCmd),
    /// Run SQL analytics.
    #[command(subcommand)]
    Query(QueryCmd),
    /// Print version.
    Version,
}

#[derive(Subcommand)]
enum ConfigCmd {
    /// Create/overwrite settings.
    Init {
        #[arg(long)]
        endpoint: String,
        #[arg(long)]
        email: String,
        #[arg(long)]
        api_token: String,
        #[arg(long)]
        data_dir: Option<String>,
    },
    /// Print settings as JSON (token redacted).
    Show,
    /// Update a single dotted setting (e.g. `sync.marginMinutes 10`).
    Set { key: String, value: String },
}

#[derive(Subcommand)]
enum ProjectCmd {
    List,
    Fetch,
    Enable { key: String },
    Disable { key: String },
}

#[derive(Subcommand)]
enum SyncCmd {
    Run {
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        force: bool,
    },
    Status {
        #[arg(long)]
        project: Option<String>,
    },
}

#[derive(Subcommand)]
enum IssueCmd {
    Search {
        #[arg(long)]
        project: String,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        assignee: Option<String>,
        #[arg(long = "type")]
        issue_type: Option<String>,
        #[arg(long)]
        label: Vec<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
        #[arg(long, default_value_t = 0)]
        offset: i64,
        #[arg(long)]
        json: bool,
    },
    Get {
        key: String,
        #[arg(long)]
        project: String,
        #[arg(long)]
        json: bool,
    },
    History {
        key: String,
        #[arg(long)]
        project: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum QueryCmd {
    Exec {
        sql: String,
        #[arg(long)]
        project: String,
        #[arg(long, default_value_t = 500)]
        limit: i64,
        #[arg(long, default_value = "table")]
        format: String,
    },
    Schema {
        #[arg(long)]
        project: String,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    init_logging(cli.verbose, cli.quiet);
    let code = match run(cli).await {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: {e}");
            e.exit_code()
        }
    };
    std::process::exit(code);
}

fn init_logging(verbose: bool, quiet: bool) {
    let level = if verbose {
        "debug"
    } else if quiet {
        "error"
    } else {
        "info"
    };
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(level))
        .with_writer(std::io::stderr)
        .try_init();
}

async fn run(cli: Cli) -> gjrs_core::Result<()> {
    let dd = cli.data_dir.as_deref();
    match cli.command {
        Command::Version => {
            println!("go-jira-rs {}", gjrs_core::VERSION);
            Ok(())
        }
        Command::Config(cmd) => run_config(dd, cmd).await,
        Command::Project(cmd) => run_project(dd, cmd).await,
        Command::Sync(cmd) => run_sync(dd, cli.quiet, cmd).await,
        Command::Issue(cmd) => run_issue(dd, cmd).await,
        Command::Query(cmd) => run_query(dd, cmd).await,
    }
}

async fn run_config(dd: Option<&str>, cmd: ConfigCmd) -> gjrs_core::Result<()> {
    let app = App::config_only(dd)?;
    match cmd {
        ConfigCmd::Init {
            endpoint,
            email,
            api_token,
            data_dir,
        } => {
            let c = app
                .config
                .initialize(&endpoint, &email, &api_token, data_dir)?;
            println!("Configuration saved.");
            output::print_json(&c)?;
        }
        ConfigCmd::Show => output::print_json(&app.config.get_redacted()?)?,
        ConfigCmd::Set { key, value } => {
            let c = app.config.set(&key, &value)?;
            output::print_json(&c)?;
        }
    }
    Ok(())
}

async fn run_project(dd: Option<&str>, cmd: ProjectCmd) -> gjrs_core::Result<()> {
    let app = App::config_only(dd)?;
    let svc = app.project_service()?;
    match cmd {
        ProjectCmd::List => output::print_projects(&svc.list()?),
        ProjectCmd::Fetch => {
            let p = svc.fetch().await?;
            println!("Fetched {} projects from Jira.", p.len());
            output::print_projects(&p);
        }
        ProjectCmd::Enable { key } => {
            let p = svc.set_enabled(&key, true)?;
            println!("Enabled {} ({})", p.key, p.name);
        }
        ProjectCmd::Disable { key } => {
            let p = svc.set_enabled(&key, false)?;
            println!("Disabled {} ({})", p.key, p.name);
        }
    }
    Ok(())
}

async fn run_sync(dd: Option<&str>, quiet: bool, cmd: SyncCmd) -> gjrs_core::Result<()> {
    let app = App::with_database(dd).await?;
    match cmd {
        SyncCmd::Run { project, force } => {
            let svc = app.sync_service()?;
            let mut sink = move |p: SyncProgress| {
                if !quiet {
                    let total = p.total.map(|t| t.to_string()).unwrap_or_else(|| "?".into());
                    println!(
                        "[{}] {:?} {}/{} — {}",
                        p.project, p.phase, p.processed, total, p.message
                    );
                }
            };
            let outcomes = svc.run(project.as_deref(), force, &mut sink).await?;
            for o in &outcomes {
                if o.success {
                    println!("✓ {} — {} items", o.project, o.items_processed);
                } else {
                    println!("✗ {} — {}", o.project, o.error.clone().unwrap_or_default());
                }
            }
        }
        SyncCmd::Status { project } => {
            let svc = app.sync_service()?;
            let statuses = svc.status(project.as_deref()).await?;
            output::print_status(&statuses);
        }
    }
    Ok(())
}

async fn run_issue(dd: Option<&str>, cmd: IssueCmd) -> gjrs_core::Result<()> {
    let app = App::with_database(dd).await?;
    let svc = app.issue_service();
    match cmd {
        IssueCmd::Search {
            project,
            status,
            assignee,
            issue_type,
            label,
            limit,
            offset,
            json,
        } => {
            let filters = IssueFilters {
                status,
                assignee,
                priority: None,
                issue_type,
                labels: label,
            };
            let (issues, total) = svc.search(&project, &filters, limit, offset).await?;
            if json {
                output::print_json(&serde_json::json!({ "issues": issues, "total": total }))?;
            } else {
                output::print_issues(&issues, total);
            }
        }
        IssueCmd::Get { key, project, json } => {
            let issue = svc.get(&project, &key).await?;
            if json {
                output::print_json(&issue)?;
            } else {
                output::print_issue_detail(&issue);
            }
        }
        IssueCmd::History { key, project, json } => {
            let history = svc.history(&project, &key).await?;
            if json {
                output::print_json(&history)?;
            } else {
                output::print_history(&history);
            }
        }
    }
    Ok(())
}

async fn run_query(dd: Option<&str>, cmd: QueryCmd) -> gjrs_core::Result<()> {
    let app = App::with_database(dd).await?;
    let svc = app.query_service();
    match cmd {
        QueryCmd::Exec {
            sql,
            project,
            limit,
            format,
        } => {
            let rs = svc.execute(&project, &sql, Some(limit)).await?;
            match format.as_str() {
                "json" => output::print_json(&rs)?,
                "csv" => output::print_csv(&rs),
                _ => output::print_resultset(&rs),
            }
        }
        QueryCmd::Schema { project } => {
            let tables = svc.schema(&project).await?;
            output::print_json(&tables)?;
        }
    }
    Ok(())
}
