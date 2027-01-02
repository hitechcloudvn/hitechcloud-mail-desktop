# The message list: its header, rows, selection and empty states.

## Conversations picked: the toolbar that takes the list header's place

# Every conversation of the list is picked; { $n } is how many.
list-all-selected = Đã chọn tất cả { $n }
# Some conversations are picked; { $n } is how many.
list-selected = Đã chọn { $n }
list-select-all = Chọn tất cả
list-clear-selection = Bỏ chọn
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
       *[other] Đã chọn { $count } cuộc trò chuyện đầu tiên.
    }
# The heading beside the list when several conversations are picked.
list-bulk-selected =
    { $n ->
       *[other] Đã chọn { $n } cuộc trò chuyện
    }

## Actions on picked conversations, and on a row's hover buttons

list-mark-done = Đánh dấu xong
list-move-to-inbox = Chuyển vào hộp thư đến
list-read-or-unread = Đã đọc hoặc chưa đọc
list-star = Gắn sao
list-move-to = Chuyển đến
list-snooze = Tạm ẩn
list-spam = Thư rác
list-trash = Thùng rác
list-select = Chọn
list-deselect = Bỏ chọn
list-saving-to-drafts = Đang lưu vào Thư nháp
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Đã lưu trên máy, đang chờ đồng bộ
list-scheduled-to-send = Đã hẹn gửi
list-remind-if-no-reply = Nhắc tôi nếu sau 3 ngày không có trả lời

## Pull to refresh

list-pull-to-refresh = Kéo để làm mới
list-release-to-refresh = Thả để làm mới
list-checking-for-mail = Đang kiểm tra thư mới…
# Shown when a refresh has finished.
list-pull-done = Xong

## The list's header

# Filter: every conversation.
list-filter-all = Tất cả
# Filter: unread conversations only.
list-filter-unread = Chưa đọc
list-filter-needs-reply = Cần trả lời
list-compose = Soạn thư
list-new-message = Thư mới

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Không có thư chưa đọc trong { $mailbox }
list-empty-unread-line = Thư bạn đã đọc vẫn còn ở đây.
list-empty-search-title = Không có kết quả
# { $query } is what was searched for.
list-empty-search-line = Không có thư nào khớp với “{ $query }”.
# Above the search's results: what was searched for. { $query } is what was typed.
list-search-for = Kết quả cho “{ $query }”
# Beside it: makes a filter for new mail like what was found (Settings › Filters).
list-create-filter = Tạo bộ lọc
# The search heading's count: how many results there are in all. { $count } is already written with
# thousands separators.
list-search-count =
    { $n ->
       *[other] { $count } kết quả
    }
# When an account could only estimate it.
list-search-about =
    { $n ->
       *[other] Khoảng { $count } kết quả
    }
list-empty-unlisted-title = Chưa tải đủ thư
list-empty-unlisted-line = Không thể kiểm tra phần còn lại. Tải lại để thử lần nữa.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Không có gì trong { $mailbox }
list-empty-snoozed-line = Nhấn H trên một cuộc trò chuyện để tạm ẩn và xem lại sau.
# Under the first new senders, over the inbox: opens all of them in Gatekeeper. { $n } is how
# many people wait, 5 or more.
new-senders-show-all = Hiện tất cả ({ $n })
list-empty-screener-title = Không có ai đang chờ
list-empty-screener-line = Thư từ người bạn chưa quen sẽ chờ ở đây để bạn quyết định.
list-empty-scheduled-line = Thư bạn hẹn gửi sau sẽ chờ ở đây đến giờ gửi.
list-empty-reminders-line = Nhấn H rồi chọn “Nhắc tôi nếu không có trả lời” để được báo khi không ai trả lời.
list-empty-line = Các cuộc trò chuyện sẽ hiện ở đây.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Không có thư chưa đọc.
       *[other] { $count } cuộc trò chuyện chưa đọc.
    }
# In Drafts, instead of how many are unread.
list-idle-drafts-line = Thư bạn đang viết dở được giữ ở đây cho đến khi gửi.
# Beside the J and K keys: they move through the list.
list-idle-move = Di chuyển
# Beside the Return key: it opens the conversation.
list-idle-open = Mở

## Inbox Zero

list-inbox-zero = Hộp thư trống.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Nhấn
list-undo-after = để hoàn tác
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Đã hẹn gửi
list-mailbox-trash = Thùng rác
list-mailbox-spam = Thư rác
list-mailbox-inbox = Hộp thư đến
list-mailbox-drafts = Thư nháp
list-mailbox-sent = Đã gửi
list-mailbox-done = Xong

