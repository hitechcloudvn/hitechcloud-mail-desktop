# Accounts: signing in and out, adding and removing them, and their pictures.

accounts-convert-jmap = Chuyển sang JMAP
accounts-convert-wait = Hãy hoàn tất thư nháp và các thay đổi đang chờ trước.
accounts-convert-later = Hãy bỏ các thư đã hẹn gửi và đã tạm ẩn trước.
accounts-convert-failed = Không chuyển được. IMAP vẫn giữ nguyên.
accounts-convert-busy = Lần chuyển trước chưa hoàn tất. Hãy thử lại sau giây lát.
accounts-convert-restart = Khởi động lại HiTechCloud Mail để hoàn tất lần chuyển trước, rồi thử lại.
accounts-convert-save = Việc chuyển bị gián đoạn. Dữ liệu IMAP vẫn được giữ.
accounts-check-jmap = Kiểm tra JMAP
accounts-checking-jmap = Đang kiểm tra JMAP…
accounts-jmap-missing = Máy chủ này không hỗ trợ JMAP.
accounts-jmap-unreachable = Không kết nối được với máy chủ để kiểm tra JMAP.
accounts-jmap-found = Máy chủ này cũng hỗ trợ JMAP.
accounts-protocol = Giao thức

accounts-no-microsoft = Tài khoản này đăng nhập bằng Microsoft, nhưng { -device } này chưa được thiết lập cho việc đó (HITECHCLOUD_MAIL_MICROSOFT_CLIENT_ID).
accounts-google-not-set-up = Cần thiết lập đăng nhập Google trước khi thêm tài khoản Gmail.
accounts-sign-in-other = Hãy đăng nhập vào tài khoản kia trong trình duyệt.
# { $error } is what went wrong, as the engine or server said it.
accounts-not-added = Chưa thêm được tài khoản: { $error }
accounts-already-there = Tài khoản đó đã có trong HiTechCloud Mail.
accounts-picture-not-yet = HiTechCloud Mail chưa thể lưu ảnh cho tài khoản này. Hãy thử lại sau giây lát.
# The button of the file picker for an account’s picture.
accounts-choose = Chọn
accounts-continues-in-browser = Hãy tiếp tục trong cửa sổ chính của HiTechCloud Mail và trình duyệt.
accounts-allow-profile = Hãy cho phép truy cập hồ sơ trong trình duyệt, rồi quay lại đây.
accounts-photo-not-added = Chưa thêm được ảnh: { $error }
accounts-allow-deletion = Hãy cho phép xoá vĩnh viễn trong trình duyệt, rồi quay lại đây.
accounts-nothing-deleted = Chưa xoá gì cả: { $error }
accounts-cleared = Đã xoá thư lưu trên { -device } này. Thư sẽ được tải lại khi cần.
accounts-still-sending = Tài khoản này còn một thư đang gửi. Hãy đăng xuất lại sau giây lát.
# { $email } is the account’s address.
accounts-removed = Đã gỡ { $email }. Thư của tài khoản đã được xoá khỏi { -device } này.
# { $email } is the account’s address.
accounts-turned-off = Đã tắt { $email }. Bạn có thể bật lại trong Cài đặt › Tài khoản.
accounts-still-sending-off = Tài khoản này còn một thư đang gửi. Hãy tắt lại sau giây lát.
accounts-signed-out-other = Đã đăng xuất khỏi tài khoản đó. Thư của tài khoản đã được xoá khỏi { -device } này.
accounts-signed-out = Đã đăng xuất. Thư lưu trên { -device } này đã được xoá.
accounts-picture-not-opened = HiTechCloud Mail không mở được tệp đó. Hãy chọn ảnh khác.
accounts-picture-not-read = HiTechCloud Mail không đọc được tệp đó. Hãy chọn ảnh khác.

## Adding an account, or signing in to one again: the cards and the form.

