use catchr::Catchr;
#[derive(Subcommand)]
enum Connectors {
    #[command(about = "List available connectors")]
    List {
        #[arg(long, help = "Category slug such as ads")]
        category: Option<String>,
        #[arg(long, help = "source, destination or actions")]
        capability: Option<String>,
    },
    #[command(about = "Describe the capabilities and options of a connector")]
    Get { platform: String },
    #[command(subcommand)]
    Actions(ConnectorsActions),
    #[command(about = "Describe destination job options")]
    Destination { platform: String },
    #[command(subcommand)]
    Source(ConnectorsSource),
}
#[derive(Subcommand)]
enum ConnectorsActions {
    #[command(about = "List supported actions")]
    List { platform: String },
    #[command(about = "Describe an available action")]
    Get { platform: String, id: String },
}
#[derive(Subcommand)]
enum ConnectorsSource {
    #[command(about = "Search fields for a connector, report or connected account")]
    Fields {
        platform: String,
        #[arg(long, help = "metric or dimension")]
        kind: Option<String>,
        #[arg(long, help = "Text in the ID, name or description")]
        search: Option<String>,
        #[arg(long, help = "Field group")]
        group: Option<String>,
        #[arg(long, help = "native, calculated or dynamic")]
        origin: Option<String>,
        #[arg(long, help = "Page size")]
        limit: Option<u32>,
        #[arg(long, help = "Continuation from the same search")]
        cursor: Option<String>,
        #[arg(long, help = "Source ID paired with account_id")]
        source_id: Option<String>,
        #[arg(long, help = "Active account ID on the source")]
        account_id: Option<String>,
        #[arg(long, default_value = "{}", help = "Source options as JSON")]
        options: String,
    },
    #[command(about = "Describe one field for the selected context")]
    Field {
        platform: String,
        id: String,
        #[arg(long, help = "Source ID paired with account_id")]
        source_id: Option<String>,
        #[arg(long, help = "Active account ID on the source")]
        account_id: Option<String>,
        #[arg(long, default_value = "{}", help = "Source options as JSON")]
        options: String,
    },
}
#[derive(Subcommand)]
enum Sources {
    #[command(about = "List configured sources and account counts")]
    List {
        #[arg(long, help = "Exact connector ID")]
        platform: Option<String>,
        #[arg(long, help = "Connection status", value_parser = ["active", "expired", "error", "pending"])]
        status: Option<String>,
        #[arg(long, help = "Use accounts to include activated accounts on each source", value_parser = ["accounts"])]
        include: Option<String>,
        #[arg(long, help = "Page size from 1 to 100")]
        limit: Option<u32>,
        #[arg(long, help = "Next cursor from the same list and filters")]
        cursor: Option<String>,
    },
    #[command(about = "Inspect a configured source")]
    Get {
        id: String,
        #[arg(long, help = "Use accounts to include activated accounts on each source", value_parser = ["accounts"])]
        include: Option<String>,
    },
    #[command(about = "List accounts with activation relative to one source")]
    Accounts {
        id: String,
        #[arg(long, help = "active by default, available for all discovered accounts, inactive for those with no active source in this scope", value_parser = ["active", "available", "inactive"])]
        scope: Option<String>,
        #[arg(long, help = "Text in the account ID or name")]
        search: Option<String>,
        #[arg(long, help = "Page size from 1 to 100")]
        limit: Option<u32>,
        #[arg(long, help = "Next cursor from the same list and filters")]
        cursor: Option<String>,
    },
}
#[derive(Subcommand)]
enum Accounts {
    #[command(about = "List accounts across sources grouped by platform and account ID")]
    List {
        #[arg(long, help = "Exact connector ID")]
        platform: Option<String>,
        #[arg(long, help = "active by default, available for all discovered accounts, inactive for those with no active source in this scope", value_parser = ["active", "available", "inactive"])]
        scope: Option<String>,
        #[arg(long, help = "Text in the account ID or name")]
        search: Option<String>,
        #[arg(long, help = "Page size from 1 to 100")]
        limit: Option<u32>,
        #[arg(long, help = "Next cursor from the same list and filters")]
        cursor: Option<String>,
    },
    #[command(about = "Get one account and its source activations")]
    Get { platform: String, id: String },
}
#[derive(Subcommand)]
enum Destinations {
    #[command(about = "List configured export destinations")]
    List {
        #[arg(long, help = "Exact connector ID")]
        platform: Option<String>,
        #[arg(long, help = "Page size from 1 to 100")]
        limit: Option<u32>,
        #[arg(long, help = "Next cursor from the same list and filters")]
        cursor: Option<String>,
    },
    #[command(about = "Inspect a destination and its public settings")]
    Get { id: String },
}
use clap::{Parser, Subcommand};
use std::{env, error::Error, process::ExitCode};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(
    version,
    about = "Catchr public API. Set CATCHR_API_KEY or run catchr auth login."
)]
struct Args {
    #[arg(long, global = true, default_value = "default")]
    profile: String,
    #[arg(long, global = true, conflicts_with = "quiet")]
    json: bool,
    #[arg(short, long, global = true)]
    quiet: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Manage API keys in the operating system keyring
    Auth {
        #[command(subcommand)]
        action: Auth,
    },
    /// Query accounts with a JSON body. Read from stdin with --body -.
    Query {
        #[arg(long, allow_hyphen_values = true)]
        body: String,
    },
    /// Query unified marketing data and discover fields across accounts
    Analytics {
        #[command(subcommand)]
        action: Analytics,
    },
    #[command(subcommand, about = "Discover connectors")]
    Connectors(Box<Connectors>),
    #[command(subcommand, about = "Inspect configured sources")]
    Sources(Box<Sources>),
    #[command(subcommand, about = "Find accounts across sources")]
    Accounts(Box<Accounts>),
    #[command(subcommand, about = "Inspect export destinations")]
    Destinations(Box<Destinations>),
    #[command(about = "Identify the organization associated with the API key")]
    Me,
    #[command(about = "Get organization usage and limits for the last 30 days")]
    Usage,
}