## The list's sections

list-section-senders = NGƯỜI GỬI MỚI
list-section-starred = CÓ GẮN SAO
list-section-rest = CÒN LẠI

## Dragging conversations

list-drag-other-account = Các cuộc trò chuyện đó thuộc tài khoản khác, và tài khoản này không nhận được.
list-drag-already-in-inbox = Đã ở trong hộp thư đến.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Tôi

## Screen readers

# What the All and Unread filters are called together.
list-filters-a11y = Bộ lọc
# A conversation's row. { $sender } is who it is from (or, in Sent and Drafts, to), { $subject } its
# subject, { $time } when it came.
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Chưa đọc
list-row-starred-a11y = Có gắn sao
# On a conversation whose latest message was written but never sent.
list-row-draft = Thư nháp
# More people than the row names: { $sender } is those it names, { $n } how many more.
list-row-more-people-a11y =
    { $n ->
       *[other] { $sender } và { $n } người khác
    }
# { $when } is when a snoozed conversation comes back, like "Nov 26" or "4:45 PM".
list-row-snoozed-a11y = Tạm ẩn đến { $when }
# A reminder: it comes back at { $when } only if nobody has replied.
list-row-reminder-a11y = Hiện lại { $when } nếu không ai trả lời
# How many messages the conversation has.
list-row-messages-a11y =
    { $n ->
       *[other] { $n } thư
    }
# A row that stands for a grouped sender's conversations.
list-row-group-a11y = Nhóm
# How many conversations it holds, while there may be older ones: "12 or more".
list-group-count-more-a11y = Từ { $n } trở lên
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Về hộp thư đến
# The question before all of a group's conversations are marked done.
list-group-done-title =
    { $n ->
       *[other] Đánh dấu { $n } cuộc trò chuyện là đã xong?
    }
# The question before all of a group's conversations go to Trash.
list-group-trash-title =
    { $n ->
       *[other] Chuyển { $n } cuộc trò chuyện vào Thùng rác?
    }
# Under those questions: how many of the conversations are starred.
list-group-ask-starred =
    { $n ->
       *[other] Trong đó { $n } cuộc trò chuyện có gắn sao.
    }
# Under those questions, when the sender may have older mail that is not loaded yet.
list-group-ask-older = Các cuộc trò chuyện cũ hơn với người gửi này vẫn giữ nguyên.
# It has a calendar invitation.
list-row-invite-a11y = Lời mời
# It has files attached.
list-row-attachments-a11y = Tệp đính kèm
# $note is the text of the user's own note on the conversation.
list-row-note-a11y = Ghi chú: { $note }
# While the mailbox loads, before any conversation is shown.
list-loading-a11y = Đang tải thư
# While the next page of the list loads.
list-loading-more-a11y = Đang tải thêm cuộc trò chuyện

# The same email came to other accounts too: the tooltip of the row's "+1", and what a screen
# reader says for it. { $accounts } is their addresses, separated by commas.
list-duplicate-also-in = Cũng có trong { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Tất cả tệp
files-kind-image = Ảnh
files-kind-pdf = PDF
files-kind-document = Tài liệu
files-kind-sheet = Bảng tính
files-kind-slides = Bản trình bày
files-kind-video = Video
files-kind-audio = Âm thanh
files-kind-archive = Tệp nén
files-kind-invite = Lời mời lịch
files-kind-code = Mã nguồn
files-kind-other = Tệp khác
files-anyone = Bất kỳ ai
files-you = Bạn
files-find = Tìm tệp
files-kinds-a11y = Loại tệp
files-senders-a11y = Người gửi
files-since = Đang hiện các tệp từ { $date }
files-everything = Đang hiện tất cả tệp
files-kept = Đang hiện tệp trong thư đã lưu của từng tài khoản
files-keep-more = Lưu thêm thư cũ
files-downloading = Vẫn đang tải thư cũ.
files-empty = Chưa có tệp nào
files-empty-line = Các tệp bạn đã gửi và nhận.
files-empty-match = Không có tệp nào khớp
files-show-all = Hiện tất cả tệp
files-picked =
    { $n ->
       *[other] Đã chọn { $n } tệp
    }
files-save-all = Lưu tất cả
files-clear = Bỏ chọn
files-saved =
    { $n ->
       *[other] Đã lưu { $n } tệp vào { $folder }.
    }

list-column-received = Đã nhận

list-row-urgent-a11y = Mức quan trọng cao
