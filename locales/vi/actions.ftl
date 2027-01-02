# A row's right-click menu in the message list.

actions-menu-mark-read = Đánh dấu đã đọc
actions-menu-mark-unread = Đánh dấu chưa đọc
actions-menu-star = Gắn sao
actions-menu-unstar = Bỏ sao
actions-menu-mark-done = Đánh dấu xong
actions-menu-move-to-inbox = Chuyển vào hộp thư đến
actions-menu-move-to-trash = Chuyển vào thùng rác
actions-menu-delete-forever = Xoá vĩnh viễn
actions-menu-report-spam = Báo cáo thư rác
actions-menu-open-in-gmail = Mở trong Gmail
# Find related mail (right-click a row): { $address } is the other person's address.
actions-menu-find-from = Thư từ { $address }
actions-menu-find-with = Mọi thư trao đổi với { $address }
actions-menu-find-subject = Thư có tiêu đề này

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Đang tải { $service } lần đầu…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Đang tải thư của bạn lần đầu…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
       *[other] { $n } cuộc trò chuyện
    }

# The update pill. { $version } is HiTechCloud Mail's version number.
actions-menu-version = HiTechCloud Mail { $version }
actions-menu-restart = Khởi động lại
actions-menu-update = Cập nhật
actions-menu-updating = Đang cập nhật lên HiTechCloud Mail { $version }…
actions-menu-checking = Đang kiểm tra HiTechCloud Mail { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Bỏ qua
# Said to a screen reader after a notice that has a button: the same button is a row of the command palette. $action is the button (Sign in again), $key the palette's key (⌘K).
actions-notice-in-palette-a11y = { $action } cũng có trong bảng lệnh, { $key }.
actions-menu-undo = Hoàn tác
actions-menu-undo-key = { -mod }Z
# In the pill of a message being sent: send it without waiting out the Undo send delay.
actions-menu-send-now = Gửi ngay
# In the Undo pill once a message went.
actions-menu-sent = Đã gửi

# The composer's From menu.
actions-menu-edit-addresses = Sửa địa chỉ…

# The label picker.
actions-menu-search = Tìm kiếm
actions-menu-no-matches = Không có kết quả
actions-menu-labels-need-account = Cần kết nối tài khoản để dùng nhãn.
actions-menu-one-account = Hãy chọn các cuộc trò chuyện trong cùng một tài khoản.
actions-menu-no-labels = Bạn chưa có nhãn nào.
actions-menu-create-new = Tạo mới…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Hộp thư đến
actions-menu-spam = Thư rác
actions-menu-nowhere = Chưa có nơi nào để chuyển đến.

actions-menu-copy = Sao chép
actions-menu-open-link = Mở liên kết
actions-menu-copy-link = Sao chép liên kết
# Right-click on a picture in an email.
actions-menu-save-image = Lưu ảnh thành…
actions-menu-copy-image = Sao chép ảnh
actions-menu-open-image = Mở ảnh
# A message's ⋯ and a row's right-click menu: its hitechcloud-mail:// link, which opens it in HiTechCloud Mail.
actions-menu-copy-hitechcloud-mail-link = Sao chép liên kết HiTechCloud Mail
# Said once the link to an email (`hitechcloud-mail://message/…`) is copied.
actions-link-copied = Đã sao chép liên kết
# Said once the sender’s address is copied (⌘⇧C, Settings › Shortcuts).
actions-address-copied = Đã sao chép địa chỉ

# The composer's signature menu.
actions-menu-no-signature = Không có chữ ký
actions-menu-edit-signatures = Sửa chữ ký…
actions-menu-reset-signature = Khôi phục chữ ký đã lưu
# A signature saved without a name.
actions-menu-untitled-signature = Chưa đặt tên

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Sửa…
actions-menu-new-folder-inside = Tạo thư mục con…
actions-menu-delete-folder = Xoá thư mục…
actions-menu-new-label-inside = Tạo nhãn con…
actions-menu-delete-label = Xoá nhãn…
actions-menu-delete-tag = Xoá thẻ…
actions-menu-move-up = Chuyển lên
actions-menu-move-down = Chuyển xuống
# New mail with the label, or in the folder, never notifies (Settings › Notifications › Except).
actions-menu-mute-notifications = Tắt thông báo
actions-menu-unmute-notifications = Bật thông báo

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Hiện trong thanh bên
# The right-click menu of the sidebar's "4 hidden" row. { $name } is a mailbox ("Spam").
actions-menu-show-mailbox = Hiện { $name }
actions-menu-show-all-hidden = Hiện tất cả
actions-menu-sidebar-settings = Cài đặt thanh bên…
actions-menu-hide-from-sidebar = Ẩn khỏi thanh bên
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the inbox categories), "labels", "folders" (an IMAP account's labels) or another.
actions-menu-reset-order =
    { $section ->
        [split] Đặt lại thứ tự nhóm hộp thư đến
        [labels] Đặt lại thứ tự nhãn
        [folders] Đặt lại thứ tự thư mục
       *[other] Đặt lại thứ tự hộp thư
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Dọn sạch thư rác…
       *[trash] Dọn sạch thùng rác…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Chế độ đọc
actions-menu-original = Chế độ gốc
actions-menu-forward-attachment = Chuyển tiếp dưới dạng tệp đính kèm
actions-menu-print-conversation = In cuộc trò chuyện
actions-menu-print = In
actions-menu-save-all-attachments = Lưu tất cả tệp đính kèm
# Colours the initials of the message's sender, on all their mail.
actions-menu-avatar-color = Màu ảnh đại diện
# Opens the inbox categories (People, Notifications, Newsletters, or Important and Other) for the message's sender, on an account whose inbox HiTechCloud Mail sorts on the device.
actions-menu-always-show-in = Luôn hiện trong…
# The first of those choices: the category their mail says, as HiTechCloud Mail sorts it.
actions-menu-category-automatic = Tự động
# Said once a sender's mail was put in one of them, with Undo beside it: $name is the sender, $category an inbox category (People, Notifications, Newsletters, Important, Other).
actions-menu-category-put = { $name } sẽ luôn hiện trong { $category }
# The same, once they went back to the first choice, Automatic.
actions-menu-category-put-automatic = { $name } lại được phân loại tự động
actions-menu-filter-like-this = Lọc thư tương tự
actions-menu-block-name = Chặn { $name }
actions-menu-unblock-name = Bỏ chặn { $name }
actions-menu-delete-message = Xoá thư này
actions-menu-restore-message = Khôi phục thư này
actions-menu-mark-unread-from-here = Đánh dấu chưa đọc từ đây
actions-menu-translate = Dịch
actions-menu-remind-if-no-reply = Nhắc tôi nếu không ai trả lời

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Đang dọn sạch { $name }…
actions-empty-already = { $name } vốn đã trống.
actions-emptied =
    { $n ->
       *[other] Đã xoá vĩnh viễn { $n } thư khỏi { $name }.
    }
# Shown with the error that stopped it.
actions-empty-failed = Chưa dọn sạch được { $name }
# { $email } is another account's address.
actions-empty-other-account = Để dọn sạch { $name } của { $email }, hãy mở tài khoản đó và dọn ở đó một lần.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Thư rác
actions-bin-trash = Thùng rác

# Deleting permanently.
actions-deleted-forever =
    { $n ->
       *[other] Đã xoá vĩnh viễn { $n } cuộc trò chuyện.
    }
# { $email } is another account's address.
actions-delete-other-account = Để xoá vĩnh viễn khỏi { $email }, hãy mở tài khoản đó và xoá ở đó một lần.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = Đã bỏ { $n } thư nháp
actions-removed-many-trash = Đã chuyển { $n } mục vào thùng rác
actions-removed-many-inbox = Đã chuyển { $n } mục vào hộp thư đến
actions-removed-many-spam = Đã báo cáo { $n } mục là thư rác
actions-removed-many-restored = Đã khôi phục { $n } mục
actions-removed-many-done = Đã đánh dấu xong { $n } mục

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Đã bỏ thư nháp
actions-removed-trash = Đã chuyển vào thùng rác
actions-removed-inbox = Đã chuyển vào hộp thư đến
actions-removed-spam = Đã báo cáo là thư rác
actions-removed-restored = Đã khôi phục
actions-removed-done = Đã đánh dấu xong

# The times offered when snoozing.
actions-snooze-later-today = Lát nữa hôm nay
actions-snooze-in-three-hours = Sau ba giờ
actions-snooze-tomorrow-morning = Sáng mai
actions-snooze-this-weekend = Cuối tuần này
actions-snooze-next-week = Tuần sau
actions-snooze-no-reply-three-days = Nhắc tôi nếu 3 ngày không ai trả lời
actions-snooze-no-reply-week = Nhắc tôi nếu một tuần không ai trả lời

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Sẽ hiện lại { $when } nếu không ai trả lời
actions-snoozed-until = Đã tạm ẩn đến { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] Không thay đổi được “{ $subject }” nên cuộc trò chuyện đã trở lại danh sách: { $error }
       *[no] Không thay đổi được “{ $subject }”: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Chưa có ai trả lời
actions-woke-back = Đã hết tạm ẩn
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Tài khoản này hiện chưa được kết nối.
actions-not-in-mailbox = Cuộc trò chuyện này không còn trong hộp thư đang mở.

# Marking done what may be done already.
actions-marked-done = Đã đánh dấu xong.
actions-done-already =
    { $n ->
       *[other] Đã được đánh dấu xong từ trước.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Không có
actions-swipe-done = Xong
actions-swipe-snooze = Tạm ẩn
actions-swipe-trash = Thùng rác
actions-swipe-read = Đã đọc
actions-swipe-star = Gắn sao

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Hộp thư đến
actions-swipe-button-inbox-tip = Chuyển vào hộp thư đến
actions-swipe-button-done = Xong
actions-swipe-button-done-tip = Đánh dấu xong
actions-swipe-button-snooze = Tạm ẩn
actions-swipe-button-snooze-tip = Tạm ẩn
actions-swipe-button-delete = Xoá
actions-swipe-button-delete-tip = Xoá vĩnh viễn
actions-swipe-button-trash = Thùng rác
actions-swipe-button-trash-tip = Chuyển vào thùng rác
actions-swipe-button-read = Đã đọc
actions-swipe-button-read-tip = Đánh dấu đã đọc
actions-swipe-button-unread = Chưa đọc
actions-swipe-button-unread-tip = Đánh dấu chưa đọc
actions-swipe-button-star = Gắn sao
actions-swipe-button-star-tip = Gắn sao
actions-swipe-button-unstar = Bỏ sao
actions-swipe-button-unstar-tip = Bỏ sao
actions-message-deleted = Đã chuyển thư vào Thùng rác

actions-menu-view-source = Xem mã nguồn
# A message's ⋯ menu, in the dark theme: a switch between its email light and dark.
actions-menu-appearance = Giao diện

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Thao tác với cuộc trò chuyện
actions-menu-mailbox-a11y = Thao tác với hộp thư
actions-menu-account-a11y = Thao tác với tài khoản
actions-menu-label-a11y = Thao tác với nhãn
actions-menu-image-a11y = Thao tác với ảnh
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Tháng trước
actions-snooze-next-month-a11y = Tháng sau

actions-menu-no-tags = Bạn chưa có thẻ nào.
