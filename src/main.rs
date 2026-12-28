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
#[derive(clap::Args)]
struct AdsAdCreate {
    #[arg(long, allow_hyphen_values = true, conflicts_with_all = ["platform", "source_id", "account_id", "parameters", "platform_options", "idempotency_key", "name", "status", "customer_id", "second_description", "budget_level", "is_adset_budget_sharing_enabled", "billing_event", "destination_type", "ad_format", "page_id", "image_hash", "call_to_action", "dsa_beneficiary", "dsa_payor", "advertising_channel_type", "contains_eu_political_advertising", "location_id", "cpc_bid", "start_time_ms", "image_id", "pin_id", "max_bid_micros", "start_time", "conversion_pixel_id", "post_id", "top_snap_media_id", "profile_id", "asset_id", "logo_asset_id", "identity_id", "video_id", "cover_image_id", "schedule_start_time", "funding_instrument_id", "tweet_id", "end_time"], help = "Complete ActionRequest JSON, or - for stdin")]
    body: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Connector platform slug")]
    platform: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Configured source ID")]
    source_id: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Provider account ID")]
    account_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Common action parameters as JSON"
    )]
    parameters: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Provider-specific action options as JSON"
    )]
    platform_options: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Stable key for one intended immediate write"
    )]
    idempotency_key: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Campaign name. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads. Required on: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    name: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Status. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    status: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Microsoft Advertising manager account ID (CustomerId). Platforms: bing-ads. Required on: bing-ads."
    )]
    customer_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Second description. Platforms: bing-ads. Required on: bing-ads."
    )]
    second_description: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Budget level. Platforms: facebook-ads. Required on: facebook-ads."
    )]
    budget_level: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Is adset budget sharing enabled. Platforms: facebook-ads. Required on: facebook-ads."
    )]
    is_adset_budget_sharing_enabled: Option<bool>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Billing event. Platforms: facebook-ads. Required on: facebook-ads."
    )]
    billing_event: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Destination type. Platforms: facebook-ads. Required on: facebook-ads."
    )]
    destination_type: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Ad format. Platforms: facebook-ads, google-ads. Required on: facebook-ads, google-ads."
    )]
    ad_format: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Facebook Page ID used by the link creative. Platforms: facebook-ads. Required on: facebook-ads."
    )]
    page_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Image hash. Platforms: facebook-ads. Required on: facebook-ads."
    )]
    image_hash: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Call to action. Platforms: facebook-ads. Required on: facebook-ads."
    )]
    call_to_action: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Dsa beneficiary. Platforms: facebook-ads."
    )]
    dsa_beneficiary: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Dsa payor. Platforms: facebook-ads."
    )]
    dsa_payor: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Advertising channel type. Platforms: google-ads. Required on: google-ads."
    )]
    advertising_channel_type: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Contains eu political advertising. Platforms: google-ads. Required on: google-ads."
    )]
    contains_eu_political_advertising: Option<bool>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Location id. Platforms: linkedin. Required on: linkedin."
    )]
    location_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Cpc bid. Platforms: linkedin. Required on: linkedin."
    )]
    cpc_bid: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Start time ms. Platforms: linkedin. Required on: linkedin."
    )]
    start_time_ms: Option<i64>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Image id. Platforms: linkedin. Required on: linkedin."
    )]
    image_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Pin id. Platforms: pinterest-ads. Required on: pinterest-ads."
    )]
    pin_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Max bid micros. Platforms: pinterest-ads. Required on: pinterest-ads."
    )]
    max_bid_micros: Option<i64>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Start time. Platforms: reddit-ads, snapchat-ads, spotify-ads, twitter-ads. Required on: reddit-ads, snapchat-ads, spotify-ads, twitter-ads."
    )]
    start_time: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Conversion pixel id. Platforms: reddit-ads. Required on: reddit-ads."
    )]
    conversion_pixel_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Post id. Platforms: reddit-ads. Required on: reddit-ads."
    )]
    post_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Top snap media id. Platforms: snapchat-ads. Required on: snapchat-ads."
    )]
    top_snap_media_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Profile id. Platforms: snapchat-ads. Required on: snapchat-ads."
    )]
    profile_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Asset id. Platforms: spotify-ads. Required on: spotify-ads."
    )]
    asset_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Logo asset id. Platforms: spotify-ads. Required on: spotify-ads."
    )]
    logo_asset_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Identity id. Platforms: tik-tok. Required on: tik-tok."
    )]
    identity_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Video id. Platforms: tik-tok. Required on: tik-tok."
    )]
    video_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Cover image id. Platforms: tik-tok. Required on: tik-tok."
    )]
    cover_image_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Schedule start time. Platforms: tik-tok. Required on: tik-tok."
    )]
    schedule_start_time: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Funding instrument id. Platforms: twitter-ads. Required on: twitter-ads."
    )]
    funding_instrument_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Tweet id. Platforms: twitter-ads. Required on: twitter-ads."
    )]
    tweet_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "End time. Platforms: twitter-ads. Required on: twitter-ads."
    )]
    end_time: Option<String>,
    #[arg(long, help = "Stage this write for review before confirmation")]
    stage: bool,
}
#[derive(clap::Args)]
struct AdsBudgetUpdate {
    #[arg(long, allow_hyphen_values = true, conflicts_with_all = ["platform", "source_id", "account_id", "parameters", "platform_options", "idempotency_key", "budget_id", "customer_id", "budget_level"], help = "Complete ActionRequest JSON, or - for stdin")]
    body: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Connector platform slug")]
    platform: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Configured source ID")]
    source_id: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Provider account ID")]
    account_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Common action parameters as JSON"
    )]
    parameters: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Provider-specific action options as JSON"
    )]
    platform_options: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Stable key for one intended immediate write"
    )]
    idempotency_key: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Budget ID in the selected ad account. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads. Required on: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    budget_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Microsoft Advertising manager account ID (CustomerId). Platforms: bing-ads. Required on: bing-ads."
    )]
    customer_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Facebook resource type that owns the budget ID. Platforms: facebook-ads. Required on: facebook-ads."
    )]
    budget_level: Option<String>,
    #[arg(long, help = "Stage this write for review before confirmation")]
    stage: bool,
}
#[derive(clap::Args)]
struct AdsCampaignCreate {
    #[arg(long, allow_hyphen_values = true, conflicts_with_all = ["platform", "source_id", "account_id", "parameters", "platform_options", "idempotency_key", "name", "objective", "status", "customer_id", "budget_level", "is_adset_budget_sharing_enabled", "advertising_channel_type", "contains_eu_political_advertising", "location_id", "cpc_bid", "start_time_ms", "campaign_group_id", "start_time", "conversion_pixel_id", "ad_set_name", "funding_instrument_id"], help = "Complete ActionRequest JSON, or - for stdin")]
    body: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Connector platform slug")]
    platform: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Configured source ID")]
    source_id: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Provider account ID")]
    account_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Common action parameters as JSON"
    )]
    parameters: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Provider-specific action options as JSON"
    )]
    platform_options: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Stable key for one intended immediate write"
    )]
    idempotency_key: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Campaign name. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads. Required on: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    name: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Objective. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    objective: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Status. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    status: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Microsoft Advertising manager account ID (CustomerId). Platforms: bing-ads. Required on: bing-ads."
    )]
    customer_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Budget level. Platforms: facebook-ads. Required on: facebook-ads."
    )]
    budget_level: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Is adset budget sharing enabled. Platforms: facebook-ads. Required on: facebook-ads."
    )]
    is_adset_budget_sharing_enabled: Option<bool>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Advertising channel type. Platforms: google-ads. Required on: google-ads."
    )]
    advertising_channel_type: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Contains eu political advertising. Platforms: google-ads. Required on: google-ads."
    )]
    contains_eu_political_advertising: Option<bool>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Location id. Platforms: linkedin. Required on: linkedin."
    )]
    location_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Cpc bid. Platforms: linkedin. Required on: linkedin."
    )]
    cpc_bid: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Start time ms. Platforms: linkedin. Required on: linkedin."
    )]
    start_time_ms: Option<i64>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Campaign group id. Platforms: linkedin. Required on: linkedin."
    )]
    campaign_group_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Start time. Platforms: reddit-ads, snapchat-ads, spotify-ads. Required on: reddit-ads, snapchat-ads, spotify-ads."
    )]
    start_time: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Conversion pixel id. Platforms: reddit-ads. Required on: reddit-ads."
    )]
    conversion_pixel_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Ad set name. Platforms: spotify-ads. Required on: spotify-ads."
    )]
    ad_set_name: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Funding instrument id. Platforms: twitter-ads. Required on: twitter-ads."
    )]
    funding_instrument_id: Option<String>,
    #[arg(long, help = "Stage this write for review before confirmation")]
    stage: bool,
}
#[derive(clap::Args)]
struct AdsCampaignEnable {
    #[arg(long, allow_hyphen_values = true, conflicts_with_all = ["platform", "source_id", "account_id", "parameters", "platform_options", "idempotency_key", "campaign_id", "customer_id"], help = "Complete ActionRequest JSON, or - for stdin")]
    body: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Connector platform slug")]
    platform: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Configured source ID")]
    source_id: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Provider account ID")]
    account_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Common action parameters as JSON"
    )]
    parameters: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Provider-specific action options as JSON"
    )]
    platform_options: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Stable key for one intended immediate write"
    )]
    idempotency_key: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Campaign ID in the selected ad account. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads. Required on: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    campaign_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Microsoft Advertising manager account ID (CustomerId). Platforms: bing-ads. Required on: bing-ads."
    )]
    customer_id: Option<String>,
    #[arg(long, help = "Stage this write for review before confirmation")]
    stage: bool,
}
#[derive(clap::Args)]
struct AdsCampaignGet {
    #[arg(long, allow_hyphen_values = true, conflicts_with_all = ["platform", "source_id", "account_id", "parameters", "platform_options", "campaign_id", "customer_id"], help = "Complete ActionRequest JSON, or - for stdin")]
    body: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Connector platform slug")]
    platform: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Configured source ID")]
    source_id: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Provider account ID")]
    account_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Common action parameters as JSON"
    )]
    parameters: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Provider-specific action options as JSON"
    )]
    platform_options: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Campaign ID in the selected ad account. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads. Required on: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    campaign_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Microsoft Advertising manager account ID (CustomerId). Platforms: bing-ads. Required on: bing-ads."
    )]
    customer_id: Option<String>,
}
#[derive(clap::Args)]
struct AdsCampaignList {
    #[arg(long, allow_hyphen_values = true, conflicts_with_all = ["platform", "source_id", "account_id", "parameters", "platform_options", "limit", "cursor", "customer_id"], help = "Complete ActionRequest JSON, or - for stdin")]
    body: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Connector platform slug")]
    platform: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Configured source ID")]
    source_id: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Provider account ID")]
    account_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Common action parameters as JSON"
    )]
    parameters: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Provider-specific action options as JSON"
    )]
    platform_options: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Maximum campaigns to return. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    limit: Option<i64>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Opaque provider cursor returned by the previous page. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    cursor: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Microsoft Advertising manager account ID (CustomerId). Platforms: bing-ads. Required on: bing-ads."
    )]
    customer_id: Option<String>,
}
#[derive(clap::Args)]
struct AdsCampaignPause {
    #[arg(long, allow_hyphen_values = true, conflicts_with_all = ["platform", "source_id", "account_id", "parameters", "platform_options", "idempotency_key", "campaign_id", "customer_id"], help = "Complete ActionRequest JSON, or - for stdin")]
    body: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Connector platform slug")]
    platform: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Configured source ID")]
    source_id: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Provider account ID")]
    account_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Common action parameters as JSON"
    )]
    parameters: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Provider-specific action options as JSON"
    )]
    platform_options: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Stable key for one intended immediate write"
    )]
    idempotency_key: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Campaign ID in the selected ad account. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads. Required on: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    campaign_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Microsoft Advertising manager account ID (CustomerId). Platforms: bing-ads. Required on: bing-ads."
    )]
    customer_id: Option<String>,
    #[arg(long, help = "Stage this write for review before confirmation")]
    stage: bool,
}
#[derive(clap::Args)]
struct AdsCampaignUpdate {
    #[arg(long, allow_hyphen_values = true, conflicts_with_all = ["platform", "source_id", "account_id", "parameters", "platform_options", "idempotency_key", "campaign_id", "name", "customer_id"], help = "Complete ActionRequest JSON, or - for stdin")]
    body: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Connector platform slug")]
    platform: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Configured source ID")]
    source_id: Option<String>,
    #[arg(long, conflicts_with = "body", help = "Provider account ID")]
    account_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Common action parameters as JSON"
    )]
    parameters: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Provider-specific action options as JSON"
    )]
    platform_options: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Stable key for one intended immediate write"
    )]
    idempotency_key: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Campaign ID in the selected ad account. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads. Required on: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    campaign_id: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Campaign name. Platforms: bing-ads, facebook-ads, google-ads, linkedin, pinterest-ads, reddit-ads, snapchat-ads, spotify-ads, tik-tok, twitter-ads."
    )]
    name: Option<String>,
    #[arg(
        long,
        conflicts_with = "body",
        help = "Microsoft Advertising manager account ID (CustomerId). Platforms: bing-ads. Required on: bing-ads."
    )]
    customer_id: Option<String>,
    #[arg(long, help = "Stage this write for review before confirmation")]
    stage: bool,
}
#[derive(Subcommand)]
enum Ads {
    #[command(subcommand)]
    Ad(Box<AdsAd>),
    #[command(subcommand)]
    Budget(Box<AdsBudget>),
    #[command(subcommand)]
    Campaign(Box<AdsCampaign>),
}
#[derive(Subcommand)]
enum AdsAd {
    #[command(about = "Create a paused ad and its campaign")]
    Create(Box<AdsAdCreate>),
}
#[derive(Subcommand)]
enum AdsBudget {
    #[command(about = "Change an advertising budget")]
    Update(Box<AdsBudgetUpdate>),
}
#[derive(Subcommand)]
enum AdsCampaign {
    #[command(about = "Create a paused campaign")]
    Create(Box<AdsCampaignCreate>),
    #[command(about = "Enable a campaign")]
    Enable(Box<AdsCampaignEnable>),
    #[command(about = "Get a campaign")]
    Get(Box<AdsCampaignGet>),
    #[command(about = "List campaigns")]
    List(Box<AdsCampaignList>),
    #[command(about = "Pause a campaign")]
    Pause(Box<AdsCampaignPause>),
    #[command(about = "Rename a campaign")]
    Update(Box<AdsCampaignUpdate>),
}
#[derive(Subcommand)]
enum Actions {
    #[command(about = "Confirm a reviewed action once")]
    Confirm {
        #[arg(long, help = "Stage identifier returned by a preview")]
        stage_id: String,
    },
    #[command(about = "Check an action and reconcile uncertain results")]
    Status {
        #[arg(long, help = "Stage identifier returned by a preview")]
        stage_id: String,
    },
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
    #[command(subcommand)]
    Ads(Box<Ads>),
    #[command(subcommand)]
    Actions(Box<Actions>),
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

fn json_object(
    value: Option<&str>,
    label: &str,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    match value {
        None => Ok(serde_json::Map::new()),
        Some(raw) => read_body(raw)?
            .as_object()
            .cloned()
            .ok_or_else(|| format!("{label} must be a JSON object").into()),
    }
}

#[allow(clippy::too_many_arguments)]
fn action_request(
    raw: Option<&str>,
    platform: Option<String>,
    source_id: Option<String>,
    account_id: Option<String>,
    parameters_json: Option<&str>,
    platform_options_json: Option<&str>,
    idempotency_key: Option<String>,
    parameter_fields: &[(&str, Option<serde_json::Value>)],
    platform_option_fields: &[(&str, Option<serde_json::Value>)],
    writes: bool,
    stage: bool,
) -> Result<catchr::models::ActionRequest> {
    let value = if let Some(raw) = raw {
        read_body(raw)?
    } else {
        let platform = platform.ok_or("--platform is required unless --body is used")?;
        let source_id = source_id.ok_or("--source-id is required unless --body is used")?;
        let account_id = account_id.ok_or("--account-id is required unless --body is used")?;
        let mut parameters = json_object(parameters_json, "--parameters")?;
        let mut platform_options = json_object(platform_options_json, "--platform-options")?;
        for (name, value) in parameter_fields {
            if let Some(value) = value {
                parameters.insert((*name).to_owned(), value.clone());
            }
        }
        for (name, value) in platform_option_fields {
            if let Some(value) = value {
                platform_options.insert((*name).to_owned(), value.clone());
            }
        }
        let mut request = serde_json::json!({
            "platform": platform,
            "source_id": source_id,
            "account_id": account_id,
        });
        let object = request.as_object_mut().expect("action request object");
        if parameters_json.is_some() || !parameters.is_empty() {
            object.insert("parameters".into(), parameters.into());
        }
        if platform_options_json.is_some() || !platform_options.is_empty() {
            object.insert("platformOptions".into(), platform_options.into());
        }
        if let Some(key) = idempotency_key {
            object.insert("idempotency_key".into(), key.into());
        }
        request
    };
    if writes
        && !stage
        && value
            .get("idempotency_key")
            .and_then(serde_json::Value::as_str)
            .is_none()
    {
        return Err(
            "--idempotency-key is required for an immediate write; staged writes may omit it"
                .into(),
        );
    }
    let request: catchr::models::ActionRequest = serde_json::from_value(value.clone())?;
    // Serde drops unknown keys by default. Never silently discard a target override.
    if serde_json::to_value(&request)? != value {
        return Err(
            "Unknown or null action envelope field. Check the target and platformOptions keys."
                .into(),
        );
    }
    Ok(request)
}

fn action_help_requested(arguments: &[String], command: &[&str], platform: &str) -> bool {
    let help = arguments
        .iter()
        .any(|argument| argument == "--help" || argument == "-h");
    let command = arguments
        .windows(command.len())
        .any(|items| items.iter().map(String::as_str).eq(command.iter().copied()));
    let platform = arguments
        .windows(2)
        .any(|items| items[0] == "--platform" && items[1] == platform)
        || arguments
            .iter()
            .any(|argument| argument.strip_prefix("--platform=") == Some(platform));
    help && command && platform
}

fn platform_action_help(arguments: &[String]) -> Option<&'static str> {
    if action_help_requested(arguments, &["ads", "ad", "create"], "bing-ads") {
        return Some("Create a paused ad and its campaign\n\nUsage: catchr ads ad create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: bing-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for bing-ads: name, campaign, ad_group, budget, creative, status, bidding, targeting. Required keys: name, campaign, ad_group, budget, creative.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for bing-ads: customer_id, additional_headlines, second_description. Required keys: customer_id, additional_headlines, second_description.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for bing-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for bing-ads.\n      --customer-id <CUSTOMER_ID>\n          Microsoft Advertising manager account ID (CustomerId). Required for bing-ads.\n      --second-description <SECOND_DESCRIPTION>\n          Second description. Required for bing-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "ad", "create"], "facebook-ads") {
        return Some("Create a paused ad and its campaign\n\nUsage: catchr ads ad create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: facebook-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for facebook-ads: name, campaign, ad_group, budget, creative, status, bidding, targeting. Required keys: name, campaign, ad_group, budget, creative.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for facebook-ads: special_ad_categories, budget_level, is_adset_budget_sharing_enabled, billing_event, destination_type, publisher_platforms, facebook_positions, ad_format, page_id, image_hash, call_to_action, dsa_beneficiary, dsa_payor. Required keys: special_ad_categories, budget_level, is_adset_budget_sharing_enabled, billing_event, destination_type, publisher_platforms, facebook_positions, ad_format, page_id, image_hash, call_to_action.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for facebook-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for facebook-ads.\n      --budget-level <BUDGET_LEVEL>\n          Budget level. Value: \"ad_set\". Required for facebook-ads.\n      --is-adset-budget-sharing-enabled <IS_ADSET_BUDGET_SHARING_ENABLED>\n          Is adset budget sharing enabled. Value: false. Required for facebook-ads.\n      --billing-event <BILLING_EVENT>\n          Billing event. Values: IMPRESSIONS, LINK_CLICKS. Required for facebook-ads.\n      --destination-type <DESTINATION_TYPE>\n          Destination type. Value: \"WEBSITE\". Required for facebook-ads.\n      --ad-format <AD_FORMAT>\n          Ad format. Value: \"SINGLE_IMAGE\". Required for facebook-ads.\n      --page-id <PAGE_ID>\n          Facebook Page ID used by the link creative. Required for facebook-ads.\n      --image-hash <IMAGE_HASH>\n          Image hash. Required for facebook-ads.\n      --call-to-action <CALL_TO_ACTION>\n          Call to action. Values: LEARN_MORE, SIGN_UP, SHOP_NOW, CONTACT_US. Required for facebook-ads.\n      --dsa-beneficiary <DSA_BENEFICIARY>\n          Dsa beneficiary. Optional for facebook-ads.\n      --dsa-payor <DSA_PAYOR>\n          Dsa payor. Optional for facebook-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "ad", "create"], "google-ads") {
        return Some("Create a paused ad and its campaign\n\nUsage: catchr ads ad create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: google-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for google-ads: name, campaign, ad_group, budget, creative, status, bidding, targeting. Required keys: name, campaign, ad_group, budget, creative.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for google-ads: advertising_channel_type, contains_eu_political_advertising, ad_format, keywords, additional_headlines, additional_descriptions. Required keys: advertising_channel_type, contains_eu_political_advertising, ad_format, keywords, additional_headlines, additional_descriptions.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for google-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for google-ads.\n      --advertising-channel-type <ADVERTISING_CHANNEL_TYPE>\n          Advertising channel type. Value: \"SEARCH\". Required for google-ads.\n      --contains-eu-political-advertising <CONTAINS_EU_POLITICAL_ADVERTISING>\n          Contains eu political advertising. Required for google-ads.\n      --ad-format <AD_FORMAT>\n          Ad format. Value: \"RESPONSIVE_SEARCH_AD\". Required for google-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "ad", "create"], "linkedin") {
        return Some("Create a paused ad and its campaign\n\nUsage: catchr ads ad create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: linkedin.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for linkedin: name, campaign, ad_group, budget, creative, status, bidding, targeting. Required keys: name, campaign, ad_group, budget, creative.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for linkedin: location_id, cpc_bid, start_time_ms, image_id. Required keys: location_id, cpc_bid, start_time_ms, image_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for linkedin.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for linkedin.\n      --location-id <LOCATION_ID>\n          Location id. Required for linkedin.\n      --cpc-bid <CPC_BID>\n          Cpc bid. Required for linkedin.\n      --start-time-ms <START_TIME_MS>\n          Start time ms. Required for linkedin.\n      --image-id <IMAGE_ID>\n          Image id. Required for linkedin.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "ad", "create"], "pinterest-ads") {
        return Some("Create a paused ad and its campaign\n\nUsage: catchr ads ad create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: pinterest-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for pinterest-ads: name, campaign, ad_group, budget, creative, status, bidding, targeting. Required keys: name, campaign, ad_group, budget, creative.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for pinterest-ads: pin_id, max_bid_micros. Required keys: pin_id, max_bid_micros.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for pinterest-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for pinterest-ads.\n      --pin-id <PIN_ID>\n          Pin id. Required for pinterest-ads.\n      --max-bid-micros <MAX_BID_MICROS>\n          Max bid micros. Required for pinterest-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "ad", "create"], "reddit-ads") {
        return Some("Create a paused ad and its campaign\n\nUsage: catchr ads ad create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: reddit-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for reddit-ads: name, campaign, ad_group, budget, creative, status, bidding, targeting. Required keys: name, campaign, ad_group, budget, creative.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for reddit-ads: start_time, conversion_pixel_id, post_id. Required keys: start_time, conversion_pixel_id, post_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for reddit-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for reddit-ads.\n      --start-time <START_TIME>\n          Start time. Required for reddit-ads.\n      --conversion-pixel-id <CONVERSION_PIXEL_ID>\n          Conversion pixel id. Required for reddit-ads.\n      --post-id <POST_ID>\n          Post id. Required for reddit-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "ad", "create"], "snapchat-ads") {
        return Some("Create a paused ad and its campaign\n\nUsage: catchr ads ad create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: snapchat-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for snapchat-ads: name, campaign, ad_group, budget, creative, status, bidding, targeting. Required keys: name, campaign, ad_group, budget, creative.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for snapchat-ads: start_time, top_snap_media_id, profile_id. Required keys: start_time, top_snap_media_id, profile_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for snapchat-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for snapchat-ads.\n      --start-time <START_TIME>\n          Start time. Required for snapchat-ads.\n      --top-snap-media-id <TOP_SNAP_MEDIA_ID>\n          Top snap media id. Required for snapchat-ads.\n      --profile-id <PROFILE_ID>\n          Profile id. Required for snapchat-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "ad", "create"], "spotify-ads") {
        return Some("Create a paused ad and its campaign\n\nUsage: catchr ads ad create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: spotify-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for spotify-ads: name, campaign, ad_group, budget, creative, status, bidding, targeting. Required keys: name, campaign, ad_group, budget, creative.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for spotify-ads: start_time, asset_id, logo_asset_id. Required keys: start_time, asset_id, logo_asset_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for spotify-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for spotify-ads.\n      --start-time <START_TIME>\n          Start time. Required for spotify-ads.\n      --asset-id <ASSET_ID>\n          Asset id. Required for spotify-ads.\n      --logo-asset-id <LOGO_ASSET_ID>\n          Logo asset id. Required for spotify-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "ad", "create"], "tik-tok") {
        return Some("Create a paused ad and its campaign\n\nUsage: catchr ads ad create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: tik-tok.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for tik-tok: name, campaign, ad_group, budget, creative, status, bidding, targeting. Required keys: name, campaign, ad_group, budget, creative.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for tik-tok: location_ids, identity_id, video_id, cover_image_id, schedule_start_time. Required keys: location_ids, identity_id, video_id, cover_image_id, schedule_start_time.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for tik-tok.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for tik-tok.\n      --identity-id <IDENTITY_ID>\n          Identity id. Required for tik-tok.\n      --video-id <VIDEO_ID>\n          Video id. Required for tik-tok.\n      --cover-image-id <COVER_IMAGE_ID>\n          Cover image id. Required for tik-tok.\n      --schedule-start-time <SCHEDULE_START_TIME>\n          Schedule start time. Required for tik-tok.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "ad", "create"], "twitter-ads") {
        return Some("Create a paused ad and its campaign\n\nUsage: catchr ads ad create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: twitter-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for twitter-ads: name, campaign, ad_group, budget, creative, status, bidding, targeting. Required keys: name, campaign, ad_group, budget, creative.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for twitter-ads: funding_instrument_id, tweet_id, start_time, end_time. Required keys: funding_instrument_id, tweet_id, start_time, end_time.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for twitter-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for twitter-ads.\n      --funding-instrument-id <FUNDING_INSTRUMENT_ID>\n          Funding instrument id. Required for twitter-ads.\n      --tweet-id <TWEET_ID>\n          Tweet id. Required for twitter-ads.\n      --start-time <START_TIME>\n          Start time. Required for twitter-ads.\n      --end-time <END_TIME>\n          End time. Required for twitter-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "budget", "update"], "bing-ads") {
        return Some("Change an advertising budget\n\nUsage: catchr ads budget update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: bing-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for bing-ads: budget_id, money. Required keys: budget_id, money.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for bing-ads: customer_id. Required keys: customer_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --budget-id <BUDGET_ID>\n          Budget ID in the selected ad account. Required for bing-ads.\n      --customer-id <CUSTOMER_ID>\n          Microsoft Advertising manager account ID (CustomerId). Required for bing-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "budget", "update"], "facebook-ads") {
        return Some("Change an advertising budget\n\nUsage: catchr ads budget update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: facebook-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for facebook-ads: budget_id, money. Required keys: budget_id, money.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for facebook-ads: budget_level. Required keys: budget_level.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --budget-id <BUDGET_ID>\n          Budget ID in the selected ad account. Required for facebook-ads.\n      --budget-level <BUDGET_LEVEL>\n          Facebook resource type that owns the budget ID. Values: campaign, ad_set. Required for facebook-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "budget", "update"], "google-ads") {
        return Some("Change an advertising budget\n\nUsage: catchr ads budget update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: google-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for google-ads: budget_id, money. Required keys: budget_id, money.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for google-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --budget-id <BUDGET_ID>\n          Budget ID in the selected ad account. Required for google-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "budget", "update"], "linkedin") {
        return Some("Change an advertising budget\n\nUsage: catchr ads budget update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: linkedin.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for linkedin: budget_id, money. Required keys: budget_id, money.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for linkedin: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --budget-id <BUDGET_ID>\n          Budget ID in the selected ad account. Required for linkedin.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "budget", "update"], "pinterest-ads") {
        return Some("Change an advertising budget\n\nUsage: catchr ads budget update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: pinterest-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for pinterest-ads: budget_id, money. Required keys: budget_id, money.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for pinterest-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --budget-id <BUDGET_ID>\n          Budget ID in the selected ad account. Required for pinterest-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "budget", "update"], "reddit-ads") {
        return Some("Change an advertising budget\n\nUsage: catchr ads budget update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: reddit-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for reddit-ads: budget_id, money. Required keys: budget_id, money.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for reddit-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --budget-id <BUDGET_ID>\n          Budget ID in the selected ad account. Required for reddit-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "budget", "update"], "snapchat-ads") {
        return Some("Change an advertising budget\n\nUsage: catchr ads budget update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: snapchat-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for snapchat-ads: budget_id, money. Required keys: budget_id, money.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for snapchat-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --budget-id <BUDGET_ID>\n          Budget ID in the selected ad account. Required for snapchat-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "budget", "update"], "spotify-ads") {
        return Some("Change an advertising budget\n\nUsage: catchr ads budget update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: spotify-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for spotify-ads: budget_id, money. Required keys: budget_id, money.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for spotify-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --budget-id <BUDGET_ID>\n          Budget ID in the selected ad account. Required for spotify-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "budget", "update"], "tik-tok") {
        return Some("Change an advertising budget\n\nUsage: catchr ads budget update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: tik-tok.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for tik-tok: budget_id, money. Required keys: budget_id, money.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for tik-tok: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --budget-id <BUDGET_ID>\n          Budget ID in the selected ad account. Required for tik-tok.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "budget", "update"], "twitter-ads") {
        return Some("Change an advertising budget\n\nUsage: catchr ads budget update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: twitter-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for twitter-ads: budget_id, money. Required keys: budget_id, money.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for twitter-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --budget-id <BUDGET_ID>\n          Budget ID in the selected ad account. Required for twitter-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "create"], "bing-ads") {
        return Some("Create a paused campaign\n\nUsage: catchr ads campaign create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: bing-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for bing-ads: name, budget, objective, status, bidding, targeting. Required keys: name, budget.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for bing-ads: customer_id. Required keys: customer_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for bing-ads.\n      --objective <OBJECTIVE>\n          Objective. Value: \"traffic\". Optional for bing-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for bing-ads.\n      --customer-id <CUSTOMER_ID>\n          Microsoft Advertising manager account ID (CustomerId). Required for bing-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "create"], "facebook-ads") {
        return Some("Create a paused campaign\n\nUsage: catchr ads campaign create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: facebook-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for facebook-ads: name, budget, objective, status, bidding, targeting. Required keys: name, budget.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for facebook-ads: special_ad_categories, budget_level, is_adset_budget_sharing_enabled. Required keys: special_ad_categories, budget_level, is_adset_budget_sharing_enabled.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for facebook-ads.\n      --objective <OBJECTIVE>\n          Objective. Value: \"traffic\". Optional for facebook-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for facebook-ads.\n      --budget-level <BUDGET_LEVEL>\n          Budget level. Value: \"campaign\". Required for facebook-ads.\n      --is-adset-budget-sharing-enabled <IS_ADSET_BUDGET_SHARING_ENABLED>\n          Is adset budget sharing enabled. Value: false. Required for facebook-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "create"], "google-ads") {
        return Some("Create a paused campaign\n\nUsage: catchr ads campaign create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: google-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for google-ads: name, budget, objective, status, bidding, targeting. Required keys: name, budget.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for google-ads: advertising_channel_type, contains_eu_political_advertising. Required keys: advertising_channel_type, contains_eu_political_advertising.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for google-ads.\n      --objective <OBJECTIVE>\n          Objective. Value: \"traffic\". Optional for google-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for google-ads.\n      --advertising-channel-type <ADVERTISING_CHANNEL_TYPE>\n          Advertising channel type. Value: \"SEARCH\". Required for google-ads.\n      --contains-eu-political-advertising <CONTAINS_EU_POLITICAL_ADVERTISING>\n          Contains eu political advertising. Required for google-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "create"], "linkedin") {
        return Some("Create a paused campaign\n\nUsage: catchr ads campaign create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: linkedin.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for linkedin: name, budget, objective, status, bidding, targeting. Required keys: name, budget.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for linkedin: location_id, cpc_bid, start_time_ms, campaign_group_id. Required keys: location_id, cpc_bid, start_time_ms, campaign_group_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for linkedin.\n      --objective <OBJECTIVE>\n          Objective. Value: \"traffic\". Optional for linkedin.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for linkedin.\n      --location-id <LOCATION_ID>\n          Location id. Required for linkedin.\n      --cpc-bid <CPC_BID>\n          Cpc bid. Required for linkedin.\n      --start-time-ms <START_TIME_MS>\n          Start time ms. Required for linkedin.\n      --campaign-group-id <CAMPAIGN_GROUP_ID>\n          Campaign group id. Required for linkedin.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "create"], "pinterest-ads") {
        return Some("Create a paused campaign\n\nUsage: catchr ads campaign create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: pinterest-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for pinterest-ads: name, budget, objective, status, bidding, targeting. Required keys: name, budget.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for pinterest-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for pinterest-ads.\n      --objective <OBJECTIVE>\n          Objective. Value: \"traffic\". Optional for pinterest-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for pinterest-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "create"], "reddit-ads") {
        return Some("Create a paused campaign\n\nUsage: catchr ads campaign create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: reddit-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for reddit-ads: name, budget, objective, status, bidding, targeting. Required keys: name, budget.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for reddit-ads: start_time, conversion_pixel_id. Required keys: start_time, conversion_pixel_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for reddit-ads.\n      --objective <OBJECTIVE>\n          Objective. Value: \"traffic\". Optional for reddit-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for reddit-ads.\n      --start-time <START_TIME>\n          Start time. Required for reddit-ads.\n      --conversion-pixel-id <CONVERSION_PIXEL_ID>\n          Conversion pixel id. Required for reddit-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "create"], "snapchat-ads") {
        return Some("Create a paused campaign\n\nUsage: catchr ads campaign create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: snapchat-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for snapchat-ads: name, budget, objective, status, bidding, targeting. Required keys: name, budget.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for snapchat-ads: start_time. Required keys: start_time.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for snapchat-ads.\n      --objective <OBJECTIVE>\n          Objective. Value: \"traffic\". Optional for snapchat-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for snapchat-ads.\n      --start-time <START_TIME>\n          Start time. Required for snapchat-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "create"], "spotify-ads") {
        return Some("Create a paused campaign\n\nUsage: catchr ads campaign create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: spotify-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for spotify-ads: name, budget, objective, status, bidding, targeting. Required keys: name, budget.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for spotify-ads: start_time, ad_set_name. Required keys: start_time, ad_set_name.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for spotify-ads.\n      --objective <OBJECTIVE>\n          Objective. Value: \"traffic\". Optional for spotify-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for spotify-ads.\n      --start-time <START_TIME>\n          Start time. Required for spotify-ads.\n      --ad-set-name <AD_SET_NAME>\n          Ad set name. Required for spotify-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "create"], "tik-tok") {
        return Some("Create a paused campaign\n\nUsage: catchr ads campaign create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: tik-tok.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for tik-tok: name, budget, objective, status, bidding, targeting. Required keys: name, budget.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for tik-tok: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for tik-tok.\n      --objective <OBJECTIVE>\n          Objective. Value: \"traffic\". Optional for tik-tok.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for tik-tok.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "create"], "twitter-ads") {
        return Some("Create a paused campaign\n\nUsage: catchr ads campaign create [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: twitter-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for twitter-ads: name, budget, objective, status, bidding, targeting. Required keys: name, budget.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for twitter-ads: funding_instrument_id. Required keys: funding_instrument_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --name <NAME>\n          Campaign name. Required for twitter-ads.\n      --objective <OBJECTIVE>\n          Objective. Value: \"traffic\". Optional for twitter-ads.\n      --status <STATUS>\n          Status. Value: \"paused\". Optional for twitter-ads.\n      --funding-instrument-id <FUNDING_INSTRUMENT_ID>\n          Funding instrument id. Required for twitter-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "enable"], "bing-ads") {
        return Some("Enable a campaign\n\nUsage: catchr ads campaign enable [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: bing-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for bing-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for bing-ads: customer_id. Required keys: customer_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for bing-ads.\n      --customer-id <CUSTOMER_ID>\n          Microsoft Advertising manager account ID (CustomerId). Required for bing-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "enable"], "facebook-ads") {
        return Some("Enable a campaign\n\nUsage: catchr ads campaign enable [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: facebook-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for facebook-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for facebook-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for facebook-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "enable"], "google-ads") {
        return Some("Enable a campaign\n\nUsage: catchr ads campaign enable [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: google-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for google-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for google-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for google-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "enable"], "linkedin") {
        return Some("Enable a campaign\n\nUsage: catchr ads campaign enable [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: linkedin.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for linkedin: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for linkedin: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for linkedin.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "enable"], "pinterest-ads") {
        return Some("Enable a campaign\n\nUsage: catchr ads campaign enable [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: pinterest-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for pinterest-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for pinterest-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for pinterest-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "enable"], "reddit-ads") {
        return Some("Enable a campaign\n\nUsage: catchr ads campaign enable [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: reddit-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for reddit-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for reddit-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for reddit-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "enable"], "snapchat-ads") {
        return Some("Enable a campaign\n\nUsage: catchr ads campaign enable [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: snapchat-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for snapchat-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for snapchat-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for snapchat-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "enable"], "spotify-ads") {
        return Some("Enable a campaign\n\nUsage: catchr ads campaign enable [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: spotify-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for spotify-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for spotify-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for spotify-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "enable"], "tik-tok") {
        return Some("Enable a campaign\n\nUsage: catchr ads campaign enable [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: tik-tok.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for tik-tok: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for tik-tok: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for tik-tok.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "enable"], "twitter-ads") {
        return Some("Enable a campaign\n\nUsage: catchr ads campaign enable [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: twitter-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for twitter-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for twitter-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for twitter-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "get"], "bing-ads") {
        return Some("Get a campaign\n\nUsage: catchr ads campaign get [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: bing-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for bing-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for bing-ads: customer_id. Required keys: customer_id.\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for bing-ads.\n      --customer-id <CUSTOMER_ID>\n          Microsoft Advertising manager account ID (CustomerId). Required for bing-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "get"], "facebook-ads") {
        return Some("Get a campaign\n\nUsage: catchr ads campaign get [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: facebook-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for facebook-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for facebook-ads: none. Required keys: none.\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for facebook-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "get"], "google-ads") {
        return Some("Get a campaign\n\nUsage: catchr ads campaign get [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: google-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for google-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for google-ads: none. Required keys: none.\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for google-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "get"], "linkedin") {
        return Some("Get a campaign\n\nUsage: catchr ads campaign get [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: linkedin.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for linkedin: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for linkedin: none. Required keys: none.\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for linkedin.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "get"], "pinterest-ads") {
        return Some("Get a campaign\n\nUsage: catchr ads campaign get [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: pinterest-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for pinterest-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for pinterest-ads: none. Required keys: none.\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for pinterest-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "get"], "reddit-ads") {
        return Some("Get a campaign\n\nUsage: catchr ads campaign get [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: reddit-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for reddit-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for reddit-ads: none. Required keys: none.\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for reddit-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "get"], "snapchat-ads") {
        return Some("Get a campaign\n\nUsage: catchr ads campaign get [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: snapchat-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for snapchat-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for snapchat-ads: none. Required keys: none.\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for snapchat-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "get"], "spotify-ads") {
        return Some("Get a campaign\n\nUsage: catchr ads campaign get [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: spotify-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for spotify-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for spotify-ads: none. Required keys: none.\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for spotify-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "get"], "tik-tok") {
        return Some("Get a campaign\n\nUsage: catchr ads campaign get [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: tik-tok.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for tik-tok: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for tik-tok: none. Required keys: none.\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for tik-tok.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "get"], "twitter-ads") {
        return Some("Get a campaign\n\nUsage: catchr ads campaign get [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: twitter-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for twitter-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for twitter-ads: none. Required keys: none.\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for twitter-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "list"], "bing-ads") {
        return Some("List campaigns\n\nUsage: catchr ads campaign list [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: bing-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for bing-ads: limit, cursor. Required keys: none.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for bing-ads: customer_id. Required keys: customer_id.\n      --limit <LIMIT>\n          Maximum campaigns to return. Optional for bing-ads.\n      --cursor <CURSOR>\n          Opaque provider cursor returned by the previous page. Optional for bing-ads.\n      --customer-id <CUSTOMER_ID>\n          Microsoft Advertising manager account ID (CustomerId). Required for bing-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "list"], "facebook-ads") {
        return Some("List campaigns\n\nUsage: catchr ads campaign list [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: facebook-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for facebook-ads: limit, cursor. Required keys: none.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for facebook-ads: none. Required keys: none.\n      --limit <LIMIT>\n          Maximum campaigns to return. Optional for facebook-ads.\n      --cursor <CURSOR>\n          Opaque provider cursor returned by the previous page. Optional for facebook-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "list"], "google-ads") {
        return Some("List campaigns\n\nUsage: catchr ads campaign list [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: google-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for google-ads: limit, cursor. Required keys: none.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for google-ads: none. Required keys: none.\n      --limit <LIMIT>\n          Maximum campaigns to return. Optional for google-ads.\n      --cursor <CURSOR>\n          Opaque provider cursor returned by the previous page. Optional for google-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "list"], "linkedin") {
        return Some("List campaigns\n\nUsage: catchr ads campaign list [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: linkedin.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for linkedin: limit, cursor. Required keys: none.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for linkedin: none. Required keys: none.\n      --limit <LIMIT>\n          Maximum campaigns to return. Optional for linkedin.\n      --cursor <CURSOR>\n          Opaque provider cursor returned by the previous page. Optional for linkedin.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "list"], "pinterest-ads") {
        return Some("List campaigns\n\nUsage: catchr ads campaign list [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: pinterest-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for pinterest-ads: limit, cursor. Required keys: none.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for pinterest-ads: none. Required keys: none.\n      --limit <LIMIT>\n          Maximum campaigns to return. Optional for pinterest-ads.\n      --cursor <CURSOR>\n          Opaque provider cursor returned by the previous page. Optional for pinterest-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "list"], "reddit-ads") {
        return Some("List campaigns\n\nUsage: catchr ads campaign list [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: reddit-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for reddit-ads: limit, cursor. Required keys: none.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for reddit-ads: none. Required keys: none.\n      --limit <LIMIT>\n          Maximum campaigns to return. Optional for reddit-ads.\n      --cursor <CURSOR>\n          Opaque provider cursor returned by the previous page. Optional for reddit-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "list"], "snapchat-ads") {
        return Some("List campaigns\n\nUsage: catchr ads campaign list [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: snapchat-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for snapchat-ads: limit, cursor. Required keys: none.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for snapchat-ads: none. Required keys: none.\n      --limit <LIMIT>\n          Maximum campaigns to return. Optional for snapchat-ads.\n      --cursor <CURSOR>\n          Opaque provider cursor returned by the previous page. Optional for snapchat-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "list"], "spotify-ads") {
        return Some("List campaigns\n\nUsage: catchr ads campaign list [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: spotify-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for spotify-ads: limit, cursor. Required keys: none.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for spotify-ads: none. Required keys: none.\n      --limit <LIMIT>\n          Maximum campaigns to return. Optional for spotify-ads.\n      --cursor <CURSOR>\n          Opaque provider cursor returned by the previous page. Optional for spotify-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "list"], "tik-tok") {
        return Some("List campaigns\n\nUsage: catchr ads campaign list [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: tik-tok.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for tik-tok: limit, cursor. Required keys: none.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for tik-tok: none. Required keys: none.\n      --limit <LIMIT>\n          Maximum campaigns to return. Optional for tik-tok.\n      --cursor <CURSOR>\n          Opaque provider cursor returned by the previous page. Optional for tik-tok.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "list"], "twitter-ads") {
        return Some("List campaigns\n\nUsage: catchr ads campaign list [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: twitter-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for twitter-ads: limit, cursor. Required keys: none.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for twitter-ads: none. Required keys: none.\n      --limit <LIMIT>\n          Maximum campaigns to return. Optional for twitter-ads.\n      --cursor <CURSOR>\n          Opaque provider cursor returned by the previous page. Optional for twitter-ads.\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "pause"], "bing-ads") {
        return Some("Pause a campaign\n\nUsage: catchr ads campaign pause [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: bing-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for bing-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for bing-ads: customer_id. Required keys: customer_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for bing-ads.\n      --customer-id <CUSTOMER_ID>\n          Microsoft Advertising manager account ID (CustomerId). Required for bing-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "pause"], "facebook-ads") {
        return Some("Pause a campaign\n\nUsage: catchr ads campaign pause [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: facebook-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for facebook-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for facebook-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for facebook-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "pause"], "google-ads") {
        return Some("Pause a campaign\n\nUsage: catchr ads campaign pause [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: google-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for google-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for google-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for google-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "pause"], "linkedin") {
        return Some("Pause a campaign\n\nUsage: catchr ads campaign pause [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: linkedin.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for linkedin: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for linkedin: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for linkedin.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "pause"], "pinterest-ads") {
        return Some("Pause a campaign\n\nUsage: catchr ads campaign pause [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: pinterest-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for pinterest-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for pinterest-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for pinterest-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "pause"], "reddit-ads") {
        return Some("Pause a campaign\n\nUsage: catchr ads campaign pause [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: reddit-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for reddit-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for reddit-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for reddit-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "pause"], "snapchat-ads") {
        return Some("Pause a campaign\n\nUsage: catchr ads campaign pause [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: snapchat-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for snapchat-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for snapchat-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for snapchat-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "pause"], "spotify-ads") {
        return Some("Pause a campaign\n\nUsage: catchr ads campaign pause [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: spotify-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for spotify-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for spotify-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for spotify-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "pause"], "tik-tok") {
        return Some("Pause a campaign\n\nUsage: catchr ads campaign pause [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: tik-tok.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for tik-tok: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for tik-tok: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for tik-tok.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "pause"], "twitter-ads") {
        return Some("Pause a campaign\n\nUsage: catchr ads campaign pause [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: twitter-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for twitter-ads: campaign_id. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for twitter-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for twitter-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "update"], "bing-ads") {
        return Some("Rename a campaign\n\nUsage: catchr ads campaign update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: bing-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for bing-ads: campaign_id, name. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for bing-ads: customer_id. Required keys: customer_id.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for bing-ads.\n      --name <NAME>\n          Campaign name. Optional for bing-ads.\n      --customer-id <CUSTOMER_ID>\n          Microsoft Advertising manager account ID (CustomerId). Required for bing-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "update"], "facebook-ads") {
        return Some("Rename a campaign\n\nUsage: catchr ads campaign update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: facebook-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for facebook-ads: campaign_id, name. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for facebook-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for facebook-ads.\n      --name <NAME>\n          Campaign name. Optional for facebook-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "update"], "google-ads") {
        return Some("Rename a campaign\n\nUsage: catchr ads campaign update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: google-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for google-ads: campaign_id, name. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for google-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for google-ads.\n      --name <NAME>\n          Campaign name. Optional for google-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "update"], "linkedin") {
        return Some("Rename a campaign\n\nUsage: catchr ads campaign update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: linkedin.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for linkedin: campaign_id, name. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for linkedin: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for linkedin.\n      --name <NAME>\n          Campaign name. Optional for linkedin.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "update"], "pinterest-ads") {
        return Some("Rename a campaign\n\nUsage: catchr ads campaign update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: pinterest-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for pinterest-ads: campaign_id, name. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for pinterest-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for pinterest-ads.\n      --name <NAME>\n          Campaign name. Optional for pinterest-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "update"], "reddit-ads") {
        return Some("Rename a campaign\n\nUsage: catchr ads campaign update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: reddit-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for reddit-ads: campaign_id, name. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for reddit-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for reddit-ads.\n      --name <NAME>\n          Campaign name. Optional for reddit-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "update"], "snapchat-ads") {
        return Some("Rename a campaign\n\nUsage: catchr ads campaign update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: snapchat-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for snapchat-ads: campaign_id, name. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for snapchat-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for snapchat-ads.\n      --name <NAME>\n          Campaign name. Optional for snapchat-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "update"], "spotify-ads") {
        return Some("Rename a campaign\n\nUsage: catchr ads campaign update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: spotify-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for spotify-ads: campaign_id, name. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for spotify-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for spotify-ads.\n      --name <NAME>\n          Campaign name. Optional for spotify-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "update"], "tik-tok") {
        return Some("Rename a campaign\n\nUsage: catchr ads campaign update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: tik-tok.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for tik-tok: campaign_id, name. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for tik-tok: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for tik-tok.\n      --name <NAME>\n          Campaign name. Optional for tik-tok.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    if action_help_requested(arguments, &["ads", "campaign", "update"], "twitter-ads") {
        return Some("Rename a campaign\n\nUsage: catchr ads campaign update [OPTIONS]\n\nOptions:\n      --body <BODY>\n          Complete ActionRequest JSON, or - for stdin\n      --profile <PROFILE>\n          [default: default]\n      --json\n          Print JSON output\n      --platform <PLATFORM>\n          Connector platform slug. Selected: twitter-ads.\n  -q, --quiet\n          Suppress output\n      --source-id <SOURCE_ID>\n          Configured source ID\n      --account-id <ACCOUNT_ID>\n          Provider account ID\n      --parameters <PARAMETERS>\n          Common action parameters as JSON. Accepted keys for twitter-ads: campaign_id, name. Required keys: campaign_id.\n      --platform-options <PLATFORM_OPTIONS>\n          Provider-specific action options as JSON. Accepted keys for twitter-ads: none. Required keys: none.\n      --idempotency-key <IDEMPOTENCY_KEY>\n          Stable key for one intended immediate write\n      --campaign-id <CAMPAIGN_ID>\n          Campaign ID in the selected ad account. Required for twitter-ads.\n      --name <NAME>\n          Campaign name. Optional for twitter-ads.\n      --stage\n          Stage this write for review before confirmation\n  -h, --help\n          Print help\n");
    }
    None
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
                Command::Ads(command) => match *command {
                    Ads::Ad(command) => match *command {
                        AdsAd::Create(args) => {
                            let AdsAdCreate {
                                body,
                                platform,
                                source_id,
                                account_id,
                                parameters,
                                platform_options,
                                idempotency_key,
                                name,
                                status,
                                customer_id,
                                second_description,
                                budget_level,
                                is_adset_budget_sharing_enabled,
                                billing_event,
                                destination_type,
                                ad_format,
                                page_id,
                                image_hash,
                                call_to_action,
                                dsa_beneficiary,
                                dsa_payor,
                                advertising_channel_type,
                                contains_eu_political_advertising,
                                location_id,
                                cpc_bid,
                                start_time_ms,
                                image_id,
                                pin_id,
                                max_bid_micros,
                                start_time,
                                conversion_pixel_id,
                                post_id,
                                top_snap_media_id,
                                profile_id,
                                asset_id,
                                logo_asset_id,
                                identity_id,
                                video_id,
                                cover_image_id,
                                schedule_start_time,
                                funding_instrument_id,
                                tweet_id,
                                end_time,
                                stage,
                            } = *args;
                            let body = action_request(
                                body.as_deref(),
                                platform,
                                source_id,
                                account_id,
                                parameters.as_deref(),
                                platform_options.as_deref(),
                                idempotency_key,
                                &[
                                    ("name", name.map(serde_json::to_value).transpose()?),
                                    ("status", status.map(serde_json::to_value).transpose()?),
                                ],
                                &[
                                    (
                                        "customer_id",
                                        customer_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "second_description",
                                        second_description.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "budget_level",
                                        budget_level.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "is_adset_budget_sharing_enabled",
                                        is_adset_budget_sharing_enabled
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                    (
                                        "billing_event",
                                        billing_event.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "destination_type",
                                        destination_type.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "ad_format",
                                        ad_format.map(serde_json::to_value).transpose()?,
                                    ),
                                    ("page_id", page_id.map(serde_json::to_value).transpose()?),
                                    (
                                        "image_hash",
                                        image_hash.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "call_to_action",
                                        call_to_action.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "dsa_beneficiary",
                                        dsa_beneficiary.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "dsa_payor",
                                        dsa_payor.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "advertising_channel_type",
                                        advertising_channel_type
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                    (
                                        "contains_eu_political_advertising",
                                        contains_eu_political_advertising
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                    (
                                        "location_id",
                                        location_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    ("cpc_bid", cpc_bid.map(serde_json::to_value).transpose()?),
                                    (
                                        "start_time_ms",
                                        start_time_ms.map(serde_json::to_value).transpose()?,
                                    ),
                                    ("image_id", image_id.map(serde_json::to_value).transpose()?),
                                    ("pin_id", pin_id.map(serde_json::to_value).transpose()?),
                                    (
                                        "max_bid_micros",
                                        max_bid_micros.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "start_time",
                                        start_time.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "conversion_pixel_id",
                                        conversion_pixel_id
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                    ("post_id", post_id.map(serde_json::to_value).transpose()?),
                                    (
                                        "top_snap_media_id",
                                        top_snap_media_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "profile_id",
                                        profile_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    ("asset_id", asset_id.map(serde_json::to_value).transpose()?),
                                    (
                                        "logo_asset_id",
                                        logo_asset_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "identity_id",
                                        identity_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    ("video_id", video_id.map(serde_json::to_value).transpose()?),
                                    (
                                        "cover_image_id",
                                        cover_image_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "schedule_start_time",
                                        schedule_start_time
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                    (
                                        "funding_instrument_id",
                                        funding_instrument_id
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                    ("tweet_id", tweet_id.map(serde_json::to_value).transpose()?),
                                    ("end_time", end_time.map(serde_json::to_value).transpose()?),
                                ],
                                true,
                                stage,
                            )?;
                            serde_json::to_value(
                                client.create_ads_ad(&body, stage.then_some(true)).await?,
                            )?
                        }
                    },
                    Ads::Budget(command) => match *command {
                        AdsBudget::Update(args) => {
                            let AdsBudgetUpdate {
                                body,
                                platform,
                                source_id,
                                account_id,
                                parameters,
                                platform_options,
                                idempotency_key,
                                budget_id,
                                customer_id,
                                budget_level,
                                stage,
                            } = *args;
                            let body = action_request(
                                body.as_deref(),
                                platform,
                                source_id,
                                account_id,
                                parameters.as_deref(),
                                platform_options.as_deref(),
                                idempotency_key,
                                &[(
                                    "budget_id",
                                    budget_id.map(serde_json::to_value).transpose()?,
                                )],
                                &[
                                    (
                                        "customer_id",
                                        customer_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "budget_level",
                                        budget_level.map(serde_json::to_value).transpose()?,
                                    ),
                                ],
                                true,
                                stage,
                            )?;
                            serde_json::to_value(
                                client
                                    .update_ads_budget(&body, stage.then_some(true))
                                    .await?,
                            )?
                        }
                    },
                    Ads::Campaign(command) => match *command {
                        AdsCampaign::Create(args) => {
                            let AdsCampaignCreate {
                                body,
                                platform,
                                source_id,
                                account_id,
                                parameters,
                                platform_options,
                                idempotency_key,
                                name,
                                objective,
                                status,
                                customer_id,
                                budget_level,
                                is_adset_budget_sharing_enabled,
                                advertising_channel_type,
                                contains_eu_political_advertising,
                                location_id,
                                cpc_bid,
                                start_time_ms,
                                campaign_group_id,
                                start_time,
                                conversion_pixel_id,
                                ad_set_name,
                                funding_instrument_id,
                                stage,
                            } = *args;
                            let body = action_request(
                                body.as_deref(),
                                platform,
                                source_id,
                                account_id,
                                parameters.as_deref(),
                                platform_options.as_deref(),
                                idempotency_key,
                                &[
                                    ("name", name.map(serde_json::to_value).transpose()?),
                                    (
                                        "objective",
                                        objective.map(serde_json::to_value).transpose()?,
                                    ),
                                    ("status", status.map(serde_json::to_value).transpose()?),
                                ],
                                &[
                                    (
                                        "customer_id",
                                        customer_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "budget_level",
                                        budget_level.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "is_adset_budget_sharing_enabled",
                                        is_adset_budget_sharing_enabled
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                    (
                                        "advertising_channel_type",
                                        advertising_channel_type
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                    (
                                        "contains_eu_political_advertising",
                                        contains_eu_political_advertising
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                    (
                                        "location_id",
                                        location_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    ("cpc_bid", cpc_bid.map(serde_json::to_value).transpose()?),
                                    (
                                        "start_time_ms",
                                        start_time_ms.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "campaign_group_id",
                                        campaign_group_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "start_time",
                                        start_time.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "conversion_pixel_id",
                                        conversion_pixel_id
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                    (
                                        "ad_set_name",
                                        ad_set_name.map(serde_json::to_value).transpose()?,
                                    ),
                                    (
                                        "funding_instrument_id",
                                        funding_instrument_id
                                            .map(serde_json::to_value)
                                            .transpose()?,
                                    ),
                                ],
                                true,
                                stage,
                            )?;
                            serde_json::to_value(
                                client
                                    .create_ads_campaign(&body, stage.then_some(true))
                                    .await?,
                            )?
                        }
                        AdsCampaign::Enable(args) => {
                            let AdsCampaignEnable {
                                body,
                                platform,
                                source_id,
                                account_id,
                                parameters,
                                platform_options,
                                idempotency_key,
                                campaign_id,
                                customer_id,
                                stage,
                            } = *args;
                            let body = action_request(
                                body.as_deref(),
                                platform,
                                source_id,
                                account_id,
                                parameters.as_deref(),
                                platform_options.as_deref(),
                                idempotency_key,
                                &[(
                                    "campaign_id",
                                    campaign_id.map(serde_json::to_value).transpose()?,
                                )],
                                &[(
                                    "customer_id",
                                    customer_id.map(serde_json::to_value).transpose()?,
                                )],
                                true,
                                stage,
                            )?;
                            serde_json::to_value(
                                client
                                    .enable_ads_campaign(&body, stage.then_some(true))
                                    .await?,
                            )?
                        }
                        AdsCampaign::Get(args) => {
                            let AdsCampaignGet {
                                body,
                                platform,
                                source_id,
                                account_id,
                                parameters,
                                platform_options,
                                campaign_id,
                                customer_id,
                            } = *args;
                            let body = action_request(
                                body.as_deref(),
                                platform,
                                source_id,
                                account_id,
                                parameters.as_deref(),
                                platform_options.as_deref(),
                                None,
                                &[(
                                    "campaign_id",
                                    campaign_id.map(serde_json::to_value).transpose()?,
                                )],
                                &[(
                                    "customer_id",
                                    customer_id.map(serde_json::to_value).transpose()?,
                                )],
                                false,
                                false,
                            )?;
                            serde_json::to_value(client.get_ads_campaign(&body).await?)?
                        }
                        AdsCampaign::List(args) => {
                            let AdsCampaignList {
                                body,
                                platform,
                                source_id,
                                account_id,
                                parameters,
                                platform_options,
                                limit,
                                cursor,
                                customer_id,
                            } = *args;
                            let body = action_request(
                                body.as_deref(),
                                platform,
                                source_id,
                                account_id,
                                parameters.as_deref(),
                                platform_options.as_deref(),
                                None,
                                &[
                                    ("limit", limit.map(serde_json::to_value).transpose()?),
                                    ("cursor", cursor.map(serde_json::to_value).transpose()?),
                                ],
                                &[(
                                    "customer_id",
                                    customer_id.map(serde_json::to_value).transpose()?,
                                )],
                                false,
                                false,
                            )?;
                            serde_json::to_value(client.list_ads_campaigns(&body).await?)?
                        }
                        AdsCampaign::Pause(args) => {
                            let AdsCampaignPause {
                                body,
                                platform,
                                source_id,
                                account_id,
                                parameters,
                                platform_options,
                                idempotency_key,
                                campaign_id,
                                customer_id,
                                stage,
                            } = *args;
                            let body = action_request(
                                body.as_deref(),
                                platform,
                                source_id,
                                account_id,
                                parameters.as_deref(),
                                platform_options.as_deref(),
                                idempotency_key,
                                &[(
                                    "campaign_id",
                                    campaign_id.map(serde_json::to_value).transpose()?,
                                )],
                                &[(
                                    "customer_id",
                                    customer_id.map(serde_json::to_value).transpose()?,
                                )],
                                true,
                                stage,
                            )?;
                            serde_json::to_value(
                                client
                                    .pause_ads_campaign(&body, stage.then_some(true))
                                    .await?,
                            )?
                        }
                        AdsCampaign::Update(args) => {
                            let AdsCampaignUpdate {
                                body,
                                platform,
                                source_id,
                                account_id,
                                parameters,
                                platform_options,
                                idempotency_key,
                                campaign_id,
                                name,
                                customer_id,
                                stage,
                            } = *args;
                            let body = action_request(
                                body.as_deref(),
                                platform,
                                source_id,
                                account_id,
                                parameters.as_deref(),
                                platform_options.as_deref(),
                                idempotency_key,
                                &[
                                    (
                                        "campaign_id",
                                        campaign_id.map(serde_json::to_value).transpose()?,
                                    ),
                                    ("name", name.map(serde_json::to_value).transpose()?),
                                ],
                                &[(
                                    "customer_id",
                                    customer_id.map(serde_json::to_value).transpose()?,
                                )],
                                true,
                                stage,
                            )?;
                            serde_json::to_value(
                                client
                                    .update_ads_campaign(&body, stage.then_some(true))
                                    .await?,
                            )?
                        }
                    },
                },
                Command::Actions(command) => match *command {
                    Actions::Confirm { stage_id } => {
                        let body: catchr::models::ActionStageReference =
                            serde_json::from_value(serde_json::json!({"stage_id": stage_id}))?;
                        serde_json::to_value(client.confirm_action(&body).await?)?
                    }
                    Actions::Status { stage_id } => {
                        let body: catchr::models::ActionStageReference =
                            serde_json::from_value(serde_json::json!({"stage_id": stage_id}))?;
                        serde_json::to_value(client.get_action_status(&body).await?)?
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
    let arguments = env::args().skip(1).collect::<Vec<_>>();
    if let Some(help) = platform_action_help(&arguments) {
        print!("{help}");
        return ExitCode::SUCCESS;
    }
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
