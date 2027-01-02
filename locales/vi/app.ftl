# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Xem
app-cancel = Huỷ
app-settings-window = Cài đặt

## Where HiTechCloud Mail keeps sign-ins and mail on this computer.

app-keychain-refused = HiTechCloud Mail không đọc được thông tin đăng nhập của bạn từ { -secrets }. Không có gì bị xoá và bạn vẫn đang đăng nhập. Hãy thử lại, và cho phép truy cập nếu { $os ->
        [linux] máy tính
       *[other] { -os }
    } hỏi.
app-keychain-waiting = { $os ->
        [linux] Máy tính của bạn
       *[other] { -os }
    } có thể đang hỏi mật khẩu hoặc xin quyền, có khi nằm sau một cửa sổ khác. HiTechCloud Mail sẽ tiếp tục ngay khi có câu trả lời.
app-store-unavailable = HiTechCloud Mail không mở được dữ liệu đã lưu trên { -device } này. Không có gì bị xoá. Hãy cho phép truy cập { $os ->
        [macos] Chuỗi khoá
        [windows] Trình quản lý thông tin xác thực
       *[linux] vòng khoá
    } rồi mở lại HiTechCloud Mail.
app-keyring-unavailable = HiTechCloud Mail không thể lưu hoặc đọc thông tin đăng nhập của bạn vì vòng khoá chưa khởi động. Hãy cài hoặc khởi động một vòng khoá hỗ trợ Secret Service, chẳng hạn GNOME Keyring, KWallet hoặc KeePassXC, rồi thử lại.

## Mailbox names, as titles.

app-view-all-inboxes = Tất cả hộp thư đến
app-view-inbox = Hộp thư đến
app-view-primary = Cá nhân
app-view-updates = Thông báo
app-view-promotions = Bản tin
app-view-social = Mạng xã hội
# The inbox categories' second part in their Important & Other style: the inbox's mail outside Important.
app-view-other = Khác
app-view-starred = Có gắn sao
app-view-snoozed = Đã tạm ẩn
app-view-reminders = Lời nhắc
# Gatekeeper is the feature's name, the same in every language: mail from people the user
# does not know waits there for an answer.
app-view-screener = Người gác cổng
app-view-scheduled = Đã hẹn gửi
app-view-files = Tệp
app-view-drafts = Thư nháp
app-view-sent = Đã gửi
app-view-done = Xong
app-view-all-mail = Tất cả thư
# A shared mailbox's archive folder.
app-view-archive = Lưu trữ
app-view-important = Quan trọng
app-view-spam = Thư rác
app-view-trash = Thùng rác
app-view-search = Tìm kiếm
# A label whose name is not known yet.
app-view-label = Nhãn
# The label HiTechCloud Mail keeps the blocked senders' mail under. On the server it stays "Blocked".
app-view-blocked = Đã chặn

## Search fields.

app-search-placeholder = Tìm thư
app-finder-placeholder = Tìm thư, người và tiêu đề
app-palette-placeholder = Nhập lệnh, tên hộp thư hoặc từ cần tìm
app-label-name = Tên nhãn

## Notices.

app-list-changed = Danh sách vừa thay đổi nên chưa thực hiện thao tác nào.
# { $whose } is the account’s address.
app-other-sign-in-expired = Phiên đăng nhập của { $whose } đã hết hạn. Hãy chuyển sang tài khoản đó để kết nối lại.
app-another-sign-in-expired = Phiên đăng nhập của một tài khoản khác đã hết hạn. Hãy chuyển sang tài khoản đó để kết nối lại.
# Windows: a portable copy on a drive with no access lists (FAT, exFAT), shown once.
app-portable-unguarded = HiTechCloud Mail không thể giữ riêng tư các thư mục của mình trên ổ đĩa này. Những người khác dùng PC này có thể mở và thay đổi chúng.
app-microsoft-expired = Phiên đăng nhập Microsoft của bạn đã hết hạn. Hãy đăng nhập lại để tiếp tục.
app-password-refused = Máy chủ không còn chấp nhận mật khẩu của tài khoản này. Hãy đăng nhập lại để tiếp tục.
app-token-refused = Máy chủ không còn chấp nhận token API của tài khoản này. Hãy đăng nhập lại để tiếp tục.
app-google-expired = Phiên đăng nhập Google của bạn đã hết hạn. Hãy kết nối lại để tiếp tục.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
       *[other] Xoá vĩnh viễn { $n } cuộc trò chuyện?
    }
