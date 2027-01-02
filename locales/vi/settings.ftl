# Settings › General

settings-language = Ngôn ngữ
settings-language-detail = Dùng cho menu, cài đặt và thông báo. Theo hệ thống dùng ngôn ngữ đã đặt trên { -device } của bạn.
settings-language-system = Theo hệ thống

# The sections, in the sidebar and as each page's title.
settings-tab-general = Chung
settings-tab-accounts = Tài khoản
settings-tab-appearance = Giao diện
settings-tab-reading = Đọc thư
settings-tab-composing = Soạn thư
settings-tab-notifications = Thông báo
settings-tab-privacy = Quyền riêng tư và bảo mật
settings-tab-filters = Bộ lọc
settings-tab-assistants = Trợ lý MCP
settings-tab-shortcuts = Phím tắt
settings-tab-about = Giới thiệu
settings-tab-diagnostics = Chẩn đoán
settings-sections-a11y = Các mục cài đặt

settings-cancel = Huỷ

# Placeholders of Settings' fields: a new signature's name, the name mail goes out with
# (a sample person's name), an added address's name, and the search fields.
settings-signature-name-placeholder = Chưa đặt tên
settings-address-name-placeholder = Nguyễn Văn An
settings-always-bcc-placeholder = archive@example.com
settings-alias-name-placeholder = Tên
settings-search = Tìm trong cài đặt
settings-shortcuts-search = Tìm phím tắt

# Settings search results.
settings-search-empty = Không tìm thấy cài đặt nào

# Settings › Diagnostics

settings-diagnostics-detail = Báo cáo về tình trạng của HiTechCloud Mail, giúp xử lý sự cố, chẳng hạn khi một tài khoản tải mãi không xong. Báo cáo được tạo trên máy tính này và không gửi đi đâu cho đến khi bạn gửi hoặc sao chép. Địa chỉ, mật khẩu và thông tin đăng nhập đều được ẩn, và báo cáo không chứa thư nào của bạn.
settings-diagnostics-making = Đang tạo báo cáo…
settings-diagnostics-email = Gửi cho bộ phận hỗ trợ
# { $address } is support's email address.
settings-diagnostics-emailed = Thư gửi đến { $address } đang mở trong cửa sổ chính, đã đính kèm báo cáo. Hãy mô tả sự cố rồi gửi thư.
settings-diagnostics-copy = Sao chép
settings-diagnostics-copied = Đã sao chép. Dán vào thư gửi đến { $address } hoặc vào báo cáo trên GitHub.
settings-diagnostics-log = Hiện tệp nhật ký
settings-diagnostics-refresh = Làm mới
# The page's explanation, and under it, beside a lock, what is never in the report
# (settings-diagnostics-detail, in two).
settings-diagnostics-intro = Báo cáo về tình trạng của HiTechCloud Mail, giúp xử lý sự cố, chẳng hạn khi một tài khoản tải mãi không xong. Báo cáo được tạo trên máy tính này và không gửi đi đâu cho đến khi bạn gửi hoặc sao chép.
settings-diagnostics-private = Địa chỉ, mật khẩu và thông tin đăng nhập đều được ẩn, và báo cáo không chứa thư nào của bạn.
# The summary card: when the report was made, and the mailbox shown with its state.
settings-diagnostics-made = Thời điểm tạo báo cáo
settings-diagnostics-mailbox = Hộp thư đang hiện
settings-diagnostics-state-sample = Thư mẫu
settings-diagnostics-state-signed-out = Đã đăng xuất
settings-diagnostics-state-signing-in = Đang đăng nhập
settings-diagnostics-state-loading = Đang tải
settings-diagnostics-state-loaded = Đã tải
settings-diagnostics-state-failed = Không thành công
# Under the mailbox's state while the first load waits on a server. { $n } is the count,
# for the plural; { $count } is the same count as shown.
settings-diagnostics-busy =
    { $n ->
       *[other] Đang chờ máy chủ, đã thử { $count } lần
    }
# The Accounts card: each account by its kind, "Shown" on the one shown, and how far its
# mail has come down to this computer.
settings-diagnostics-no-accounts = Chưa có tài khoản nào
settings-diagnostics-shown = Đang hiện
settings-diagnostics-all-kept = Đã lưu đủ
settings-diagnostics-downloading = Đang tải xuống
settings-diagnostics-paused = Đã tạm dừng
settings-diagnostics-stopped = Đã dừng
settings-diagnostics-not-started = Chưa bắt đầu
# { $count } is the number of conversations kept, as shown ("2,841").
settings-diagnostics-conversations =
    { $n ->
       *[other] { $count } cuộc trò chuyện
    }
# After the conversations: { $month } is the oldest month kept ("December 2025").
settings-diagnostics-back-to = từ { $month } đến nay
# In amber under an account. { $why } is why its download last stopped.
settings-diagnostics-error = Lỗi gần nhất: { $why }
# Then what waits to go out, its parts after it ("Waiting to go out · 3 changes").
settings-diagnostics-waiting = Đang chờ gửi đi
settings-diagnostics-changes =
    { $n ->
       *[other] { $count } thay đổi
    }
settings-diagnostics-stuck =
    { $n ->
       *[other] Số lần dừng liên tiếp: { $count }
    }
# { $said } is what the app's log said of the last try, as it was written.
settings-diagnostics-last-try = Lần thử gần nhất: { $said }
# The log's last lines, folded under its title with how many there are.
settings-diagnostics-log-title = Nhật ký
settings-diagnostics-lines =
    { $n ->
       *[other] { $count } dòng
    }
settings-diagnostics-no-log = Hệ thống này không có nhật ký.
settings-diagnostics-log-empty = Nhật ký trống.
# In the log's title: each line wrapped, rather than on one line scrolling sideways.
settings-diagnostics-wrap = Tự xuống dòng
# Clear log, in the log's title, and the question it asks first.
settings-diagnostics-clear = Xoá nhật ký
settings-diagnostics-clear-title = Xoá nhật ký?
settings-diagnostics-clear-detail = Nhật ký của HiTechCloud Mail trên máy tính này sẽ bị xoá sạch và bắt đầu ghi lại từ bây giờ. Không thể hoàn tác.
settings-diagnostics-clear-confirm = Xoá
settings-diagnostics-clear-failed = Không xoá được nhật ký.

# Settings › Privacy & Security › Screener

settings-screener = Người gác cổng
settings-screener-what = Thư đầu tiên từ người bạn không quen sẽ chờ ở Người gác cổng cho đến khi bạn chấp nhận hoặc chặn họ. Thư không hiện trong hộp thư đến và không có thông báo. Các ứng dụng thư khác vẫn hiện thư này.

# Settings › Privacy & Security › Blocked senders

settings-blocked = Người gửi bị chặn
settings-blocked-what = Thư của họ vào thẳng nhãn Đã chặn, được đánh dấu đã đọc và không bao giờ có thông báo.
settings-blocked-how = Để chặn một người, hãy mở thư của họ và chọn Chặn trong menu ⋯ của thư đó.
settings-blocked-none = Chưa chặn ai
settings-blocked-unblock = Bỏ chặn
# Beside "Blocked senders" when no one is blocked (else the number).
settings-blocked-count-none = Không có

# A notice when the system refused to make HiTechCloud Mail the default mail app.
settings-mail-app-not-made =
    { $os ->
        [macos] macOS chưa đặt HiTechCloud Mail làm ứng dụng thư mặc định. Hãy thử lại sau ít phút.
        [windows] Windows chưa đặt HiTechCloud Mail làm ứng dụng thư mặc định. Hãy thử lại sau ít phút.
       *[linux] Hệ thống chưa đặt HiTechCloud Mail làm ứng dụng thư mặc định. Hãy thử lại sau ít phút.
    }

# The dialog before removing an account.
settings-sign-out = Đăng xuất
# { $email } is the account's address.
settings-sign-out-title = Đăng xuất khỏi { $email }?
settings-sign-out-detail = HiTechCloud Mail sẽ đăng xuất và xoá thư của tài khoản này cùng ghi chú của bạn về các thư đó khỏi { -device } này. Thư trên máy chủ và các tài khoản khác của bạn vẫn giữ nguyên.
# Under it, when the account still has something waiting; { $n } is how many.
settings-sign-out-unsent = { $n } thư chưa được gửi. Nếu đăng xuất, thư sẽ bị xoá.
settings-sign-out-changes = { $n } thay đổi chưa lên đến máy chủ. Nếu đăng xuất, thay đổi sẽ bị mất.
settings-sign-out-scheduled = { $n } thư đã hẹn gửi sẽ không được gửi và vẫn nằm trong Thư nháp.
# The switch beside each account in Settings › Accounts: off, HiTechCloud Mail stops checking the
# account and leaves it out of the main window, keeping its sign-in and mail.
settings-account-turn-off = Tắt tài khoản
settings-account-turn-on = Bật tài khoản
# The switch's tip when the account is the only one on.
settings-account-last-on = Phải bật ít nhất một tài khoản

# Settings › General

settings-login = Mở HiTechCloud Mail khi đăng nhập máy
settings-check-every = Kiểm tra thư mới
# The choices of how often to check: "10 s", "1 min".
settings-seconds = { $n } giây
settings-minutes = { $n } phút
settings-save-to = Lưu tệp đính kèm vào
settings-save-downloads = Tải về
# The choice that picks a folder (before one is picked).
settings-save-other = Khác…
settings-save-ask = Hỏi mỗi lần
# The button of the system's folder picker.
settings-save-choose = Chọn
# { $folder } is the folder's name.
settings-save-ask-detail = Hỏi với từng tệp, bắt đầu từ { $folder }.
# HiTechCloud Mail's icon in the tray (the menu bar on a Mac), and closing the window leaving it running.
settings-tray =
    { $os ->
        [macos] Hiện HiTechCloud Mail trên thanh menu
       *[other] Giữ HiTechCloud Mail ở khay hệ thống
    }
settings-tray-detail =
    { $os ->
        [macos] Mở HiTechCloud Mail, kiểm tra thư hoặc thoát từ biểu tượng trên thanh menu.
       *[other] Khi bạn đóng cửa sổ, HiTechCloud Mail vẫn chạy ở khay hệ thống để kiểm tra thư và báo cho bạn. Muốn thoát, dùng menu của biểu tượng ở khay.
    }
