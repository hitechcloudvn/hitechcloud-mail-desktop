<!-- hitechcloud:keep -->
> **HiTechCloud Mail** là phiên bản sửa đổi của [Nimbra](https://github.com/nimbra-mail/desktop) do Luan Gjokaj và những người đóng góp cho Nimbra phát triển, được [HiTechCloud](https://hitechcloud.vn) đổi thương hiệu và phân phối theo cùng giấy phép GNU GPL v3.0 trở lên. Xem [NOTICE](../../NOTICE) và [CHANGES-HITECHCLOUD.md](../../CHANGES-HITECHCLOUD.md). Các tác giả của Nimbra không làm ra và không hỗ trợ bản này.
<!-- /hitechcloud:keep -->

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/icon-dark.png" />
    <img src="../../.github/assets/icon-light.png" alt="HiTechCloud Mail" width="128" height="128" />
  </picture>

  <h1>HiTechCloud Mail</h1>

  <p>
    <a href="../../README.md">English</a> ·
    <strong>Tiếng Việt</strong> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.pt-BR.md">Português (Brasil)</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <a href="README.md">Thêm</a>
  </p>

  <p><strong>Thư nhanh như chớp. Không rườm rà.</strong></p>

  <p>
    Ứng dụng thư gốc cho macOS, Windows và Linux, viết bằng Rust và vẽ bằng GPU với <a href="https://www.gpui.rs">GPUI</a>.<br />
    Mỗi thao tác một phím, thư nằm trên máy của bạn, và không có thứ gì bạn không cần.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 or newer" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 or newer" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3da639?style=flat" alt="GPL-3.0 license" /></a>
    <a href="https://support.hitechcloud.vn"><img src="https://img.shields.io/badge/support-HiTechCloud-0b6fb8?style=flat" alt="HiTechCloud Support" /></a>
  </p>

  <p>
    <a href="https://hitechcloud.vn"><strong>hitechcloud.vn</strong></a> ·
    <a href="#tính-năng">Tính năng</a> ·
    <a href="#cài-đặt">Cài đặt</a> ·
    <a href="#phím-tắt">Phím tắt</a> ·
    <a href="#quyền-riêng-tư">Quyền riêng tư</a> ·
    <a href="../guide.md">Hướng dẫn</a> ·
    <a href="../../CONTRIBUTING.md">Đóng góp</a> ·
    <a href="https://support.hitechcloud.vn">Hỗ trợ</a>
  </p>
</div>

## Tính năng

- **Nhanh từ gốc.** Viết bằng Rust, chạy trên GPU, không dùng Electron.
- **Mỗi việc một phím.** `E` xong, `H` tạm ẩn, `R` trả lời, `⌘K` mọi thao tác.
- **Mọi tài khoản trong một hộp thư.** Gmail, Microsoft, IMAP và JMAP, tìm kiếm chung một chỗ.
- **Không gian.** Công việc, Cá nhân và nhiều hơn nữa, mỗi không gian một hộp thư đến riêng.
- **Hộp thư đến chia nhóm.** Cá nhân, Thông báo và Bản tin, hoặc Quan trọng và Khác, có số đếm cho từng nhóm.
- **Tạm ẩn, nhắc lại,** hoàn tác gửi và gửi sau.
- **Thương hiệu đã xác minh.** Logo BIMI của người gửi kèm dấu xác minh khi có chứng chỉ, và kiểm tra chữ ký S/MIME, OpenPGP.
- **Riêng tư.** Thư nằm trên máy của bạn, được mã hoá, đọc được cả khi ngoại tuyến.
- **[Trợ giúp viết bằng AI](../ai.md).** Dùng mô hình bạn chọn, tắt cho đến khi bạn cần.
- **[Trợ lý](../assistants.md) và [REST API](../rest-api.md).** Kết nối Claude, Cursor, ứng dụng MCP hoặc phần mềm của bạn, chỉ trong những tài khoản bạn cho phép.
- **Giao diện sáng và tối,** với mười bộ màu.
- **26 ngôn ngữ,** có tiếng Việt, theo ngôn ngữ của hệ thống.
- **Ai cũng dùng được.** Hỗ trợ trình đọc màn hình và bàn phím ở mọi nơi.

[Hướng dẫn sử dụng](../guide.vi.md) · [Tất cả tính năng (tiếng Anh)](../guide.md#features) · [Tài liệu giới thiệu (PowerPoint, PDF)](../presentation/README.md)

<p align="center">
  <img src="../../.github/assets/screens/vi-inbox-light.png" alt="HiTechCloud Mail tiếng Việt: thanh bên, danh sách và một cuộc trò chuyện đang mở" width="100%" />
</p>

| Giao diện tối | Soạn thư |
| --- | --- |
| ![Hộp thư đến ở giao diện tối](../../.github/assets/screens/vi-inbox-dark.png) | ![Đang soạn một thư](../../.github/assets/screens/vi-compose-light.png) |
| **Mọi thao tác, chỉ cần gõ tên** | **Tìm trong mọi thư** |
| ![Bảng lệnh](../../.github/assets/screens/vi-palette-dark.png) | ![Tìm kiếm người và cuộc trò chuyện](../../.github/assets/screens/vi-search-dark.png) |
| **Mười bộ màu** | **Quản lý bản tin** |
| ![Cài đặt giao diện](../../.github/assets/screens/vi-appearance-light.png) | ![Danh sách đăng ký nhận thư](../../.github/assets/screens/vi-subscriptions-light.png) |
| **Quyền riêng tư trong tay bạn** | **Trợ lý chỉ thấy điều bạn cho phép** |
| ![Cài đặt quyền riêng tư và bảo mật](../../.github/assets/screens/vi-privacy-light.png) | ![Cài đặt trợ lý MCP](../../.github/assets/screens/vi-assistants-light.png) |

## Tài khoản

| Tài khoản | Cách HiTechCloud Mail kết nối |
| --- | --- |
| Gmail, Google Workspace | Đăng nhập Google qua HiTechCloud ID khi HiTechCloud mở tính năng này; trước lúc đó, chọn **Địa chỉ khác** và dùng [mật khẩu ứng dụng](https://myaccount.google.com/apppasswords) (IMAP và SMTP) |
| Outlook.com, Hotmail, Microsoft 365 | IMAP và SMTP, đăng nhập Microsoft qua HiTechCloud ID khi HiTechCloud mở tính năng này |
| Fastmail, Stalwart, máy chủ JMAP bất kỳ | JMAP, với mã API hoặc mật khẩu |
| iCloud, Yahoo, Zoho, mọi dịch vụ khác | IMAP và SMTP, với mật khẩu hoặc mật khẩu ứng dụng |

Thư mới đến ngay khi máy chủ hỗ trợ (IMAP IDLE, JMAP push), và chỉ phần thay đổi mới được tải về. Mật khẩu và phiên đăng nhập nằm trong kho khoá của hệ điều hành. Chưa hỗ trợ: POP3, và máy chủ Exchange qua EWS hoặc ActiveSync. Chi tiết ở [Kết nối thư của bạn](../accounts.md).

## Cài đặt

- **Mac** (macOS 12 trở lên): [`HiTechCloudMail.dmg`](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest), hoặc `brew install --cask hitechcloudvn/tap/hitechcloud-mail`
- **Windows** (10 và 11): [`HiTechCloudMail-Setup.exe`](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest). Windows có thể cảnh báo nhà phát hành không xác định: chọn **More info**, rồi **Run anyway**.
- **Linux** (Ubuntu 24.04 trở lên, Debian; x86_64 và arm64): `sudo apt install ./hitechcloud_mail_<phiên bản>_<kiến trúc>.deb`
- **Fedora 40 trở lên, openSUSE Tumbleweed:** `sudo dnf install ./hitechcloud-mail-<phiên bản>-1.<kiến trúc>.rpm` (openSUSE dùng `zypper install`)
- **Bản phân phối bất kỳ, không cần cài:** tệp AppImage của bản phát hành, `chmod +x` rồi chạy. Cần glibc 2.35 trở lên.
- **Hoặc** tệp tarball của bản phát hành, rồi chạy `./install.sh` (cài vào `~/.local`, không cần quyền root).

Bản mới có trên [trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases); trên Mac, `brew upgrade` cũng cập nhật được. Ứng dụng chưa tự cập nhật, và các bản dựng chưa được Apple hay Microsoft ký, nên hệ điều hành có thể hỏi lại khi mở lần đầu. Đây là bản alpha: có thể còn chỗ chưa hoàn thiện. [CHANGELOG.md](../../CHANGELOG.md) ghi những gì mới, và [Phát triển HiTechCloud Mail](../development.md) hướng dẫn tự dựng.

## Phím tắt

| Phím | Thao tác |
| --- | --- |
| `J` / `K` | Cuộc trò chuyện sau / trước |
| `E` | Đánh dấu xong |
| `H` | Tạm ẩn |
| `R` / `C` | Trả lời / thư mới |
| `/` | Tìm kiếm |
| `⌘K` | Thao tác bất kỳ, bằng cách gõ tên |
| `?` | Mọi phím tắt |

Đổi được mọi phím trong **Cài đặt › Phím tắt**. Danh sách đầy đủ ở [docs/keys.md](../keys.md).

## Quyền riêng tư

- **Không có máy chủ trung gian.** HiTechCloud Mail nói chuyện thẳng với máy chủ thư của bạn. Khi đăng nhập Gmail hay Outlook, HiTechCloud ID giữ phiên đăng nhập và cấp quyền truy cập ngắn hạn cho ứng dụng; nội dung thư không đi qua đó.
- **Mã hoá khi lưu,** còn mật khẩu và khoá nằm trong kho khoá của hệ điều hành.
- **Thư được khoá chặt:** không chạy mã, không tải gì từ xa ngoài hình ảnh, và chỉ tải ảnh khi bạn yêu cầu.
- **Trợ lý chỉ hoạt động khi bạn cho phép.** Mặc định tắt và chỉ chạy trên máy; thư mà trợ lý đọc sẽ được gửi tới nhà cung cấp của trợ lý đó.
- **Không gửi số liệu sử dụng.** Các bản phát hành của HiTechCloud không gửi gì về cách bạn dùng ứng dụng.

Chi tiết ở [Quyền riêng tư và bảo mật](../privacy.md).

## HiTechCloud Mail trên mọi thiết bị

| Thiết bị | Tải về | Ngôn ngữ |
| --- | --- | --- |
| [Mac, Windows, Linux](https://github.com/hitechcloudvn/hitechcloud-mail-desktop) | [Trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest), hoặc [Homebrew](https://github.com/hitechcloudvn/homebrew-tap) | 26 |
| [Android](https://github.com/hitechcloudvn/hitechcloud-mail-android) | [Trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-android/releases) | 26 |
| [iPhone và iPad](https://github.com/hitechcloudvn/hitechcloud-mail-ios) | [Trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-ios/releases) | 26 |
| [HarmonyOS](https://github.com/hitechcloudvn/hitechcloud-mail-harmony) | [Trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-harmony/releases) (chưa chạy thử trên máy thật) | Anh, Việt |

Tất cả dùng chung một [lõi thư](https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core) viết bằng Rust.

## Đóng góp

Xem [CONTRIBUTING.md](../../CONTRIBUTING.md). Phát hiện lỗ hổng bảo mật? Hãy báo riêng theo [SECURITY.md](../../SECURITY.md). Có câu hỏi hay ý tưởng? Liên hệ [HiTechCloud Support](https://support.hitechcloud.vn).

## Giấy phép

HiTechCloud Mail là phần mềm tự do theo GNU General Public License v3.0 trở lên ([LICENSE](../../LICENSE)), kèm một điều khoản bổ sung cho các kho ứng dụng ([APP_STORE_EXCEPTION.md](../../APP_STORE_EXCEPTION.md)). Tài liệu trong [docs/presentation](../presentation/README.md) có giấy phép riêng.
