# Security Policy

## Reporting a vulnerability

Email **John Anthony Mariquit** at <john@mariquit.com> with the subject `SECURITY: rusty-bins - <short summary>`. Do not post suspected vulnerabilities in public issues, pull requests, or discussions. If you need to encrypt your report, ask for a key before sending details.

Include the affected tool or installer, release tag or commit, OS and architecture, conditions required, observed impact, and a minimal example. Remove credentials and private project data.

## What to expect

Rusty Bins has one maintainer. These targets are best-effort:

| Stage | Target |
| --- | --- |
| Acknowledgement | Within 5 working days |
| Initial assessment | Within 14 days |
| Fix or documented mitigation | Depends on severity |

Allow time for a fix before public disclosure. Mention any fixed disclosure date or preference about credit in your first report.

## Supported versions

Security fixes go to `main` and are distributed in new releases of the affected tools. Older releases do not receive backports. Use the latest release of each tool.

## Scope

Report security issues in the published tools, installer, or release artifacts. Examples include unexpected writes outside the selected install destination, checksum verification failures that still allow installation, and disclosure of data outside the requested scan. Report third-party vulnerabilities upstream unless Rusty Bins introduces or worsens the issue.