# Linux, on a desktop with no tray (GNOME without an extension): in place of the two above.
settings-tray-none = Để HiTechCloud Mail chạy nền
settings-tray-none-detail = Khi bạn đóng cửa sổ, HiTechCloud Mail vẫn chạy để kiểm tra thư và báo cho bạn. Mở lại HiTechCloud Mail để hiện cửa sổ, hoặc nhấn { -mod }Q trong cửa sổ để thoát.
settings-auto-update = Tự động cập nhật
# What the update check does: where it looks differs (the Mac's feed is on hitechcloud.vn,
# Windows' on HiTechCloud Mail's GitHub releases, Linux's package source).
settings-auto-update-detail =
    { $os ->
        [macos] Cứ vài giờ lại tìm phiên bản mới trên hitechcloud.vn, tải xuống trong nền rồi nhắc bạn khởi động lại. Khi kiểm tra, ứng dụng chỉ gửi yêu cầu tìm bản mới, không gửi gì khác.
        [windows] Cứ vài giờ lại tìm phiên bản mới trong các bản phát hành của HiTechCloud Mail trên GitHub, tải xuống trong nền rồi nhắc bạn khởi động lại. Khi kiểm tra, ứng dụng chỉ gửi yêu cầu tìm bản mới, không gửi gì khác.
       *[linux] Cứ vài giờ lại tìm phiên bản mới trên hitechcloud.vn và báo cho bạn. Hệ thống cài bản mới từ nguồn gói của HiTechCloud Mail, sau đó bạn khởi động lại ứng dụng. Khi kiểm tra, ứng dụng chỉ gửi yêu cầu tìm bản mới, không gửi gì khác.
    }
# Linux, the tarball and the AppImage, which download their updates themselves.
settings-auto-update-detail-github = Cứ vài giờ lại tìm phiên bản mới trong các bản phát hành của HiTechCloud Mail trên GitHub, tải xuống trong nền rồi nhắc bạn khởi động lại. Khi kiểm tra, ứng dụng chỉ gửi yêu cầu tìm bản mới, không gửi gì khác.
settings-mail-app = Ứng dụng thư mặc định
settings-mail-app-make-default = Đặt làm mặc định
# Under Default mail app on Windows, where Make default opens Windows' own Settings.
settings-mail-app-windows = Mở Cài đặt của Windows để bạn chọn HiTechCloud Mail làm ứng dụng email.

# Settings › Accounts

settings-account-add = Thêm tài khoản
settings-no-account = Chưa có tài khoản nào
settings-drag-to-reorder = Kéo để sắp xếp lại
# Tooltips of an account's photo.
settings-account-choose-picture = Chọn ảnh
settings-account-remove-picture = Gỡ ảnh
settings-account-sign-in-again = Đăng nhập lại
settings-account-sign-in-again-tip = Đăng nhập bằng mật khẩu hoặc khoá API mới
# A Fastmail account's button, for a new API token.
settings-account-new-token = Token mới
settings-account-new-token-tip = Đăng nhập bằng token API mới
settings-account-photo-sign-in-tip = Để hiện ảnh Microsoft của bạn
settings-account-photo-microsoft = Hiện ảnh Microsoft của bạn
settings-account-photo-microsoft-detail = Nhấp Đăng nhập lại ở trên để Microsoft chia sẻ ảnh. Trong lúc chờ, bạn có thể tự chọn một ảnh.
settings-account-photo-google = Hiện ảnh Google của bạn
settings-account-photo-google-detail = Cho phép truy cập hồ sơ cơ bản một lần trong trình duyệt, bằng chính tài khoản này.
settings-account-photo-allow = Cho phép
settings-account-photo-letter = Thấy chữ cái thay vì ảnh của bạn?
settings-account-photo-letter-detail = Google gửi ảnh này cho mọi ứng dụng. Để có ảnh thật của bạn, cần bật People API trong dự án Google Cloud của HiTechCloud Mail.
settings-account-photo-check-again = Kiểm tra lại
settings-account-photo-none = Google không có ảnh cho tài khoản này
settings-account-photo-none-detail = Nếu bạn đã đặt ảnh, có thể quản trị viên Workspace không cho ứng dụng xem ảnh.

# Settings › Appearance

settings-theme = Chủ đề
settings-theme-system = Theo hệ thống
settings-theme-light = Sáng
settings-theme-dark = Tối
settings-colors = Màu sắc
# The sets of colours' names.
settings-colors-hitechcloud-mail = HiTechCloud Mail
settings-colors-mono = Mono
settings-colors-one = One
settings-colors-nord = Nord
settings-colors-jetbrains = JetBrains
settings-colors-meridian = Meridian
settings-colors-catppuccin = Catppuccin
settings-colors-tokyonight = Tokyo Night
settings-colors-gruvbox = Gruvbox
settings-colors-rosepine = Rosé Pine
settings-colors-custom = Tuỳ chỉnh
settings-theme-json = Chủ đề dạng JSON
settings-theme-json-detail = Sao chép bộ màu này để chia sẻ, hoặc dán chủ đề người khác gửi cho bạn.
settings-theme-json-copied = Đã sao chép. Dán vào bất cứ đâu để chia sẻ.
settings-theme-json-pasted = Chủ đề bạn dán giờ là bộ màu Tuỳ chỉnh
settings-theme-json-pasted-name = “{ $name }” giờ là bộ màu Tuỳ chỉnh
settings-theme-json-none = Bộ nhớ tạm không có chủ đề nào. Hãy sao chép JSON của chủ đề rồi dán vào đây.
# $field is the colour's place in the JSON (dark.accent), $value what it says.
settings-theme-json-bad-color = { $field } là “{ $value }”, không phải màu dạng #6e5cf6
settings-community-themes = Chủ đề từ cộng đồng
settings-community-themes-detail = Bộ sưu tập mở trong trình duyệt: sao chép một chủ đề ở đó rồi dán vào đây.
settings-community-themes-open = Xem
settings-custom-start = Bắt đầu từ
settings-custom-start-detail = Sao chép màu sáng và tối của một bộ có sẵn để chỉnh tiếp
settings-custom-start-pick = Chọn…
settings-custom-editing = Đang chỉnh
settings-custom-editing-detail = Chủ đề sáng và tối có màu riêng
settings-custom-background = Nền
settings-custom-sidebar = Thanh bên
settings-custom-sidebar-text = Chữ ở thanh bên
settings-custom-icons = Biểu tượng ở thanh bên
settings-custom-icons-detail = Mỗi thư mục và nhãn một màu, hoặc tất cả cùng màu chữ của thanh bên
settings-custom-icons-color = Nhiều màu
settings-custom-icons-plain = Một màu
settings-custom-text = Chữ
settings-custom-accent = Màu nhấn
settings-custom-gradient-end = Cuối dải màu
settings-custom-alert = Xoá và cảnh báo
settings-custom-star = Sao và lời nhắc
settings-custom-done = Xong
settings-custom-hex-detail = Mã màu hex, hoặc một trong các màu này
settings-custom-low-contrast = Một số chữ có thể khó đọc trên nền này
settings-custom-send = Gửi
settings-interface-size = Cỡ giao diện
settings-interface-size-detail = Mọi thứ trong cửa sổ HiTechCloud Mail ({ -alt }{ -mod }+ và { -alt }{ -mod }−)
settings-follow-text-size = Theo cỡ chữ của hệ thống
settings-follow-text-size-detail = Cỡ giao diện tăng theo cỡ chữ đặt trong phần trợ năng của hệ thống
settings-text-size = Cỡ chữ của thư
# { $size } is the size's name, in lowercase ("default").
settings-text-size-detail = Chữ trong nội dung thư: { $size } ({ -mod }+ và { -mod }−)
settings-contrast = Độ tương phản
settings-contrast-detail = Tăng cường làm chữ và viền rõ hơn. Theo hệ thống dùng cài đặt trợ năng của hệ thống.
settings-contrast-system = Theo hệ thống
settings-contrast-increased = Tăng cường
settings-scrollbars = Hiện thanh cuộn
settings-scrollbars-detail = Thanh bên cạnh mỗi danh sách và thư cuộn được, để bạn biết đang ở đâu và kéo để di chuyển.
settings-app-icon = Biểu tượng ứng dụng
settings-inbox-type = Kiểu hộp thư đến
# An account's inbox categories (Accounts › an account): none, People / Notifications / Newsletters, or Important / Other.
settings-inbox-categories-off = Tắt
settings-inbox-categories-categories = Danh mục
settings-inbox-categories-important-other = Quan trọng và Khác
settings-inbox-default = Mặc định
settings-inbox-starred-first = Thư có gắn sao trước
settings-reading-pane = Khung đọc
settings-pane-right = Bên phải danh sách
settings-pane-no-split = Không chia
settings-density = Mật độ
settings-density-default = Mặc định
settings-density-comfortable = Thoải mái
settings-density-compact = Thu gọn
settings-separation = Giữa các thư
settings-separation-none = Không có
settings-separation-lines = Đường kẻ
settings-separation-stripes = Sọc xen kẽ
settings-subject-own-line = Tiêu đề trên dòng riêng
settings-subject-own-line-detail = Trong danh sách thư, phần đầu nội dung nằm dưới tiêu đề.
settings-two-line-preview = Xem trước hai dòng
settings-two-line-preview-detail = Dưới tiêu đề, phần đầu nội dung thư hiện trên hai dòng nhỏ, vẫn vừa chỗ của một dòng.
settings-unread-stand-out = Làm nổi bật thư chưa đọc
settings-unread-stand-out-detail = Thư chưa đọc in đậm, thư đã đọc nhạt hơn.
settings-account-colors = Màu tài khoản
settings-account-colors-detail = Trong danh sách gồm nhiều tài khoản, như Tất cả hộp thư đến, mỗi thư có một vạch mảnh bên trái theo màu của tài khoản. Ảnh tài khoản ở thanh bên cũng có viền cùng màu: nhấp chuột phải vào tài khoản ở đó để đổi màu.
settings-inbox-zero = Hộp thư trống
# What Inbox Zero shows: the sun or the moon as the clock puts them, or the old big headline.
settings-inbox-zero-daylight = Mặt trời và mặt trăng
settings-inbox-zero-classic = Cổ điển
# Settings › Appearance: which buttons a conversation's row in the list shows under the pointer.
settings-row-buttons = Nút trên mỗi cuộc trò chuyện, tối đa bốn nút
settings-row-button-done = Đánh dấu xong
settings-row-button-snooze = Tạm ẩn
settings-row-button-remind = Nhắc tôi nếu không có trả lời
settings-row-button-read = Đánh dấu đã đọc hoặc chưa đọc
settings-row-button-star = Gắn sao
settings-row-button-trash = Chuyển vào thùng rác
settings-row-button-spam = Báo cáo thư rác
settings-newest-first = Thư mới nhất ở trên
settings-newest-first-detail = Khi mở cuộc trò chuyện, thư mới nhất nằm trên cùng.
settings-conversations = Gộp thư thành cuộc trò chuyện
settings-conversations-detail = Các thư trả lời nằm chung một dòng. Nếu tắt, danh sách hiện riêng từng thư.
settings-group-by-sender = Nhóm thư theo người gửi
settings-group-by-sender-detail = Các cuộc trò chuyện với cùng một người hoặc dịch vụ nằm chung một hàng.
settings-deduplicate-mail = Gộp thư trùng
settings-deduplicate-mail-detail = Khi cùng một thư đến nhiều tài khoản của bạn, Tất cả hộp thư đến chỉ hiện một dòng và chỉ báo một lần. Thao tác của bạn áp dụng cho mọi bản.
settings-pictures = Ảnh hồ sơ