app-delete-forever-body = Thư sẽ bị xoá hẳn khỏi máy chủ. Không thể hoàn tác thao tác này.
app-delete-forever = Xoá vĩnh viễn
# An assistant (Claude, Cursor…) connects to HiTechCloud Mail for the first time. { $name } is the app.
app-allow-assistant-title = Cho phép { $name }?
app-allow-assistant-body = { $name } muốn dùng các công cụ trợ lý của HiTechCloud Mail. Ứng dụng này chỉ truy cập được những tài khoản bạn bật trong Cài đặt › Trợ lý MCP, và HiTechCloud Mail luôn hỏi bạn trước khi gửi bất cứ thứ gì. Thư được đọc sẽ chuyển đến nhà cung cấp của trợ lý đó.
app-allow-assistant = Cho phép
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Gửi thư do { $name } viết?
app-assistant-send-body = { $name } đã viết thư này từ { $account }. Bạn có thể gửi luôn hoặc sửa trước. Sau khi gửi, bạn vẫn có vài giây để hoàn tác.
app-assistant-send = Gửi
app-assistant-edit = Sửa
app-assistant-send-new = mới
app-assistant-send-from = Từ
app-assistant-send-to = Đến
app-assistant-send-cc = Cc
app-assistant-send-bcc = Bcc
app-assistant-send-subject = Tiêu đề
app-assistant-send-files = Tệp
app-assistant-delete-title = Xoá thư nháp này?
# { $people }: the addresses, with commas between them.
app-assistant-send-unknown = Bạn chưa từng viết thư cho { $people }.
# Counts down to the message going, beside Undo send. { $n } is the seconds left.
app-assistant-send-in = Gửi sau { $n } giây
app-assistant-sending = Đang gửi thư do { $name } viết…
app-assistant-unsent = Chưa gửi. Thư vẫn nằm trong Thư nháp.
# Edit was pressed on an assistant's message while another one is being written in HiTechCloud Mail.
app-assistant-edit-busy = Hãy hoàn tất hoặc đóng thư đang mở trong HiTechCloud Mail trước, rồi sửa thư này.
# Edit was pressed on it, but its draft had been changed meanwhile: the composer shows that one.
app-assistant-edit-changed = Thư nháp này vừa thay đổi. Đây là bản hiện tại, không có những sửa đổi bạn đã làm trong cuộc trò chuyện.
# In the command palette, while an assistant's question waits in its own window: goes to it.
app-assistant-answer = Trả lời câu hỏi của trợ lý
# How many people a message goes to, over a list too long to show whole. { $n } is 4 or more.
app-assistant-send-people = { $n } người nhận
# An assistant asks to make or delete a filter, which is shown below. { $name } is the
# assistant, { $account } the address.
app-assistant-filter-title = Cho phép { $name } thêm bộ lọc?
app-assistant-filter-body = { $name } muốn thêm bộ lọc này vào { $account }. Từ nay bộ lọc sẽ sắp xếp thư mới ở đó. Bạn có thể thay đổi trong Cài đặt › Bộ lọc.
app-assistant-filter-delete-title = Cho phép { $name } xoá bộ lọc?
app-assistant-filter-delete-body = { $name } muốn xoá bộ lọc này khỏi { $account }. Những thư đã được sắp xếp vẫn ở nguyên chỗ cũ.
app-full-access-title = Cần thêm một quyền
app-full-access-body = Để xoá vĩnh viễn, cần quyền truy cập đầy đủ vào Gmail. HiTechCloud Mail chỉ xin quyền này khi cần đến. Trang của Google sẽ mở trong trình duyệt để bạn cho phép; trước đó không có gì bị xoá.
app-full-access-continue = Tiếp tục trong trình duyệt
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Dọn sạch Thư rác?
       *[trash] Dọn sạch Thùng rác?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
           *[other] Mọi thứ trong Thư rác của { $n } tài khoản sẽ bị xoá hẳn khỏi máy chủ. Không thể hoàn tác thao tác này.
        }
       *[trash] { $n ->
           *[other] Mọi thứ trong Thùng rác của { $n } tài khoản sẽ bị xoá hẳn khỏi máy chủ. Không thể hoàn tác thao tác này.
        }
    }
