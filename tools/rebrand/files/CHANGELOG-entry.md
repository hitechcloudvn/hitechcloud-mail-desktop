<!-- hitechcloud:keep -->
## [0.1.88-hitechcloud.1] - 2026-12-27

The first HiTechCloud Mail release: Nimbra 0.1.88 (https://github.com/nimbra-mail/desktop, commit 30fbf72), rebranded by HiTechCloud under the same license (GPL-3.0-or-later). See CHANGES-HITECHCLOUD.md.

### Changed

- **HiTechCloud Mail.** The name, icons, identifiers (`vn.hitechcloud.mail`), links and downloads are HiTechCloud's. The engine is hitechcloud-mail-core 0.1.132-hitechcloud.1.
- **No automatic updates yet.** Download new versions from this repository's Releases.
- **Self-signed builds (bản tự ký).** The macOS disk images carry an ad-hoc signature and are not notarized: open the app once with right-click › Open, or allow it in System Settings › Privacy & Security. The Windows installer has no Authenticode signature (SmartScreen asks to confirm). Linux packages are not signed.
- **Gmail and Outlook sign-in** are to go through HiTechCloud's IAM, not wired yet: this release builds in no Google or Microsoft client. IMAP/SMTP and JMAP accounts work.
<!-- /hitechcloud:keep -->
