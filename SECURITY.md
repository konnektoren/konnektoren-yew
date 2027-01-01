# Security policy

This policy covers `konnektoren-yew` and the components maintained in this repository.

## Report a vulnerability privately

Ask a project maintainer for a private reporting channel before sharing vulnerability details.

Do not disclose details in public issues, discussions, or merge requests. If you are unsure whether a behavior is a vulnerability, report it privately.

## What to include

- Affected component, version or commit, relevant configuration, and feature flags.
- Expected and observed behavior, required permissions, and potential impact.
- Minimal reproduction steps using synthetic data in an authorized test environment.
- For HTTP APIs, include the method, versioned route, redacted request and response, status code, and, if available, a UTC timestamp and request ID.

Remove personal data, authorization headers, cookies, connection strings, wallet credentials, signed transactions, and other secrets. Never attach a live database or an `.env` file.

If you encounter someone else's data, stop and report what happened without copying or sharing it. You do not need to test against production or develop an exploit.

## Versions and disclosure

Please identify the affected version even if it is not the latest release. Coordinate disclosure privately with the maintainers so users have an opportunity to apply a fix or mitigation. Include your preferred attribution or say if you would like to remain anonymous.