app-empty-bin = { $bin ->
        [spam] Dọn sạch Thư rác
       *[trash] Dọn sạch Thùng rác
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Xoá “{ $name }”?
app-delete-folder-body = Đây là thư mục trên máy chủ của tài khoản này: thư mục sẽ bị xoá cùng mọi thư bên trong.
app-delete-label-body = Nhãn sẽ bị gỡ khỏi Gmail. Các thư có nhãn này vẫn ở nguyên chỗ cũ.
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = Nhãn sẽ bị gỡ khỏi máy chủ thư của bạn. Những thư chỉ có nhãn này sẽ chuyển sang Xong; các thư khác vẫn ở nguyên chỗ cũ.
# A label of Proton Mail, through Proton Mail Bridge (not one of its folders).
app-delete-proton-label-body = Nhãn sẽ bị gỡ khỏi Proton Mail. Các thư có nhãn này vẫn ở nguyên chỗ cũ.
# A folder of Proton Mail, through Proton Mail Bridge: its mail stays in Proton's All Mail.
app-delete-proton-folder-body = Thư mục sẽ bị gỡ khỏi Proton Mail. Thư bên trong vẫn nằm trong Tất cả thư.
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = Thẻ sẽ bị gỡ khỏi các thư trên máy chủ thư của bạn. Các thư vẫn ở nguyên chỗ cũ.
app-delete-folder = Xoá thư mục
app-delete-label = Xoá nhãn
app-delete-tag = Xoá thẻ
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
       *[other] Có { $n } tài khoản dùng nhãn này. Hãy chọn tài khoản cần gỡ nhãn:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Đăng nhập lại
app-status-sign-in = Đăng nhập
app-status-microsoft-ended = Microsoft đã kết thúc phiên đăng nhập của tài khoản này. HiTechCloud Mail sẽ mở trang của Microsoft trong trình duyệt để bạn đăng nhập lại.
app-status-waiting-microsoft = Đang chờ Microsoft
app-status-waiting-google = Đang chờ Google
app-status-finish-in-browser = Hãy hoàn tất đăng nhập trong trình duyệt, rồi quay lại đây.
app-status-google-app-password = Google không còn chấp nhận mật khẩu ứng dụng của tài khoản này. Hãy đăng nhập lại bằng mật khẩu mới.
app-status-jmap-password = Máy chủ không còn chấp nhận mật khẩu của tài khoản này. Hãy đăng nhập lại, hoặc dùng mật khẩu ứng dụng hay khoá API nếu máy chủ có hỗ trợ.
app-status-jmap-token = Máy chủ không còn chấp nhận token API của tài khoản này. Hãy đăng nhập lại bằng token mới.
app-status-own-servers = Máy chủ thư không còn chấp nhận mật khẩu của tài khoản này. Hãy đăng nhập lại, hoặc dùng mật khẩu ứng dụng nếu tài khoản bật đăng nhập hai bước.
app-status-connect = Kết nối hộp thư của bạn
app-status-first-gmail = Thêm Gmail bằng mật khẩu ứng dụng từ Tài khoản Google, hoặc thêm bất kỳ địa chỉ nào khác. Thư của bạn được mã hoá và chỉ nằm trên { -device } này.
app-status-add-gmail = Thêm Gmail
app-status-google = HiTechCloud Mail mở trang của Google trong trình duyệt để bạn đăng nhập. Ứng dụng có thể đọc và lưu trữ thư, cũng như gửi thư bạn viết. Trước khi xoá vĩnh viễn, Google sẽ hỏi ý kiến bạn.
app-status-connect-gmail = Kết nối Gmail
app-status-failed = Đã xảy ra lỗi
app-status-try-again = Thử lại
app-status-waiting-secrets = { $os ->
        [macos] Đang chờ Chuỗi khoá
        [windows] Đang chờ Trình quản lý thông tin xác thực
       *[linux] Đang chờ vòng khoá
    }
app-status-fetching = Đang tải hộp thư đến
app-status-few-seconds = Việc này mất vài giây.
app-welcome-private = HiTechCloud Mail đăng nhập qua nhà cung cấp thư của bạn. Thư của bạn được mã hoá và chỉ nằm trên { -device } này.
app-status-other-address = Dùng địa chỉ khác
app-google-before = Bạn từng đăng nhập bằng Google?
app-use-google-sign-in = Dùng đăng nhập Google
app-google-stuck = Bị kẹt ở trang của Google?
app-use-app-password = Dùng mật khẩu ứng dụng

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (HITECHCLOUD_MAIL_NOTIFY_TEST).
app-mailbox-notify-test = Thông báo đang hoạt động.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
       *[other] Còn { $n } thư mới nữa
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Chưa có ai trả lời
app-mailbox-back-from-snooze = Đã hết tạm ẩn
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }: cập nhật lần cuối { $time }
# The same, when it has not answered since HiTechCloud Mail started.
app-mailbox-not-checked = { $account }: không kiểm tra được thư mới
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Chưa xoá được thư nháp: { $error }
app-mailbox-account-offline = Tài khoản đó đang ngoại tuyến. Thay đổi sẽ được thực hiện khi có kết nối trở lại.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Hãy thêm một tài khoản để gửi thư, hoặc sao chép báo cáo.
app-diagnostics-composing = Hãy hoàn tất hoặc đóng thư bạn đang viết, rồi thử lại.
app-diagnostics-not-opened = Không mở được thư. Hãy sao chép báo cáo.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Chuyện gì đã xảy ra, và lúc đó bạn đang làm gì?{"\u000A"}{"\u000A"}{"\u000A"}Báo cáo chẩn đoán được đính kèm. Báo cáo không chứa thư, địa chỉ hay mật khẩu.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Gợi ý địa chỉ, tìm người trong tìm kiếm và hiện ảnh của họ, dựa trên danh bạ trên máy Mac này. Không có gì được gửi đi.
app-contacts-restricted = Danh bạ Apple không khả dụng trên máy Mac này.
app-contacts-denied = HiTechCloud Mail chưa được phép đọc danh bạ của bạn. Bạn có thể cho phép trong Cài đặt hệ thống.
app-contacts-not-asked = HiTechCloud Mail cần bạn cho phép để đọc danh bạ.
app-contacts-waiting = Đang chờ macOS hỏi bạn về quyền truy cập.
app-contacts-not-read = Không đọc được danh bạ của bạn.
app-contacts-reading = Đang đọc danh bạ của bạn.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Không có liên hệ nào có địa chỉ email trên máy Mac này.
       *[other] { $count } liên hệ có địa chỉ email.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Đã lưu từ: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
       *[other] Đang đếm thư: đã có { $count } cuộc trò chuyện
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
       *[other] Đang liệt kê thư: đã có { $count } thư
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
       *[other] Đang tải thư: còn { $count } cuộc trò chuyện
    }