# The mail text size's names, in Settings and over each message.
settings-text-size-small = Nhỏ
settings-text-size-default = Mặc định
settings-text-size-medium = Vừa
settings-text-size-large = Lớn
settings-text-size-extra-large = Rất lớn
settings-text-size-huge = Cực lớn
settings-text-size-largest = Lớn nhất
# The popover's line and a notice: { $size } is the size's name ("Large text size").
settings-text-size-named = Cỡ chữ: { $size }
settings-text-size-back-to-default = Về mặc định

# The app icons' names (Settings › Appearance › App Icon).
settings-app-icon-hitechcloud-mail = Tự động
settings-app-icon-hitechcloud-mail-light = HiTechCloud Mail Sáng
settings-app-icon-hitechcloud-mail-dark = HiTechCloud Mail Tối
settings-app-icon-detail = Hiện trên { -dock }, cả khi HiTechCloud Mail đã đóng.

# Settings › Privacy & Security › Contacts and Profile Pictures

settings-contacts = Danh bạ
settings-apple-contacts = Danh bạ Apple
# The buttons under what went wrong with Apple Contacts.
settings-contacts-try-again = Thử lại
settings-contacts-allow = Cho phép truy cập
settings-contacts-open-settings = Mở Cài đặt hệ thống
settings-encrypted-dns = DNS mã hoá
settings-encrypted-dns-detail = Khi tìm ảnh, truy vấn DNS được gửi đến 1.1.1.1 qua HTTPS.

# Settings › Reading

settings-mark-read = Đánh dấu đã đọc
settings-mark-read-opened = Khi mở
settings-mark-read-after = Sau { $n } giây
settings-mark-read-manually = Thủ công
settings-space-next-unread = Nhấn Space để mở thư chưa đọc tiếp theo
settings-space-next-unread-detail = Khi đã đọc đến cuối thư, Space chuyển sang cuộc trò chuyện chưa đọc tiếp theo.
settings-attachments = Hiện tệp đính kèm
settings-attachments-below = Bên dưới thư
settings-attachments-above = Bên trên thư
settings-original = Hiện định dạng gốc
settings-original-detail = Nhấn ⇧V để đổi cho riêng một thư.
settings-images = Tải ảnh từ xa
settings-images-detail = Ảnh có thể cho người gửi biết bạn đã mở thư của họ.
# A list of senders (email addresses) and domains whose remote images load although the switch above is off.
settings-images-from = Luôn tải ảnh từ
settings-images-from-what = Ảnh từ xa của họ vẫn được tải khi Tải ảnh từ xa đang tắt, nếu thư được chứng thực là do họ gửi.
settings-images-from-how = Để thêm người gửi hoặc tên miền, hãy chọn Luôn tải từ trong phần Tải ảnh ở một thư của họ.
settings-images-from-none = Chưa có ai
settings-images-from-remove = Gỡ
settings-reader-images = Hiện ảnh trong chế độ đọc
settings-reader-images-detail = Tắt để chỉ đọc chữ. Thư có ảnh vẫn có thể hiện ảnh khi bạn muốn.
settings-dark-emails = Làm tối thư khi dùng chủ đề tối
settings-dark-emails-detail = Ảnh vẫn giữ nguyên màu.

# Settings › Composing

settings-undo-send = Hoàn tác gửi
settings-undo-send-off = Tắt
settings-quote = Kèm thư gốc khi trả lời
settings-done-after-answer = Đánh dấu xong sau khi trả lời hoặc chuyển tiếp
settings-done-after-answer-detail = Sau khi thư được gửi, cuộc trò chuyện rời hộp thư đến, như khi bạn chọn Xong.
settings-attachment-reminder = Nhắc đính kèm tệp
settings-attachment-reminder-detail = Hỏi lại trước khi gửi nếu thư có nhắc đến tệp đính kèm nhưng chưa có tệp nào.
settings-compose-in-window = Mở thư mới và thư trả lời trong cửa sổ mới
settings-send-from = Gửi thư mới từ
settings-send-from-detail = Dùng khi ở Tất cả hộp thư đến và khi mở liên kết từ ứng dụng khác. Khi đang xem một tài khoản, thư gửi từ địa chỉ của tài khoản đó.

# Settings › Composing › Addresses

settings-addresses = Địa chỉ
settings-addresses-no-account = Hãy thêm tài khoản để gửi thư từ các địa chỉ khác của tài khoản đó.
settings-addresses-account = Tài khoản
settings-addresses-account-gmail = Các địa chỉ có thể dùng để gửi thư từ tài khoản này, theo danh sách của Gmail.
settings-addresses-account-jmap = Các địa chỉ có thể dùng để gửi thư từ tài khoản này, theo danh sách của máy chủ, cùng các địa chỉ bạn thêm.
settings-addresses-account-other = Các địa chỉ khác dùng để gửi thư từ tài khoản này. Khi trả lời, thư được gửi từ chính địa chỉ đã nhận.
settings-addresses-name = Tên của bạn
settings-addresses-name-detail = Tên này đi kèm khi gửi thư từ địa chỉ này, ví dụ “Nguyễn Văn An <an@example.com>”. Để trống nếu chỉ muốn hiện địa chỉ.
# Settings › Composing › Addresses: addresses every message of the account goes to as Bcc.
settings-always-bcc = Luôn gửi Bcc
settings-always-bcc-detail = Mọi thư gửi từ tài khoản này, kể cả thư trả lời và chuyển tiếp, đều gửi Bcc đến các địa chỉ này. Phân cách bằng dấu phẩy. Muốn bỏ một địa chỉ ở riêng một thư, hãy gỡ khỏi ô Bcc của thư đó.
# { $address } is where replies go.
settings-addresses-reply-to = Thư trả lời gửi về { $address }
# A pill beside an address that Gmail lists.
settings-addresses-from-gmail = Từ Gmail
# A pill: { $server } is the SMTP server Gmail sends the address's mail through.
settings-addresses-via = Qua { $server }
# A pill: { $server } is the provider's name ("Fastmail").
settings-addresses-from-server = Từ { $server }
settings-addresses-gmail-default = Thư mới dùng địa chỉ này, như trong Gmail.
# Settings › Composing › Addresses: a pill on the address new messages start from, and the button that makes another address it.
settings-addresses-default = Mặc định
settings-addresses-make-default = Đặt làm mặc định
settings-addresses-default-detail = Thư mới dùng địa chỉ này, cả trong tài khoản này và ở Tất cả hộp thư đến.
settings-addresses-remove = Gỡ địa chỉ
settings-addresses-unaligned = Thư từ địa chỉ này được gửi qua máy chủ của Gmail, nên có thể bị một số người nhận xem là thư rác. Trong Gmail, hãy đặt gửi qua máy chủ SMTP riêng của địa chỉ, hoặc thêm Gmail vào SPF và DKIM của tên miền.
settings-addresses-add-gmail = Thêm địa chỉ
settings-addresses-add-gmail-detail = Trước tiên Gmail sẽ xác minh địa chỉ là của bạn. Khi xong, địa chỉ tự hiện trong HiTechCloud Mail.
settings-addresses-open-gmail = Mở cài đặt Gmail
settings-addresses-add = Thêm
# Under the card of addresses.
settings-addresses-caption-gmail = Các địa chỉ này lấy từ mục Gửi thư bằng địa chỉ trong Gmail và luôn khớp với mục đó. Gmail chỉ gửi từ một địa chỉ sau khi địa chỉ đã được xác nhận ở đó.
settings-addresses-caption-jmap = Trước tiên, hãy thêm địa chỉ làm danh tính gửi trong cài đặt của nhà cung cấp. Khi xong, địa chỉ tự hiện trong HiTechCloud Mail. Địa chỉ bạn tự nhập chỉ gửi được khi có danh tính gửi tương ứng.
settings-addresses-caption-other = Trước tiên, hãy thiết lập địa chỉ với nhà cung cấp thư của bạn. HiTechCloud Mail gửi thư qua máy chủ của tài khoản này. Nếu máy chủ không nhận ra địa chỉ, máy chủ có thể từ chối thư hoặc gửi từ địa chỉ chính của bạn.
# Why an address typed in could not be added.
settings-addresses-not-an-address = Đây không phải là địa chỉ email.
settings-addresses-own-address = Đây là địa chỉ chính của tài khoản.
settings-addresses-already-there = Địa chỉ này đã có sẵn.

# Settings › Composing › Signatures

