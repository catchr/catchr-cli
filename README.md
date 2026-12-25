# Catchr Rust CLI

Private preview of the Catchr public API. Build from this checkout with `cargo install --locked --path .`.

## Discover connectors and check organization usage

Supply `CATCHR_API_KEY` through your environment or secret manager. Keep the key
out of source control and browser code. Use a server with Catchr public API v1
enabled. Run each example separately. The lookup for an unknown action
demonstrates HTTP 404.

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

Set CATCHR_API_KEY for scripts. For interactive use, run catchr auth login and catchr auth logout with the same --profile. Linux uses the kernel keyring. Use --quiet for exit status only. The sdk directory is an exact source snapshot of catchr-rust.

The identity response contains an organization with a string ID and a name.

~~~json
{"organization":{"id":"12345","name":"Acme Agency"}}
~~~

The usage response covers the rolling last 30 days. Each summary contains `used`
and `limit` for platforms and accounts. A null limit means unlimited capacity.
Identify an account by its platform and ID. See `usage.json` for a complete example.

If you receive HTTP 401, check that the key is current. Replace it if someone
regenerated the company key. If the organization is unexpected, check which
company supplied your key before making further requests.

## Verify the checkout

Run `python3 verify.py` to build and exercise the client against a local test server.
No real credentials are required.

Generated from Catchr public OpenAPI 1.0.0 by Atome.
Submit changes to the generation templates there. The bundled contract SHA-256 is
`3a0e5a5f946de23e78aa6e54f07ef5bce6347b277067693ff1c81f8df2c2d782`.
