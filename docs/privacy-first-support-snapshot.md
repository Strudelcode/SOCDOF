# Privacy-first support snapshot

The support snapshot is a versioned JSON diagnostic made only from compile-time facts. It contains
product/package version, target OS and architecture, and debug-build state.

It explicitly excludes database contents, account identifiers, personal/company settings, documents,
attachments, application log messages, environment variables, and absolute paths. It does not read
local files, perform network requests, or send telemetry.

The core API is socdof_core::support_report::SupportSnapshot::current() and serializes through
to_json(). The report has its own schema version so the support UI can evolve safely.

A future support UI must display the report and let the user review it before saving or attaching it.
Never auto-upload it or silently include it in a ticket. Regression tests verify the allowlisted shape,
stable serialization, and sensitive-field exclusions.