settings-signatures = Chữ ký
settings-signatures-by-address = Chữ ký theo địa chỉ
settings-signature-gmail-own = Gmail có chữ ký cho địa chỉ này. Bạn có thể dùng làm mặc định cho tài khoản.
settings-signature-use-gmail = Dùng chữ ký Gmail
settings-signature-use-gmail-tip = Thêm chữ ký mà Gmail có cho địa chỉ này
settings-signature-account-default = Mặc định của tài khoản
settings-signature-none = Không có chữ ký
settings-signatures-no-account = Hãy thêm tài khoản để tạo chữ ký.
settings-signatures-account = Mỗi tài khoản có chữ ký riêng, cùng các chữ ký dùng chung.
# A notice: { $n } is how many signatures an account can have.
settings-signature-limit = Mỗi tài khoản có tối đa { $n } chữ ký.
settings-signature-new = Chữ ký mới
# A new account's first signature. Keep the word "HiTechCloud Mail" as it is: it becomes a link to hitechcloud.vn.
settings-signature-sent-with = Gửi bằng HiTechCloud Mail
# Beside the default signature, and its badge.
settings-signature-default = Mặc định
settings-signature-make-default = Đặt làm mặc định
settings-signature-none-detail-empty = Thư từ tài khoản này không có chữ ký. Chọn Chữ ký mới để tạo.
settings-signature-none-detail = Thư mới từ tài khoản này không có sẵn chữ ký. Bạn có thể chọn chữ ký khi soạn thư bất cứ lúc nào.
settings-signature-shared = Dùng cho mọi tài khoản
settings-signature-shared-detail = Mọi tài khoản dùng chung chữ ký này. Thay đổi ở đây áp dụng cho tất cả.
# Over the signature's name field (shown in capitals).
settings-signature-name = Tên
settings-signature-delete = Xoá chữ ký
# The editor's three forms.
settings-signature-text = Văn bản
settings-signature-html = HTML
settings-signature-preview = Xem trước
settings-signature-mode-a11y = Định dạng chữ ký
settings-signature-text-hint = Định dạng như khi soạn thư: { -mod }B, { -mod }I, { -mod }U và { -mod }K để chèn liên kết.
settings-signature-html-hint = Mã lệnh, biểu mẫu và liên kết không an toàn sẽ bị loại bỏ khi lưu.
settings-signature-preview-hint = Ảnh được lưu trên { -device } này.
# In place of the line above, when a picture the signature links to has no copy to show.
# Add picture… and Refresh images are the buttons beside it.
settings-signature-image-private = Không tải được một ảnh: địa chỉ của ảnh nằm trong mạng riêng. Dùng Thêm ảnh… để thêm ảnh từ tệp.
settings-signature-image-failed = Không tải được một ảnh. Kiểm tra địa chỉ của ảnh, hoặc thử lại bằng Làm mới ảnh.
settings-signature-refresh-images = Làm mới ảnh
# Writing help in Settings › Composing: the sparkles in the signature's toolbar turn
# its body into a chat that makes the signature (a tooltip).
settings-signature-ai-tip = Tạo bằng trợ giúp viết
# The chat's field: before there is a signature, then to change it.
settings-signature-ai-placeholder = Mô tả chữ ký: tên, chức danh, điện thoại, liên kết…
settings-signature-ai-change = Yêu cầu thay đổi: nhỏ hơn, thêm liên kết, hai cột…
# Under the chat, before the first ask.
settings-signature-ai-hint = Cho biết chữ ký cần có gì: tên, chức danh, công ty, điện thoại, trang web và màu sắc. Nếu có logo, hãy nhập địa chỉ https:// của ảnh. Mỗi câu trả lời sẽ thay chữ ký hiện tại, và Hoàn tác đưa về bản trước đó.
# The chat's buttons: ask, and stop while it writes.
settings-signature-ai-go = Tạo
settings-signature-ai-stop = Dừng
settings-signature-ai-writing = Đang viết chữ ký…
# { $provider }: a company ("Anthropic") or a service's address.
settings-signature-ai-notice = Nội dung bạn yêu cầu và chữ ký hiện tại sẽ được gửi đến { $provider }, theo điều khoản của họ. Bạn chỉ được hỏi một lần.
# On the signature writing help made: back to the one before (a button and its tooltip).
settings-signature-ai-undo = Hoàn tác
settings-signature-ai-undo-tip = Quay lại chữ ký trước khi trợ giúp viết thay đổi
settings-signature-html-only = Chữ ký này có mã HTML mà trình soạn văn bản không giữ được. Hãy sửa ở dạng HTML.
settings-signature-edit-html = Sửa ở dạng HTML
settings-signature-empty = Chữ ký này đang trống.
settings-signature-placeholder = Viết chữ ký của bạn…
# Pictures in the signature's text (a logo), added from the row under its editor. They
# are sent inside each message, not as attachments.
settings-signature-picture = Ảnh
settings-signature-picture-detail = Logo hoặc ảnh dạng PNG, JPEG, GIF hay WebP, chèn tại vị trí con trỏ. Kéo để di chuyển, nhấp để đổi kích thước. Ảnh nằm ngay trong thư, không phải tệp đính kèm.
settings-signature-picture-add = Thêm ảnh…
# On the button while the chosen file is being prepared.
settings-signature-picture-adding = Đang thêm…
# The Open dialog's button.
settings-signature-picture-prompt = Chọn
# Why the file chosen could not be the picture.
settings-signature-picture-unreadable = Không đọc được tệp.
settings-signature-picture-too-large = Tệp này lớn hơn 10 MB. Hãy chọn tệp nhỏ hơn.
settings-signature-picture-not-picture = HiTechCloud Mail không dùng được tệp này. Hãy chọn ảnh PNG, JPEG, GIF hoặc WebP.
settings-signature-picture-too-detailed = Ảnh này quá nhiều chi tiết để làm chữ ký. Nên dùng logo đơn giản hơn.
settings-signature-picture-not-saved = Không lưu được ảnh trên { -device } này.

# The dialog before deleting a signature. { $name } is its name.
settings-signature-delete-title = Xoá “{ $name }”?
settings-signature-delete-shared = Đây là chữ ký dùng chung nên mọi tài khoản sẽ mất chữ ký này. Thư đã gửi và thư nháp vẫn giữ nguyên.
settings-signature-delete-detail = Thư mới sẽ không dùng được chữ ký này nữa. Thư đã gửi và thư nháp vẫn giữ nguyên.
settings-signature-delete-confirm = Xoá

# Settings › Shortcuts
# { $preset } is a set of keys to start from, named after an app: HiTechCloud Mail, Gmail, Apple
# Mail or Outlook.

settings-shortcuts-keys-like = Phím tắt giống như
# Under "Keys like": how many shortcuts were changed from the preset's.
settings-shortcuts-changed-from = Đã đổi { $n } phím tắt so với { $preset }
# The dialog before putting every shortcut back.
settings-shortcuts-reset-title = Đặt lại mọi phím tắt?
settings-shortcuts-reset-confirm = Đặt lại
settings-shortcuts-reset-own = { $n } phím tắt bạn đã đổi sẽ trở về phím ban đầu.
settings-shortcuts-reset-to = { $n } phím tắt bạn đã đổi sẽ trở về phím của { $preset }.
# The dialog before taking another preset's keys over keys changed by hand.
settings-shortcuts-preset-title = Dùng phím tắt của { $preset }?
settings-shortcuts-preset-confirm = Dùng của { $preset }
settings-shortcuts-preset-detail = { $n } phím tắt bạn đã đổi cũng sẽ chuyển sang phím của { $preset }.

# Settings › Notifications

settings-notify = Báo cho tôi khi có thư mới
settings-mute-new-mail = Tắt thông báo thư mới
settings-mute-spaces = Tắt thông báo của Không gian
# Under a switch the system's settings keep from working.
settings-notifications-blocked = Thông báo của HiTechCloud Mail đang tắt trong { -notification-settings }.
# Setup in the macOS Notifications pane. Allow Notifications is the system switch.
settings-notification-send-test = Gửi thử
settings-notification-testing = Đang chờ hệ thống…
settings-notification-failed = Không gửi được thông báo. Hãy kiểm tra cài đặt hệ thống.
settings-guide-ask = Cho phép thông báo thư mới
settings-guide-ask-detail = { -os } sẽ hỏi bạn có cho phép HiTechCloud Mail gửi thông báo trên { -device } của bạn không.
settings-guide-allow = Xin quyền
settings-guide-prompt = Đang chờ cấp quyền
settings-guide-prompt-detail = Chọn Cho phép trong yêu cầu thông báo của { -os }.
settings-guide-checking = Đang kiểm tra cài đặt thông báo…
settings-guide-bundle = Mở HiTechCloudMail.app để thiết lập thông báo.
settings-guide-unavailable = Không truy cập được cài đặt thông báo
settings-guide-manual = Mở Cài đặt hệ thống › Thông báo › HiTechCloud Mail, rồi quay lại đây.
settings-guide-blocked = Thông báo của HiTechCloud Mail đang tắt trên { -device } này
settings-guide-still-blocked = Thông báo vẫn đang tắt trong Cài đặt hệ thống
settings-guide-still-quiet = Biểu ngữ vẫn đang tắt trong Cài đặt hệ thống
settings-guide-allow-detail = Trong Cài đặt hệ thống › Thông báo › HiTechCloud Mail, bật Cho phép thông báo. Quay lại đây để thử.
settings-guide-quiet = Biểu ngữ đang tắt
settings-guide-banner-detail = Trong Cài đặt hệ thống › Thông báo › HiTechCloud Mail, chọn Biểu ngữ hoặc Cảnh báo. Quay lại đây để thử.
settings-guide-open = Mở Cài đặt hệ thống
settings-guide-check = Kiểm tra lại
settings-guide-ready = Đã cho phép thông báo
settings-guide-sample = Đây là thông báo thử từ HiTechCloud Mail.
settings-guide-test-detail = Gửi một biểu ngữ thử, không dùng thư nào của bạn.
settings-guide-confirm = Bạn có thấy biểu ngữ thử không?
settings-guide-seen = Có, tôi đã thấy
settings-guide-not-seen = Không
settings-guide-done = Thông báo đang hoạt động
settings-guide-missing = Kiểm tra chế độ Tập trung và cài đặt biểu ngữ
settings-guide-focus = Trong Trung tâm điều khiển, xem chế độ Tập trung có đang tắt thông báo của HiTechCloud Mail không. Trong Cài đặt hệ thống › Thông báo › HiTechCloud Mail, chọn Biểu ngữ hoặc Cảnh báo. Sau đó thử lại.
settings-notify-about = Thông báo về
settings-notify-inbox = Hộp thư đến
settings-notify-all-folders = Tất cả thư mục
settings-notify-all-folders-detail = Gồm cả thư mục và nhãn của riêng bạn. Không gồm Thư rác, Thùng rác và Đã gửi.
# Under Notify about, while some labels or folders are muted (their right-click menu's
# Mute notifications): a heading and its line, then a chip for each, whose × unmutes it,
# and an Add chip. The longer line is said when one of them is a label, which can be on
# mail that stays in the inbox.
settings-notify-except = Ngoại trừ
settings-notify-except-detail = Thư ở những nơi này không bao giờ có thông báo.
settings-notify-except-detail-inbox = Thư ở những nơi này không bao giờ có thông báo, kể cả khi nằm trong Hộp thư đến.
settings-notify-except-add = Thêm
# A chip's × for screen readers. { $name } is the label's or folder's name.
settings-notify-unmute = Bật lại thông báo của { $name }
# After a label or folder whose new mail never notifies: in the list to mute one from, and
# said after its name in the sidebar.
settings-notify-muted = Đã tắt thông báo
# A muted folder's chip with Notify about: Inbox, dimmed: mail filed in a folder does not
# notify then anyway. { $name } is its name.
settings-notify-except-idle = { $name } chỉ có tác dụng khi chọn Tất cả thư mục: hiện giờ thư trong thư mục này vốn không có thông báo.
settings-sound = Phát âm thanh
settings-sound-hear = Nghe thử
settings-notification-pictures = Hiện ảnh người gửi
# The group of switches for the buttons on a new mail's notification.
settings-notification-buttons = Nút trên thông báo
settings-badge = Hiện số trên biểu tượng ứng dụng
# macOS: the unread count beside HiTechCloud Mail's icon in the menu bar, and why it is greyed out
# while that icon is off (Settings › General).
settings-menu-bar-count = Hiện số thư chưa đọc trên thanh menu
settings-menu-bar-count-off = Để dùng, hãy bật Hiện HiTechCloud Mail trên thanh menu trong mục Chung.
settings-badge-counts = Phạm vi đếm trên biểu tượng
settings-badge-spaces = Không gian được đếm trên biểu tượng

