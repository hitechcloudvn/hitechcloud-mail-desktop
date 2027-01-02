# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-hitechcloud-mail = Giới thiệu về HiTechCloud Mail
menu-app-check-for-updates = Kiểm tra bản cập nhật…
menu-app-settings = Cài đặt…
menu-app-hide-hitechcloud-mail = Ẩn HiTechCloud Mail
menu-app-hide-others = Ẩn ứng dụng khác
menu-app-show-all = Hiện tất cả
menu-app-quit-hitechcloud-mail = Thoát HiTechCloud Mail

menu-file = Tệp
menu-file-new-message = Thư mới
menu-file-check-for-mail = Kiểm tra thư mới
menu-file-print-conversation = In cuộc trò chuyện…
menu-file-print-this-message = In thư này…
menu-file-close-window = Đóng cửa sổ

menu-edit = Sửa
menu-edit-cut = Cắt
menu-edit-copy = Sao chép
menu-edit-paste = Dán
menu-edit-select-all = Chọn tất cả
menu-edit-find-mail = Tìm thư
menu-edit-command-palette = Bảng lệnh…

menu-view = Xem
menu-view-show-or-hide-sidebar = Hiện hoặc ẩn thanh bên
menu-view-sidebar-icons = Thu thanh bên còn biểu tượng
menu-view-show-or-hide-list = Hiện hoặc ẩn danh sách
menu-view-original-formatting-or-reader = Định dạng gốc hoặc chế độ đọc
menu-view-default-text-size = Cỡ chữ mặc định
menu-view-bigger-text = Chữ to hơn
menu-view-smaller-text = Chữ nhỏ hơn
menu-view-actual-size = Kích thước thực
menu-view-zoom-in = Phóng to
menu-view-zoom-out = Thu nhỏ

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Giao diện
menu-appearance-system = Theo hệ thống
menu-appearance-light = Sáng
menu-appearance-dark = Tối
menu-appearance-switch-light-and-dark = Chuyển giữa sáng và tối

menu-message = Thư
menu-message-reply = Trả lời
menu-message-reply-all = Trả lời tất cả
menu-message-forward = Chuyển tiếp
menu-message-forward-as-attachment = Chuyển tiếp dưới dạng tệp đính kèm
menu-message-mark-done = Đánh dấu xong
menu-message-mark-read-or-unread = Đánh dấu đã đọc hoặc chưa đọc
menu-message-star = Gắn sao
menu-message-snooze = Tạm ẩn…
menu-message-move-to = Chuyển đến…
menu-message-move-to-trash = Chuyển vào thùng rác
menu-message-report-spam = Báo cáo thư rác
menu-message-undo = Hoàn tác

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Cửa sổ
menu-window-minimize = Thu nhỏ
menu-window-close-window = Đóng cửa sổ

# The buttons at the right end of a window's top bar on Linux, where the desktop draws
# no title bar (GNOME): beside the close button, named like Close Window above.
menu-window-button-minimize = Thu nhỏ
menu-window-button-maximize = Phóng to
menu-window-button-restore = Khôi phục

menu-help = Trợ giúp
menu-help-report-a-problem = Báo cáo sự cố…
menu-help-keyboard-shortcuts = Phím tắt
menu-help-release-notes = Ghi chú phát hành
menu-help-diagnostics = Chẩn đoán…

# The menu of HiTechCloud Mail's icon in the Dock.
menu-dock-new-message = Thư mới
menu-dock-inbox = Hộp thư đến
menu-dock-starred = Có gắn sao
menu-dock-snoozed = Đã tạm ẩn
menu-dock-drafts = Thư nháp
menu-dock-sent = Đã gửi

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Nhập lệnh, tên hộp thư hoặc từ cần tìm
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Thư mục hoặc nhãn
       *[other] Thư mục hoặc nhãn cho { $n } cuộc trò chuyện
    }
palette-move-to = Chuyển đến…
# Command palette: turns images in reader mode off, or on again (a setting, kept).
palette-hide-images = Ẩn ảnh ở chế độ đọc
palette-show-images = Hiện ảnh ở chế độ đọc
palette-snooze = Tạm ẩn…
palette-all-inboxes = Tất cả hộp thư đến
# Beside an account's row, dimmed.
palette-account = Tài khoản
# The last row while typing; $words is what was typed.
palette-search-mail = Tìm “{ $words }” trong thư
palette-inbox = Hộp thư đến
palette-spam = Thư rác
palette-new-folder = Thư mục mới…
palette-new-label = Nhãn mới…
# Group headings, shown in capitals.
palette-head-conversation = Cuộc trò chuyện này
palette-head-commands = Lệnh
palette-head-go-to = Đi đến
palette-head-mail = Thư
palette-head-recent = Gần đây
palette-head-move-to = Chuyển đến
palette-head-everywhere = Mọi nơi
# The badge before the field in Move to.
palette-move-to-badge = Chuyển đến
palette-nowhere = Chưa có nơi nào để chuyển đến.
palette-no-matches = Không tìm thấy
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Chuyển
palette-enter-open = Mở
palette-enter-search = Tìm
palette-enter-run = Chạy
palette-hint-navigate = Di chuyển
palette-hint-commands = Lệnh
palette-hint-close = Đóng

menu-message-view-source = Xem mã nguồn
palette-view-source = Xem mã nguồn
palette-copy-source = Sao chép mã nguồn

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Bảng lệnh
palette-results-a11y = Kết quả
palette-count-a11y =
    { $n ->
       *[other] { $n } kết quả
    }

palette-hint-shortcut = Đổi phím tắt
palette-hint-remove = Bỏ phím tắt
palette-across-moving = Đang chuyển vào { $folder } trong { $account }…
palette-across-moved = Đã chuyển vào { $folder } trong { $account }. Hoàn tác chỉ khôi phục bản gốc.
palette-across-copied = Đã sao chép vào { $folder } trong { $account }. { $n } cuộc trò chuyện đã thay đổi trong lúc đó nên bản gốc không được chuyển đi.
palette-across-moved-away = Đã chuyển vào { $folder } trong { $account }. Bản gốc nằm trong Thùng rác.
palette-across-failed = Chưa chuyển sang { $account }, bản gốc vẫn giữ nguyên: { $why }
palette-across-some-there = Một số thư trong đó đã có sẵn trong { $account }.
palette-across-not-connected = { $account } chưa kết nối.
palette-across-copy-badge = Sao chép vào
palette-across-copy-placeholder =
    { $n ->
        [0] Thư mục ở tài khoản khác để sao chép vào
       *[other] Thư mục ở tài khoản khác để sao chép { $n } cuộc trò chuyện vào
    }
palette-across-enter-copy = Sao chép
palette-across-copying = Đang sao chép vào { $folder } trong { $account }…
palette-across-copy-done = Đã sao chép vào { $folder } trong { $account }. Bản gốc vẫn ở chỗ cũ.
palette-across-copy-failed = Chưa sao chép sang { $account }: { $why }
palette-across-into-placeholder = Thư mục trong { $account }
palette-across-menu-account = Sang { $account }…
palette-across-has-draft = Cuộc trò chuyện này có thư nháp chưa gửi. Hãy gửi hoặc bỏ thư nháp trước, hoặc chọn sao chép cuộc trò chuyện.
palette-across-nothing = Cuộc trò chuyện này không có thư nào để chuyển hoặc sao chép.
palette-across-partly = { $n } cuộc trò chuyện đã sang { $account }, số còn lại vẫn giữ nguyên: { $why }
