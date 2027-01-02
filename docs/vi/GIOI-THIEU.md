# Giới thiệu HiTechCloud Mail cho máy tính

Tài liệu này nói HiTechCloud Mail là gì, dành cho ai, làm được gì và chưa làm được gì. Nội dung ứng với phiên bản 1.1.0.

## HiTechCloud Mail là gì

HiTechCloud Mail là ứng dụng thư điện tử cài trên máy Mac, Windows và Linux. Ứng dụng kết nối thẳng tới máy chủ thư bạn đang dùng, tải thư về, mã hoá rồi lưu trên máy của bạn. Bạn đọc, tìm và sắp xếp thư của nhiều tài khoản trong một cửa sổ.

HiTechCloud Mail không phải dịch vụ hộp thư. Bạn cần có sẵn một địa chỉ thư, ví dụ Gmail, iCloud hoặc thư theo tên miền của công ty.

![Hộp thư đến của HiTechCloud Mail với thư mẫu](../../.github/assets/screens/vi-inbox-light.png)

## Nguồn gốc và giấy phép

<!-- hitechcloud:keep -->
HiTechCloud Mail là phiên bản sửa đổi của [Nimbra](https://github.com/nimbra-mail/desktop), dự án mã nguồn mở của Luan Gjokaj và những người đóng góp. HiTechCloud đổi thương hiệu, thêm một số phần và phân phối theo cùng giấy phép GNU GPL v3.0 trở lên. Các tác giả của Nimbra không phát hành, không bảo trợ và không hỗ trợ bản này.
<!-- /hitechcloud:keep -->

Mã nguồn công khai tại [github.com/hitechcloudvn/hitechcloud-mail-desktop](https://github.com/hitechcloudvn/hitechcloud-mail-desktop). Những thay đổi so với bản gốc được ghi trong [CHANGES-HITECHCLOUD.md](../../CHANGES-HITECHCLOUD.md).

## Dành cho ai

| Người dùng | Việc ứng dụng giúp được |
| --- | --- |
| Người có nhiều địa chỉ thư | Xem chung một hộp thư, tìm chung một ô tìm kiếm |
| Người nhận nhiều thư mỗi ngày | Xử lý bằng phím, chia nhóm hộp thư đến, đặt bộ lọc |
| Người tách việc công và việc riêng | Mỗi không gian có hộp thư đến và danh sách tài khoản riêng |
| Người cần giữ thư trên máy mình | Thư được mã hoá trên máy, đọc được khi không có mạng |
| Lập trình viên | REST API trên máy, trợ lý MCP, mã nguồn mở để tự dựng |

## Vấn đề và cách giải quyết

| Vấn đề | Cách HiTechCloud Mail xử lý |
| --- | --- |
| Mỗi tài khoản một ứng dụng hoặc một tab trình duyệt | Gộp vào mục **Tất cả hộp thư đến**, hoặc chia theo không gian |
| Bản tin lẫn với thư của người thật | Nhóm hộp thư đến: Cá nhân, Thông báo, Bản tin |
| Thư chưa xử lý được ngay nằm lẫn trong danh sách | Tạm ẩn thư, đến giờ thư quay lại |
| Quên theo dõi thư đã gửi | Lời nhắc chỉ hiện khi không ai trả lời |
| Khó biết thư có giả mạo không | Kiểm tra người gửi, chữ ký số và dấu hiệu lừa đảo ngay trên máy |

## Các nhóm tính năng

**Đọc thư.** Thư trao đổi qua lại được gộp thành cuộc trò chuyện. Thư hiện đúng định dạng gốc, hoặc ở chế độ đọc đơn giản. Ảnh từ xa có thể tắt. Có thể giữ vài cuộc trò chuyện trong thẻ để đọc qua lại.

**Sắp xếp.** Mỗi thao tác thường dùng có một phím: `E` đánh dấu xong, `H` tạm ẩn, `V` chuyển, `L` gắn nhãn. Có bộ lọc, thao tác nhanh, quy tắc màu, ghi chú riêng, gộp thư theo người gửi, hộp thư thông minh, và chuyển hoặc chép thư giữa các tài khoản trong cùng không gian.

**Tìm kiếm.** Kết quả từ thư trên máy hiện khi bạn đang gõ, kết quả từ máy chủ hiện sau. Có thể dùng toán tử như `from:`, `has:attachment`, `newer_than:`.

**Soạn và gửi.** Hoàn tác gửi, gửi sau, Trả lời sau, mẫu thư tự điền tên và ngày, đánh dấu mức quan trọng cao, chữ ký, địa chỉ gửi khác, ký số và mã hoá bằng S/MIME hoặc OpenPGP.

**An toàn.** Dấu người gửi đã xác minh, kiểm tra chữ ký số, cảnh báo lừa đảo, Người gác cổng giữ thư của người lạ.

**Trợ giúp và kết nối.** Trợ giúp viết, trợ lý MCP và REST API. Cả ba đều tắt cho đến khi bạn bật.

**Giao diện.** 10 bộ màu có sẵn, bản sáng và tối, bố cục gần giống Gmail, Apple Mail và Outlook, thanh bên thu gọn còn biểu tượng, 26 ngôn ngữ. Bản tiếng Việt dịch đủ 3.738 trên 3.738 dòng chữ.

## Loại tài khoản dùng được

| Tài khoản | Cách kết nối | Dùng được ngay |
| --- | --- | --- |
| Gmail, Google Workspace | IMAP và SMTP với mật khẩu ứng dụng | Có, nếu tài khoản cho phép tạo mật khẩu ứng dụng |
| iCloud, Yahoo, AOL | IMAP và SMTP với mật khẩu ứng dụng | Có |
| Thư theo tên miền riêng | IMAP và SMTP, ứng dụng tự tìm máy chủ | Có |
| Fastmail, Stalwart, máy chủ JMAP | JMAP với mã API hoặc mật khẩu | Có |
| Outlook.com, Hotmail, Microsoft 365 | Đăng nhập Microsoft qua HiTechCloud ID | Chưa, cần HiTechCloud bật ở máy chủ |

Đăng nhập Google qua HiTechCloud ID cũng cần HiTechCloud bật ở máy chủ. Trước lúc đó, dùng mật khẩu ứng dụng.

## Giới hạn hiện nay

- Ứng dụng **còn đang phát triển**. Có thể còn lỗi, nên hãy giữ đường vào webmail.
- Bản dựng **chưa được Apple hay Microsoft ký**. Bản Mac chỉ ký tạm trên máy dựng và chưa qua khâu kiểm duyệt của Apple. Hệ điều hành có thể cảnh báo khi mở lần đầu.
- **Chưa có chính sách quản trị tập trung**: người quản trị không khoá được cài đặt trên máy người dùng. Xem [Triển khai](TRIEN-KHAI.md).
- Ứng dụng **chưa tự cập nhật**. Bạn tải bản mới ở trang phát hành; trên Mac có thể dùng Homebrew.
- **Không hỗ trợ POP3**, và không hỗ trợ Exchange qua EWS hoặc ActiveSync.
- **Gửi sau** chạy trên máy của bạn. Ứng dụng phải đang mở khi đến giờ gửi.
- Tiện ích màn hình chỉ có trên macOS 14 trở lên; Danh bạ Apple chỉ dùng được trên Mac.
- Đăng nhập Google và Microsoft qua HiTechCloud ID phụ thuộc cấu hình ở máy chủ HiTechCloud.

## Ứng dụng trên thiết bị khác

HiTechCloud Mail còn có dự án cho [Android](https://github.com/hitechcloudvn/hitechcloud-mail-android), [iPhone và iPad](https://github.com/hitechcloudvn/hitechcloud-mail-ios) và [HarmonyOS](https://github.com/hitechcloudvn/hitechcloud-mail-harmony). Chúng dùng chung phần lõi xử lý thư với bản máy tính. Mỗi dự án có tài liệu và tình trạng riêng.

## Liên hệ

Trang chủ: [hitechcloud.vn](https://hitechcloud.vn). Hỗ trợ: [support.hitechcloud.vn](https://support.hitechcloud.vn). Mã nguồn: [github.com/hitechcloudvn](https://github.com/hitechcloudvn).