# Settings › Privacy & Security

settings-mail-here = Thư trên { -device } này
settings-keep-mail = Thời gian giữ thư trên { -device } này
settings-keep-mail-every = Áp dụng cho mọi tài khoản. Bạn có thể đặt riêng cho từng tài khoản tại trang của tài khoản đó trong mục Tài khoản.
# How far back mail is kept.
settings-keep-weeks = { $n } tuần
settings-keep-months = { $n } tháng
settings-keep-years = { $n } năm
settings-keep-everything = Toàn bộ thư
settings-clear = Xoá thư lưu trên { -device } này
settings-clear-detail = Thư của bạn vẫn còn trên máy chủ và sẽ tải lại khi cần.
settings-clear-detail-contacts = Thư của bạn vẫn còn trên máy chủ và sẽ tải lại khi cần. Dữ liệu HiTechCloud Mail lưu từ Danh bạ Apple cũng bị xoá, và Danh bạ Apple sẽ tắt.
settings-clear-button = Xoá
# Privacy's Clear: every account's mail.
settings-clear-all-button = Xoá tất cả
# The Clear button once clicked, asking for a second click.
settings-clear-armed = Nhấp lần nữa để xoá
# Every account's mail on this device. { $size } is a size such as "4.8 GB".
settings-used = Dung lượng đã dùng trên { -device } này
# { $messages } is settings-messages; { $accounts } is how many accounts.
settings-used-detail = { $messages } trong { $accounts } tài khoản
# How many messages are kept. { $count } is the number, written for the language.
settings-messages =
    { $n ->
       *[other] { $count } thư
    }
# The storage bar's key. { $size }, { $free } and { $total } are sizes such as "4.8 GB".
settings-storage-hitechcloud-mail = HiTechCloud Mail · { $size }
settings-storage-this-account = Tài khoản này · { $size }
settings-storage-other-accounts = Tài khoản khác · { $size }
settings-storage-other-apps = Ứng dụng khác · { $size }
settings-storage-free = Còn trống · { $free } trên { $total }
settings-usage-counts = Đếm lượt dùng ẩn danh
settings-usage-counts-detail = Mỗi lần mở, ứng dụng gửi một lượt đếm kèm phiên bản ứng dụng và { -os }: không có mã định danh, không có địa chỉ, không có gì về thư của bạn. Nhờ đó chúng tôi biết có bao nhiêu người dùng HiTechCloud Mail.
# What HiTechCloud Mail does to keep mail private, under the settings.
settings-fact-encrypted = Mã hoá trên ổ đĩa
settings-fact-encrypted-detail =
    { $os ->
        [macos] Thư trên { -device } này được khoá bằng một khoá chỉ lưu trong Chuỗi khoá của bạn.
        [windows] Thư trên { -device } này được khoá bằng một khoá chỉ lưu trong Trình quản lý thông tin xác thực của Windows.
       *[linux] Thư trên { -device } này được khoá bằng một khoá chỉ lưu trong vòng khoá đăng nhập của bạn.
    }
settings-fact-sign-ins =
    { $os ->
        [macos] Thông tin đăng nhập nằm trong Chuỗi khoá
        [windows] Thông tin đăng nhập nằm trong Trình quản lý thông tin xác thực
       *[linux] Thông tin đăng nhập nằm trong vòng khoá
    }
settings-fact-sign-ins-detail = Mật khẩu và thông tin đăng nhập không bao giờ được ghi ra tệp.
settings-fact-scopes = Chỉ những quyền cần thiết
settings-fact-scopes-detail = HiTechCloud Mail xin quyền đọc, sắp xếp và gửi thư. Quyền xoá vĩnh viễn được hỏi riêng một lần.
settings-fact-safe = Thư hiển thị an toàn
settings-fact-safe-detail = Mã lệnh trong thư không bao giờ chạy, liên kết mở trong trình duyệt. Ảnh từ xa có thể cho người gửi biết bạn đã mở thư, nên bạn tự quyết định trong Cài đặt › Đọc thư.
settings-shortcuts-how = Nhấp vào phím tắt để đổi. Nhấn Esc để huỷ.
settings-shortcuts-search-clear = Xoá
settings-shortcuts-no-match = Không có phím tắt phù hợp
# { $query } is what was typed in the search.
settings-shortcuts-no-match-detail = Không có mục nào tên “{ $query }”. Hãy thử từ khác.
settings-shortcuts-reset-all = Đặt lại mọi phím tắt
# In a shortcut's field while its new key is typed.
settings-shortcuts-type = Nhấn phím tắt
settings-shortcuts-no-key = Chưa có phím
# The tooltip of a shortcut's reset button (its own keys follow).
settings-shortcuts-reset-one = Đặt lại
settings-shortcuts-replace = Thay
# The actions that have a key typed: { $one } and { $two } are their names.
settings-shortcuts-two = { $one } và { $two }
settings-shortcuts-more = { $one }, { $two } và { $n } mục khác
# { $key } is the keys, { $names } the actions that have them.
settings-shortcuts-take-back = Phím ban đầu ({ $key }) đang được dùng cho { $names }. Lấy lại?
settings-shortcuts-replace-question = { $key } đang được dùng cho { $names }. Thay?
# A key typed for an action that needs a modifier.
settings-shortcuts-needs-chord =
    { $os ->
        [macos] Hãy dùng phím kèm ⌘ hoặc ⌃ ở đây để không gõ nhầm vào thư.
       *[other] Hãy dùng phím kèm Ctrl ở đây để không gõ nhầm vào thư.
    }
# { $key } is the key typed, { $name } what it does already.
settings-shortcuts-fixed = { $key } là phím của { $name } và không thể đổi.

# Settings › About

# { $version } is HiTechCloud Mail's version ("1.2.0").
settings-about-version = Phiên bản { $version }
# { $status } is what the last check for a new version found.
settings-about-version-status = Phiên bản { $version } · { $status }
settings-about-restart = Khởi động lại để cập nhật
settings-about-update-now = Cập nhật ngay
settings-about-updating = Đang cập nhật…
settings-about-check = Kiểm tra bản cập nhật
settings-about-checking = Đang kiểm tra…
settings-about-website = Mở trang web
# Opens the newsletter question again.
settings-about-news = Nhận tin về HiTechCloud Mail
settings-about-privacy = Quyền riêng tư
settings-about-terms = Điều khoản

# Settings › Appearance › Profile Pictures: where sender pictures come from.
settings-source-apple-detail = Ảnh trên thẻ của người đó trong danh bạ của bạn. Chỉ đọc trên { -device } này và không gửi đi đâu.
settings-source-business = Logo doanh nghiệp
settings-source-business-detail = Logo của chính công ty, chỉ hiện trên thư được chứng thực là do công ty đó gửi.
settings-source-gravatar = Gravatar
settings-source-gravatar-detail = Ảnh mà mỗi người đặt trên Gravatar. Gravatar nhận mã băm của địa chỉ họ, có thể dùng để đối chiếu ra địa chỉ, và địa chỉ IP của bạn.
settings-source-website = Biểu tượng trang web
settings-source-website-detail = Biểu tượng của trang web công ty người gửi. Trang web đó thấy địa chỉ IP của bạn.
settings-source-google = Biểu tượng từ Google
settings-source-google-detail = Vẫn là biểu tượng đó nhưng lấy từ Google, dành cho các trang web chặn ứng dụng. Google thấy tên miền của người gửi và địa chỉ IP của bạn.
# A picture in a signature's preview not downloaded yet; { $alt } is its description.
settings-signature-image = Ảnh
settings-signature-image-alt = Ảnh: { $alt }

