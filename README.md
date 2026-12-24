# Catchr Rust CLI

Private preview of the Catchr public API. Build from this checkout with `cargo install --locked --path .`.
Use a company API key from the environment. Keep it out of source control.
The server must support public API v1.

~~~sh
catchr me
catchr me --json
~~~

Set CATCHR_API_KEY for scripts. For interactive use, run catchr auth login and catchr auth logout with the same --profile. Linux uses the kernel keyring. Use --quiet for exit status only. The sdk directory is an exact source snapshot of catchr-rust.


Run `python3 verify.py` to build and exercise the client against a local test server.
No real credentials are required.

Generated from Catchr public OpenAPI 1.0.0 by Atome.
Submit changes to the generation templates there. The bundled contract SHA-256 is
`85815083242d3a2993222139309769730e4ddbf4e7dd6d7169f8289d765fd757`.
