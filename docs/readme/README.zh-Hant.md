<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/icon-dark.png" />
    <img src="../../.github/assets/icon-light.png" alt="HiTechCloud Mail" width="128" height="128" />
  </picture>

  <h1>HiTechCloud Mail</h1>

  <p>
    <a href="../../README.md">English</a> ·
    <a href="README.vi.md">Tiếng Việt</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.pt-BR.md">Português (Brasil)</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <strong>繁體中文</strong> ·
    <a href="README.md">更多</a>
  </p>

  <p><strong>極速郵件，毫不臃腫。</strong></p>

  <p>
    適用於 macOS、Windows 和 Linux 的原生郵件用戶端，以 Rust 撰寫，透過 <a href="https://www.gpui.rs">GPUI</a> 在 GPU 上繪製。<br />
    每個動作只要一個鍵，你的郵件留在你的電腦上，裡面沒有任何你沒要求的東西。
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 或以上版本" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 和 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux：Ubuntu 24.04 或以上版本" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3da639?style=flat" alt="GPL-3.0 授權" /></a>
    <a href="https://support.hitechcloud.vn"><img src="https://img.shields.io/badge/support-HiTechCloud-0b6fb8?style=flat" alt="HiTechCloud Support" /></a>
  </p>

  <p>
    <a href="https://hitechcloud.vn"><strong>hitechcloud.vn</strong></a> ·
    <a href="#features">功能</a> ·
    <a href="#install">安裝</a> ·
    <a href="#keys">快速鍵</a> ·
    <a href="#privacy">隱私權</a> ·
    <a href="../../docs/guide.md">指南</a> ·
    <a href="../../CONTRIBUTING.md">參與貢獻</a> ·
    <a href="https://support.hitechcloud.vn">Support</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/screens/en-inbox-dark.png" />
    <img src="../../.github/assets/screens/en-inbox-light.png" alt="HiTechCloud Mail 的視窗：側邊欄裡有分類收件匣、信箱和標籤，旁邊是對話列表和一封開啟的郵件。" width="100%" />
  </picture>
</p>

<a id="features"></a>

## 功能

