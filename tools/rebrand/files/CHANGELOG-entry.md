<!-- hitechcloud:keep -->
## [0.1.88-hitechcloud.1] - 2026-12-27

The first HiTechCloud Mail release: Nimbra 0.1.88 (https://github.com/nimbra-mail/desktop, commit 30fbf72), rebranded by HiTechCloud under the same license (GPL-3.0-or-later). See CHANGES-HITECHCLOUD.md.

### Changed

- **HiTechCloud Mail.** The name, icons, identifiers (`vn.hitechcloud.mail`), links and downloads are HiTechCloud's. The engine is hitechcloud-mail-core 0.1.132-hitechcloud.1.
- **No automatic updates yet.** Download new versions from this repository's Releases.
- **Self-signed builds (bản tự ký).** Not signed by Apple or Microsoft. macOS (Apple silicon and Intel disk images, ad-hoc signature, not notarized): drag HiTechCloudMail.app to Applications, then right-click it › Open › Open, or run `xattr -dr com.apple.quarantine "/Applications/HiTechCloudMail.app"`. Windows (installer and portable zip, x64): if SmartScreen stops it, choose More info › Run anyway. Linux (AppImage, .deb, .rpm, tarball; x86_64 and aarch64): packages are not signed. SHA256SUMS.txt lists every file's checksum.
- **Gmail and Outlook sign-in** are to go through HiTechCloud's IAM, not wired yet: this release builds in no Google or Microsoft client. IMAP/SMTP and JMAP accounts work.
<!-- /hitechcloud:keep -->