# Settings › Accounts › an account's page (its pencil button).
settings-account-edit = Sửa tài khoản
# What the user calls the account, shown in the sidebar instead of its address.
settings-account-nickname = Tên
settings-account-nickname-detail = Hiện ở thanh bên thay cho địa chỉ. Không bao giờ gửi đi.
settings-account-color = Màu
settings-account-color-detail = Tô màu mục đang chọn ở thanh bên khi bạn xem tài khoản này. Cũng dùng để đánh dấu thư của tài khoản khi bật Màu tài khoản trong mục Giao diện.
settings-account-avatar-color = Màu ảnh đại diện
settings-account-avatar-color-detail = Nền sau chữ cái đầu tên bạn ở những nơi không có ảnh, kể cả trên thư của bạn.
# A picker on each account's page. Gmail's categories are its own; another account's inbox is sorted on this device.
settings-inbox-categories = Danh mục hộp thư đến
settings-inbox-categories-detail = Các danh mục (Cá nhân, Thông báo, Bản tin) hoặc Quan trọng và Khác.
# A switch on a Gmail account's page, under Inbox categories. Primary is Gmail's own category.
settings-gmail-sorting = Phân loại cả trên Gmail
settings-gmail-sorting-detail = Chuyển thư tự động ra khỏi mục Chính ngay trong Gmail, và cho bạn chọn nơi xếp thư của từng người gửi.
# A switch on an account's page, shown while its inbox categories are on. Its detail line names the categories that still notify.
settings-important-only = Chỉ thông báo thư quan trọng
settings-important-only-categories = Chỉ Cá nhân và Thông báo.
settings-important-only-important = Chỉ Quan trọng.
settings-mailbox-behaviors = Vai trò của các hộp thư
settings-mailbox-behavior = Vai trò của hộp thư
settings-mailbox-archive = Lưu trữ
settings-mailbox-archive-detail = Nơi chứa thư bạn đánh dấu xong. Hiện ở mục Xong trên thanh bên, không nằm trong Thư mục.
settings-mailbox-trash = Thùng rác
settings-mailbox-spam = Thư rác
settings-mailbox-sent = Đã gửi
settings-mailbox-drafts = Thư nháp
settings-mailbox-server = Mặc định của máy chủ
settings-mailbox-default = { $name } (mặc định)
settings-mailbox-all-mail = Tất cả thư
settings-mailbox-gmail-detail = Khi lưu trữ có thể gắn thêm một nhãn. Gmail vẫn dùng Thùng rác, Thư rác, Đã gửi và Thư nháp của Gmail.
settings-mailbox-missing = Thư mục đã chọn không còn trên máy chủ nên đang dùng thư mục mặc định.
settings-mailbox-emptied = Khi dọn sạch, mọi thứ trong thư mục này sẽ bị xoá vĩnh viễn.
# Asked before a folder picked on an account's page becomes Trash or Spam.
settings-mailbox-trash-title = Dùng “{ $folder }” làm Thùng rác?
settings-mailbox-spam-title = Dùng “{ $folder }” làm Thư rác?
settings-mailbox-use-trash = Dùng làm Thùng rác
settings-mailbox-use-spam = Dùng làm Thư rác
# The group title above signing in again.
settings-account-sign-in = Đăng nhập
settings-account-change-servers = Đổi máy chủ
# { $incoming } and { $outgoing } are the account's IMAP and SMTP server names.
settings-account-servers-detail = Máy chủ nhận { $incoming }, máy chủ gửi { $outgoing }. Khi bạn đổi máy chủ hoặc mật khẩu, HiTechCloud Mail sẽ kiểm tra trước khi lưu.
settings-account-token-detail = Đăng nhập bằng token API của Fastmail. Hãy tạo token mới nếu token cũ không còn dùng được.
settings-account-password-detail = Đăng nhập bằng mật khẩu hoặc khoá API.
settings-account-sign-in-microsoft = Đăng nhập bằng Microsoft, trong trình duyệt.
settings-account-sign-in-google = Đăng nhập bằng Google, trong trình duyệt.
# The group title above a Microsoft account's shared mailboxes: Microsoft 365 mailboxes
# its user has Full Access to (such as support@), shown under Shared in the sidebar.
settings-account-shared = Hộp thư dùng chung
settings-account-shared-detail = Các hộp thư bạn có toàn quyền truy nhập (Full Access) trong Microsoft 365, chẳng hạn support@. Các hộp thư này hiện trong mục Dùng chung ở thanh bên.
settings-account-shared-add = Thêm
# On the Add button while HiTechCloud Mail checks with Microsoft that the mailbox can be opened.
settings-account-shared-checking = Đang kiểm tra…
settings-account-shared-remove = Gỡ hộp thư dùng chung
# The group title above the account's mail on this device.
settings-account-storage = Dung lượng
settings-account-storage-here = Trên { -device } này
# { $messages } is settings-messages; { $date } a month and year, such as "January 2025".
settings-account-storage-detail = { $messages }, lưu từ { $date }
settings-account-storage-nothing = Chưa lưu thư nào
settings-account-clear = Xoá thư đã lưu của tài khoản này
# { $size } is how much it frees, such as "1.2 GB".
settings-account-clear-detail = Giải phóng khoảng { $size }. Thư vẫn còn trên máy chủ và sẽ tải lại khi cần. Tài khoản vẫn đăng nhập.

## Assistants: apps like Claude or Cursor that use HiTechCloud Mail through MCP.

settings-assistants-loading = Đang tải…
settings-assistants-on = Cho phép trợ lý dùng HiTechCloud Mail
settings-assistants-on-detail = Claude, Cursor và các ứng dụng hỗ trợ MCP có thể truy cập những tài khoản bạn cho phép. Không có gì được chia sẻ cho đến khi bạn chọn mức quyền cho tài khoản.
settings-assistants-accounts = Tài khoản
settings-assistants-live = Đang dùng HiTechCloud Mail
settings-assistants-off = Tắt
settings-assistants-read = Đọc
settings-assistants-triage = Phân loại
settings-assistants-drafts = Soạn nháp
settings-assistants-send = Gửi
settings-assistants-off-detail = Trợ lý không thấy tài khoản này.
settings-assistants-read-detail = Trợ lý có thể tìm và đọc thư cùng tệp đính kèm.
settings-assistants-triage-detail = Thêm quyền lưu trữ, chuyển vào thùng rác, gắn sao, gắn nhãn và đánh dấu thư đã đọc hoặc chưa đọc.
settings-assistants-drafts-detail = Thêm quyền viết thư nháp. Thư chỉ được lưu, không được gửi.
settings-assistants-send-detail = Thêm quyền đề nghị gửi thư nháp. HiTechCloud Mail cho bạn xem từng thư, và thư chỉ được gửi khi bạn đồng ý.
# Settings › Assistants MCP: which files on this computer assistants may attach to their drafts.
settings-assistants-files = Tệp trên { -device } này
settings-assistants-files-label = Đính kèm vào thư nháp
settings-assistants-files-none = Không có
# The option that opens the folder picker; once a folder is chosen, the folder's name shows instead.
settings-assistants-files-folder = Chọn thư mục…
settings-assistants-files-any = Mọi tệp
settings-assistants-files-none-detail = Trợ lý chỉ đính kèm được tệp lấy từ thư của bạn và tệp văn bản do trợ lý viết.
# { $folder } is the chosen folder's whole path.
settings-assistants-files-folder-detail = Các tệp trong { $folder } và các thư mục con.
settings-assistants-files-any-detail = Mọi tệp bạn mở được, trừ tệp ẩn và các tệp riêng của hệ thống và ứng dụng.
settings-assistants-files-any-warning = Trợ lý có thể đính kèm bất kỳ tệp nào của bạn vào thư nháp, kể cả khi một thư bảo trợ lý làm vậy. Hãy xem kỹ từng tệp trước khi gửi.
# The button of the system's folder picker.
settings-assistants-files-choose = Cho phép
settings-assistants-api = REST API
settings-assistants-api-on = Cho phép chương trình dùng REST API
settings-assistants-api-on-detail = Tập lệnh và ứng dụng trên { -device } này có thể truy cập tài khoản của bạn bằng một khoá, mỗi tài khoản theo mức quyền ở trên.
# $why is the system's words, such as "Address already in use".
settings-assistants-api-problem = Không khởi động được REST API: { $why }
settings-assistants-api-key = Khoá
settings-assistants-api-key-none = Tạo một khoá để dùng API.
settings-assistants-api-key-made = Khoá mới sẽ thay khoá bạn đã tạo, khoá cũ sẽ không dùng được nữa.
settings-assistants-api-new-key = Sao chép khoá mới
settings-assistants-api-key-copied = Đã sao chép khoá. Hãy cất ở nơi an toàn: khoá sẽ không hiện lại.
settings-assistants-api-try = Dùng thử
settings-assistants-api-try-detail = Chạy lệnh này trong cửa sổ dòng lệnh, có kèm khoá của bạn.
settings-assistants-connect-title = Kết nối trợ lý
settings-assistants-claude-code = Chạy lệnh này một lần trong cửa sổ dòng lệnh để thêm HiTechCloud Mail vào Claude Code.
settings-assistants-copy = Sao chép
settings-assistants-copied = Đã sao chép. Dán vào nơi trợ lý yêu cầu.
settings-assistants-connect = Kết nối
settings-assistants-disconnect = Ngắt kết nối
settings-assistants-connected = { $name } đã kết nối với HiTechCloud Mail.
settings-assistants-not-connected = Thêm HiTechCloud Mail vào cài đặt của { $name }.
settings-assistants-not-installed = { $name } chưa được cài đặt trên máy tính này.
settings-assistants-restart-app = Đã kết nối. Khởi động lại ứng dụng đó để thấy HiTechCloud Mail.
settings-assistants-removed = Đã ngắt kết nối.
settings-assistants-status-connected = Đã kết nối
settings-assistants-status-ready = Chưa kết nối
settings-assistants-status-missing = Chưa cài đặt
settings-assistants-other = Ứng dụng khác
settings-assistants-other-detail = Dùng lệnh này cho bất kỳ ứng dụng nào chạy được máy chủ MCP cục bộ.
settings-assistants-clients = Trợ lý bạn đã phản hồi
settings-assistants-allowed = Đã cho phép
settings-assistants-refused = Không cho phép
settings-assistants-forget = Quên
settings-assistants-activity = Hoạt động gần đây
settings-assistants-activity-all = Tất cả hoạt động
settings-assistants-clear = Xoá nhật ký hoạt động
settings-assistants-clear-detail = Xoá bản ghi những việc trợ lý đã làm, không hoàn tác các việc đó.
settings-assistants-clear-button = Xoá
settings-assistants-clear-armed = Nhấp lần nữa để xoá
# { $name } is the assistant, such as "Claude".
settings-assistants-did-accounts = { $name } đã xem các tài khoản của bạn
settings-assistants-did-mailboxes = { $name } đã xem danh sách hộp thư
settings-assistants-did-list = { $name } đã xem danh sách cuộc trò chuyện
settings-assistants-did-search = { $name } đã tìm trong thư của bạn
settings-assistants-did-read = { $name } đã đọc một cuộc trò chuyện
settings-assistants-did-open = { $name } đã xem nội dung bạn đang mở
settings-assistants-did-attachments = { $name } đã xem tệp đính kèm
settings-assistants-did-change = { $name } đã sắp xếp cuộc trò chuyện
settings-assistants-did-draft = { $name } đã viết một thư nháp
settings-assistants-did-edit-draft = { $name } đã sửa một thư nháp
settings-assistants-did-delete-draft = { $name } đã xoá một thư nháp
settings-assistants-did-send = { $name } đã đề nghị gửi một thư nháp
settings-assistants-did-filters = { $name } đã xem danh sách bộ lọc
settings-assistants-did-add-filter = { $name } đã đề nghị thêm một bộ lọc
settings-assistants-did-delete-filter = { $name } đã đề nghị xoá một bộ lọc
settings-assistants-no-activity = Chưa có gì.
settings-assistants-was-refused = Đã từ chối
settings-assistants-failed = Không thành công
settings-assistants-facts = Quyền riêng tư và an toàn
settings-assistants-fact-provider-title = Thư của bạn được gửi đến nhà cung cấp trợ lý
settings-assistants-fact-provider = Thư mà trợ lý đọc được xử lý theo điều khoản của nhà cung cấp đó. HiTechCloud Mail không bao giờ dùng thư của bạn để huấn luyện AI.
settings-assistants-fact-send-title = Bạn duyệt từng thư
settings-assistants-fact-send = Không thư nào được gửi nếu bạn chưa đồng ý trong HiTechCloud Mail, và bạn vẫn có vài giây để hoàn tác sau khi gửi.
settings-assistants-fact-never-title = Có những việc trợ lý không được làm
settings-assistants-fact-injection-title = Thư có thể chứa chỉ dẫn
settings-assistants-fact-injection = Một thư có thể tìm cách ra lệnh cho trợ lý. Chỉ cấp cho mỗi tài khoản mức quyền cần thiết.

