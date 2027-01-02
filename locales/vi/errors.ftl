# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Bạn đang ngoại tuyến. HiTechCloud Mail sẽ cập nhật khi có kết nối trở lại.
# The mail server was reached but took too long to answer. { $host } is its name.
errors-no-answer = { $host } mất quá nhiều thời gian để trả lời. Hãy thử lại sau giây lát.
errors-signed-out = Phiên đăng nhập của bạn đã hết hạn
errors-rate-limited = Gmail đang bận (quá nhiều yêu cầu). Hãy thử lại sau một phút.
# A JMAP request that waited too long for one of the account’s request slots: nothing
# was changed, and it is tried again by itself where it can be.
errors-busy = Máy chủ thư đang bận. Hãy thử lại sau giây lát.
# A move or label between a shared mailbox and the account's own (or another shared one).
errors-other-mailbox = Chưa thể chuyển thư giữa hộp thư dùng chung và hộp thư khác.
# Gmail over IMAP with All Mail's Show in IMAP turned off: Done (or removing a label) had no copy to change.
errors-all-mail-hidden = Gmail không thể đưa thư ra khỏi hộp thư khi mục Tất cả thư bị ẩn khỏi IMAP. Trong phần cài đặt của Gmail, mục Nhãn, hãy bật Hiển thị trong IMAP cho Tất cả thư.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft không cho phép bạn mở { $address }. Hãy kiểm tra xem bạn có quyền truy cập đầy đủ (Full Access) và hộp thư đã bật IMAP chưa (quản trị viên có thể kiểm tra cả hai). Quyền mới cấp có thể mất đến một giờ mới có hiệu lực.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Đó không phải là địa chỉ email.
errors-shared-mailbox-own-address = Đó là địa chỉ của chính tài khoản này. Hãy thêm một hộp thư được chia sẻ với tài khoản.
errors-shared-mailbox-already-there = Hộp thư dùng chung đó đã có rồi.
errors-shared-mailbox-not-microsoft = Chỉ tài khoản Microsoft mới mở được hộp thư dùng chung theo cách này.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Mỗi tài khoản mở được tối đa { $most } hộp thư dùng chung.
errors-shared-mailbox-no-id = HiTechCloud Mail chưa thêm được. Hãy thử lại.
errors-may-have-arrived = Không nhận được phản hồi từ Gmail. Hãy kiểm tra kết nối của bạn.
errors-too-large = Cuộc trò chuyện này quá lớn để mở trong HiTechCloud Mail.
errors-draft-gone = Thư nháp đó không còn trong Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud cần mật khẩu dành riêng cho ứng dụng ở đây, không phải mật khẩu Tài khoản Apple của bạn.
       *[other] { $name } cần mật khẩu ứng dụng ở đây, không phải mật khẩu của tài khoản.
    }
errors-auth-failed = Máy chủ không chấp nhận tên người dùng hoặc mật khẩu.
errors-smtp-turned-off = Hãy đăng nhập lại vào Microsoft để gửi thư từ tài khoản này: tổ chức của bạn đã tắt gửi thư qua SMTP.
errors-needs-full-access = Để xoá vĩnh viễn, cần thêm một quyền từ Google.
errors-needs-consent = Hãy đăng nhập lại vào Microsoft để hiển thị ảnh của tài khoản.
errors-alias-not-an-address = Đó không phải là địa chỉ email.
errors-alias-own-address = Đó là địa chỉ của chính tài khoản này.
errors-alias-already-there = Địa chỉ đó đã có rồi.
# A background request stopped because what started it was paused.
errors-held = một yêu cầu chạy nền đã nhường chỗ

errors-no-message-id = Thư này không có Message-ID nên không thể đưa sang tài khoản khác.
errors-not-kept = Máy chủ đã nhận thư này, nhưng thư không có trong thư mục đó.