accounts-private = Mặc định riêng tư.
accounts-add-inbox = Thêm hộp thư
accounts-add-another-inbox = Thêm hộp thư khác
accounts-another-address = Địa chỉ khác
accounts-close = Đóng
# Settings › Accounts, the page the form is on: the back link and the page’s title.
accounts-accounts = Tài khoản
accounts-add-account = Thêm tài khoản
accounts-card-google = Gmail và Google Workspace. Đăng nhập trên trang của Google.
accounts-card-google-app-password = Gmail, dùng mật khẩu ứng dụng từ Tài khoản Google của bạn.
accounts-card-microsoft = Outlook.com, Hotmail và Microsoft 365. Đăng nhập trên trang của Microsoft.
accounts-card-gmail-hitechcloud-id = Gmail qua HiTechCloud ID
accounts-card-gmail-hitechcloud-id-detail = Gmail và Google Workspace. Đăng nhập bằng HiTechCloud ID, rồi cho phép truy cập trên trang của Google. HiTechCloud Mail không lưu mật khẩu Google.
accounts-card-outlook-hitechcloud-id = Outlook qua HiTechCloud ID
accounts-card-outlook-hitechcloud-id-detail = Outlook.com, Hotmail và Microsoft 365. Đăng nhập bằng HiTechCloud ID, rồi cho phép truy cập trên trang của Microsoft.
accounts-card-other = Fastmail, iCloud, Zoho hoặc tên miền riêng của bạn. HiTechCloud Mail tự tìm máy chủ.
accounts-fastmail-title = Fastmail đăng nhập bằng token API
accounts-fastmail-body = Hãy tạo token trong phần cài đặt của Fastmail, cấp quyền Mail, và cả Email submission để HiTechCloud Mail gửi được thư. Mật khẩu của bạn chỉ Fastmail biết.
accounts-jmap-title = Máy chủ này có JMAP
accounts-jmap-body = Đăng nhập bằng mật khẩu của bạn. Nếu nhà cung cấp cho tạo mật khẩu ứng dụng hoặc khoá API, bạn cũng có thể dùng chúng.
# A JMAP server only DNS names, of another organization than the address. $asked: the
# address's domain; $name: the server. Its button is accounts-certificate-use-host.
accounts-jmap-foreign = Máy chủ JMAP được khai báo cho { $asked } là { $name }, thuộc về một tổ chức khác. Có thể ai đó đang giả danh nhà cung cấp để lấy mật khẩu của bạn. Chỉ tiếp tục với máy chủ này nếu chính nhà cung cấp đã đưa cho bạn.
accounts-make-api-token = Tạo token API
accounts-google-review-title = Google vẫn đang xét duyệt HiTechCloud Mail
accounts-google-review-body = Trong lúc chờ, hãy thêm Gmail bằng mật khẩu ứng dụng. Chỉ mất một phút và cần bật Xác minh 2 bước.
accounts-make-app-password = Tạo mật khẩu ứng dụng
accounts-make-app-specific-password = Tạo mật khẩu dành riêng cho ứng dụng
accounts-step-by-step = Hướng dẫn từng bước
# Under the form: another way to sign in to the same address.
accounts-rather-imap = Bạn muốn dùng IMAP?
accounts-use-password-instead = Dùng mật khẩu
accounts-use-imap-instead = Dùng IMAP
accounts-takes-tokens = Máy chủ này cũng nhận token API.
accounts-use-token-instead = Dùng token API
accounts-has-jmap = Máy chủ này cũng có JMAP.
accounts-use-jmap-instead = Dùng JMAP
accounts-manual-prompt = Bạn biết thông số máy chủ?
accounts-manual-setup = Thiết lập thủ công

## The form’s fields and buttons.

accounts-email = Email
accounts-password = Mật khẩu
accounts-app-password = Mật khẩu ứng dụng
accounts-api-token = Token API
accounts-user-name = Tên người dùng
accounts-jmap-server = Máy chủ JMAP
accounts-incoming = Thư đến (IMAP)
accounts-outgoing = Thư đi (SMTP)
accounts-port = Cổng
accounts-security = Bảo mật
accounts-smtp-own-login = Đăng nhập riêng cho máy chủ thư đi (SMTP)
accounts-password-hint = Mật khẩu hoặc mật khẩu ứng dụng
accounts-username-hint = Thường là địa chỉ email của bạn
# The Gmail form’s app password field.
accounts-app-password-hint = 16 chữ cái do Google cấp
accounts-token-hint = Dán token vào đây
accounts-secret-hint = Mật khẩu, mật khẩu ứng dụng hoặc khoá API
accounts-back = Quay lại
accounts-help = Trợ giúp
accounts-checking = Đang kiểm tra…
accounts-add = Thêm

## What the form says under its fields.

accounts-finish-microsoft = Hãy hoàn tất đăng nhập Microsoft trong trình duyệt…
accounts-checking-token = Đang tìm máy chủ và kiểm tra token…
accounts-checking-jmap-password = Đang tìm máy chủ và kiểm tra mật khẩu…
accounts-checking-password = Đang tìm máy chủ và kiểm tra mật khẩu…
accounts-kept-token = Được lưu trong { $os ->
        [macos] Chuỗi khoá trên máy Mac của bạn
        [windows] Trình quản lý thông tin xác thực của Windows
       *[linux] vòng khoá đăng nhập của bạn
    }. Bạn có thể thu hồi token trên Fastmail bất cứ lúc nào.
