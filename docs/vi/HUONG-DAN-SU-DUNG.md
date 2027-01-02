# Hướng dẫn sử dụng HiTechCloud Mail

Hướng dẫn này dành cho người dùng bản Mac, Windows và Linux, phiên bản 1.1.0. Tên nút và tên mục được ghi đúng như trong giao diện tiếng Việt của ứng dụng.

Phím trong tài liệu viết theo bàn phím Mac. Trên Windows và Linux, dùng `Ctrl` thay cho `⌘` và `Alt` thay cho `⌥`. Trong ứng dụng, bấm `?` để xem mọi phím tắt.

Các hình dùng thư mẫu có sẵn trong ứng dụng, không phải thư của người thật. Một số thư mẫu viết bằng tiếng Anh.

<!-- hitechcloud:keep -->
HiTechCloud Mail là phiên bản sửa đổi của dự án mã nguồn mở [Nimbra](https://github.com/nimbra-mail/desktop), theo giấy phép GNU GPL v3.0 trở lên. Các tác giả của Nimbra không phát hành và không hỗ trợ bản này.
<!-- /hitechcloud:keep -->

## Cài đặt

Tải tệp cài ở [trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest). Trong bảng, `<bản>` là số phiên bản và `<kiến trúc>` là loại bộ xử lý của máy.

| Hệ điều hành | Yêu cầu | Tệp |
| --- | --- | --- |
| Mac chip Apple | macOS 12 trở lên | `HiTechCloudMail.dmg` |
| Mac chip Intel | macOS 12 trở lên | `HiTechCloudMail-Intel.dmg` |
| Windows | Windows 10 hoặc 11, 64 bit | `HiTechCloudMail-Setup-<bản>.exe` |
| Windows, bản mang theo | Windows 10 hoặc 11, 64 bit | `HiTechCloudMail-Portable-<bản>.zip` |
| Ubuntu, Debian | Ubuntu 24.04 trở lên | `hitechcloud_mail_<bản>_<kiến trúc>.deb` |
| Fedora, openSUSE | Fedora 40 trở lên, openSUSE Tumbleweed | `hitechcloud-mail-<bản>-1.<kiến trúc>.rpm` |
| Linux khác | glibc 2.35 trở lên cho AppImage, 2.39 cho tarball | Tệp AppImage hoặc tarball |

### Trên Mac

1. Mở tệp `.dmg` rồi kéo HiTechCloud Mail vào thư mục Applications.
2. Mở ứng dụng. Bản này chưa qua khâu kiểm duyệt của Apple nên macOS có thể chặn lần mở đầu tiên.
3. Nếu bị chặn, mở System Settings, vào Privacy & Security và cho phép mở ứng dụng.

Bạn cũng có thể cài bằng Homebrew:

```sh
brew install --cask hitechcloudvn/tap/hitechcloud-mail
```

### Trên Windows

1. Chạy tệp `HiTechCloudMail-Setup-<bản>.exe`. Không cần quyền quản trị, vì ứng dụng chỉ cài cho người dùng hiện tại.
2. Nếu Windows báo nhà phát hành không xác định, chọn **More info** rồi **Run anyway**.
3. Mở HiTechCloud Mail từ menu Start.

Bản mang theo chạy từ một thư mục và giữ dữ liệu trong hai thư mục con `Data` và `Cache`. Khoá giải mã nằm ở Trình quản lý thông tin xác thực của Windows, nên chép thư mục sang máy khác thì không đọc được thư đã lưu.

### Trên Linux

```sh
# Ubuntu, Debian
sudo apt install ./hitechcloud_mail_<bản>_<kiến trúc>.deb

# Fedora
sudo dnf install ./hitechcloud-mail-<bản>-1.<kiến trúc>.rpm
```

Với openSUSE, dùng `zypper install`. Với AppImage, chạy `chmod +x` cho tệp rồi mở. Với tarball, giải nén rồi chạy `./install.sh`; ứng dụng được cài vào `~/.local` và không cần quyền root.

### Kiểm tra tệp đã tải

Mỗi bản phát hành có tệp `SHA256SUMS.txt` ghi mã kiểm của từng tệp. Nếu có công cụ `gh` của GitHub, bạn kiểm tra được tệp có đúng do kho mã này dựng ra không:

```sh
gh attestation verify <tệp> --repo hitechcloudvn/hitechcloud-mail-desktop
```

### Cập nhật và gỡ cài đặt

Từ bản 1.1.0, số phiên bản không còn đuôi `-hitechcloud.N`. Người quản trị cài cho nhiều máy thì xem [Triển khai](TRIEN-KHAI.md).

Ứng dụng chưa tự cập nhật. Tải bản mới rồi cài đè lên bản cũ; thư và cài đặt được giữ nguyên. Nếu đã cài bằng Homebrew, chạy `brew upgrade`.

Trên Windows, gỡ ứng dụng không xoá thư đã lưu. Muốn xoá hết dữ liệu, hãy đăng xuất các tài khoản trong ứng dụng trước khi gỡ.

## Thêm tài khoản

![Màn hình chào với ba lựa chọn: Google, Outlook và địa chỉ khác](../../.github/assets/screens/vi-welcome-light.png)

Lần đầu mở, ứng dụng hiện màn hình chào để chọn loại tài khoản. Về sau, vào **Cài đặt › Tài khoản › Thêm tài khoản**.

### Gmail bằng mật khẩu ứng dụng

Mật khẩu ứng dụng là mật khẩu riêng do Google tạo cho một ứng dụng, khác với mật khẩu Google của bạn.

1. Bật xác minh hai bước trong tài khoản Google.
2. Tạo mật khẩu ứng dụng tại [myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords).
3. Trong HiTechCloud Mail, chọn **Địa chỉ khác**, nhập địa chỉ Gmail và dán mật khẩu ứng dụng.

Một số tài khoản không tạo được mật khẩu ứng dụng: tài khoản cơ quan bị quản trị viên tắt tính năng này, tài khoản bật Bảo vệ nâng cao, và tài khoản chỉ dùng khoá bảo mật.

### iCloud, Yahoo, AOL và tên miền riêng

1. Chọn **Địa chỉ khác**.
2. Nhập địa chỉ và mật khẩu. iCloud, Yahoo và AOL cần mật khẩu ứng dụng tạo ở trang của nhà cung cấp.
3. Ứng dụng tự tìm máy chủ từ địa chỉ. Nếu không tìm được, hãy nhập máy chủ IMAP và SMTP do nơi cung cấp hộp thư đưa cho bạn.

IMAP là giao thức đọc thư trên máy chủ. SMTP là giao thức gửi thư.

### Fastmail và máy chủ JMAP

JMAP là giao thức mới hơn, gộp cả đọc và gửi thư. Nhập địa chỉ rồi dùng mã API hoặc mật khẩu của tài khoản.

### Google và Outlook qua HiTechCloud ID

Thẻ **Google** và **Outlook** đăng nhập qua HiTechCloud ID. Cách này chỉ chạy khi HiTechCloud đã bật ở máy chủ, và Google cần xác minh HiTechCloud trước. Nếu chưa bật, ứng dụng sẽ báo. Với Gmail, bạn dùng mật khẩu ứng dụng. Với tài khoản Microsoft, bạn cần chờ tính năng này, hoặc tự đăng ký ứng dụng với Microsoft theo [hướng dẫn tiếng Anh](../accounts.md).

### Nhiều tài khoản

- **Tất cả hộp thư đến** gộp thư đến của mọi tài khoản.
- `⌘1` mở tất cả hộp thư đến, `⌘2` trở đi mở từng tài khoản.
- Trong **Cài đặt › Tài khoản**, công tắc cạnh mỗi tài khoản cho phép tạm ngừng dùng mà không cần đăng xuất.
- **Vai trò của các hộp thư** cho phép chọn thư mục nào là Đã gửi, Thư nháp, Lưu trữ, Thư rác và Thùng rác.
- Hộp thư được chia sẻ trên máy chủ JMAP hoặc IMAP hiện ở mục **Dùng chung**. Hộp thư này không nằm trong tìm kiếm và thông báo.

## Màn hình chính

![Màn hình chính ở nền tối](../../.github/assets/screens/vi-inbox-dark.png)

Màn hình chính có ba phần:

1. **Thanh bên** ở bên trái: tài khoản, hộp thư, nhãn hoặc thư mục. `⌘B` để ẩn hoặc hiện.
2. **Danh sách** ở giữa: các cuộc trò chuyện, mới nhất ở trên. `⇧⌘B` để ẩn hoặc hiện.
3. **Khung đọc** ở bên phải: cuộc trò chuyện đang mở.

Bấm chuột phải vào bất kỳ mục nào để xem các thao tác dùng được. Kéo mép danh sách để đổi độ rộng.

### Thu thanh bên còn biểu tượng

Kéo mép phải của thanh bên vào trong cho tới khi chữ biến mất, hoặc bấm `⌥⌘B` (`Ctrl+Alt+B` trên Windows và Linux). Mỗi mục còn một biểu tượng, số thư chưa đọc nằm cạnh biểu tượng; trỏ chuột để xem tên. Nhãn và thư mục có thêm chữ cái đầu.

Để hiện lại tên, kéo mép ra, bấm đúp vào mép, hoặc bấm nút ở đầu thanh bên. Ứng dụng nhớ lựa chọn này cho lần mở sau.

### Ẩn bớt nhãn và thư mục

Bấm chuột phải vào một nhãn, thẻ hoặc thư mục ở thanh bên để ẩn. Mục đã ẩn vẫn còn trên máy chủ. Dòng **… mục đang ẩn** ở cuối phần đó cho phép hiện lại.

### Bảng lệnh

![Bảng lệnh](../../.github/assets/screens/vi-palette-dark.png)

Bấm `⌘K`, gõ tên việc cần làm rồi bấm Enter. Bảng lệnh cũng mở được hộp thư và nhãn theo tên. Dùng cách này khi bạn không nhớ phím.

## Đọc thư

- `J` và `K` chuyển xuống và lên trong danh sách.
- Mỗi thư trong cuộc trò chuyện gập lại một dòng. Bấm vào dòng để mở.
- `⇧V` chuyển giữa định dạng gốc và chế độ đọc. Chế độ đọc bỏ kiểu trình bày của thư và chỉ tải ảnh khi bạn chọn.
- `⌘+` và `⌘−` đổi cỡ chữ của thư.
- `O` mở cuộc trò chuyện trong cửa sổ riêng.
- `⌘P` in cuộc trò chuyện.
- `⌘[` và `⌘]`, hoặc nút bên của chuột, quay lại và tiến tới các cuộc trò chuyện đã mở.

- `⌥⌘F` tìm chữ trong cuộc trò chuyện đang mở.
- **Cài đặt › Giao diện › Khung đọc** đặt khung đọc bên phải, **Bên dưới danh sách**, hoặc bỏ hẳn khung đọc.

### Đọc nhiều cuộc trò chuyện trong thẻ

Giữ một cuộc trò chuyện trong thẻ để quay lại sau khi đọc thư khác.

1. Bấm chuột giữa, `⌥`-bấm, hoặc bấm `⇧O` trên một cuộc trò chuyện. Cũng có thể bấm chuột phải rồi chọn **Mở trong thẻ mới**.
2. Thẻ nằm ở trên khung đọc. Thư trong thẻ vẫn là chưa đọc cho đến khi bạn mở thẻ.
3. `⇧⌘]` và `⇧⌘[` chuyển thẻ. `⌘W`, nút × hoặc bấm chuột giữa đóng thẻ.

Thẻ đóng lại khi bạn đánh dấu xong hoặc xoá thư trong đó. Thẻ không được giữ sau khi thoát ứng dụng.

### Ảnh từ xa

Ảnh nằm trên máy chủ của người gửi có thể cho họ biết bạn đã mở thư. Theo mặc định ứng dụng tải các ảnh này. Muốn chặn, tắt **Cài đặt › Đọc thư › Tải ảnh từ xa**; khi cần, bấm tải ảnh ở từng thư. Thư trong Thư rác và Thùng rác luôn chờ bạn đồng ý.

### Tệp đính kèm

- Bấm vào tệp để xem trước, hoặc dùng nút lưu.
- Khi thư có từ hai tệp, trỏ vào một tệp và đánh dấu vào ô. Giữ `⇧` rồi bấm để chọn cả đoạn.
- Kéo các tệp đã chọn ra thư mục, hoặc bấm nút lưu để lưu đúng những tệp đó. Kéo ra ngoài dùng được trên Mac, Windows và Linux chạy Wayland.
- Mục **Tệp** ở thanh bên liệt kê các tệp trong thư đã lưu trên máy, lọc theo loại, người gửi và tên.

### Mã xác minh và lời mời

Khi thư có mã xác minh, ứng dụng hiện nút sao chép mã. Thư mời họp có tệp lịch hiện thẻ gồm tên cuộc họp, thời gian, địa điểm và đường dẫn tham gia.

## Sắp xếp thư

| Phím | Việc |
| --- | --- |
| `E` | Đánh dấu xong, chuyển thư ra khỏi hộp thư đến |
| `H` | Tạm ẩn |
| `V` | Chuyển đến thư mục hoặc nhãn khác |
| `L` | Gắn nhãn |
| `S` | Gắn hoặc bỏ sao |
| `U` | Đánh dấu chưa đọc hoặc đã đọc |
| `N` | Ghi chú |
| `X` | Chọn cuộc trò chuyện, để xử lý nhiều cuộc trò chuyện cùng lúc |
| `⌫` | Chuyển vào thùng rác |
| `!` | Báo cáo thư rác |
| `Z` | Hoàn tác |

Khi hộp thư đến không còn thư, ứng dụng hiện màn hình hộp thư trống.

![Màn hình hộp thư trống](../../.github/assets/screens/vi-zero-light.png)

### Nhóm hộp thư đến

Nhóm hộp thư đến tách thư thành **Cá nhân**, **Thông báo** và **Bản tin**, hoặc **Quan trọng** và **Khác**. Bật ở trang của từng tài khoản trong **Cài đặt › Tài khoản**.

Nếu một người gửi bị xếp sai, bấm chuột phải vào cuộc trò chuyện, chọn **Luôn hiện trong…** rồi chọn nhóm. Chọn **Tự động** để trở lại như cũ.

### Nhóm thư theo người gửi

Bật **Cài đặt › Giao diện › Nhóm thư theo người gửi** để thư của cùng một người gửi nằm trên một dòng. Mở dòng đó để xem từng cuộc trò chuyện, hoặc bấm chuột phải để xử lý cả nhóm.

### Bộ lọc

Bộ lọc xử lý thư mới ngay khi đến: đánh dấu xong, đánh dấu đã đọc, gắn sao, gắn nhãn, chuyển hoặc xoá.

1. Vào **Cài đặt › Bộ lọc** và chọn **Bộ lọc mới**. Hoặc mở menu ⋯ của một thư và chọn **Lọc thư tương tự**.
2. Nhập điều kiện, ví dụ `from:hoadon@example.com`.
3. Chọn việc cần làm rồi lưu.

Bộ lọc chạy trên máy của bạn. Thư đến khi ứng dụng đang đóng được xử lý ở lần mở sau.

### Hộp thư thông minh

Hộp thư thông minh giữ một tìm kiếm ở thanh bên dưới tên do bạn đặt. Thư vẫn nằm ở chỗ cũ.

1. Bấm `+` cạnh mục hộp thư ở thanh bên rồi chọn **Hộp thư thông minh mới**.
2. Đặt tên và chọn điều kiện: người gửi, người nhận, tiêu đề, ngày, tệp đính kèm. Chọn khớp tất cả hoặc khớp bất kỳ.
3. Sửa hoặc xoá bằng chuột phải, hoặc ở **Cài đặt › Hộp thư thông minh**.

### Trả lời sau

1. Bấm `⇧R` trên những thư cần trả lời. Thư vẫn nằm trong hộp thư đến và máy chủ thư không biết việc này.
2. Mở **Trả lời sau** ở đầu thanh bên.
3. Chọn **Trả lời lần lượt**. Gửi xong một thư, ứng dụng mở thư kế tiếp. **Bỏ qua** giữ lại thư nháp, **Dừng** kết thúc lượt.

### Chuyển thư sang tài khoản khác

Bấm `V`. Danh sách có thư mục của các tài khoản khác trong cùng không gian. Ứng dụng chép từng thư sang trước, rồi mới đưa bản gốc vào Thùng rác. Bấm `Tab` trong danh sách đó để chép thay vì chuyển.

Từ bản 1.1.0, thư tìm thấy bằng tìm kiếm cũng rời khỏi chỗ cũ khi bạn chuyển đi, thay vì chỉ được gắn thêm nhãn.

### Thao tác nhanh

Thao tác nhanh làm nhiều bước bằng một phím, ví dụ đánh dấu đã đọc, gắn nhãn rồi chuyển. Tạo ở **Cài đặt › Phím tắt › Thao tác nhanh**. Bước **Lưu tệp đính kèm vào** lưu tệp của cuộc trò chuyện vào một thư mục trước khi chuyển thư đi. Có thể chỉ lưu một loại tệp, hoặc chỉ tệp của thư mới nhất.

### Quy tắc màu và ghi chú

- Quy tắc màu tô nền các dòng thư theo người gửi, tên miền hoặc tiêu đề. Quản lý ở **Cài đặt › Giao diện**.
- Ghi chú (`N`) là lời nhắn cho riêng bạn trên một cuộc trò chuyện. Ghi chú được mã hoá, chỉ nằm trên máy này và không gửi lên máy chủ thư.

### Đăng ký nhận thư

![Trang đăng ký nhận thư](../../.github/assets/screens/vi-subscriptions-light.png)

Trang **Đăng ký nhận thư** liệt kê các bản tin bạn nhận trong 12 tháng gần đây, có nhóm riêng cho bản tin chưa từng mở. Đánh dấu những người gửi không cần nữa rồi chọn huỷ đăng ký. Nơi gửi nào không cho huỷ bằng một lần bấm sẽ nằm ở mục **Cần tự hoàn tất**.

### Người gác cổng và chặn người gửi

**Người gác cổng** giữ thư đầu tiên của người bạn không quen ở một mục riêng, không thông báo, cho đến khi bạn chấp nhận hoặc chặn. Bật cho từng tài khoản ở **Cài đặt › Quyền riêng tư và bảo mật**.

Để chặn một người gửi, mở menu ⋯ của thư và chọn **Chặn**.

## Tạm ẩn và lời nhắc

**Tạm ẩn** đưa thư ra khỏi hộp thư đến và đưa thư trở lại vào giờ bạn chọn.

1. Bấm `H`.
2. Chọn một mốc có sẵn như **Sáng mai**, **Cuối tuần này**, **Tuần sau**. Hoặc gõ thời gian: `7d` là 7 ngày, `2w` là 2 tuần, `16:30` là giờ trong ngày.
3. Muốn thư chỉ quay lại nếu không có ai trả lời, bật **Chỉ khi không ai trả lời**.

Thư đang tạm ẩn nằm ở mục **Đã tạm ẩn**. Thư chờ trả lời nằm ở mục **Lời nhắc**.

## Tìm kiếm

![Tìm kiếm người và thư](../../.github/assets/screens/vi-search-dark.png)

Bấm `/` rồi gõ. Kết quả từ thư trên máy hiện ngay, kết quả từ máy chủ hiện sau. Bấm `⌥T` để tìm cả trong Thùng rác và Thư rác.

| Gõ | Tìm |
| --- | --- |
| `from:lan@example.com` | Thư từ địa chỉ này |
| `to:` và `with:` | Thư gửi đến một người; mọi thư trao đổi với một người |
| `subject:báo giá` | Tiêu đề có từ này |
| `is:unread` | Thư chưa đọc |
| `has:attachment` | Thư có tệp đính kèm |
| `newer_than:7d` | Thư trong 7 ngày gần đây |
| `larger:5M` | Thư lớn hơn 5 MB |

Các điều kiện ghép được với nhau, ví dụ `from:lan@example.com has:attachment newer_than:30d`.

## Soạn và gửi thư

![Cửa sổ soạn thư](../../.github/assets/screens/vi-compose-light.png)

| Phím | Việc |
| --- | --- |
| `C` | Thư mới |
| `R` / `A` | Trả lời / trả lời tất cả |
| `F` | Chuyển tiếp |
| `⌘↵` | Gửi |
| `⇧⌘↵` | Gửi sau |
| `⇧⌘A` | Đính kèm tệp |
| `⌥T` | Hiện Cc và Bcc |

- Thư nháp tự lưu.
- Kéo tệp vào cửa sổ để đính kèm. Tổng dung lượng tối đa 25 MB.
- Bảng dán từ trang web hoặc bảng tính vẫn giữ dạng bảng.

### Hoàn tác gửi

Sau khi bấm **Gửi**, bạn có 6 giây để bấm **Hoàn tác** hoặc `⌘Z`. Đổi thời gian này thành 10, 20 hoặc 30 giây, hoặc tắt, ở **Cài đặt › Soạn thư › Hoàn tác gửi**.

### Gửi sau

Chọn **Gửi sau** rồi chọn thời điểm. Thư nằm ở mục **Đã hẹn gửi**. Máy của bạn là nơi gửi thư, nên ứng dụng phải đang mở khi đến giờ. Nếu không, thư được gửi khi bạn mở lại ứng dụng.

### Chữ ký, mẫu thư và địa chỉ gửi khác

- **Chữ ký**: tạo và chọn chữ ký mặc định ở **Cài đặt › Soạn thư**. Có thể đặt chữ ký theo từng địa chỉ.
- **Mẫu thư**: lưu nội dung hay dùng ở **Cài đặt › Soạn thư**, rồi chèn khi soạn. Mẫu thư điền được tên và ngày, ví dụ `{{to_first_name}}`, và điền sẵn người nhận. Khi đọc thư, bấm `T` rồi số của mẫu để trả lời.
- **Mức quan trọng cao**: đánh dấu thư gửi đi là quan trọng. Thư đến có dấu này hiện dấu “!” màu đỏ.
- **Địa chỉ gửi khác**: thêm ở **Cài đặt › Soạn thư**, khi máy chủ thư cho phép gửi bằng địa chỉ đó.

### Ký số và mã hoá

Ký số giúp người nhận biết thư do bạn gửi và không bị sửa. Mã hoá giúp chỉ người nhận đọc được thư. HiTechCloud Mail dùng được hai chuẩn S/MIME và OpenPGP.

1. Thêm chứng chỉ S/MIME hoặc khoá OpenPGP ở trang của tài khoản trong **Cài đặt › Tài khoản**.
2. Khi soạn thư, bấm nút ổ khoá rồi chọn ký số hoặc mã hoá.
3. Muốn mã hoá, bạn cần có chứng chỉ hoặc khoá của người nhận.

## Kiểm tra người gửi

- **Dấu cạnh tên người gửi** nghĩa là chứng chỉ của thương hiệu (VMC) xác nhận logo thuộc về họ, và thư qua được kiểm tra DMARC. DMARC là cách tên miền cho biết thư nào đúng do mình gửi.
- **Đã ký số** nghĩa là chữ ký hợp lệ. Mở chi tiết thư để xem người ký.
- **Cảnh báo lừa đảo** hiện khi thư có dấu hiệu giả mạo. Bạn có thể chuyển thư vào thư rác hoặc tin người gửi. Việc kiểm tra chạy trên máy, không gửi nội dung thư đi đâu.

Thư không có dấu xác minh chưa hẳn là thư giả, vì nhiều nơi gửi không có loại chứng chỉ này.

## Không gian

Không gian là một nhóm tài khoản có thanh bên, hộp thư chung và tìm kiếm riêng. Ví dụ bạn tạo một không gian cho công việc và một cho cá nhân.

1. Bấm dấu `+` ở cuối thanh bên và chọn **Không gian mới**.
2. Đặt tên và chọn các tài khoản.
3. Chuyển không gian bằng `⌃⇥`, hoặc `⌃1` đến `⌃9` trên Mac, `Alt+1` đến `Alt+9` trên Windows và Linux.

## Trợ giúp viết

Trợ giúp viết dùng một mô hình ngôn ngữ do bạn chọn để soạn, sửa và tóm tắt. Tính năng này tắt cho đến khi bạn bật ở **Cài đặt › AI**.

| Lựa chọn | Nội dung thư đi đâu |
| --- | --- |
| Mô hình trên máy: Ollama, LM Studio, llama.cpp, Jan, Foundry Local | Không rời máy |
| Khoá API của bạn: Anthropic, OpenAI, Gemini hoặc dịch vụ tương thích | Tới nhà cung cấp đó |
| Chương trình đã cài: Claude Code, Codex, Antigravity | Tới nhà cung cấp của chương trình đó |

Khi soạn thư, bấm `⌘J` rồi chọn việc: viết, viết hay hơn, sửa ngữ pháp, rút ngắn, viết dài hơn, đổi giọng văn hoặc dịch. Các chỗ thay đổi được đánh dấu ngay trong thư để bạn chấp nhận hoặc bỏ từng chỗ. Định dạng, liên kết và ảnh được giữ lại.

Khi đọc thư, `⌘J` tóm tắt cuộc trò chuyện, `⌥⌘J` mở bảng hỏi về thư của bạn.

Ứng dụng hỏi bạn trước lần đầu gửi nội dung tới nhà cung cấp ở ngoài máy. Thư mã hoá không bao giờ được gửi cho nhà cung cấp ở ngoài máy. Kết quả có thể sai, nên hãy đọc lại trước khi gửi.

## Trợ lý MCP

![Cài đặt trợ lý MCP](../../.github/assets/screens/vi-assistants-light.png)

MCP là chuẩn để ứng dụng trợ lý dùng công cụ của ứng dụng khác. Với HiTechCloud Mail, trợ lý như Claude hoặc Cursor có thể tìm, đọc và xử lý thư trong các tài khoản bạn cho phép.

1. Mở **Cài đặt › Trợ lý MCP** và bật **Cho phép trợ lý dùng HiTechCloud Mail**.
2. Chọn mức quyền cho từng tài khoản.
3. Kết nối ứng dụng trợ lý theo hướng dẫn ngay trên màn hình đó.

| Mức | Trợ lý được làm |
| --- | --- |
| Tắt | Không thấy tài khoản này |
| Đọc | Tìm và đọc thư, tệp đính kèm |
| Phân loại | Thêm: lưu trữ, xoá, gắn sao, gắn nhãn, đánh dấu đã đọc |
| Soạn nháp | Thêm: viết thư nháp |
| Gửi | Thêm: đề nghị gửi. Bạn phải đồng ý từng thư |

Thư mà trợ lý đọc sẽ được gửi tới nhà cung cấp của trợ lý đó. **Hoạt động gần đây** ghi lại những việc trợ lý đã làm.

## REST API

REST API cho phép chương trình trên cùng máy làm việc với thư qua địa chỉ `http://127.0.0.1:47823`. Mục này nằm trong **Cài đặt › Trợ lý MCP** và tắt theo mặc định.

1. Bật **Cho phép chương trình dùng REST API**.
2. Tạo khoá và cất ở nơi an toàn. Khoá chỉ hiện một lần.
3. Chọn mức quyền cho từng tài khoản, như với trợ lý.

```sh
curl -H "Authorization: Bearer $HITECHCLOUD_MAIL_KEY" \
  http://127.0.0.1:47823/v1/accounts
```

Danh sách lệnh nằm trong tài liệu [REST API](../rest-api.md).

## Cài đặt

![Cài đặt giao diện](../../.github/assets/screens/vi-appearance-light.png)

Mở bằng `⌘,`.

| Mục | Dùng để |
| --- | --- |
| Chung | Ngôn ngữ, mở khi đăng nhập máy, chạy nền, sao lưu cài đặt |
| Tài khoản | Thêm, tắt, đăng xuất; tuỳ chọn riêng của từng tài khoản |
| Không gian | Tạo và sắp xếp không gian |
| Giao diện | Bố cục có sẵn, bộ màu, sáng tối, khung đọc, mật độ, cỡ giao diện, ảnh hồ sơ, quy tắc màu |
| Đọc thư | Ảnh từ xa, cỡ chữ, cách mở thư |
| Soạn thư | Hoàn tác gửi, chữ ký, mẫu thư |
| Thông báo | Nơi báo thư mới, các ngoại lệ, số trên biểu tượng |
| Quyền riêng tư và bảo mật | Thời gian giữ thư, Người gác cổng, DNS mã hoá |
| Bộ lọc | Danh sách bộ lọc của từng tài khoản |
| Hộp thư thông minh | Tạo, sửa, xoá hộp thư thông minh |
| AI | Trợ giúp viết |
| Trợ lý MCP | Trợ lý và REST API |
| Phím tắt | Đổi phím, chọn bộ phím giống Gmail hoặc Outlook, thao tác nhanh |
| Chẩn đoán | Báo cáo tình trạng để gửi khi cần hỗ trợ |
| Giới thiệu | Phiên bản và giấy phép |

### Sao lưu cài đặt

**Cài đặt › Chung › Sao lưu** xuất tuỳ chọn, tài khoản, chữ ký, mẫu thư, bộ lọc, ghi chú và phím tắt ra một tệp. Sau khi nhập tệp trên máy khác, bạn cần đăng nhập lại các tài khoản. Tệp có thông tin riêng, hãy cất ở nơi an toàn.

### Tệp cài đặt

**Cài đặt › Chung › Sao lưu › Tệp cài đặt** mở `preferences.json`, gồm tuỳ chọn, phím tắt và thao tác nhanh. Sửa tệp rồi quay lại ứng dụng thì thay đổi có hiệu lực. Tài khoản, chữ ký, mẫu thư và mật khẩu không nằm trong tệp này.

![Cài đặt quyền riêng tư và bảo mật](../../.github/assets/screens/vi-privacy-light.png)

### Thời gian giữ thư trên máy

Mặc định ứng dụng giữ thư của 1 năm gần nhất, tối đa khoảng 1 GB nội dung cho mỗi tài khoản. Thư cũ hơn vẫn ở trên máy chủ và tìm được khi có mạng. Đổi thành 3 tháng, 6 tháng, 2 năm, 5 năm hoặc toàn bộ thư ở **Cài đặt › Quyền riêng tư và bảo mật**.

## Dùng khi không có mạng

Bạn vẫn đọc và tìm được thư đã lưu trên máy. Các thao tác như đánh dấu xong hoặc chuyển thư được xếp hàng và gửi lên máy chủ khi có mạng lại. Thư đã bấm gửi cũng chờ và được gửi sau.

## Xử lý sự cố

| Hiện tượng | Nguyên nhân thường gặp | Cách xử lý |
| --- | --- | --- |
| Mac hoặc Windows cảnh báo khi mở lần đầu | Bản dựng chưa được Apple, Microsoft ký | Làm theo mục Cài đặt ở trên |
| Gmail từ chối mật khẩu | Đang dùng mật khẩu Google thường | Tạo mật khẩu ứng dụng |
| Thẻ Google hoặc Outlook báo chưa dùng được | HiTechCloud chưa bật đăng nhập ở máy chủ | Gmail: dùng mật khẩu ứng dụng |
| Không tìm thấy máy chủ | Tên miền không công bố cấu hình thư | Nhập máy chủ IMAP và SMTP bằng tay |
| Lần tải đầu lâu | Hộp thư lớn, hoặc máy chủ yêu cầu chậm lại | Để ứng dụng mở; việc tải chạy tiếp ở nền |
| Không thấy thư cũ | Thư cũ hơn thời gian giữ trên máy | Tìm khi có mạng, hoặc tăng thời gian giữ |
| Thư hẹn giờ gửi muộn | Ứng dụng đóng khi đến giờ | Để ứng dụng chạy nền |
| Không có thông báo | Hệ điều hành đang tắt thông báo | Kiểm tra cài đặt của hệ điều hành và mục Thông báo |
| Trên Linux, thư chỉ hiện ở chế độ đọc | Thiếu `bubblewrap` hoặc `xdg-dbus-proxy` | Cài hai gói đó rồi mở lại |
| REST API trả lỗi 401 | Thiếu khoá hoặc sai khoá | Tạo khoá mới trong Cài đặt |
| REST API trả lỗi 403 | Tài khoản chưa cho phép mức quyền đó | Đổi mức quyền của tài khoản |

### Lấy báo cáo chẩn đoán

1. Mở **Cài đặt › Chẩn đoán**.
2. Đọc báo cáo. Địa chỉ và mật khẩu đã được ẩn, và báo cáo không có thư của bạn.
3. Chọn **Sao chép**, rồi dán vào yêu cầu hỗ trợ tại [support.hitechcloud.vn](https://support.hitechcloud.vn).

## Hỏi đáp

**HiTechCloud có đọc được thư của tôi không?**
Ứng dụng kết nối thẳng tới máy chủ thư của bạn. Thư không đi qua máy chủ của HiTechCloud. Nếu đăng nhập qua HiTechCloud ID, dịch vụ này giữ phiên đăng nhập với Google hoặc Microsoft và biết bạn đã kết nối hộp thư nào.

**Ứng dụng có gửi số liệu sử dụng không?**
Bản phát hành của HiTechCloud không gửi. Mã nguồn có phần đếm lượt mở, nhưng phần này chỉ chạy khi bản dựng được cấp khoá, và bản của HiTechCloud không có khoá.

**Ứng dụng có tốn phí không?**
Mã nguồn và bản phát hành được công bố trên GitHub theo giấy phép GPL v3.0 trở lên. Dịch vụ hộp thư hoặc dịch vụ mô hình ngôn ngữ bạn kết nối có thể thu phí riêng.

**Tôi mất máy thì sao?**
Thư trên máy được mã hoá, khoá nằm trong kho khoá của hệ điều hành. Bạn nên thu hồi mật khẩu ứng dụng ở nhà cung cấp thư. Thư trên máy chủ không bị ảnh hưởng.

**Có dùng được với POP3 hoặc Exchange không?**
Không có POP3. Exchange qua EWS hoặc ActiveSync cũng chưa có. Nếu máy chủ Exchange bật IMAP và SMTP, bạn có thể thử thêm bằng **Địa chỉ khác**.

**Xoá ứng dụng có mất thư không?**
Thư trên máy chủ vẫn còn. Những thứ chỉ nằm trên máy, như ghi chú và thư đang chờ gửi, có thể mất khi bạn đăng xuất hoặc xoá dữ liệu.

**Có bản cho điện thoại không?**
Có dự án riêng cho Android, iPhone, iPad và HarmonyOS. Xem [Giới thiệu](GIOI-THIEU.md).

## Cần giúp

- Hỗ trợ: [support.hitechcloud.vn](https://support.hitechcloud.vn)
- Báo lỗi: [github.com/hitechcloudvn/hitechcloud-mail-desktop/issues](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/issues)
- Lỗi bảo mật: báo riêng theo [SECURITY.md](../../SECURITY.md), không đăng công khai
