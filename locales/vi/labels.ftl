# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Đã xoá thư mục.
labels-label-deleted = Đã xoá nhãn.
labels-tag-deleted = Đã xoá thẻ.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Đây là thư mục: thư bên trong cũng bị xoá.
labels-delete-label-detail = Thư mang nhãn này vẫn được giữ lại.

labels-need-connection = Cần có tài khoản đang kết nối để dùng nhãn.
labels-one-account = Mỗi nhãn thuộc về một tài khoản: hãy chọn các cuộc trò chuyện trong cùng một tài khoản để gắn nhãn.
labels-leaving-offline = Cần có kết nối mạng để chuyển từ đây về hộp thư đến.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Tên thư mục
labels-label-name = Tên nhãn
labels-tag-name = Tên thẻ
# Its titles.
labels-edit-folder = Sửa thư mục
labels-edit-label = Sửa nhãn
labels-new-folder = Thư mục mới
labels-new-label = Nhãn mới
labels-edit-tag = Sửa thẻ
labels-new-tag = Thẻ mới
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Tên được đổi ở mọi tài khoản có nhãn này, kể cả trên máy chủ thư. Các nhãn bên trong cũng chuyển theo.
labels-sheet-new-every = Nhãn được tạo ở mọi tài khoản chưa có: trên máy chủ thư và trong Gmail.
labels-sheet-rename-folder = Thư mục cũng được đổi tên và di chuyển trên máy chủ thư. Các thư mục bên trong chuyển theo.
labels-sheet-rename-server = Nhãn cũng được đổi tên và di chuyển trên máy chủ thư. Các nhãn bên trong chuyển theo.
labels-sheet-new-jmap = Nhãn được lưu trên máy chủ thư, nên nhãn này cũng được tạo ở đó.
labels-sheet-new-server = Mục này cũng được tạo trên máy chủ thư của bạn.
labels-sheet-rename-gmail = Thay đổi cũng áp dụng trong Gmail. Các nhãn bên trong chuyển theo.
labels-sheet-new-gmail-apply = Nhãn được thêm vào cuộc trò chuyện này và vào danh sách nhãn của Gmail.
labels-sheet-new-gmail = Nhãn được thêm vào danh sách nhãn của Gmail.
# A tag of an IMAP account: a keyword on each message, which never moves it.
labels-sheet-tag = Thẻ được lưu trên máy chủ thư, trong từng thư được gắn. Thư vẫn ở nguyên thư mục của nó.
labels-cancel = Huỷ
labels-save = Lưu
labels-create = Tạo
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Tài khoản
labels-all-accounts = Tất cả tài khoản
labels-color = Màu
labels-color-kept-here = Màu được lưu trên máy tính này.
labels-color-kept-partly = Gmail lưu màu của nhãn; các tài khoản khác lưu màu trên máy tính này.
labels-nest-under = Đặt trong
labels-no-parent-folder = Không nằm trong thư mục nào
labels-no-parent-label = Không nằm trong nhãn nào
# Proton Mail Bridge keeps each of your own folders and labels inside its Folders or
# its Labels: a new one is nested under one of these.
labels-proton-folders = Thư mục
labels-proton-labels = Nhãn

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Đã tạo “{ $name }”.
# The Undo pill after dragging a label or folder into another: its whole new name ("Work/Clients").
labels-moved = Đã chuyển đến “{ $name }”
labels-labelled = Đã gắn nhãn “{ $name }”.
labels-every-account-has = Mọi tài khoản đều đã có “{ $name }”.
labels-created-everywhere = Đã tạo “{ $name }” ở mọi tài khoản.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = Chưa tạo được “{ $name }”. { $refused }
labels-created-not-everywhere = Đã tạo “{ $name }”, trừ ở { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Mỗi lần chỉ chặn được một người gửi.
labels-block-open-first = Mở cuộc trò chuyện để chặn người gửi.
labels-unblock-offline = Cần có kết nối mạng để bỏ chặn.
labels-unblocked = Đã bỏ chặn { $name }
labels-blocked = Đã chặn { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Đã chuyển vào hộp thư đến và bỏ chặn người gửi.