#[derive(Subcommand)]
enum Analytics {
    #[command(subcommand)]
    CustomFields(CustomFields),
    /// Query multiple platforms with a JSON body. Read from stdin with --body -.
    Query {
        #[arg(long, allow_hyphen_values = true)]
        body: String,
    },
    /// List unified fields for selected accounts. Read from stdin with --body -.
    Fields {
        #[arg(long, allow_hyphen_values = true)]
        body: String,
    },
}

#[derive(Subcommand)]
enum Auth {
    /// Validate and save a company API key
    Login,
    /// Remove the saved key for this profile
    Logout,
}

fn entry(profile: &str) -> Result<keyring::Entry> {
    Ok(keyring::Entry::new("catchr-cli", profile)?)
}

#[derive(Subcommand)]
enum CustomFields {
    #[command(subcommand)]
    Expressions(Expressions),
    #[command(subcommand)]
    Functions(Functions),
    List {
        #[arg(long)]
        search: Option<String>,
        #[arg(long)]
        r#type: Option<String>,
        #[arg(long)]
        archived: Option<String>,
        #[arg(long)]
        cursor: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
    Create {
        #[arg(long, allow_hyphen_values = true)]
        body: String,
        #[arg(long)]
        idempotency_key: String,
    },
    Get {
        id: String,
    },
    Update {
        id: String,
        #[arg(long, allow_hyphen_values = true)]
        body: String,
    },
    Delete {
        id: String,
        #[arg(long)]
        if_match: String,
    },
    Archive {
        id: String,
        #[arg(long, allow_hyphen_values = true)]
        body: String,
    },
    Dependencies {
        id: String,
    },
    Unarchive {
        id: String,
        #[arg(long, allow_hyphen_values = true)]
        body: String,
    },
}

#[derive(Subcommand)]
enum Expressions {
    Format {
        #[arg(long, allow_hyphen_values = true)]
        body: String,
    },
    Parse {
        #[arg(long, allow_hyphen_values = true)]
        body: String,
    },
    Preview {
        #[arg(long, allow_hyphen_values = true)]
        body: String,
    },
    Validate {
        #[arg(long, allow_hyphen_values = true)]
        body: String,
    },
}

#[derive(Subcommand)]
enum Functions {
    List {},
}

fn read_body(body: &str) -> Result<serde_json::Value> {
    Ok(if body == "-" {
        serde_json::from_reader(std::io::stdin().lock())?
    } else {
        serde_json::from_str(body)?
    })
}

fn query_output(
    result: catchr::QueryResult,
    quiet: bool,
    json: bool,
) -> Result<Option<serde_json::Value>> {
    match result {
        catchr::QueryResult::Rows(rows) => Ok(Some(serde_json::to_value(rows)?)),
        catchr::QueryResult::Csv(text) => {
            if !quiet {
                if json {
                    println!("{}", serde_json::to_string(&text)?);
                } else {
                    print!("{text}");
                }
            }
            Ok(None)
        }
    }
}

fn print_usage(usage: &catchr::models::Usage) {
    println!("{} to {}", usage.period_start, usage.as_of);
    for (label, quota) in [
        ("Platforms", &usage.summary.platforms),
        ("Accounts", &usage.summary.accounts),
    ] {
        let limit = quota
            .limit
            .map_or_else(|| "Unlimited".to_owned(), |value| value.to_string());
        println!("{label:<12} {} / {limit}", quota.used);
    }
    if !usage.platforms.is_empty() {
        println!(
            "{}",
            usage.platforms.join(", ").replace(char::is_control, " ")
        );
    }
    if !usage.accounts.is_empty() {
        println!("Platform\tID\tName\tLast used");
        for account in &usage.accounts {
            println!(
                "{}",
                [
                    &account.platform,
                    &account.id,
                    &account.name,
                    &account.last_used_at
                ]
                .map(|value| value.replace(char::is_control, " "))
                .join("\t")
            );
        }
    }
}

async fn run(args: Args) -> Result<()> {
    let output = match args.command {
        Command::Auth { action } => {
            let store = entry(&args.profile)?;
            match action {
                Auth::Login => {
                    let key = rpassword::prompt_password("Catchr API key: ")?;
                    let key = key.trim();
                    if key.is_empty() {
                        return Err("Missing API key".into());
                    }
                    Catchr::new(key)?.me().await?;
                    store.set_password(key)?;
                    serde_json::json!({"status":"signed in"})
                }
                Auth::Logout => {
                    store.delete_credential()?;
                    serde_json::json!({"status":"signed out"})
                }
            }
        }
        command => {
            // Never send a key from the OS keyring to an overridden server.
            let client = match env::var("CATCHR_API_KEY") {
                Ok(key) if !key.trim().is_empty() => match env::var("CATCHR_BASE_URL") {
                    Ok(url) => Catchr::with_base_url(key, &url)?,
                    Err(_) => Catchr::new(key)?,
                },
                _ => {
                    if env::var_os("CATCHR_BASE_URL").is_some() {
                        return Err("A custom URL requires CATCHR_API_KEY".into());
                    }
                    let key = entry(&args.profile)?
                        .get_password()
                        .map_err(|_| "Run catchr auth login or set CATCHR_API_KEY")?;
                    Catchr::new(key)?
                }
            };
            match command {
                Command::Query { body } => {
                    let query: catchr::models::Query = serde_json::from_value(read_body(&body)?)?;
                    match query_output(
                        client.analytics().query(&query).await?,
                        args.quiet,
                        args.json,
                    )? {
                        Some(output) => output,
                        None => return Ok(()),
                    }
                }
                Command::Analytics { action } => match action {
                    Analytics::CustomFields(command) => match command {
                        CustomFields::List {
                            search,
                            r#type,
                            archived,
                            cursor,
                            limit,
                        } => {
                            let mut params = serde_json::json!({});
                            if let Some(value) = search {
                                params["search"] = value.into();
                            }
                            if let Some(value) = r#type {
                                params["type"] = value.into();
                            }
                            if let Some(value) = archived {
                                params["archived"] = value.into();
                            }
                            if let Some(value) = cursor {
                                params["cursor"] = value.into();
                            }
                            if let Some(value) = limit {
                                params["limit"] = value.into();
                            }
                            client.analytics().custom_fields().list(&params).await?
                        }
                        CustomFields::Create {
                            body,
                            idempotency_key,
                        } => {
                            client
                                .analytics()
                                .custom_fields()
                                .create(&read_body(&body)?, &idempotency_key)
                                .await?
                        }
                        CustomFields::Expressions(Expressions::Format { body }) => {
                            client
                                .analytics()
                                .custom_fields()
                                .expressions()
                                .format(&read_body(&body)?)
                                .await?
                        }
                        CustomFields::Expressions(Expressions::Parse { body }) => {
                            client
                                .analytics()
                                .custom_fields()
                                .expressions()
                                .parse(&read_body(&body)?)
                                .await?
                        }
                        CustomFields::Expressions(Expressions::Preview { body }) => {
                            client
                                .analytics()
                                .custom_fields()
                                .expressions()
                                .preview(&read_body(&body)?)
                                .await?
                        }
                        CustomFields::Expressions(Expressions::Validate { body }) => {
                            client
                                .analytics()
                                .custom_fields()
                                .expressions()
                                .validate(&read_body(&body)?)
                                .await?
                        }
                        CustomFields::Functions(Functions::List {}) => {
                            client
                                .analytics()
                                .custom_fields()
                                .functions()
                                .list()
                                .await?
                        }
                        CustomFields::Get { id } => {
                            client.analytics().custom_fields().get(&id).await?
                        }
                        CustomFields::Update { id, body } => {
                            client
                                .analytics()
                                .custom_fields()
                                .update(&id, &read_body(&body)?)
                                .await?
                        }
                        CustomFields::Delete { id, if_match } => {
                            client
                                .analytics()
                                .custom_fields()
                                .delete(&id, &if_match)
                                .await?
                        }
                        CustomFields::Archive { id, body } => {
                            client
                                .analytics()
                                .custom_fields()
                                .archive(&id, &read_body(&body)?)
                                .await?
                        }
                        CustomFields::Dependencies { id } => {
                            client.analytics().custom_fields().dependencies(&id).await?
                        }
                        CustomFields::Unarchive { id, body } => {
                            client
                                .analytics()
                                .custom_fields()
                                .unarchive(&id, &read_body(&body)?)
                                .await?
                        }
                    },
                    Analytics::Query { body } => {
                        let query: catchr::models::UnifiedQuery =
                            serde_json::from_value(read_body(&body)?)?;
                        match query_output(
                            client.unified_query(&query).await?,
                            args.quiet,
                            args.json,
                        )? {
                            Some(output) => output,
                            None => return Ok(()),
                        }
                    }
                    Analytics::Fields { body } => {
                        let selection: catchr::models::UnifiedFields =
                            serde_json::from_value(read_body(&body)?)?;
                        serde_json::to_value(client.unified_fields(&selection).await?)?
                    }
                },
                Command::Me => serde_json::to_value(client.me().await?)?,
                Command::Usage => {
                    let usage = client.usage().await?;
                    if !args.json {
                        if !args.quiet {
                            print_usage(&usage);
                        }
                        return Ok(());
                    }
                    serde_json::to_value(usage)?
                }
                Command::Connectors(command) => match *command {
                    Connectors::List {
                        category,
                        capability,
                    } => serde_json::to_value(
                        client
                            .list_connectors(&catchr::ListConnectorsParams {
                                category,
                                capability,
                            })
                            .await?,
                    )?,
                    Connectors::Get { platform } => {
                        serde_json::to_value(client.get_connector(&platform).await?)?
                    }
                    Connectors::Actions(ConnectorsActions::List { platform }) => {
                        serde_json::to_value(client.list_connector_actions(&platform).await?)?
                    }
                    Connectors::Actions(ConnectorsActions::Get { platform, id }) => {
                        serde_json::to_value(client.get_connector_action(&platform, &id).await?)?
                    }
                    Connectors::Destination { platform } => {
                        serde_json::to_value(client.get_connector_destination(&platform).await?)?
                    }
                    Connectors::Source(ConnectorsSource::Fields {
                        platform,
                        kind,
                        search,
                        group,
                        origin,
                        limit,
                        cursor,
                        source_id,
                        account_id,
                        options,
                    }) => serde_json::to_value(
                        client
                            .list_connector_fields(
                                &platform,
                                &catchr::ListConnectorFieldsParams {
                                    kind,
                                    search,
                                    group,
                                    origin,
                                    limit,
                                    cursor,
                                    source_id,
                                    account_id,
                                    options: serde_json::from_str(&options)?,
                                },
                            )
                            .await?,
                    )?,
                    Connectors::Source(ConnectorsSource::Field {
                        platform,
                        id,
                        source_id,
                        account_id,
                        options,
                    }) => serde_json::to_value(
                        client
                            .get_connector_field(
                                &platform,
                                &id,
                                &catchr::GetConnectorFieldParams {
                                    source_id,
                                    account_id,
                                    options: serde_json::from_str(&options)?,
                                },
                            )
                            .await?,
                    )?,
                },
                Command::Sources(command) => match *command {
                    Sources::List {
                        platform,
                        status,
                        include,
                        limit,
                        cursor,
                    } => serde_json::to_value(
                        client
                            .list_sources(&catchr::ListSourcesParams {
                                platform,
                                status,
                                include,
                                limit,
                                cursor,
                            })
                            .await?,
                    )?,
                    Sources::Get { id, include } => serde_json::to_value(
                        client
                            .get_source(&id, &catchr::GetSourceParams { include })
                            .await?,
                    )?,
                    Sources::Accounts {
                        id,
                        scope,
                        search,
                        limit,
                        cursor,
                    } => serde_json::to_value(
                        client
                            .list_source_accounts(
                                &id,
                                &catchr::ListSourceAccountsParams {
                                    scope,
                                    search,
                                    limit,
                                    cursor,
                                },
                            )
                            .await?,
                    )?,
                },
                Command::Accounts(command) => match *command {
                    Accounts::List {
                        platform,
                        scope,
                        search,
                        limit,
                        cursor,
                    } => serde_json::to_value(
                        client
                            .list_accounts(&catchr::ListAccountsParams {
                                platform,
                                scope,
                                search,
                                limit,
                                cursor,
                            })
                            .await?,
                    )?,
                    Accounts::Get { platform, id } => {
                        serde_json::to_value(client.get_account(&platform, &id).await?)?
                    }
                },
                Command::Destinations(command) => match *command {
                    Destinations::List {
                        platform,
                        limit,
                        cursor,
                    } => serde_json::to_value(
                        client
                            .list_destinations(&catchr::ListDestinationsParams {
                                platform,
                                limit,
                                cursor,
                            })
                            .await?,
                    )?,
                    Destinations::Get { id } => {
                        serde_json::to_value(client.get_destination(&id).await?)?
                    }
                },
                Command::Auth { .. } => unreachable!(),
            }
        }
    };
    if !args.quiet {
        if args.json {
            println!("{output}");
        } else if let Some(org) = output.get("organization") {
            println!(
                "Organization    {}\nID              {}",
                org["name"].as_str().unwrap_or_default(),
                org["id"].as_str().unwrap_or_default()
            );
        } else {
            println!("{output:#}");
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    match run(Args::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("catchr: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;
    #[test]
    fn valid_commands() {
        super::Args::command().debug_assert();
    }
}
