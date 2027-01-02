## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
       *[other] { $n } cuộc trò chuyện
    }
# Everything was as the action would set it.
quick-nothing = { $name }: không có gì để thay đổi.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
       *[other] { $n } được giữ nguyên: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
       *[other] { $accounts } không có thư mục “{ $folder }”
    }
quick-no-tag =
    { $count ->
       *[other] { $accounts } không có nhãn “{ $tag }”
    }
quick-not-connected =
    { $count ->
       *[other] { $accounts } chưa kết nối
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
       *[other] chưa có danh sách thư mục của { $accounts }, hãy mở tài khoản đó một lần
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = nằm trong Thư nháp, Thư rác hoặc Thùng rác
# Reminders are kept with the mail on this computer.
quick-no-reminders = không mở được thư lưu trên { -device } này nên không thể nhắc lại
# Several account names.
quick-two = { $one } và { $two }
quick-more = { $one }, { $two } và { $n } tài khoản khác

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Mới
quick-edit = Sửa
quick-delete = Xoá
quick-delete-question = Xoá “{ $name }”?
# The page's title.
quick-title-new = Thao tác nhanh mới
quick-title-edit = Sửa thao tác nhanh
quick-name = Tên
# An example of a name.
quick-name-placeholder = Bản tin
quick-key = Phím
quick-key-detail = Áp dụng cho cuộc trò chuyện đang mở hoặc đang chọn.
quick-key-clear = Gỡ phím
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } đang dùng cho { $names }. Nếu bạn lưu, phím sẽ chuyển sang thao tác này.
# The heading over the steps below.
quick-steps = Các bước
quick-step-read = Đã đọc hoặc chưa đọc
quick-step-star = Sao
quick-step-add-tags = Thêm nhãn
quick-step-remove-tags = Gỡ nhãn
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Nhắc tôi
quick-no-reminder = Không nhắc
quick-remind-detail = Cuộc trò chuyện rời hộp thư đến và hiện lại vào lúc đó.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Tạm ẩn: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Sau đó
# A step's options; the first leaves the conversation as it is.
quick-as-is = Giữ nguyên
quick-mark-read = Đánh dấu đã đọc
quick-mark-unread = Đánh dấu chưa đọc
quick-star-on = Gắn sao
quick-star-off = Bỏ sao
quick-choose-tag = Chọn nhãn…
quick-no-tags = Chưa có nhãn nào
quick-all-tags = Không còn nhãn khác
# The ✕ on a tag in the list.
quick-tag-off = Bỏ “{ $tag }” khỏi danh sách
quick-then-stay = Để nguyên chỗ cũ
quick-then-archive = Lưu trữ
quick-then-move = Chuyển
quick-folder = Thư mục
quick-folder-detail = Tìm theo tên trong tài khoản của từng cuộc trò chuyện.
quick-choose-folder = Chọn thư mục…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Hiện không tài khoản nào có: { $names }
quick-save = Lưu
quick-needs = Cần có tên và ít nhất một bước.
# Its steps in a line, under its name.
quick-sum-add = Thêm { $tags }
quick-sum-remove = Gỡ { $tags }
quick-sum-move = Chuyển đến { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Xem thêm trong Cài đặt › Phím tắt
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Sửa thao tác nhanh…

# A step: another copy into a folder (on Gmail another label), or none.
quick-step-copy = Đồng thời sao chép vào
quick-copy-detail = Thêm một bản nữa, dù cuộc trò chuyện được chuyển đi đâu.
quick-no-copy = Không sao chép
quick-sum-copy = Sao chép vào { $folder }
# A reason a conversation is left alone, as those above.
quick-one-folder = ở { $accounts }, mỗi thư chỉ nằm trong một thư mục nên sao chép sẽ làm thư bị chuyển đi

# A step: the attachments saved to a folder of the computer or its network.
quick-step-save = Lưu tệp đính kèm vào
quick-save-detail = Làm trước tiên; khi hoàn tác, các tệp vẫn ở đó.
quick-save-off = Không lưu
quick-save-gone = Hiện không có trên máy tính này: { $folder }
quick-sum-save = Lưu tệp đính kèm vào { $folder }
# While the files are saved, and after.
quick-saving = { $name }: đang lưu tệp đính kèm…
quick-saved = Số tệp đã lưu vào { $folder }: { $n }. Hoàn tác vẫn giữ các tệp ở đó.
quick-saved-before = Các tệp đính kèm đã có sẵn trong { $folder }.
quick-no-files = Không có tệp đính kèm để lưu.
# After what was saved.
quick-saved-only = Danh sách đã thay đổi trong lúc đó nên các bước còn lại không được thực hiện.
# Reasons a conversation is left alone, as those above.
quick-no-save-folder = không truy cập được thư mục “{ $folder }”
quick-not-saved = không lưu được “{ $file }” ({ $error })
quick-not-read = không đọc được tệp đính kèm ({ $error })
quick-locked = thư đã mã hoá và không mở được ở đây

quick-save-kind = Tệp cần lưu
quick-save-all-kinds = Tất cả tệp
quick-save-from = Lưu từ
quick-save-every = Mọi thư
quick-save-latest = Thư mới nhất có tệp
quick-save-latest-detail = Chỉ thư mới nhất có những tệp như vậy.