# Under the bar while the download waits: why. Also above Settings in the sidebar.
app-kept-paused-offline = Bạn đang ngoại tuyến
app-kept-paused-signed-out = Đã đăng xuất. Hãy đăng nhập lại để tiếp tục
app-kept-paused-slow-down = Máy chủ yêu cầu chậm lại
app-kept-paused-no-answer = Máy chủ không phản hồi
# Gmail limits how much an account downloads a day: HiTechCloud Mail waits for room again.
app-kept-paused-daily-limit = Đã đạt giới hạn tải xuống trong ngày
# One of those, and when it tries again today. { $why } is one of them; { $time } is a
# time of day ("12:10 PM").
app-kept-paused-retry = { $why }. Sẽ thử lại lúc { $time }
# The same when it tries again on another day. { $when } is a day and time, like
# "tomorrow at 12:10 PM" or "Tue 12:10 PM".
app-kept-paused-retry-day = { $why }. Sẽ thử lại { $when }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Tải về

## The loading screen, while the first load waits for the server.

app-loading-slow = Máy chủ thư phản hồi hơi lâu: với hộp thư lớn, lần đầu có thể mất vài phút. HiTechCloud Mail sẽ tự thử tiếp, bạn không cần làm gì.
app-loading-rate-limited = Dịch vụ thư yêu cầu HiTechCloud Mail chậm lại một chút. Ứng dụng sẽ tự thử tiếp, bạn không cần làm gì.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = Đã đạt giới hạn của dịch vụ thư: { $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Thử lại sau { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Đang thử lại…
# The card's title, and the notification when that starts.
app-cooldown-title = Đã tạm dừng đồng bộ
app-cooldown-body = { $account } đã đạt giới hạn của dịch vụ thư. HiTechCloud Mail sẽ tự thử lại sau { $time }.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Cuộc trò chuyện
# The system's Open or Save window did not appear. { $error } is what the system said.
app-file-window-failed = Không mở được cửa sổ chọn tệp: { $error }

app-view-junk = Thư rác
app-view-junk-email = Email rác
app-view-sent-items = Mục đã gửi
app-view-deleted-items = Mục đã xoá
app-assistant-smart-title = Cho phép { $name } thêm hộp thư thông minh?
app-assistant-smart-body = { $name } muốn thêm hộp thư thông minh này vào thanh bên. Hộp thư chỉ liệt kê thư, không chuyển thư nào.
app-assistant-smart-add = Thêm hộp thư thông minh
app-assistant-smart-change-title = Cho phép { $name } sửa hộp thư thông minh?
app-assistant-smart-change-body = { $name } muốn đổi “{ $mailbox }” thành như sau.
app-assistant-smart-delete-title = Cho phép { $name } xoá hộp thư thông minh?
app-assistant-smart-delete-body = { $name } muốn xoá hộp thư thông minh này. Các thư trong đó vẫn ở nguyên chỗ cũ.
app-assistant-smart-also = Ngoài ra
app-assistant-change = Thay đổi
app-assistant-setting-title = Cho phép { $name } đổi một cài đặt?
app-assistant-setting-body = { $name } muốn đổi cài đặt này. Bạn có thể đổi lại trong Cài đặt.
app-assistant-setting = Cài đặt
app-assistant-setting-now = Hiện tại
app-assistant-setting-then = Đổi thành
app-assistant-setting-on = Bật
app-assistant-setting-off = Tắt
app-assistant-suggest-title = Cho phép { $name } đề xuất sửa thư nháp này?
app-assistant-suggest-body = { $name } muốn đề xuất sửa “{ $subject }” trong { $account }. Bạn chấp nhận hoặc từ chối từng đề xuất ngay trong thư. Cho tới khi bạn thoát HiTechCloud Mail, trợ lý có thể đọc nội dung bạn gõ trong thư nháp này và đề xuất tiếp.
app-assistant-settings-title = { $n ->
        [one] Cho phép { $name } đổi một cài đặt?
       *[other] Cho phép { $name } đổi { $n } cài đặt?
    }
app-assistant-settings-body = { $n ->
        [one] { $name } muốn đổi cài đặt này. Bạn có thể đổi lại trong Cài đặt.
       *[other] { $name } muốn đổi cùng lúc các cài đặt này. Bạn có thể đổi lại trong Cài đặt.
    }
app-assistant-settings-change = { $from } → { $to }
app-assistant-settings-none = Không có
app-assistant-settings-shortcut = Phím tắt: { $action }
app-assistant-settings-hide-sidebar = Ẩn thanh bên
app-assistant-settings-hidden-mailboxes = Hộp thư bị ẩn