accounts-kept-jmap = Được lưu trong { $os ->
        [macos] Chuỗi khoá của bạn
        [windows] Trình quản lý thông tin xác thực của Windows
       *[linux] vòng khoá đăng nhập của bạn
    }. Nếu bật đăng nhập hai bước, bạn cần mật khẩu ứng dụng hoặc khoá API.
accounts-kept-password = Được lưu trong { $os ->
        [macos] Chuỗi khoá trên máy Mac của bạn
        [windows] Trình quản lý thông tin xác thực của Windows
       *[linux] vòng khoá đăng nhập của bạn
    }. Nếu bật đăng nhập hai bước, bạn cần mật khẩu ứng dụng.

## What went wrong while adding an account.

accounts-servers-not-found = HiTechCloud Mail không tìm thấy máy chủ của tài khoản này. Hãy kiểm tra thông tin máy chủ ở trên.
accounts-whole-address = Hãy nhập đầy đủ địa chỉ email.
accounts-paste-token = Hãy dán token API.
accounts-type-password = Hãy nhập mật khẩu của tài khoản.
accounts-smtp-login-missing = Hãy nhập tên người dùng và mật khẩu của máy chủ thư đi.
accounts-smtp-login-refused = Máy chủ thư đi (SMTP) không chấp nhận tên người dùng và mật khẩu này.
# { $provider } is a provider’s name, such as Yahoo.
accounts-oauth-missing = Tài khoản { $provider } phải đăng nhập qua trang của { $provider }. HiTechCloud Mail chưa hỗ trợ cách này.
accounts-microsoft-off = Bản xem trước này chưa bật đăng nhập bằng Microsoft.
accounts-microsoft-unreachable = Không kết nối được với máy chủ thư của Microsoft. Hãy kiểm tra kết nối mạng rồi thử lại.
accounts-no-jmap = HiTechCloud Mail không tìm thấy máy chủ JMAP cho địa chỉ này. Hãy kiểm tra lại địa chỉ, hoặc thêm bằng mật khẩu trong mục Địa chỉ khác.
accounts-jmap-not-found = HiTechCloud Mail không tìm thấy máy chủ JMAP cho địa chỉ này. Hãy nhập địa chỉ máy chủ ở trên, hoặc chuyển sang IMAP.
accounts-jmap-server-missing = Hãy nhập địa chỉ máy chủ JMAP.
accounts-jmap-server-https = Máy chủ JMAP phải dùng HTTPS.
accounts-jmap-server-invalid = Địa chỉ máy chủ JMAP không hợp lệ.
accounts-google-app-password-only = Hãy nhập mật khẩu ứng dụng từ Tài khoản Google của bạn. HiTechCloud Mail chưa thể dùng đăng nhập Google cho tài khoản mới.
accounts-server-unreachable = Không kết nối được với máy chủ. Hãy kiểm tra kết nối mạng rồi thử lại.
accounts-icloud-custom-domain = Với địa chỉ thuộc tên miền riêng, iCloud yêu cầu đăng nhập bằng địa chỉ iCloud của bạn, không phải địa chỉ này. Hãy nhập địa chỉ iCloud vào ô Tên người dùng bên dưới (kết thúc bằng @icloud.com, @me.com hoặc @mac.com) và dùng mật khẩu dành riêng cho ứng dụng tạo tại account.apple.com.
accounts-use-app-password-google = Hãy dùng mật khẩu ứng dụng từ Tài khoản Google, không phải mật khẩu Google của bạn.
accounts-use-app-password-yahoo = Yahoo chỉ chấp nhận mật khẩu ứng dụng ở đây, không phải mật khẩu Yahoo của bạn. Hãy tạo mật khẩu ứng dụng trong phần cài đặt bảo mật tài khoản của Yahoo rồi dán vào.
accounts-use-app-password-aol = AOL chỉ chấp nhận mật khẩu ứng dụng ở đây, không phải mật khẩu AOL của bạn. Hãy tạo mật khẩu ứng dụng trong phần cài đặt bảo mật tài khoản của AOL rồi dán vào.
accounts-use-app-password-apple = iCloud chỉ chấp nhận mật khẩu dành riêng cho ứng dụng ở đây, không phải mật khẩu Tài khoản Apple của bạn. Hãy tạo tại account.apple.com, trong mục Đăng nhập và bảo mật, rồi dán vào.
# Put after accounts-server-refused’s first sentence. { $said } is the server’s own words.
accounts-server-said = {" "}Máy chủ trả lời: “{ $said }”.
# { $which } is "incoming" (IMAP) or "outgoing" (SMTP); { $reason } is accounts-server-said, or nothing.
accounts-server-refused = { $which ->
        [incoming] Máy chủ thư đến (IMAP) không chấp nhận mật khẩu này.{ $reason } Hãy kiểm tra xem tài khoản đã bật IMAP chưa. Nếu bật đăng nhập hai bước, hãy dùng mật khẩu ứng dụng.
       *[outgoing] Máy chủ thư đi (SMTP) không chấp nhận mật khẩu này.{ $reason } Hãy kiểm tra xem tài khoản đã bật IMAP chưa. Nếu bật đăng nhập hai bước, hãy dùng mật khẩu ứng dụng.
    }
