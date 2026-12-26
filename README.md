# Catchr CLI

[![Client checks](https://github.com/catchr/catchr-cli/actions/workflows/client.yml/badge.svg?branch=main)](https://github.com/catchr/catchr-cli/actions/workflows/client.yml)
[![License MIT](https://img.shields.io/badge/license-MIT-7d41f5)](LICENSE)
[![API v1](https://img.shields.io/badge/Catchr_API-v1-1c1642)](https://docs.catchr.io/api/)

Query marketing data from [Catchr](https://www.catchr.io). Discover available
fields, find active accounts and export a campaign report as JSON or CSV.

[API reference](https://docs.catchr.io/api/) · [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

## Install from source

This is a private preview. From the repository root, use Rust 1.91.1 and Cargo with its bin directory on PATH.

~~~sh
cargo install --locked --path .
~~~

Cargo package `catchr-cli` installs the `catchr` executable.

## Verify your workspace

Store the key from **Settings → API** in the `CATCHR_API_KEY` environment
variable on your server. Keep it out of source control and browser code.
Leave `CATCHR_BASE_URL` unset for Catchr. Only override it for a trusted
test server with a separate test key.

For interactive use, run `catchr auth login`, then `catchr me`. Run
`catchr auth logout` with the same `--profile` to remove the saved key.
Linux uses the kernel keyring. Use `--quiet` for exit status only.
The `sdk` directory contains the Rust SDK source for this build.

~~~sh
catchr me
catchr me --json
~~~

Check the organization name and string ID before requesting any data.

## Get campaign clicks for the last seven days

[Find your active Facebook Ads account and source](https://docs.catchr.io/api/query/).
Replace `act_111` and `1` in [query.json](query.json) with those IDs.
Run the [campaign example](examples/campaigns.sh) from the repository root.

~~~sh
sh examples/campaigns.sh
~~~

Example output

~~~json
[{"campaign_name":"Paris, France","clicks":12}]
~~~

An empty array means no rows matched. Check the date range and filters.
For HTTP 401, verify the workspace and replace stale keys. For HTTP 404,
check the requested identifier and whether the connector supports the action.

## Operation reference

Run examples separately with your own IDs. The unknown action example
demonstrates HTTP 404. Usage covers the rolling last 30 days. A null
limit means unlimited capacity. See [usage.json](usage.json).

### GET /v1/accounts – List accounts across sources grouped by platform and account ID

~~~sh
catchr accounts list --scope available --platform facebook-ads
catchr accounts list --scope available --platform facebook-ads --json
~~~

### GET /v1/accounts/{platform}/{id} – Get one account and its source activations

~~~sh
catchr accounts get facebook-ads act_111
catchr accounts get facebook-ads act_111 --json
~~~

### GET /v1/connectors – List available connectors

~~~sh
catchr connectors list --category ads --capability source
catchr connectors list --category ads --capability source --json
~~~

### GET /v1/connectors/{platform} – Describe the capabilities and options of a connector

~~~sh
catchr connectors get facebook-ads
catchr connectors get facebook-ads --json
~~~

### GET /v1/connectors/{platform}/actions – List supported actions

~~~sh
catchr connectors actions list facebook-ads
catchr connectors actions list facebook-ads --json
~~~

### GET /v1/connectors/{platform}/actions/{id} – Describe an available action

~~~sh
catchr connectors actions get facebook-ads unknown
catchr connectors actions get facebook-ads unknown --json
~~~

### GET /v1/connectors/{platform}/destination – Describe destination job options

~~~sh
catchr connectors destination big-query
catchr connectors destination big-query --json
~~~

### GET /v1/connectors/{platform}/source/fields – Search fields for a connector, report or connected account

~~~sh
catchr connectors source fields amazon-ads --kind metric --limit 2 --options '{"report":"SPONSORED_PRODUCTS"}'
catchr connectors source fields amazon-ads --kind metric --limit 2 --options '{"report":"SPONSORED_PRODUCTS"}' --json
~~~

### GET /v1/connectors/{platform}/source/fields/{id} – Describe one field for the selected context

~~~sh
catchr connectors source field shopify customer/city
catchr connectors source field shopify customer/city --json
~~~

### GET /v1/destinations – List configured export destinations

~~~sh
catchr destinations list --platform big-query
catchr destinations list --platform big-query --json
~~~

### GET /v1/destinations/{id} – Inspect a destination and its public settings

~~~sh
catchr destinations get 1
catchr destinations get 1 --json
~~~

### GET /v1/me – Identify the organization associated with the API key

~~~sh
catchr me
catchr me --json
~~~

### GET /v1/usage – Get organization usage and limits for the last 30 days

~~~sh
catchr usage
catchr usage --json
~~~

### POST /v1/query – Query one or more accounts as JSON or CSV

~~~sh
catchr query --body '{"platform": "facebook-ads", "accounts": [{"id": "act_111", "source_id": "1"}], "date": "LAST_7_DAYS", "fields": ["campaign_name", "clicks"], "filters": [{"field": "clicks", "type": "greater_than", "value": 0}], "format": "json"}'
catchr query --body '{"platform": "facebook-ads", "accounts": [{"id": "act_111", "source_id": "1"}], "date": "LAST_7_DAYS", "fields": ["campaign_name", "clicks"], "filters": [{"field": "clicks", "type": "greater_than", "value": 0}], "format": "csv"}' > report.csv
~~~

### GET /v1/sources – List configured sources and account counts

~~~sh
catchr sources list --include accounts
catchr sources list --include accounts --json
~~~

### GET /v1/sources/{id} – Inspect a configured source

~~~sh
catchr sources get 1 --include accounts
catchr sources get 1 --include accounts --json
~~~

### GET /v1/sources/{id}/accounts – List accounts with activation relative to one source

~~~sh
catchr sources accounts 1 --scope inactive
catchr sources accounts 1 --scope inactive --json
~~~

## Verify the checkout

Before customizing the sample, run `python3 verify.py` with the prerequisites
above and Python 3.10+ with venv. Rust builds also need rustfmt and clippy.
The local test server uses synthetic credentials and checks the campaign output.

Generated from [Catchr OpenAPI 1.0.0](openapi.json).
Contract SHA-256 `70666aa7499c4f8496fd678da5dc11853b44102decf1cc765fd8abcd124e4efe`.
