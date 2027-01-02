# Tài liệu kỹ thuật HiTechCloud Mail

Tài liệu dành cho lập trình viên và người vận hành bản Mac, Windows và Linux. Nội dung ứng với phiên bản 1.1.0, đọc từ mã nguồn của kho này.

## Tổng quan kỹ thuật

| Mục | Giá trị |
| --- | --- |
| Ngôn ngữ | Rust, edition 2024, cần Rust 1.100 trở lên |
| Giao diện | GPUI 0.3.0 (thư viện vẽ giao diện bằng GPU), có bản vá riêng |
| Lõi thư | `hitechcloud-mail-core`, thẻ `v0.1.149-hitechcloud.1` |
| Hiện thư HTML | WKWebView (Mac), WebView2 (Windows), WPE WebKit (Linux) |
| Mạng | rustls cho TLS, ureq cho HTTPS, tokio cho MCP và REST API |
| Ngôn ngữ giao diện | 26, dùng định dạng Fluent |
| Kích thước mã | 392 tệp Rust trong `src/`, 355.022 dòng, tính cả kiểm thử |
| Kiểm thử | 3.316 hàm có chú thích `#[test]` trong `src/` |
| Giấy phép | GPL-3.0-or-later, kèm ngoại lệ cho kho ứng dụng |

Cách đếm:

```sh
find src -name '*.rs' | wc -l
find src -name '*.rs' | xargs wc -l | tail -1
grep -rhoE '#\[(gpui::|tokio::)?test' src | wc -l
ls locales | wc -l
```

## Nguồn gốc mã