## Appearance › Sidebar: which mailboxes the sidebar shows.

settings-sidebar = Thanh bên
settings-sidebar-inbox-stays = Khi chỉ có một tài khoản, đây là lối vào hộp thư đến nên mục này luôn hiện.
settings-sidebar-titles = Luôn hiện tiêu đề các mục
settings-sidebar-titles-detail = Tiêu đề bị cuộn khuất sẽ nằm ở đầu hoặc cuối thanh bên. Nhấp vào tiêu đề để đến mục đó.
settings-sidebar-hidden-row = Hiện dòng cho hộp thư đã ẩn
settings-sidebar-hidden-row-detail = Cuối mỗi mục có dòng “4 mục đã ẩn” để hiện tạm các hộp thư đó. Nếu tắt, bạn bật lại hộp thư tại đây.
settings-smime = S/MIME
settings-smime-certificate = Chứng chỉ
settings-smime-certificate-detail = Ký số thư của bạn và đọc thư được mã hoá cho bạn. Nhập chứng chỉ dưới dạng tệp .p12 hoặc .pfx.
settings-smime-import = Nhập…
settings-smime-import-prompt = Nhập
settings-smime-import-button = Nhập
settings-smime-cancel = Huỷ
settings-smime-password = Mật khẩu của { $file }
settings-smime-password-detail = Mật khẩu đã đặt khi xuất tệp. HiTechCloud Mail lưu chứng chỉ trong { -secrets }, không lưu tệp hay mật khẩu của tệp.
settings-smime-password-placeholder = Mật khẩu
settings-smime-issued = Do { $issuer } cấp, có hiệu lực đến { $date }
settings-smime-remove = Gỡ
settings-smime-remove-ask = Gỡ chứng chỉ của { $address }?
settings-smime-remove-detail = Thư mã hoá bằng chứng chỉ này sẽ không mở được trên { -device } này cho đến khi bạn nhập lại.
settings-smime-sign = Ký số thư mới
settings-smime-sign-detail = Người nhận biết chắc thư do bạn gửi và chưa bị thay đổi.
settings-smime-encrypt = Mã hoá thư mới
settings-smime-encrypt-detail = Chỉ người nhận có chứng chỉ mới đọc được. HiTechCloud Mail sẽ có chứng chỉ của họ sau khi họ gửi cho bạn một thư đã ký số.
settings-smime-unreadable = Không đọc được tệp này.
settings-smime-wrong-password = Mật khẩu này không mở được tệp.
settings-smime-no-key = Tệp có chứng chỉ nhưng không có khoá riêng. Hãy xuất lại kèm khoá riêng.
settings-smime-not-for-mail = Chứng chỉ này không dùng để ký số hay mã hoá thư.
settings-smime-not-for-address = Chứng chỉ này thuộc về địa chỉ khác, không phải địa chỉ của tài khoản này.
settings-smime-expired = Chứng chỉ này đã hết hạn.
settings-smime-keychain = Không lưu được chứng chỉ vào { -secrets }.
settings-openpgp = OpenPGP
settings-openpgp-key = Khoá
settings-openpgp-key-detail = Ký số thư của bạn và đọc thư được mã hoá cho bạn. Tạo khoá mới, hoặc nhập khoá của bạn từ tệp .asc, .gpg hay .key.
settings-openpgp-create = Tạo khoá
settings-openpgp-creating = Đang tạo…
settings-openpgp-import = Nhập…
settings-openpgp-import-prompt = Nhập
settings-openpgp-import-button = Nhập
settings-openpgp-cancel = Huỷ
settings-openpgp-passphrase = Cụm mật khẩu của { $file }
settings-openpgp-passphrase-detail = Khoá này được bảo vệ bằng cụm mật khẩu. HiTechCloud Mail chỉ hỏi một lần và lưu khoá trong { -secrets }, không lưu tệp hay cụm mật khẩu.
settings-openpgp-passphrase-placeholder = Cụm mật khẩu
settings-openpgp-fingerprint = Dấu vân tay { $fingerprint }
settings-openpgp-details = { $algorithm }, tạo ngày { $created }
settings-openpgp-details-expires = { $algorithm }, tạo ngày { $created }, hết hạn ngày { $expires }
settings-openpgp-public = Khoá công khai
settings-openpgp-public-detail = Chia sẻ khoá này để người khác mã hoá thư gửi cho bạn và kiểm tra chữ ký số của bạn.
settings-openpgp-export = Xuất…
settings-openpgp-backup = Sao lưu khoá riêng
settings-openpgp-backup-detail = Ai có tệp này đều đọc được thư mã hoá cho bạn và ký số thay bạn. Hãy cất tệp ở nơi an toàn.
settings-openpgp-backup-button = Sao lưu…
settings-openpgp-backup-passphrase = Cụm mật khẩu cho bản sao lưu
settings-openpgp-backup-passphrase-detail = Dùng để bảo vệ tệp. Bạn sẽ cần cụm mật khẩu này khi nhập lại khoá. Để trống nếu muốn lưu khoá không có cụm mật khẩu.
settings-openpgp-backup-file = khoa-rieng
settings-openpgp-save = Lưu…
settings-openpgp-saved = Đã lưu { $name }.
settings-openpgp-not-saved = Không lưu được tệp: { $error }
settings-openpgp-remove = Gỡ
settings-openpgp-remove-ask = Gỡ khoá OpenPGP của { $address }?
settings-openpgp-remove-detail = Thư mã hoá bằng khoá này sẽ không mở được trên { -device } này cho đến khi bạn nhập lại. Nếu đây là bản duy nhất, hãy sao lưu trước.
settings-openpgp-scheme = Thư mới dùng
settings-openpgp-scheme-detail = Tài khoản này có cả chứng chỉ S/MIME và khoá OpenPGP. Chọn loại dùng để ký số và mã hoá thư mới.
settings-openpgp-sign = Ký số thư mới bằng OpenPGP
settings-openpgp-sign-detail = Người nhận biết chắc thư do bạn gửi và chưa bị thay đổi.
settings-openpgp-encrypt = Mã hoá thư mới bằng OpenPGP
settings-openpgp-encrypt-detail = Chỉ những người nhận mà HiTechCloud Mail đã có khoá OpenPGP mới đọc được.
settings-openpgp-unreadable = Tệp này không phải là khoá OpenPGP.
settings-openpgp-wrong-passphrase = Cụm mật khẩu này không mở được khoá.
settings-openpgp-no-secret = Đây là khoá công khai. Hãy nhập khoá riêng để ký số và đọc thư đã mã hoá.
settings-openpgp-not-for-address = Khoá này thuộc về địa chỉ khác, không phải địa chỉ của tài khoản này.
settings-openpgp-unusable = Khoá này đã hết hạn, đã bị thu hồi hoặc không dùng được.
settings-openpgp-keychain = Không lưu được khoá vào { -secrets }.
settings-openpgp-not-created = Không tạo được khoá: { $error }
settings-openpgp-people = Khoá OpenPGP của người khác
settings-openpgp-people-detail = Các khoá HiTechCloud Mail dùng để mã hoá thư gửi cho họ và kiểm tra chữ ký số của họ.
settings-openpgp-people-import-title = Nhập khoá công khai
settings-openpgp-people-empty = Chưa có khoá nào
settings-openpgp-people-empty-detail = Khoá xuất hiện ở đây khi bạn nhập khoá, tìm thấy khoá lúc soạn thư hoặc thêm khoá từ một thư.
settings-openpgp-people-added = Đã thêm { $count } khoá.
settings-openpgp-origin-imported = Đã nhập
settings-openpgp-origin-autocrypt = Từ thư của họ
settings-openpgp-origin-wkd = Từ tên miền của họ
settings-openpgp-origin-keyserver = Từ keys.openpgp.org
settings-openpgp-origin-attached = Đính kèm trong thư
settings-openpgp-origin-manual = Do bạn thêm
settings-openpgp-trust-unverified = Chưa xác minh
settings-openpgp-trust-verified = Đã xác minh
settings-openpgp-trust-changed = Đã thay đổi
settings-openpgp-verify = Xác minh…
settings-openpgp-verify-ask = So sánh dấu vân tay này với { $address }
settings-openpgp-verify-detail = Hãy nhờ họ đọc dấu vân tay của họ cho bạn, gặp trực tiếp hoặc qua điện thoại. Chỉ đánh dấu đã xác minh khi mọi nhóm ký tự đều khớp.
settings-openpgp-mark-verified = Đánh dấu đã xác minh
settings-openpgp-remove-key-ask = Gỡ khoá của { $address }?
settings-openpgp-remove-key-detail = Không thể mã hoá thư gửi đến { $address } cho đến khi HiTechCloud Mail lại có khoá của họ.

