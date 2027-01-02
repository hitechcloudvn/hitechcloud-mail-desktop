# Changes made by HiTechCloud

HiTechCloud Mail Desktop is a modified version of **Nimbra desktop**
(<https://github.com/nimbra-mail/desktop>), by Luan Gjokaj and the Nimbra contributors,
licensed under the GNU General Public License v3.0 or later with the additional
permission in [APP_STORE_EXCEPTION.md](APP_STORE_EXCEPTION.md). This version is distributed
under the same license; HiTechCloud's changes are licensed under it too. See [NOTICE](NOTICE).

The full upstream history is kept in this repository. The first HiTechCloud release is based
on upstream commit `30fbf72f786355c9386198b75a8925b1858daac9` (2026-12-27, release v0.1.88).

## 2026-12-27: v0.1.88-hitechcloud.1

1. **Name.** "Nimbra" is "HiTechCloud Mail" everywhere it is shown (the app, its 25
   languages, installers, packages, documentation); identifiers, files and folders follow
   (`HiTechCloudMail.app`, `hitechcloud-mail` binary, `hitechcloud-mail-mcp` helper,
   `hitechcloud_mail_*.deb`, `hitechcloud-mail-*.rpm`, `HiTechCloudMail-Setup-*.exe`).
2. **Identifiers.** Bundle and application id `vn.hitechcloud.mail` (macOS, Windows toasts,
   Linux desktop file and AppStream metainfo); URL scheme `hitechcloud-mail:`; new Windows
   installer AppId and toast activator CLSID, so it never replaces or clashes with Nimbra.
3. **Icons.** Every icon (macOS Icon Composer document and .icns, Windows .ico, Linux
   hicolor PNGs, Dock pictures, About, README) is made from HiTechCloud's own logo file
   (`tools/rebrand/brand/hitechcloud500.png`, unchanged from hitechcloud.vn) by
   `tools/rebrand/icons.py`. Upstream's alternate app icons (variants of its logo) are
   removed; the wordmark is HiTechCloud's logo file; the menu bar icon is the logo as a
   template picture; the disk image background lost upstream's caption. Upstream's
   README screenshots are removed.
4. **Engine.** Depends on `hitechcloud-mail-core` from
   <https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core> (v0.1.140-hitechcloud.1).
5. **No upstream servers.** Links point to <https://hitechcloud.vn>, support to
   <https://support.hitechcloud.vn>, downloads to this repository's GitHub Releases.
   Automatic updates are **off**: no update feed is built in, upstream's update public key
   and Apple team id are removed (placeholders until HiTechCloud signs releases). Upstream's
   APT/DNF/pacman package sources and their signing keys are removed from the packages.
   Anonymous usage counts (PostHog) are only built in with a key, and none is set.
6. **Releases.** GitHub Actions runs on GitHub-hosted runners. Tags `vX.Y.Z-hitechcloud.N`
   publish self-signed builds ("bản tự ký"): macOS disk images (Apple silicon and Intel,
   ad-hoc signature, not notarized), Windows installer and portable zip (no Authenticode
   signature), Linux AppImage, .deb, .rpm and tarball (x86_64 and aarch64), unsigned. The Discord announcement and the
   Homebrew push are removed (the cask lives in <https://github.com/hitechcloudvn/homebrew-tap>).
7. **Sign-in.** No Google or Microsoft OAuth client is built in (the release workflows pass
   none): Gmail and Outlook sign in through HiTechCloud ID (IAM), which works once HiTechCloud has
   turned it on at its server. IMAP/SMTP and JMAP accounts work; a developer can still use their own clients
   with `~/.config/hitechcloud-mail/oauth.env`. No usage-count (PostHog) key is built in.

## 2026-12-29: merged upstream 0.1.90 and later

1. Merged upstream desktop up to commit `22f3aba` (2026-12-29, after release v0.1.90). The engine is hitechcloud-mail-core 0.1.140-hitechcloud.1, pinned by its release tag. Released as v0.1.90-hitechcloud.1.
2. Added the verified sender badge (Verified Mark Certificates) and the Security line in a message's details.

## 2026-12-30: merged upstream 0.1.91

1. Merged upstream desktop up to commit `c748d0f` (2026-12-30, release v0.1.91), with the engine hitechcloud-mail-core 0.1.141-hitechcloud.1, pinned by its release tag. Released as v0.1.91-hitechcloud.1.
2. Added the REST API (`src/mcp/rest.rs`, [docs/rest-api.md](docs/rest-api.md)).

## 2026-12-30: Vietnamese

1. Added Vietnamese (`locales/vi`), and READMEs that promise only what HiTechCloud publishes.
2. The engine is hitechcloud-mail-core 0.1.142-hitechcloud.1, pinned by its release tag. Released as v0.1.91-hitechcloud.2.

## 2026-12-30: merged upstream after 0.1.91

1. Merged upstream desktop up to commit `e824600` (2026-12-30, after release v0.1.91), with the engine hitechcloud-mail-core 0.1.143-hitechcloud.1, pinned by its release tag. Released as v0.1.91-hitechcloud.3.

## 2026-12-31: merged upstream again after 0.1.91

1. Merged upstream desktop up to commit `8aeb4e5` (2026-12-30, after release v0.1.91), without its new wordmark: ours stays. The engine is hitechcloud-mail-core 0.1.143-hitechcloud.1, as before. Released as v0.1.91-hitechcloud.4.

## Keeping up with upstream

```sh
git remote add upstream https://github.com/nimbra-mail/desktop.git   # once
git fetch upstream
git merge upstream/main            # conflicts: take upstream's side, the tool redoes ours
python3 tools/rebrand/rebrand.py desktop --icons   # needs Pillow; reads tools/rebrand/patches.py
grep -rniE 'nimbr|riangle' . --exclude-dir=.git   # only notices and credits may remain
```

Warnings printed by the tool name a patch whose spot upstream changed: fix it in
`tools/rebrand/patches.py`.

## 2026-12-31: Microsoft Store

1. Added the Microsoft Store package: `windows/store/`, `.github/workflows/store.yml` and `src/store_windows.rs`, with the places that ask it whether they run packaged (`folders`, `system`, `tray`, `system_events`, `notify_windows`, `mail_app_windows`, `mcp/connect`). Released as v0.1.91-hitechcloud.5.

## 2027-01-02: merged upstream after 0.1.94

1. Merged upstream desktop up to commit `8ada724` (2027-01-01, after release v0.1.94), with the engine hitechcloud-mail-core 0.1.149-hitechcloud.1, pinned by its release tag.
2. Took these pull requests, still open upstream: #1809, #1814, #1818, #1820, #1821, #1828, #1830, #1832, #1838, #1842, #1844, #1848, #1865, #1867, then #1816 (tabs), #1822 (sidebar as icons) and #1873 (moving mail found by a search). When upstream merges them, its version wins.
3. Translated everything new into Vietnamese.
4. Released as v1.1.0. From here on versions are HiTechCloud's own, plain `X.Y.Z` with the tag `vX.Y.Z`, and no longer upstream's with `-hitechcloud.N`. When merging upstream, keep our version in `Cargo.toml` and `Cargo.lock`.
5. The Microsoft Store's version (`windows/store/version.ps1`) has tests of its own, run by `store.yml`: 1.1.0 is 2.1.0.0 there, above the 1.1.9105.0 it had.
6. Added [docs/vi/TRIEN-KHAI.md](docs/vi/TRIEN-KHAI.md), how an organisation installs the app on many computers.