<!-- hitechcloud:keep -->
Kho này là phiên bản sửa đổi của [Nimbra desktop](https://github.com/nimbra-mail/desktop), giữ nguyên lịch sử và giấy phép. Phiên bản 1.1.0 dựa trên Nimbra sau 0.1.94, commit 8ada724, cộng một số yêu cầu gộp còn đang mở ở đó. Các tác giả của Nimbra không phát hành và không hỗ trợ bản này.
<!-- /hitechcloud:keep -->

Phần HiTechCloud thêm hoặc đổi gồm: tên và biểu tượng, đăng nhập qua HiTechCloud ID, REST API, dấu người gửi đã xác minh theo VMC, bản dịch tiếng Việt và quy trình phát hành. Danh sách đầy đủ ở [CHANGES-HITECHCLOUD.md](../../CHANGES-HITECHCLOUD.md).

## Kiến trúc

Ứng dụng chạy trong một tiến trình chính, chia thành bốn lớp:

| Lớp | Ở đâu | Nhiệm vụ |
| --- | --- | --- |
| Giao diện | `src/sidebar.rs`, `src/list.rs`, `src/reading.rs`, `src/composer.rs`, `src/settings_*.rs` | Vẽ màn hình, nhận phím và chuột |
| Trạng thái ứng dụng | `src/app.rs`, `src/mailbox.rs`, `src/threads.rs`, `src/queue.rs`, `src/outgoing.rs` | Hộp thư đang mở, hàng đợi thao tác, thư đang gửi |
| Lõi thư | crate `hitechcloud-mail-core` | Giao thức, đọc MIME, kho mã hoá, tìm kiếm, gửi |
| Hệ điều hành | `src/webview/`, `src/notify*`, `src/integration.rs` và các tệp theo hệ điều hành | Web view, thông báo, kho khoá, liên kết `mailto:` |

Ngoài tiến trình chính còn có:

- `hitechcloud-mail-mcp`: chương trình nhỏ do ứng dụng trợ lý khởi chạy, chuyển lệnh MCP tới HiTechCloud Mail.
- Các tiến trình web của hệ điều hành để hiện thư HTML. Trên Linux, chúng chạy trong hộp cát bubblewrap.

Quy tắc chia mã theo hệ điều hành: mỗi khả năng có một module, phần gọi không cần biết đang chạy ở đâu. `cfg` chỉ nằm bên trong module. Xem [Platforms](../platforms.md).

## Bản đồ mã nguồn

| Đường dẫn | Nội dung |
| --- | --- |
| `src/main.rs` | Khai báo module, khởi động |
| `src/app.rs` | Trạng thái chính, phím, bố cục cửa sổ |
| `src/accounts.rs`, `src/add_account.rs` | Tài khoản, thêm tài khoản |
| `src/mailbox.rs`, `src/threads.rs`, `src/labels.rs` | Hộp thư, cuộc trò chuyện, nhãn |
| `src/sidebar.rs`, `src/sidebar_rail.rs` | Thanh bên, và thanh bên thu gọn còn biểu tượng |
| `src/tabs.rs` | Cuộc trò chuyện mở trong thẻ |
| `src/settings_file.rs` | Tệp cài đặt `preferences.json` |
| `src/finder.rs`, `src/palette.rs` | Tìm kiếm, bảng lệnh |
| `src/composer.rs`, `src/editor.rs`, `src/editor.html` | Soạn thư |
| `src/outgoing.rs`, `src/scheduled_box.rs` | Gửi, hoàn tác, gửi sau |
| `src/kept.rs`, `src/storage.rs` | Thư lưu trên máy, dung lượng |
| `src/queue.rs`, `src/pending.rs` | Hàng đợi thao tác khi máy chủ chưa kịp cập nhật |
| `src/screener.rs`, `src/scam_card.rs` | Người gác cổng, cảnh báo lừa đảo |
| `src/ai/` | Trợ giúp viết và các nhà cung cấp mô hình |
| `src/mcp/` | Máy chủ MCP, mức quyền, nhật ký; `rest.rs` là REST API |
| `src/webview/` | Web view bị khoá cho thư HTML, mỗi hệ điều hành một tệp |
| `src/settings_window.rs`, `src/settings_backup.rs` | Cửa sổ cài đặt, sao lưu cài đặt |
| `src/shortcuts.rs`, `src/quick_actions.rs` | Phím tắt, thao tác nhanh |
| `src/i18n.rs`, `locales/` | Đa ngôn ngữ |
| `src/diagnostics.rs`, `src/logging.rs` | Báo cáo chẩn đoán, nhật ký |
| `src/bin/hitechcloud-mail-mcp.rs` | Chương trình trung gian MCP |
| `macos/`, `windows/`, `linux/` | Tiện ích Mac, bộ cài Windows, tệp đóng gói Linux |
| `patches/`, `scripts/` | Bản vá thư viện, script dựng và phát hành |
| `tools/rebrand/` | Công cụ đổi thương hiệu sau khi gộp mã gốc |

Các tệp dài nhất là `settings_window.rs` (14.625 dòng), `composer.rs` (11.299) và `reading.rs` (11.187).

### Lõi thư

Lõi nằm ở kho [hitechcloud-mail-desktop-core](https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core), dùng chung cho cả ứng dụng điện thoại. Cargo lấy lõi theo thẻ phát hành. Các phần chính:

| Phần | Nhiệm vụ |
| --- | --- |
| `gmail.rs`, `graph.rs`, `imap_mail`, `jmap` | Kết nối từng loại máy chủ |
| `discover.rs` | Tìm máy chủ từ địa chỉ thư |
| `mailstore` | Cơ sở dữ liệu thư đã mã hoá |
| `store.rs`, `secret_store.rs` | Bản ghi mã hoá và kho khoá |
| `mime`, `sending.rs`, `smtp.rs`, `outbox.rs` | Đọc thư, tạo thư và gửi |
| `smime`, `openpgp` | Ký số và mã hoá |
| `bimi`, `scam` | Logo người gửi, dấu hiệu lừa đảo |
| `snooze.rs`, `screener.rs`, `filters.rs`, `sorting` | Tạm ẩn, Người gác cổng, bộ lọc, chia nhóm |

## Luồng dữ liệu

### Khi có thư mới

1. Máy chủ báo có thay đổi. IMAP dùng IDLE cho tối đa 5 tài khoản, JMAP dùng kênh đẩy. Kết nối Gmail trực tiếp kiểm tra mỗi 30 giây.
2. Lõi chỉ tải phần thay đổi kể từ lần trước, nếu máy chủ hỗ trợ.
3. Thư được đọc, chia nhóm, chạy qua bộ lọc và Người gác cổng.
4. Thư được ghi vào cơ sở dữ liệu mã hoá trên máy.
5. Danh sách đang mở cập nhật và thông báo hiện ra.

### Khi bạn thao tác

1. Danh sách thay đổi ngay trên màn hình.
2. Thao tác được đưa vào hàng đợi (`src/queue.rs`) và gửi lên máy chủ theo lô.
3. `src/pending.rs` giữ thay đổi để các hộp thư khác hiển thị đúng cho đến khi máy chủ xác nhận.
4. Khi không có mạng, hàng đợi được lưu và gửi sau.
5. `Z` hoàn tác thao tác gần nhất.

### Khi gửi thư

1. Thư chờ hết thời gian hoàn tác, mặc định 6 giây.
2. Lõi tạo nội dung MIME, ký số hoặc mã hoá nếu được chọn.
3. Thư được gửi qua SMTP, Gmail API hoặc JMAP.
4. Nếu mất mạng, thư nằm trong hàng gửi và được thử lại.

## Lưu trữ trên máy

| Hệ điều hành | Dữ liệu | Nhật ký |
| --- | --- | --- |
| macOS | `~/Library/Application Support/HiTechCloud Mail` | `~/Library/Logs/HiTechCloud Mail` |
| Windows | `%APPDATA%\HiTechCloud Mail` | `%LOCALAPPDATA%\HiTechCloud Mail\Cache` |
| Linux | `~/.local/share/hitechcloud-mail` | `~/.cache/hitechcloud-mail` |

Tệp nhật ký tên là `hitechcloud-mail.log`. Bản trước đó được giữ thành `hitechcloud-mail.old.log`.

Mỗi tài khoản có hai phần lưu trữ:

- **Kho bản ghi**: hàng đợi, số đếm, cài đặt của tài khoản. Từng bản ghi được mã hoá bằng ChaCha20-Poly1305.
- **Cơ sở dữ liệu thư**: SQLite mã hoá bằng SQLCipher (AES-256), gồm danh sách, nội dung và chỉ mục tìm kiếm.

Khoá là 32 byte ngẫu nhiên cho mỗi tài khoản, nằm trong kho khoá của hệ điều hành. Khoá của cơ sở dữ liệu thư được tính ra từ khoá này và chỉ nằm trong bộ nhớ. Đăng xuất xoá cả thư mục dữ liệu lẫn khoá của tài khoản.

Mỗi cơ sở dữ liệu có một luồng ghi và vài kết nối đọc. Việc đọc không chạy trên luồng giao diện.

## Mô hình bảo mật

| Đối tượng | Biện pháp |
| --- | --- |
| Mật khẩu, phiên đăng nhập | Chỉ nằm trong kho khoá của hệ điều hành |
| Thư trên ổ đĩa | Mã hoá; tệp dữ liệu không đọc được nếu thiếu khoá |
| Đường truyền | TLS bằng rustls, luôn kiểm tra chứng chỉ |
| Thư HTML | Script của thư không chạy; chính sách CSP chặn khung, biểu mẫu, phông và script từ xa |
| Liên kết trong thư | Chỉ `http`, `https`, `mailto`; mở ở trình duyệt khi bạn bấm |
| Web view trên Linux | Chạy trong bubblewrap; nếu thiếu, ứng dụng dùng chế độ đọc riêng, không tắt hộp cát |
| Trợ lý MCP | Mức quyền theo tài khoản, nhật ký, hỏi trước khi gửi |
| REST API | Chỉ nghe ở `127.0.0.1`, cần khoá, từ chối yêu cầu từ trang web |

### Kho khoá theo hệ điều hành

- macOS: Chuỗi khoá. Khoá của kho trợ lý chỉ cấp cho HiTechCloud Mail.
- Windows: Trình quản lý thông tin xác thực. Chương trình khác chạy dưới cùng người dùng có thể đọc.
- Linux: Secret Service, ví dụ GNOME Keyring hoặc KWallet. Giới hạn giống Windows.

### Điều nằm ngoài phạm vi

SECURITY.md không tính các tình huống kẻ tấn công đã điều khiển máy hoặc tài khoản đang mở của bạn. Mã hoá trên ổ đĩa không bảo vệ trước phần mềm độc hại chạy dưới chính người dùng đó.

### Kết nối ra ngoài

Ngoài máy chủ thư, ứng dụng có thể kết nối tới:

- máy chủ ảnh của người gửi, khi tải ảnh từ xa đang bật
- tên miền của người gửi để lấy logo BIMI; Gravatar và nguồn ảnh khác nếu bạn bật
- `1.1.1.1` để tra DNS mã hoá khi tìm ảnh
- HiTechCloud ID, nếu bạn đăng nhập bằng cách này
- nhà cung cấp mô hình ngôn ngữ, nếu bạn bật trợ giúp viết với nhà cung cấp ngoài máy
- `hitechcloud.vn`, chỉ khi bạn đồng ý nhận tin

Mã nguồn có phần đếm lượt mở ứng dụng, nhưng chỉ hoạt động khi bản dựng được cấp khoá. Bản phát hành của HiTechCloud không có khoá này.

### Báo lỗi bảo mật

Báo riêng qua mục Security của kho trên GitHub, theo [SECURITY.md](../../SECURITY.md). Không đăng lỗi bảo mật thành issue công khai.

## Trợ lý MCP và REST API

Cả hai dùng chung một bộ công cụ trong `src/mcp/tools.rs` và `src/mcp/write.rs`, cùng kiểm tra quyền trong `src/mcp/access.rs`. Tài liệu liệt kê 42 công cụ MCP, cùng một số công cụ phục vụ phần xem thư trong ứng dụng trợ lý. REST API có 17 điểm truy cập và tệp mô tả `/v1/openapi.json`.

```sh
grep -cE '^\| `(GET|POST|PATCH|DELETE) /v1' docs/rest-api.md
```

| Mức | MCP | REST API |
| --- | --- | --- |
| Đọc | Liệt kê, tìm, đọc, lấy tệp đính kèm | `GET` tài khoản, hộp thư, cuộc trò chuyện, tìm kiếm, bộ lọc |
| Phân loại | Đổi trạng thái, gắn nhãn, tạm ẩn, ghi chú, bộ lọc | `POST` `threads/change` (có `spam` và `not_spam`), `threads/label`, `threads/snooze`, `messages/change` |
| Soạn nháp | Tạo, đọc, sửa, xoá thư nháp của mình | `POST`, `GET`, `PATCH`, `DELETE` ở `drafts` |
| Gửi | Đề nghị gửi | `POST drafts/{draft_id}/send` |

Lệnh gửi chờ người dùng trả lời trong ứng dụng tối đa 5 phút. Nếu thư không được gửi, REST API trả về `409`.

```sh
curl -H "Authorization: Bearer $HITECHCLOUD_MAIL_KEY" \
  "http://127.0.0.1:47823/v1/search?query=is:unread&limit=5"
```

| Mã lỗi | Ý nghĩa |
| --- | --- |
| `400` | Yêu cầu sai định dạng |
| `401` | Thiếu khoá, sai khoá, hoặc API đang tắt |
| `403` | Tài khoản không cho phép, hoặc yêu cầu đến từ trang web |
| `404` | Không có điểm truy cập hoặc đối tượng này |
| `409` | Bạn không gửi thư, hoặc thư nháp đã đổi hay đã được hẹn giờ |
| `413` | Yêu cầu quá lớn |
| `422` | Không làm được; phần `error` ghi lý do từ máy chủ thư hoặc ứng dụng |
| `429` | Quá nhiều yêu cầu cho tài khoản này, chờ một phút |

Khoá có tiền tố `htcm_`. Ứng dụng chỉ lưu mã băm SHA-256 của khoá. Chi tiết: [REST API](../rest-api.md), [Assistants](../assistants.md).

### Rủi ro khi dùng trợ lý

Nội dung thư do người khác viết và có thể chứa câu lệnh nhằm lừa trợ lý. Ứng dụng đánh dấu nội dung thư là không đáng tin, giới hạn quyền theo tài khoản và luôn hỏi trước khi gửi. Dù vậy, nên chọn mức quyền thấp nhất đủ dùng.

## Cấu hình

Người dùng thường chỉ cần cửa sổ Cài đặt. Các tệp và biến môi trường sau dành cho lập trình viên.

### Ứng dụng đăng nhập riêng

Để dùng ứng dụng OAuth của riêng bạn với Google hoặc Microsoft, tạo tệp `~/.config/hitechcloud-mail/oauth.env` với quyền `600`:

```sh
HITECHCLOUD_MAIL_GOOGLE_CLIENT_ID=...
HITECHCLOUD_MAIL_GOOGLE_CLIENT_SECRET=...
HITECHCLOUD_MAIL_MICROSOFT_CLIENT_ID=...
```

Không đưa tệp này vào kho mã. Cách đăng ký ở [Connecting your mail](../accounts.md).

### Biến môi trường

| Biến | Tác dụng |
| --- | --- |
| `HITECHCLOUD_MAIL_DEMO=1` | Mở với thư mẫu, không dùng tài khoản thật |
| `HITECHCLOUD_MAIL_SCREEN` | Mở thẳng một màn hình để chụp ảnh |
| `HITECHCLOUD_MAIL_THEME` | Chọn sáng hoặc tối khi chụp ảnh |
| `HITECHCLOUD_MAIL_LOG` | `1`: in cảnh báo của mọi crate; `debug`: in tất cả |
| `HITECHCLOUD_MAIL_X11=1` | Chạy trên X11 thay vì Wayland |
| `HITECHCLOUD_MAIL_HOME` | Thư mục dữ liệu cho bản mang theo trên Windows |
| `HITECHCLOUD_MAIL_WPE_DIR` | Nơi có WPE WebKit khi dựng trên Linux |

## Dựng từ mã nguồn

Bước chung cho mọi hệ điều hành:

```sh
git clone https://github.com/hitechcloudvn/hitechcloud-mail-desktop
cd hitechcloud-mail-desktop
scripts/gpui-patch.sh sync
```

Lệnh cuối tải GPUI đúng phiên bản và áp dụng `patches/gpui.patch` vào `third_party/gpui`. Thiếu bước này thì không dựng được.

### macOS

Máy phát triển cần Xcode 26.

```sh
cargo run
scripts/bundle-macos.sh
```

`cargo run` đủ để thử giao diện. Thông báo và tiện ích cần gói ứng dụng do `bundle-macos.sh` tạo ra.

### Windows

Cần Visual Studio Build Tools (MSVC), Strawberry Perl và NASM.

```sh
cargo build --release --features vendored-openssl
```

### Linux

Cài các gói phát triển được liệt kê ở [Platforms](../platforms.md), rồi:

```sh
wpe="$(scripts/wpe-fetch.sh)"
PKG_CONFIG_PATH="$wpe/lib/pkgconfig" LD_LIBRARY_PATH="$wpe/lib" cargo run
```

`wpe-fetch.sh` tải bản WPE WebKit dựng sẵn và kiểm tra bằng mã SHA-256 trong `linux/wpe.lock`. Bản dựng thiếu WPE vẫn chạy, nhưng thư chỉ hiện ở chế độ đọc riêng của ứng dụng.

### Sửa cả lõi thư

Đặt kho lõi ở thư mục `../core` rồi chạy:

```sh
scripts/local-core.sh on
scripts/local-core.sh status
scripts/local-core.sh off
```

Chạy `off` trước khi commit.

## Kiểm thử

| Lệnh | Việc |
| --- | --- |
| `cargo fmt --check` | Kiểm tra định dạng mã |
| `cargo clippy --all-targets` | Tìm lỗi thường gặp |
| `cargo test` | Chạy toàn bộ kiểm thử, gồm các luồng người dùng bằng tiếng Anh |
| `scripts/flows.sh` | Chạy luồng người dùng ở mọi ngôn ngữ và so ảnh |
| `scripts/flows.sh fit` | Tìm chữ bị cắt hoặc đè lên nhau |
| `scripts/coverage.sh` | Đo độ phủ |
| `scripts/i18n-coverage.py` | Đo tỷ lệ dịch |

Kiểm thử dùng thư mẫu, máy chủ thư giả trong bộ nhớ và kho khoá trong bộ nhớ, nên không đụng tới tài khoản thật. Tài liệu kiểm thử ghi khoảng 3.200 luồng và 31.200 ảnh khi chạy đủ ngôn ngữ.

Kiểm thử với máy chủ IMAP và SMTP thật nằm ở kho lõi. Các luồng so ảnh không thấy nội dung trong web view.

## CI và phát hành

CI là các bước máy chủ GitHub tự chạy khi có thay đổi. Kho có 9 tệp trong `.github/workflows/`:

| Tệp | Việc |
| --- | --- |
| `ci.yml` | Kiểm tra trên macOS khi đẩy vào `main` |
| `linux.yml` | Kiểm tra trên Linux; khi có thẻ thì đóng gói deb, rpm, AppImage, tarball |
| `windows.yml` | Kiểm tra trên Windows; khi có thẻ thì tạo bộ cài và bản mang theo |
| `macos.yml` | Khi có thẻ thì dựng hai bản dmg và tạo bản phát hành |
| `store.yml` | Dựng gói Microsoft Store, cài thử trên Windows; khi có thẻ thì thêm vào bản phát hành |
| `wpe.yml` | Dựng WPE WebKit, chạy bằng tay |
| `pr-title.yml` | Kiểm tra tiêu đề yêu cầu gộp theo Conventional Commits |
| `vouch-gate.yml`, `vouch-manage.yml` | Quản lý ai được chạy CI tự động |

### Đánh số phiên bản

Từ 1.1.0, HiTechCloud Mail có số phiên bản riêng dạng `X.Y.Z`, thẻ là `vX.Y.Z`. Số này không còn đi theo số của dự án gốc. `Cargo.toml`, thẻ và tên tệp phát hành ghi cùng một số. Các bản trước đó có dạng `0.1.91-hitechcloud.5`.

Microsoft Store cần bốn số, số cuối là 0 và bản sau phải cao hơn bản trước. `windows/store/version.ps1` tính số này: `1.1.0` thành `2.1.0.0`, `1.1.1` thành `2.1.100.0`. `windows/store/version-tests.ps1` kiểm tra công thức, chạy được bằng PowerShell trên mọi hệ điều hành.

### Các bước phát hành

1. Cập nhật phiên bản trong `Cargo.toml`, `Cargo.lock` và `linux/vn.hitechcloud.mail.metainfo.xml`, và thêm mục mới vào `CHANGELOG.md`. Thiếu mục này thì bước tạo bản phát hành báo lỗi.
2. Chạy kiểm thử và công cụ kiểm tra thương hiệu.
3. Gộp vào `main`, tạo thẻ `vX.Y.Z`.
4. `macos.yml` tạo bản phát hành cùng ghi chú. `windows.yml` và `linux.yml` chờ rồi thêm tệp của mình; `store.yml` thêm gói cho Microsoft Store.
5. Mỗi bước cập nhật `SHA256SUMS.txt` và tạo chứng thực nguồn gốc cho tệp.
6. Cập nhật Homebrew cask với phiên bản và mã kiểm mới.

Bản Mac chỉ được ký tạm (ad hoc), chưa có Developer ID và chưa qua kiểm duyệt của Apple. Bản Windows chưa có chữ ký Authenticode. Tài liệu [Releasing](../releasing.md) còn mô tả quy trình của dự án gốc, gồm ký và tự cập nhật; những phần đó chưa áp dụng cho bản HiTechCloud.

### Gộp mã từ dự án gốc

```sh
git fetch upstream
git merge upstream/main
python3 tools/rebrand/rebrand.py desktop --icons
python3 -B tools/rebrand/rebrand.py desktop --check
```

Khi xung đột, lấy phía dự án gốc rồi để công cụ áp dụng lại thay đổi của HiTechCloud. Công cụ báo cảnh báo khi một bản vá không còn khớp; sửa ở `tools/rebrand/patches.py`.

## Vận hành và gỡ lỗi

- **Báo cáo chẩn đoán**: `Cài đặt › Chẩn đoán` cho biết phiên bản, loại tài khoản, tiến độ tải và các dòng nhật ký cuối. Địa chỉ và mật khẩu được ẩn.
- **Nhật ký**: xem bảng ở mục Lưu trữ trên máy. Nhật ký không ghi nội dung thư, mật khẩu hay mã đăng nhập.
- **Chạy từ dòng lệnh**: đặt `HITECHCLOUD_MAIL_LOG=1` để xem cảnh báo của mọi thư viện.
- **Lỗi web view trên Linux**: kiểm tra `/usr/bin/bwrap` và `/usr/bin/xdg-dbus-proxy`. Nhật ký ghi lý do khi không mở được.
- **Cơ sở dữ liệu thư hỏng**: ứng dụng xoá bản sao trên máy và tải lại từ máy chủ.
- **REST API không trả lời**: xem lý do ngay ở `Cài đặt › Trợ lý MCP`, ví dụ cổng 47823 đã có chương trình khác dùng.

## Mở rộng ứng dụng

### Thêm một tuỳ chọn

1. Khai báo tuỳ chọn theo mẫu macro `setting!` có sẵn.
2. Thêm hàng vào mục phù hợp trong cửa sổ Cài đặt.
3. Đưa tuỳ chọn vào `src/settings_backup.rs` nếu cần sao lưu.
4. Thêm chữ vào `locales/en-US/`, rồi dịch ở các ngôn ngữ khác.

### Thêm một ngôn ngữ

1. Tạo thư mục trong `locales/` với các tệp `.ftl`.
2. Khai báo trong `src/i18n.rs` và danh sách ngôn ngữ của gói Mac.
3. Chạy `scripts/i18n-coverage.py` và `scripts/flows.sh fit`.

Chuỗi chưa dịch sẽ hiện bằng tiếng Anh.

### Thêm nhà cung cấp mô hình

Dịch vụ tương thích với giao diện OpenAI không cần viết mã: chọn **Dịch vụ khác** trong Cài đặt. Với giao diện khác, thêm một tệp trong `src/ai/providers/` theo các tệp có sẵn.

### Sửa cách tải, lưu hoặc gửi thư

Sửa ở kho lõi trước, phát hành thẻ mới, rồi nâng thẻ trong `Cargo.toml` của kho này.

### Đóng góp

Đọc [CONTRIBUTING.md](../../CONTRIBUTING.md). Tiêu đề yêu cầu gộp theo Conventional Commits, ví dụ `fix: ...` hoặc `docs: ...`.

## Giới hạn kỹ thuật đã biết

- Chưa có chính sách quản trị tập trung (Group Policy, hồ sơ cấu hình MDM). Xem [Triển khai](TRIEN-KHAI.md).
- Chưa có kho gói apt hoặc dnf; người dùng tải tệp từ trang phát hành.
- Phần tự cập nhật có trong mã nhưng không hoạt động ở bản HiTechCloud, vì bản dựng không được cấp địa chỉ nguồn cập nhật.
- Kiểm thử tự động không thay cho việc thử trên máy thật với từng nhà cung cấp thư.
- Kéo tệp ra ngoài trên Linux cần Wayland.
- Danh sách thư mục dùng chung chưa hỗ trợ chuyển thư giữa hộp thư riêng và hộp thư dùng chung.

## Thuật ngữ

| Thuật ngữ | Nghĩa |
| --- | --- |
| Ad hoc | Chữ ký tạm trên Mac, không gắn với nhà phát triển đã đăng ký |
| BIMI | Chuẩn để tên miền công bố logo hiện cạnh thư |
| CSP | Chính sách cho biết một trang được tải và chạy những gì |
| DMARC, SPF, DKIM | Các cách kiểm tra thư có đúng do tên miền đó gửi không |
| Fluent | Định dạng tệp dịch giao diện |
| GPUI | Thư viện giao diện viết bằng Rust, vẽ bằng GPU |
| IMAP, SMTP | Giao thức đọc thư và gửi thư |
| IDLE | Phần của IMAP cho phép máy chủ báo ngay khi có thư mới |
| JMAP | Giao thức thư mới hơn, dùng HTTPS và JSON |
| MCP | Chuẩn để ứng dụng trợ lý dùng công cụ của ứng dụng khác |
| MIME | Định dạng nội dung và tệp đính kèm của thư |
| OAuth | Cách đăng nhập không đưa mật khẩu cho ứng dụng |
| S/MIME, OpenPGP | Hai chuẩn ký số và mã hoá thư |
| SQLCipher | SQLite có mã hoá toàn bộ tệp |
| VMC | Chứng chỉ xác nhận logo thuộc về một tổ chức |
| WPE WebKit | Bản WebKit cho thiết bị và Linux, ứng dụng dùng để hiện thư |