## Conversations' notes (Appearance).
settings-notes = Ghi chú
settings-row-notes = Hiện ghi chú trong danh sách
settings-row-notes-detail = Mỗi ghi chú hiện dưới thư tương ứng trong danh sách.
settings-note-color = Màu ghi chú
settings-note-color-detail = Dùng cho ghi chú trong danh sách và trong thư đang mở.

# Settings › Shortcuts: the list of quick actions, and what they are.
settings-quick-actions = Thao tác nhanh
settings-quick-actions-detail = Thực hiện nhiều bước chỉ với một phím, như đánh dấu đã đọc, gắn nhãn rồi chuyển thư.

## Settings › Filters: what to do with new mail that matches a search, as Gmail's filters.
settings-filters-what = Sắp xếp thư mới ngay khi đến.
settings-filters-none = Chưa có bộ lọc
settings-filters-how = Để tạo bộ lọc, chọn Lọc thư tương tự trong menu ⋯ của một thư, hoặc chọn Bộ lọc mới.
# Under the list of filters.
settings-filters-when = Bộ lọc tự động sắp xếp thư mới. Thư đến khi HiTechCloud Mail đang đóng sẽ được sắp xếp ở lần mở tiếp theo. Bộ lọc được lưu trên máy tính này.
settings-filter-new = Bộ lọc mới
settings-filter-edit = Sửa bộ lọc
settings-filter-edit-button = Sửa
settings-filter-delete = Xoá
# Headings of the filter's page.
settings-filter-matches = Khi thư mới khớp với
settings-filter-do = Thực hiện
settings-filter-from = Từ
settings-filter-to = Đến
settings-filter-subject = Tiêu đề
settings-filter-words = Có các từ
settings-filter-without = Không có các từ
settings-filter-attachment = Có tệp đính kèm
# Placeholders of the filter's fields.
settings-filter-from-placeholder = Tên, địa chỉ hoặc tên miền
settings-filter-any = Bất kỳ
settings-filter-words-placeholder = Từ hoặc cụm tìm kiếm, như giao hàng OR đơn hàng
settings-filter-none = Không có
settings-filter-count =
    { $count ->
        [0] Không có cuộc trò chuyện nào khớp
       *[other] { $count } cuộc trò chuyện hiện có khớp
    }
settings-filter-count-many = Hơn { $count } cuộc trò chuyện hiện có khớp
settings-filter-archive = Bỏ qua hộp thư đến
settings-filter-read = Đánh dấu đã đọc
settings-filter-star = Gắn sao
# Where a message can have several labels (Gmail).
settings-filter-label = Gắn nhãn
# Where a message is in one folder (most IMAP accounts): it moves there.
settings-filter-move = Chuyển vào thư mục
settings-filter-place-none = Không có
# The empty picker under the labels already picked, to add one more.
settings-filter-place-more = Thêm nhãn
settings-filter-trash = Chuyển vào thùng rác
settings-filter-also = Áp dụng cho thư hiện có
settings-filter-also-count = Áp dụng cho { $count } cuộc trò chuyện hiện có
settings-filter-create = Tạo bộ lọc
settings-filter-save = Lưu
settings-filter-gone = Nhãn hoặc thư mục đó không còn nữa. Hãy sửa bộ lọc để chọn nơi khác.
settings-filter-needs-match = Hãy thêm ít nhất một điều kiện cho thư.
settings-filter-needs-action = Hãy chọn việc bộ lọc cần làm.
settings-filter-too-many = Mỗi tài khoản có tối đa 200 bộ lọc.
# A search with a word only Gmail knows, or too long.
settings-filter-cannot-use = Bộ lọc không dùng được cụm tìm kiếm này. Hãy bỏ phần chỉ Gmail mới hiểu, hoặc rút ngắn lại.
settings-filter-not-saved = Không lưu được bộ lọc. Hãy thử lại.
settings-filter-applied = Đã áp dụng cho { $count } cuộc trò chuyện.
# Apply to existing messages failed (offline, say): the filter itself is saved.
settings-filter-not-applied = Không áp dụng được cho thư hiện có. Hãy kiểm tra kết nối, rồi sửa bộ lọc để thử lại.
# What a filter does, in a list: "Skip the inbox, mark as read, label Deliveries".
settings-filter-does-archive = bỏ qua hộp thư đến
settings-filter-does-read = đánh dấu đã đọc
settings-filter-does-star = gắn sao
settings-filter-does-label = gắn nhãn { $name }
settings-filter-does-move = chuyển vào { $name }
settings-filter-does-trash = chuyển vào thùng rác

## Composing › Templates (the composer's saved messages)

settings-templates-delete = Xoá mẫu thư
settings-templates-deleted = Đã xoá “{ $name }”
settings-templates-undo = Hoàn tác

settings-template-recipients-placeholder = name@example.com
settings-pane-below = Bên dưới danh sách
settings-worded-buttons = Hiện chữ trên nút của thanh công cụ
settings-worded-buttons-detail = Khi đủ chỗ, kèm các nút Trả lời, Trả lời tất cả và Chuyển tiếp.
settings-column-titles = Tiêu đề cột
settings-column-titles-detail = Từ, Tiêu đề và Đã nhận ở phía trên danh sách.
settings-checkboxes = Luôn hiện ô chọn
settings-checkboxes-detail = Ở vị trí ảnh người gửi, không chỉ khi đưa con trỏ tới.
settings-mailbox-names = Tên hộp thư
settings-mailbox-names-detail = Cách gọi Đã gửi, Xong, Thư rác và Thùng rác. Trên máy chủ không có gì thay đổi.
settings-mark = Sao hoặc cờ
settings-mark-detail = Cách hiện những thư bạn đánh dấu để xem lại. Trong các ứng dụng thư khác, cả hai là cùng một dấu.
settings-mark-star = Sao
settings-mark-flag = Cờ
settings-presets = Bố cục có sẵn
settings-presets-detail = Một bố cục để bắt đầu. Đặt ngăn đọc, danh sách, thanh công cụ và tên hộp thư, cùng với kiểu cuộc trò chuyện, thứ tự thư và nơi mở thư mới. Sau đó bạn có thể đổi từng mục.
settings-presets-changed = { $n } cài đặt khác với { $preset }
settings-presets-title = Dùng bố cục { $preset }?
settings-presets-confirm = Dùng { $preset }
settings-presets-asks = { $n } cài đặt bố cục bạn đã đổi sẽ bị thay thế.
settings-keep-read = Giữ thư vừa đọc trong mục Chưa đọc
settings-keep-read-detail = Cuộc trò chuyện bạn mở trong mục Chưa đọc vẫn nằm trong danh sách cho tới khi bạn rời đi rồi quay lại.
settings-landing = Cuộn thư kế tiếp tới
settings-landing-detail = Khi ↓ hoặc J chuyển tới một thư chưa hiện đầy đủ.
settings-landing-top = Trên cùng
settings-landing-middle = Giữa
settings-landing-bottom = Dưới cùng
settings-file-pictures = Hiện hình thu nhỏ của tệp đính kèm
settings-file-pictures-detail = Ảnh, được tải khi bạn mở thư có tối đa 5 MB tệp đính kèm. Không áp dụng cho Thư rác.
settings-file-pictures-detail-pdf = Ảnh và PDF, được tải khi bạn mở thư có tối đa 5 MB tệp đính kèm. Không áp dụng cho Thư rác.
settings-account-picture = Ảnh
settings-account-site-icon = Dùng biểu tượng của trang web
settings-account-site-icon-detail = Lấy biểu tượng của { $site } làm ảnh tài khoản này. Trang web thấy địa chỉ IP của bạn, nhưng không thấy địa chỉ email.
settings-assistants-did-smart = { $name } đã xem danh sách hộp thư thông minh
settings-assistants-did-add-smart = { $name } đã xin thêm hộp thư thông minh
settings-assistants-did-change-smart = { $name } đã xin sửa hộp thư thông minh
settings-assistants-did-delete-smart = { $name } đã xin xoá hộp thư thông minh
settings-assistants-did-settings = { $name } đã xem cài đặt của bạn
settings-assistants-did-change-setting = { $name } đã xin đổi một cài đặt
settings-assistants-did-change-settings = { $name } đã xin đổi cài đặt của bạn
settings-assistants-fact-asks = Trợ lý không bao giờ xoá vĩnh viễn thư, xem thông tin đăng nhập của bạn hay tự đổi quyền của mình. Bộ lọc, hộp thư thông minh và một số cài đặt chỉ thay đổi khi bạn đồng ý.
settings-palette-keys = Từ bảng lệnh
settings-palette-keys-detail =
    { $os ->
        [macos] Hộp thư, nhãn, tài khoản và Không gian cũng có thể có phím tắt. Chọn một mục trong bảng lệnh rồi nhấn ⌘↵.
       *[other] Hộp thư, nhãn, tài khoản và Không gian cũng có thể có phím tắt. Chọn một mục trong bảng lệnh rồi nhấn Ctrl+↵.
    }
settings-palette-keys-open = Mở bảng lệnh
settings-templates-new = Mẫu thư mới
settings-templates-edit = Sửa mẫu thư

settings-mailbox-trash-emptied = Hiện chưa có gì bị xoá. Sau này, khi dọn sạch Thùng rác, mọi thứ trong thư mục này sẽ bị xoá vĩnh viễn.
settings-mailbox-spam-emptied = Hiện chưa có gì bị xoá. Sau này, khi dọn sạch Thư rác, mọi thứ trong thư mục này sẽ bị xoá vĩnh viễn.
