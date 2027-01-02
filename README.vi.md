<p align="center"><img src="docs/presentation/images/banner-vi.png" alt="HiTechCloud Mail: Ứng dụng thư cho macOS, Windows và Linux, mỗi thao tác một phím"></p>

# HiTechCloud Mail

[English](README.md) · **Tiếng Việt**

Ứng dụng thư trên máy tính viết bằng Rust, vẽ bằng GPU với [GPUI](https://www.gpui.rs), không dùng Electron. Tài khoản Gmail, Microsoft, IMAP và JMAP chung một hộp thư, chung một ô tìm kiếm; thao tác nào cũng có phím và thư được mã hoá trên máy bạn. Đây là bản alpha, chỉnh sửa từ một dự án mã nguồn mở được ghi công ở bên dưới.

**Showcase**: [tính năng, luồng xử lý, thành phần](docs/presentation/SHOWCASE.vi.md) · **Bài giới thiệu**: [PowerPoint](docs/presentation/hitechcloud-mail-desktop-vi.pptx), [PDF](docs/presentation/hitechcloud-mail-desktop-vi.pdf)

**Tài liệu tiếng Việt**: [mục lục](docs/vi/README.md), [triển khai cho tổ chức](docs/vi/TRIEN-KHAI.md) · **Bài trình bày đầy đủ**: [PowerPoint](docs/presentation/hitechcloud-mail-desktop-day-du-vi.pptx), [PDF](docs/presentation/hitechcloud-mail-desktop-day-du-vi.pdf) · [Catalog](docs/presentation/hitechcloud-mail-desktop-catalog-vi.pdf) · [Sổ tay kỹ thuật](docs/presentation/hitechcloud-mail-desktop-so-tay-ky-thuat-vi.pdf)

<p align="center"><img src="docs/presentation/images/features-vi.png" alt="Ứng dụng có gì: Mỗi việc một phím; Không gian; Tạm ẩn, gửi sau; Người gửi xác minh; AI giúp viết thư; MCP và REST API"></p>

<p align="center">
<img src=".github/assets/screens/en-inbox-light.png" width="32%" alt="Thanh bên, danh sách thư và cuộc trò chuyện đang mở">
<img src=".github/assets/screens/en-palette-dark.png" width="32%" alt="Bảng lệnh: gõ tên thao tác cần làm">
<img src=".github/assets/screens/vi-inbox-dark.png" width="32%" alt="Giao diện tiếng Việt, nền tối">
<img src=".github/assets/screens/vi-appearance-light.png" width="32%" alt="Các bộ màu và cách bố trí">
<img src=".github/assets/screens/vi-subscriptions-light.png" width="32%" alt="Danh sách bản tin đang nhận">
<img src=".github/assets/screens/vi-assistants-light.png" width="32%" alt="Chọn phần trợ lý được phép truy cập">
</p>

## Cách hoạt động

<p align="center"><img src="docs/presentation/images/flow-vi.png" alt="Máy chủ → Lõi thư → Kho trên máy → Bạn"></p>

## Nguồn gốc

<!-- hitechcloud:keep -->
> **HiTechCloud Mail** là phiên bản sửa đổi của [Nimbra](https://github.com/nimbra-mail/desktop) do Luan Gjokaj và những người đóng góp cho Nimbra phát triển, được [HiTechCloud](https://hitechcloud.vn) đổi thương hiệu và phân phối theo cùng giấy phép GNU GPL v3.0 trở lên. Xem [NOTICE](NOTICE) và [CHANGES-HITECHCLOUD.md](CHANGES-HITECHCLOUD.md). Các tác giả của Nimbra không làm ra và không hỗ trợ bản này.
<!-- /hitechcloud:keep -->

Ngôn ngữ khác: [Español](docs/readme/README.es.md) · [Deutsch](docs/readme/README.de.md) · [Français](docs/readme/README.fr.md) · [Português (Brasil)](docs/readme/README.pt-BR.md) · [Русский](docs/readme/README.ru.md) · [日本語](docs/readme/README.ja.md) · [简体中文](docs/readme/README.zh-Hans.md) · [thêm](docs/readme/README.md)

## Tính năng

- **Nhanh từ gốc.** Viết bằng Rust, chạy trên GPU, không dùng Electron.
- **Mỗi việc một phím.** `E` xong, `H` tạm ẩn, `R` trả lời, `⌘K` mọi thao tác.
- **Mọi tài khoản trong một hộp thư.** Gmail, Microsoft, IMAP và JMAP, tìm kiếm chung một chỗ.
- **Không gian.** Công việc, Cá nhân và nhiều hơn nữa, mỗi không gian một hộp thư đến riêng.
- **Hộp thư đến chia nhóm.** Cá nhân, Thông báo và Bản tin, hoặc Quan trọng và Khác, có số đếm cho từng nhóm.
- **Tạm ẩn, nhắc lại,** hoàn tác gửi và gửi sau.
- **Trả lời sau,** gom thư cần trả lời rồi trả lời lần lượt; mẫu thư tự điền tên và ngày.
- **Hộp thư thông minh,** giữ một tìm kiếm ngay ở thanh bên.
- **Bố cục theo ý bạn.** Bố cục có sẵn gần giống Gmail, Apple Mail, Outlook; thanh bên thu gọn còn biểu tượng; mở cuộc trò chuyện trong thẻ.
- **Thương hiệu đã xác minh.** Logo BIMI của người gửi kèm dấu xác minh khi có chứng chỉ, và kiểm tra chữ ký S/MIME, OpenPGP.
- **Riêng tư.** Thư nằm trên máy của bạn, được mã hoá, đọc được cả khi ngoại tuyến.
- **[Trợ giúp viết bằng AI](docs/ai.md).** Dùng mô hình bạn chọn, tắt cho đến khi bạn cần.
- **[Trợ lý](docs/assistants.md) và [REST API](docs/rest-api.md).** Kết nối Claude, Cursor, ứng dụng MCP hoặc phần mềm của bạn, chỉ trong những tài khoản bạn cho phép.
- **Giao diện sáng và tối,** với mười bộ màu.
- **26 ngôn ngữ,** có tiếng Việt, theo ngôn ngữ của hệ thống.
- **Ai cũng dùng được.** Hỗ trợ trình đọc màn hình và bàn phím ở mọi nơi.

[Hướng dẫn sử dụng](docs/guide.vi.md) · [Tất cả tính năng (tiếng Anh)](docs/guide.md#features)

## Tài khoản

| Tài khoản | Cách HiTechCloud Mail kết nối |
| --- | --- |
| Gmail, Google Workspace | Đăng nhập Google qua HiTechCloud ID khi HiTechCloud mở tính năng này; trước lúc đó, chọn **Địa chỉ khác** và dùng [mật khẩu ứng dụng](https://myaccount.google.com/apppasswords) (IMAP và SMTP) |
| Outlook.com, Hotmail, Microsoft 365 | IMAP và SMTP, đăng nhập Microsoft qua HiTechCloud ID khi HiTechCloud mở tính năng này |
| Fastmail, Stalwart, máy chủ JMAP bất kỳ | JMAP, với mã API hoặc mật khẩu |
| iCloud, Yahoo, Zoho, mọi dịch vụ khác | IMAP và SMTP, với mật khẩu hoặc mật khẩu ứng dụng |

Thư mới đến ngay khi máy chủ hỗ trợ (IMAP IDLE, JMAP push), và chỉ phần thay đổi mới được tải về. Mật khẩu và phiên đăng nhập nằm trong kho khoá của hệ điều hành. Chưa hỗ trợ: POP3, và máy chủ Exchange qua EWS hoặc ActiveSync. Chi tiết ở [Kết nối thư của bạn](docs/accounts.md).

## Cài đặt

- **Mac** (macOS 12 trở lên): [`HiTechCloudMail.dmg`](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest), hoặc `brew install --cask hitechcloudvn/tap/hitechcloud-mail`
- **Windows** (10 và 11): [`HiTechCloudMail-Setup-<phiên bản>.exe`](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest). Windows có thể cảnh báo nhà phát hành không xác định: chọn **More info**, rồi **Run anyway**.
- **Linux** (Ubuntu 24.04 trở lên, Debian; x86_64 và arm64): `sudo apt install ./hitechcloud_mail_<phiên bản>_<kiến trúc>.deb`
- **Fedora 40 trở lên, openSUSE Tumbleweed:** `sudo dnf install ./hitechcloud-mail-<phiên bản>-1.<kiến trúc>.rpm` (openSUSE dùng `zypper install`)
- **Bản phân phối bất kỳ, không cần cài:** tệp AppImage của bản phát hành, `chmod +x` rồi chạy. Cần glibc 2.35 trở lên.
- **Hoặc** tệp tarball của bản phát hành, rồi chạy `./install.sh` (cài vào `~/.local`, không cần quyền root).

Bản mới có trên [trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases); trên Mac, `brew upgrade` cũng cập nhật được. Ứng dụng chưa tự cập nhật, và các bản dựng chưa được Apple hay Microsoft ký, nên hệ điều hành có thể hỏi lại khi mở lần đầu. Đây là bản alpha: có thể còn chỗ chưa hoàn thiện. [CHANGELOG.md](CHANGELOG.md) ghi những gì mới, và [Phát triển HiTechCloud Mail](docs/development.md) hướng dẫn tự dựng.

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

Đổi được mọi phím trong **Cài đặt › Phím tắt**. Danh sách đầy đủ ở [docs/keys.md](docs/keys.md).

## Quyền riêng tư

- **Không có máy chủ trung gian.** HiTechCloud Mail nói chuyện thẳng với máy chủ thư của bạn. Khi đăng nhập Gmail hay Outlook, HiTechCloud ID giữ phiên đăng nhập và cấp quyền truy cập ngắn hạn cho ứng dụng; nội dung thư không đi qua đó.
- **Mã hoá khi lưu,** còn mật khẩu và khoá nằm trong kho khoá của hệ điều hành.
- **Thư được khoá chặt:** không chạy mã, không tải gì từ xa ngoài hình ảnh, và chỉ tải ảnh khi bạn yêu cầu.
- **Trợ lý chỉ hoạt động khi bạn cho phép.** Mặc định tắt và chỉ chạy trên máy; thư mà trợ lý đọc sẽ được gửi tới nhà cung cấp của trợ lý đó.
- **Không gửi số liệu sử dụng.** Các bản phát hành của HiTechCloud không gửi gì về cách bạn dùng ứng dụng.

Chi tiết ở [Quyền riêng tư và bảo mật](docs/privacy.md).

## HiTechCloud Mail trên mọi thiết bị

| Thiết bị | Tải về | Ngôn ngữ |
| --- | --- | --- |
| [Mac, Windows, Linux](https://github.com/hitechcloudvn/hitechcloud-mail-desktop) | [Trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest), hoặc [Homebrew](https://github.com/hitechcloudvn/homebrew-tap) | 26 |
| [Android](https://github.com/hitechcloudvn/hitechcloud-mail-android) | [Trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-android/releases) | 26 |
| [iPhone và iPad](https://github.com/hitechcloudvn/hitechcloud-mail-ios) | [Trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-ios/releases) | 26 |
| [HarmonyOS](https://github.com/hitechcloudvn/hitechcloud-mail-harmony) | [Trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-harmony/releases) (chưa chạy thử trên máy thật) | Anh, Việt |

Tất cả dùng chung một [lõi thư](https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core) viết bằng Rust.

## Đóng góp

Xem [CONTRIBUTING.md](CONTRIBUTING.md). Phát hiện lỗ hổng bảo mật? Hãy báo riêng theo [SECURITY.md](SECURITY.md). Có câu hỏi hay ý tưởng? Liên hệ [HiTechCloud Support](https://support.hitechcloud.vn).

## Giấy phép

HiTechCloud Mail là phần mềm tự do theo GNU General Public License v3.0 trở lên ([LICENSE](LICENSE)), kèm một điều khoản bổ sung cho các kho ứng dụng ([APP_STORE_EXCEPTION.md](APP_STORE_EXCEPTION.md)). Tài liệu trong [docs/presentation](docs/presentation/README.md) có giấy phép riêng.

## Tài liệu dự án

[Giấy phép](LICENSE) · [Thông báo pháp lý](NOTICE) · [Chính sách bảo mật](SECURITY.md) · [Đóng góp](CONTRIBUTING.md) · [Quy tắc ứng xử](CODE_OF_CONDUCT.md) · [Hỗ trợ](SUPPORT.md) · [Nhật ký thay đổi](CHANGELOG.md)
