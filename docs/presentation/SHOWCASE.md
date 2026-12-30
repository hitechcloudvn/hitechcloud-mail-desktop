<p align="center"><img src="images/banner-en.png" alt="HiTechCloud Mail"></p>

# HiTechCloud Mail: showcase

**English** · [Tiếng Việt](SHOWCASE.vi.md) · [Back to README](../../README.md)

Native mail client for macOS, Windows and Linux, driven by single keys.

Download: [PowerPoint](hitechcloud-mail-desktop-en.pptx) · [PDF](hitechcloud-mail-desktop-en.pdf)

Full set, in Vietnamese: [PowerPoint](hitechcloud-mail-desktop-day-du-vi.pptx) · [PDF](hitechcloud-mail-desktop-day-du-vi.pdf) · [Catalog](hitechcloud-mail-desktop-catalog-vi.pdf) · [Handbook](hitechcloud-mail-desktop-so-tay-ky-thuat-vi.pdf) · [Guides](../vi/README.md)

## Less time in the inbox

| Before | With this project |
| --- | --- |
| Each account has its own app or tab | One inbox and one search for all accounts |
| Filing a message takes several clicks | E marks done, H snoozes, R replies |
| Mail add-ons copy messages to their cloud | Mail and keys stay on your computer |

## What it brings

<img src="images/features-en.png" alt="One key per action; Spaces; Snooze and send later; Verified senders; AI writing help; MCP and REST API">

## Screenshots

**Sidebar, message list and an open conversation**

<img src="../../.github/assets/screens/en-inbox-light.png" alt="Sidebar, message list and an open conversation">

**Command palette: type the name of an action**

<img src="../../.github/assets/screens/en-palette-dark.png" alt="Command palette: type the name of an action">

**Vietnamese interface, dark theme**

<img src="../../.github/assets/screens/vi-inbox-dark.png" alt="Vietnamese interface, dark theme">

**Color sets and layout options**

<img src="../../.github/assets/screens/vi-appearance-light.png" alt="Color sets and layout options">

**Newsletter subscriptions in one list**

<img src="../../.github/assets/screens/vi-subscriptions-light.png" alt="Newsletter subscriptions in one list">

**Choosing what an assistant may access**

<img src="../../.github/assets/screens/vi-assistants-light.png" alt="Choosing what an assistant may access">

## What happens to a new message

<img src="images/flow-en.png" alt="Server → Engine → Local store → You">

## Around the app

| Part | What it does |
| --- | --- |
| Desktop app | Rust and GPUI, for macOS, Windows and Linux |
| Mail engine | hitechcloud-mail-core, shared with the phone apps |
| Local REST API | For scripts and your own software |
| MCP server | Lets Claude, Cursor and other assistants work with mail |
| docs/ | Guide, keys, accounts, privacy and development |

## First ten minutes

1. Install the package for your system
2. Add an account. Gmail works with an app password
3. Press ? to see the keys, then clear ten messages
4. Pick a theme in Settings, Appearance

```bash
# macOS 12+
brew install --cask hitechcloudvn/tap/hitechcloud-mail

# Ubuntu 24.04+, Debian
sudo apt install ./hitechcloud_mail_<version>_<arch>.deb

# Fedora 40+
sudo dnf install ./hitechcloud-mail-<version>-1.<arch>.rpm

# Windows 10 and 11: run HiTechCloudMail-Setup.exe
```

## Before you rely on it

- **Alpha.** Expect rough edges and keep access to your webmail
- **Not signed yet.** macOS and Windows may warn before the first start
- **No automatic updates.** Get new versions from Releases or with brew upgrade
- **No POP3 or Exchange EWS.** ActiveSync is not supported either

## Deck preview

[<img src="images/deck-en.png" alt="Deck preview">](hitechcloud-mail-desktop-en.pdf)
