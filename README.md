<!-- hitechcloud:keep -->
> **HiTechCloud Mail** is a modified version of [Nimbra](https://github.com/nimbra-mail/desktop) by Luan Gjokaj and the Nimbra contributors, rebranded and distributed by [HiTechCloud](https://hitechcloud.vn) under the same license, the GNU GPL v3.0 or later. See [NOTICE](NOTICE) and [CHANGES-HITECHCLOUD.md](CHANGES-HITECHCLOUD.md). It is not made or supported by the Nimbra authors.
<!-- /hitechcloud:keep -->

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/icon-dark.png" />
    <img src=".github/assets/icon-light.png" alt="HiTechCloud Mail" width="128" height="128" />
  </picture>

  <h1>HiTechCloud Mail</h1>

  <p>
    <strong>English</strong> ·
    <a href="docs/readme/README.vi.md">Tiếng Việt</a> ·
    <a href="docs/readme/README.es.md">Español</a> ·
    <a href="docs/readme/README.de.md">Deutsch</a> ·
    <a href="docs/readme/README.fr.md">Français</a> ·
    <a href="docs/readme/README.pt-BR.md">Português (Brasil)</a> ·
    <a href="docs/readme/README.ru.md">Русский</a> ·
    <a href="docs/readme/README.ja.md">日本語</a> ·
    <a href="docs/readme/README.zh-Hans.md">简体中文</a> ·
    <a href="docs/readme/README.md">More</a>
  </p>

  <p><strong>Blazing fast mail. No bloat.</strong></p>

  <p>
    A native email client for macOS, Windows and Linux, written in Rust and drawn on the GPU with <a href="https://www.gpui.rs">GPUI</a>.<br />
    Every action is one key, your mail stays on your computer, and there is nothing in it you didn’t ask for.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 or newer" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 or newer" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3da639?style=flat" alt="GPL-3.0 license" /></a>
    <a href="https://support.hitechcloud.vn"><img src="https://img.shields.io/badge/support-HiTechCloud-0b6fb8?style=flat" alt="HiTechCloud Support" /></a>
  </p>

  <p>
    <a href="https://hitechcloud.vn"><strong>hitechcloud.vn</strong></a> ·
    <a href="#features">Features</a> ·
    <a href="#install">Install</a> ·
    <a href="#keys">Keys</a> ·
    <a href="#privacy">Privacy</a> ·
    <a href="docs/guide.md">Guide</a> ·
    <a href="CONTRIBUTING.md">Contributing</a> ·
    <a href="https://support.hitechcloud.vn">Support</a>
  </p>
</div>

## Features

- **Fast by nature.** Native Rust on the GPU, no Electron.
- **One key for everything.** `E` done, `H` snooze, `R` reply, `⌘K` any action.
- **Every account, one inbox.** Gmail, Microsoft, IMAP and JMAP, one search.
- **[Spaces](https://hitechcloud.vn/).** Work, Personal and more, each with its own inbox.
- **Inbox categories.** People, Notifications and Newsletters, or Important and Other, each with a count, per account.
- **Snooze, reminders,** undo send and send later.
- **Verified brands.** The sender's BIMI logo with a check when its certificate says so, and S/MIME and OpenPGP signatures checked.
- **Private.** Your mail stays on your computer, encrypted, offline too.
- **[AI writing help](docs/ai.md).** With the model you choose, off until you want it.
- **[Assistants](docs/assistants.md) and a [REST API](docs/rest-api.md).** Claude, Cursor or any MCP app, in the accounts you allow.
- **Light and dark themes,** in ten color sets.
- **Speaks 26 languages,** Vietnamese among them, following your system's.
- **Accessible to everyone.** Screen readers and the keyboard, everywhere.

[Everything it does](docs/guide.md#features)

<p align="center">
  <img src=".github/assets/screens/en-inbox-dark.png" alt="HiTechCloud Mail in dark: the sidebar, the list and an open conversation" width="100%" />
</p>

| Any action, by typing | Writing |
| --- | --- |
| ![The command palette: any action, by typing](.github/assets/screens/en-palette-dark.png) | ![Writing a message](.github/assets/screens/en-compose-light.png) |

Ten color sets, each in light and dark, and the list laid out your way: beside the reading pane or across the window, at three densities. All in Settings › Appearance.

<p align="center">
  <img src=".github/assets/screens/en-inbox-light.png" alt="The same conversation in light" width="100%" />
</p>

## Accounts

| Account | How HiTechCloud Mail connects |
| --- | --- |
| Gmail, Google Workspace | Google sign-in through HiTechCloud ID once HiTechCloud has opened it; until then, **Another address** with an [app password](https://myaccount.google.com/apppasswords) (IMAP and SMTP) |
| Outlook.com, Hotmail, Microsoft 365 | IMAP and SMTP, with Microsoft sign-in through HiTechCloud ID once HiTechCloud has opened it |
| Fastmail, Stalwart, any JMAP server | JMAP, with an API token or the password |
| iCloud, Yahoo, Zoho, any other | IMAP and SMTP, with the password or an app password |

New mail arrives at once where the server supports it (IMAP IDLE, JMAP push), and only what changed is fetched (CONDSTORE). Passwords and sign-ins stay in your system's keychain. Not supported yet: POP3, and Exchange servers over EWS or ActiveSync. [Connecting your mail](docs/accounts.md) has the details.

## Install

- **Mac** (macOS 12+): [`HiTechCloudMail.dmg`](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest), or `brew install --cask hitechcloudvn/tap/hitechcloud-mail`
- **Windows** (10 and 11): [`HiTechCloudMail-Setup.exe`](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest). Windows may warn about an unknown publisher: choose **More info**, then **Run anyway**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 and arm64): `sudo apt install ./hitechcloud_mail_<version>_<arch>.deb`
- **Fedora 40+, openSUSE Tumbleweed:** `sudo dnf install ./hitechcloud-mail-<version>-1.<arch>.rpm` (`zypper install` on openSUSE)
- **Any distribution, nothing to install:** the release's AppImage (`hitechcloud-mail-<version>-linux-<arch>.AppImage`, WPE WebKit inside): `chmod +x` it and run it. Needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 and later).
- **Or** the release's tarball, then `./install.sh` (into `~/.local`, no root).

New versions are on the [releases page](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases); on a Mac, `brew upgrade` brings them too. The app doesn't update itself yet, and its builds aren't signed by Apple or Microsoft: the system may ask before it opens the first time. It is in alpha: expect rough edges. [Connecting your mail](docs/accounts.md) covers Gmail, Microsoft, IMAP and JMAP, [CHANGELOG.md](CHANGELOG.md) has what's new, and [Developing HiTechCloud Mail](docs/development.md) has how to build it yourself.

## Keys

| Key | Action |
| --- | --- |
| `J` / `K` | Next / previous thread |
| `E` | Mark done |
| `H` | Snooze |
| `R` / `C` | Reply / new message |
| `/` | Search |
| `⌘K` | Any action, by typing |
| `?` | Every shortcut |

Every key can be changed in **Settings › Shortcuts**. The full list is in [docs/keys.md](docs/keys.md).

## Privacy

- **No server in between.** HiTechCloud Mail talks straight to your mail servers. Signing in to Gmail or Outlook goes through HiTechCloud ID, which keeps that sign-in and gives the app short-lived access; your mail does not pass through it.
- **Encrypted at rest,** with sign-ins and the key in the Keychain (Credential Manager on Windows, the login keyring on Linux).
- **Locked-down email:** no scripts, nothing remote but images, and in the reader, images only when you ask.
- **Assistants only when you say so.** Off by default and local only; mail an assistant reads goes to its provider.
- **No usage counts.** HiTechCloud's releases send nothing about how you use the app.

[Privacy and security](docs/privacy.md) has every detail.

## HiTechCloud Mail everywhere

| Where | Get it | Languages |
| --- | --- | --- |
| [Mac, Windows, Linux](https://github.com/hitechcloudvn/hitechcloud-mail-desktop) | [Releases](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest), or [Homebrew](https://github.com/hitechcloudvn/homebrew-tap) | 26 |
| [Android](https://github.com/hitechcloudvn/hitechcloud-mail-android) | [Releases](https://github.com/hitechcloudvn/hitechcloud-mail-android/releases) | 26 |
| [iPhone and iPad](https://github.com/hitechcloudvn/hitechcloud-mail-ios) | [Releases](https://github.com/hitechcloudvn/hitechcloud-mail-ios/releases) | 26 |
| [HarmonyOS](https://github.com/hitechcloudvn/hitechcloud-mail-harmony) | [Releases](https://github.com/hitechcloudvn/hitechcloud-mail-harmony/releases) (not run on a device yet) | English, Vietnamese |

All of them run the same [mail engine](https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core), written in Rust.

## Documentation

- [Using HiTechCloud Mail](docs/guide.md): reading, organising, snooze, blocking, writing ([tiếng Việt](docs/guide.vi.md))
- [Keyboard shortcuts](docs/keys.md)
- [Connecting your mail](docs/accounts.md)
- [Privacy and security](docs/privacy.md)
- [Assistants (MCP)](docs/assistants.md)
- [REST API](docs/rest-api.md)
- [Developing HiTechCloud Mail](docs/development.md) and [testing](docs/testing.md)

## Contributing

Bug fixes are welcome; for anything bigger, start a discussion first. [CONTRIBUTING.md](CONTRIBUTING.md) has how to run it and what a good change looks like, and [Translations](CONTRIBUTING.md#translations) how to help translate. Found a security problem? Report it privately: see [SECURITY.md](SECURITY.md). Questions or ideas? Talk to us on [HiTechCloud Support](https://support.hitechcloud.vn).

## License

HiTechCloud Mail is free software, licensed under the GNU General Public License v3.0 or later ([LICENSE](LICENSE)), with an additional permission for app stores ([APP_STORE_EXCEPTION.md](APP_STORE_EXCEPTION.md)): anyone may ship HiTechCloud Mail or a fork through the App Store, Google Play or the Microsoft Store, as long as its source stays available under the same license. Versions released before this change were MIT ([docs/license-history/MIT-LICENSE.txt](docs/license-history/MIT-LICENSE.txt)). The presentation files in [docs/presentation](docs/presentation/README.md) have their own license.