accounts-server-not-reached = { $which ->
        [incoming] Không kết nối được với máy chủ thư đến (IMAP). Hãy kiểm tra tên máy chủ và cổng.
       *[outgoing] Không kết nối được với máy chủ thư đi (SMTP). Hãy kiểm tra tên máy chủ và cổng.
    }
# { $error } is what went wrong, as the engine or server said it.
accounts-server-error = { $which ->
        [incoming] Máy chủ thư đến (IMAP): { $error }
       *[outgoing] Máy chủ thư đi (SMTP): { $error }
    }
accounts-port-number = { $which ->
        [incoming] Cổng thư đến phải là một số, ví dụ 993 hoặc 465.
       *[outgoing] Cổng thư đi phải là một số, ví dụ 993 hoặc 465.
    }
accounts-already-with-google = Địa chỉ này đã có trong HiTechCloud Mail, đăng nhập bằng Google.
# The certificate a server showed is for another name: { $name } is a name it is for, that works. { $which } is "incoming" (IMAP) or "outgoing" (SMTP).
accounts-certificate-other-name = { $which ->
        [incoming] Chứng chỉ của máy chủ thư đến (IMAP) được cấp cho tên khác: { $name }. HiTechCloud Mail có thể dùng tên đó và vẫn kiểm tra chứng chỉ như thường lệ.
       *[outgoing] Chứng chỉ của máy chủ thư đi (SMTP) được cấp cho tên khác: { $name }. HiTechCloud Mail có thể dùng tên đó và vẫn kiểm tra chứng chỉ như thường lệ.
    }
# The same, but { $name } is a name of another organisation than the server asked for, { $asked }: its host, or an attacker. The button only fills in the name.
accounts-certificate-foreign-name = { $which ->
        [incoming] Máy chủ thư đến (IMAP) của { $asked } đưa ra chứng chỉ cấp cho { $name }, thuộc về một tổ chức khác. Có thể ai đó đang giả danh nhà cung cấp để lấy mật khẩu của bạn. Chỉ tiếp tục với tên này nếu chính nhà cung cấp đã đưa cho bạn.
       *[outgoing] Máy chủ thư đi (SMTP) của { $asked } đưa ra chứng chỉ cấp cho { $name }, thuộc về một tổ chức khác. Có thể ai đó đang giả danh nhà cung cấp để lấy mật khẩu của bạn. Chỉ tiếp tục với tên này nếu chính nhà cung cấp đã đưa cho bạn.
    }
# A server on this computer (a program such as Proton Mail Bridge) has a certificate of its own. { $fingerprint } is its SHA-256 fingerprint.
accounts-certificate-local = { $which ->
        [incoming] Máy chủ thư đến (IMAP) trên máy tính này ({ $host }) dùng chứng chỉ tự tạo, giống như Proton Mail Bridge. Chỉ tin cậy nếu chính bạn đã cài một chương trình như vậy. SHA-256: { $fingerprint }
       *[outgoing] Máy chủ thư đi (SMTP) trên máy tính này ({ $host }) dùng chứng chỉ tự tạo, giống như Proton Mail Bridge. Chỉ tin cậy nếu chính bạn đã cài một chương trình như vậy. SHA-256: { $fingerprint }
    }
# The button under accounts-certificate-other-name and accounts-certificate-foreign-name.
accounts-certificate-use-host = Dùng { $name }
# The button under accounts-certificate-local.
accounts-certificate-trust = Tin cậy chứng chỉ này
# Screen readers: the names of the server fields that repeat a label (Port, Security,
# and the outgoing server's own User name and Password), with the server they are for.
accounts-incoming-port-a11y = Cổng, Thư đến (IMAP)
accounts-outgoing-port-a11y = Cổng, Thư đi (SMTP)
accounts-incoming-security-a11y = Bảo mật, Thư đến (IMAP)
accounts-outgoing-security-a11y = Bảo mật, Thư đi (SMTP)
accounts-outgoing-user-name-a11y = Tên người dùng, Thư đi (SMTP)
accounts-outgoing-password-a11y = Mật khẩu, Thư đi (SMTP)

accounts-site-not-reached = HiTechCloud Mail không kết nối được tới { $site }. Hãy thử lại sau ít phút.
accounts-site-no-icon = { $site } không có biểu tượng nào HiTechCloud Mail dùng được. Nhấp vào ảnh của tài khoản trong Cài đặt › Tài khoản để chọn ảnh.
