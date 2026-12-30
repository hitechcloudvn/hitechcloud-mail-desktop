<p align="center"><img src="images/banner-vi.png" alt="HiTechCloud Mail"></p>

# Showcase: HiTechCloud Mail

[English](SHOWCASE.md) · **Tiếng Việt** · [Về README](../../README.vi.md)

Ứng dụng thư cho macOS, Windows và Linux, mỗi thao tác một phím.

Tải về: [PowerPoint](hitechcloud-mail-desktop-vi.pptx) · [PDF](hitechcloud-mail-desktop-vi.pdf)

Bản đầy đủ: [PowerPoint](hitechcloud-mail-desktop-day-du-vi.pptx) · [PDF](hitechcloud-mail-desktop-day-du-vi.pdf) · [Catalog](hitechcloud-mail-desktop-catalog-vi.pdf) · [Sổ tay kỹ thuật](hitechcloud-mail-desktop-so-tay-ky-thuat-vi.pdf) · [Hướng dẫn](../vi/README.md)

## Bớt thời gian ngồi với hộp thư

| Trước đây | Với dự án này |
| --- | --- |
| Mỗi tài khoản một ứng dụng hoặc một tab | Một hộp thư và một ô tìm kiếm cho mọi tài khoản |
| Xếp một lá thư phải bấm nhiều lần | E là xong, H là tạm ẩn, R là trả lời |
| Tiện ích thư chép nội dung lên máy chủ của họ | Thư và khoá nằm trên máy bạn |

## Ứng dụng có gì

<img src="images/features-vi.png" alt="Mỗi việc một phím; Không gian; Tạm ẩn, gửi sau; Người gửi xác minh; AI giúp viết thư; MCP và REST API">

## Hình ảnh thực tế

**Thanh bên, danh sách thư và cuộc trò chuyện đang mở**

<img src="../../.github/assets/screens/en-inbox-light.png" alt="Thanh bên, danh sách thư và cuộc trò chuyện đang mở">

**Bảng lệnh: gõ tên thao tác cần làm**

<img src="../../.github/assets/screens/en-palette-dark.png" alt="Bảng lệnh: gõ tên thao tác cần làm">

**Giao diện tiếng Việt, nền tối**

<img src="../../.github/assets/screens/vi-inbox-dark.png" alt="Giao diện tiếng Việt, nền tối">

**Các bộ màu và cách bố trí**

<img src="../../.github/assets/screens/vi-appearance-light.png" alt="Các bộ màu và cách bố trí">

**Danh sách bản tin đang nhận**

<img src="../../.github/assets/screens/vi-subscriptions-light.png" alt="Danh sách bản tin đang nhận">

**Chọn phần trợ lý được phép truy cập**

<img src="../../.github/assets/screens/vi-assistants-light.png" alt="Chọn phần trợ lý được phép truy cập">

## Chuyện gì xảy ra khi có thư mới

<img src="images/flow-vi.png" alt="Máy chủ → Lõi thư → Kho trên máy → Bạn">

## Những phần quanh ứng dụng

| Thành phần | Nhiệm vụ |
| --- | --- |
| Ứng dụng máy tính | Rust và GPUI, chạy trên macOS, Windows, Linux |
| Lõi thư | hitechcloud-mail-core, dùng chung với ứng dụng điện thoại |
| REST API trên máy | Cho script và phần mềm của bạn |
| Máy chủ MCP | Để Claude, Cursor và trợ lý khác làm việc với thư |
| docs/ | Hướng dẫn, phím tắt, tài khoản, quyền riêng tư, phát triển |

## Mười phút đầu tiên

1. Cài gói dành cho hệ điều hành của bạn
2. Thêm tài khoản. Gmail dùng được với mật khẩu ứng dụng
3. Bấm ? để xem phím tắt rồi dọn thử mười lá thư
4. Chọn bộ màu trong Cài đặt, Giao diện

```bash
# macOS 12+
brew install --cask hitechcloudvn/tap/hitechcloud-mail

# Ubuntu 24.04+, Debian
sudo apt install ./hitechcloud_mail_<version>_<arch>.deb

# Fedora 40+
sudo dnf install ./hitechcloud-mail-<version>-1.<arch>.rpm

# Windows 10 and 11: run HiTechCloudMail-Setup.exe
```

## Trước khi dùng làm ứng dụng chính

- **Bản alpha.** Còn chỗ chưa hoàn thiện, hãy giữ đường vào webmail
- **Chưa được ký.** macOS và Windows có thể cảnh báo khi mở lần đầu
- **Chưa tự cập nhật.** Lấy bản mới ở trang phát hành hoặc bằng brew upgrade
- **Không có POP3, Exchange EWS.** ActiveSync cũng chưa được hỗ trợ

## Xem trước bài giới thiệu

[<img src="images/deck-vi.png" alt="Xem trước bài giới thiệu">](hitechcloud-mail-desktop-vi.pdf)