- **天生就快。** 原生 Rust，GPU 繪製，不用 Electron。
- **一個鍵搞定一切。** `E` 完成，`H` 延後，`R` 回覆，`⌘K` 任何動作。
- **所有帳號，一個收件匣。** 一次搜尋全部。
- **[空間](https://hitechcloud.vn/)。** 工作、個人等，各有自己的收件匣。
- **分類收件匣。** 主要、最新快訊、促銷內容、社交網路，各有計數。
- **延後和提醒，** 取消寄出和稍後寄出。
- **私密。** 郵件留在你的電腦上，加密儲存，離線可用。
- **[AI 寫作助手](https://hitechcloud.vn/)。** 用你選的模型，不開啟就不用。
- **[助理](https://hitechcloud.vn/)。** Claude、Cursor 或任何 MCP App，限你允許的帳號。
- **淺色和深色[主題](https://hitechcloud.vn/)，** 還有[社群主題](https://hitechcloud.vn/)。
- **說你的語言，** 跟隨系統設定。
- **[人人可用](https://hitechcloud.vn/)。** 螢幕閱讀器和鍵盤，處處支援。

[它能做的一切](../guide.md#features)

## 主題

十組配色，每組都有淺色和深色，列表也能依你的習慣排列：放在閱讀窗格旁邊，或橫跨整個視窗，並有三種密度可選。全部位於設定 › 外觀。

## 帳號

| 帳號 | HiTechCloud Mail 如何連線 |
| --- | --- |
| Gmail、Google Workspace | 透過[應用程式密碼](https://myaccount.google.com/apppasswords)使用 IMAP 和 SMTP；HiTechCloud 開放後，可透過 HiTechCloud ID 以 Google 登入 |
| Outlook.com、Hotmail、Microsoft 365 | IMAP 和 SMTP；HiTechCloud 開放後，可透過 HiTechCloud ID 以 Microsoft 登入 |
| Fastmail、Stalwart、任何 JMAP 伺服器 | JMAP，使用 API 權杖或密碼 |
| iCloud、Yahoo、Zoho 及其他 | IMAP 和 SMTP，使用密碼或應用程式密碼 |

只要伺服器支援，新郵件會立即送達（IMAP IDLE、JMAP push），而且只擷取有變動的內容（CONDSTORE）。密碼和登入資訊保存在系統的鑰匙圈中。尚不支援：POP3，以及透過 EWS 或 ActiveSync 連線的 Exchange 伺服器。詳情請見[連線你的郵件](../accounts.md)。

<a id="install"></a>

## 安裝

- **Mac**（macOS 12+）：[`HiTechCloudMail.dmg`](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest)，或 `brew install --cask hitechcloudvn/tap/hitechcloud-mail`
- **Windows**（10 和 11）：[`HiTechCloudMail-Setup.exe`](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest)。Windows 可能會警告發行者不明：選擇**其他資訊**，再選擇**仍要執行**。
- **Linux**（Ubuntu 24.04+、Debian；x86_64 和 arm64）：`sudo apt install ./hitechcloud_mail_<version>_<arch>.deb`
- **Fedora 40+、openSUSE Tumbleweed：**`sudo dnf install ./hitechcloud-mail-<version>-1.<arch>.rpm`（openSUSE 上用 `zypper install`）
- **任何發行版，無需安裝：**該版本的 AppImage（`hitechcloud-mail-<version>-linux-<arch>.AppImage`，內含 WPE WebKit）：用 `chmod +x` 設為可執行後直接執行。需要 glibc 2.35 或更新版本（Ubuntu 22.04、Debian 12、Fedora 36 及更新版本）。
- **或**下載該版本的 tar 壓縮檔，再執行 `./install.sh`（安裝到 `~/.local`，無需 root）。

目前處於 Alpha 階段：難免有些粗糙。[連線你的郵件](../accounts.md)介紹了 Gmail、Microsoft、IMAP 和 JMAP，[CHANGELOG.md](../../CHANGELOG.md) 列出了新功能，[開發 HiTechCloud Mail](../development.md) 說明了如何自行建置。

<a id="keys"></a>

## 快速鍵

| 按鍵 | 動作 |
| --- | --- |
| `J` / `K` | 下一個／上一個對話 |
| `E` | 標示為完成 |
| `H` | 延後 |
| `R` / `C` | 回覆／新郵件 |
| `/` | 搜尋 |
| `⌘K` | 輸入即可執行任何動作 |
| `?` | 所有快速鍵 |

每個按鍵都能在**設定 › 快速鍵**中更改。完整列表請見 [docs/keys.md](../keys.md)。

<a id="privacy"></a>

## 隱私權

- **沒有 HiTechCloud Mail 伺服器。** HiTechCloud Mail 直接與你的郵件伺服器溝通。
- **資料加密儲存，** 登入資訊和金鑰保存在鑰匙圈中（Windows 上為認證管理員，Linux 上為登入金鑰圈）。
- **郵件嚴格受限：** 不執行指令碼，除圖片外不載入任何遠端內容，在閱讀器中只有你要求時才顯示圖片。
- **助理只在你同意時啟用。** 預設關閉，僅限本機；助理讀取的郵件會傳送給它的供應商。
- **不傳送使用統計。** HiTechCloud 發行的版本不會傳送任何有關您如何使用 App 的資訊。

[隱私權與安全性](../privacy.md)包含所有細節，連遙測事件本身也在內。

## 文件

- [使用 HiTechCloud Mail](../guide.md)：閱讀、整理、延後、封鎖、撰寫
- [鍵盤快速鍵](../keys.md)
- [連線你的郵件](../accounts.md)
- [隱私權與安全性](../privacy.md)
- [助理（MCP）](../assistants.md)
- [開發 HiTechCloud Mail](../development.md) 和[測試](../testing.md)

## 參與貢獻

歡迎修正錯誤；較大的改動請先發起討論。[CONTRIBUTING.md](../../CONTRIBUTING.md) 說明了如何執行專案以及好的改動是什麼樣子，[翻譯](../../CONTRIBUTING.md#translations)說明了如何協助翻譯。發現安全性問題？請私下回報：請見 [SECURITY.md](../../SECURITY.md)。有問題或想法？到 [HiTechCloud Support](https://support.hitechcloud.vn) 跟我們聊聊。

## 授權

HiTechCloud Mail 是自由軟體，採用 GNU General Public License v3.0 或更新版本（[LICENSE](../../LICENSE)）授權，並附有適用於應用程式商店的額外許可（[APP_STORE_EXCEPTION.md](../../APP_STORE_EXCEPTION.md)）：只要原始碼繼續以相同的授權條款提供，任何人都可以透過 App Store、Google Play 或 Microsoft Store 發佈 HiTechCloud Mail 或其分支。此次變更之前發佈的版本採用 MIT 授權條款（[../license-history/MIT-LICENSE.txt](../license-history/MIT-LICENSE.txt)）。
