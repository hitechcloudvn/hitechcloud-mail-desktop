# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Thư mới
compose-reply = Trả lời
compose-pill-draft = Nháp

# Fields
compose-from = Từ
compose-from-tip = Gửi từ địa chỉ khác
compose-add-account = Thêm tài khoản
compose-to = Đến
compose-cc = Cc
compose-bcc = Bcc
compose-subject = Tiêu đề
compose-body-placeholder = Viết thư…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Bcc
compose-add-cc-bcc = Thêm Cc và Bcc
compose-hide-cc-bcc = Ẩn Cc và Bcc
compose-moving-attachments = Đang chuyển tệp đính kèm…

# The formatting toolbar (tooltips).
compose-format-bold = Đậm
compose-format-italic = Nghiêng
compose-format-underline = Gạch chân
compose-format-link = Liên kết
compose-format-bullets = Danh sách dấu đầu dòng
compose-format-numbers = Danh sách đánh số
compose-format-quote = Trích dẫn
compose-format-clear = Xoá định dạng
compose-format-undo = Hoàn tác
compose-format-redo = Làm lại
compose-format-font = Phông chữ
compose-format-size = Cỡ chữ
compose-format-strikethrough = Gạch ngang
compose-format-color = Màu chữ
compose-format-align = Căn lề
compose-format-outdent = Giảm thụt lề
compose-format-indent = Tăng thụt lề
# The toolbar's menus: fonts (the names of real fonts stay as they are), sizes, colours
# and alignment.
compose-font-sans = Không chân
compose-font-serif = Có chân
compose-font-fixed = Đơn cách
compose-font-wide = Rộng
compose-font-narrow = Hẹp
compose-size-small = Nhỏ
compose-size-normal = Bình thường
compose-size-large = Lớn
compose-size-huge = Rất lớn
compose-color-background = Màu nền
compose-color-text = Màu chữ
# The button that takes the chosen colour off (its tooltip): the message's own.
compose-color-default = Màu mặc định
compose-align-left = Căn trái
compose-align-center = Căn giữa
compose-align-right = Căn phải

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Tách ra
compose-dock = Đưa về dưới cuộc trò chuyện
compose-open-window = Mở trong cửa sổ riêng
compose-close = Đóng
compose-back-into-window = Đưa lại vào cửa sổ chính

# Attachments
compose-attach = Đính kèm
compose-attach-files = Đính kèm tệp
compose-preview-file = Xem trước
compose-remove-file = Gỡ
compose-files-fold = Thu gọn còn một dòng
compose-files-unfold = Hiện mọi tệp đính kèm
compose-no-folders = Không thể đính kèm thư mục. Hãy nén thành tệp zip trước.
compose-too-large = Tổng dung lượng tệp đính kèm tối đa là 25 MB.
compose-paste-picture-failed = Không dán được ảnh đó.
compose-paste-file-failed = Không đọc được một tệp đã sao chép.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Đang gửi…
compose-status-saving = Đang lưu…
compose-status-saved = Đã lưu vào Thư nháp
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Đã lưu trên máy
compose-status-sample = Chế độ thư mẫu: không gửi gì cả.
# The account it would be sent from is signed out.
compose-status-signed-out = Hãy đăng nhập lại để gửi.
compose-status-drop = Thả tệp vào đây để đính kèm.
compose-discard-draft = Bỏ thư nháp
compose-send-later = Gửi sau
compose-send-later-tip = Thư được gửi từ { -device } này khi HiTechCloud Mail đang chạy
compose-send = Gửi

# Asked when a composer with something written is closed.
compose-save-title = Lưu thư nháp này?
compose-save-detail = Lưu vào Thư nháp để viết tiếp sau, hoặc bỏ những gì bạn đã viết.
compose-discard = Bỏ
compose-cancel = Huỷ
compose-save-draft = Lưu thư nháp

# Notices and errors
compose-draft-discarded = Đã bỏ thư nháp
# A message being written was put away, saved to Drafts, for another one that opened in its place.
compose-draft-saved = Đã lưu thư nháp
compose-desk-busy = Hãy hoàn tất thư trong cửa sổ đó trước, rồi đưa thư này trở lại.
compose-not-connected = Tài khoản đó chưa được kết nối. Hãy thử lại sau giây lát.
compose-sample-mode-drafts = Chế độ thư mẫu: thư nháp không được lưu.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Chưa lưu được thư nháp: { $error }
compose-not-deleted = Chưa xoá được thư nháp: { $error }
compose-from-not-changed = Chưa đổi được địa chỉ gửi vì không đọc được tệp đính kèm ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = “{ $subject }” cần bạn xem lại: { $error }
compose-still-saving = Thư nháp đó vẫn đang được lưu. Hãy thử lại sau giây lát.
compose-draft-deleted-elsewhere = Thư nháp này đã bị xoá trên thiết bị khác. Hãy viết tiếp để lưu thành thư nháp mới.
compose-draft-gone-on-send = Chưa gửi: thư nháp này đã được gửi hoặc bị xoá trên thiết bị khác. Hãy gửi lại để gửi dưới dạng thư mới.
compose-sent-elsewhere = Thư này đã được gửi từ thiết bị khác. Hãy viết tiếp để lưu các thay đổi thành thư nháp mới.
# A forward was not saved or sent: the message it forwards was moved or deleted on the server,
# so the attachments read from it were taken off.
compose-forwarded-gone = Thư được chuyển tiếp không còn trên máy chủ nên các tệp đính kèm của thư đó đã bị gỡ. Bạn có thể gửi thư mà không có tệp, hoặc chuyển tiếp lại thư đó từ vị trí hiện tại.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Dán hoặc viết HTML của chữ ký
compose-editor-signature-tip = Chọn chữ ký
compose-editor-signature-add = Thêm chữ ký
compose-editor-signature-edited = Đã sửa
compose-editor-quote-tip = Hiện thư được trích dẫn
compose-editor-link-placeholder = Dán hoặc nhập liên kết, rồi nhấn Return
compose-smime-sign = Ký số bằng chứng chỉ của bạn
compose-smime-signed = Đã ký số bằng chứng chỉ của bạn
compose-smime-encrypt = Mã hoá
compose-smime-encrypted = Đã mã hoá cho người nhận
compose-smime-no-certificate = Thư này cần được ký số hoặc mã hoá, nhưng tài khoản chưa có chứng chỉ trên { -device } này. Hãy tắt cả hai, hoặc nhập chứng chỉ trong Cài đặt.
compose-smime-missing =
    { $count ->
       *[other] Không thể mã hoá cho { $addresses } vì chưa có chứng chỉ của họ. Bạn sẽ có chứng chỉ khi nhận được thư đã ký số từ họ.
    }
compose-openpgp-sign = Ký số bằng khoá OpenPGP của bạn
compose-openpgp-signed = Đã ký số bằng khoá OpenPGP của bạn
compose-openpgp-attach-key = Đính kèm khoá công khai của tôi
compose-openpgp-key-attached = Đã đính kèm khoá công khai của bạn
compose-openpgp-key-not-attached = Không đính kèm được khoá công khai của bạn.
compose-openpgp-no-key = Thư này cần được ký số hoặc mã hoá, nhưng tài khoản chưa có khoá OpenPGP trên { -device } này. Hãy tắt cả hai, hoặc thêm khoá trong Cài đặt.
compose-openpgp-missing =
    { $count ->
       *[other] Không thể mã hoá cho { $addresses } vì chưa có khoá OpenPGP của họ.
    }
compose-openpgp-find =
    { $count ->
       *[other] Tìm khoá
    }
compose-openpgp-finding =
    { $count ->
       *[other] Đang tìm khoá…
    }
compose-openpgp-none-on-domain =
    { $count ->
       *[other] Tên miền của họ không công bố khoá. Bạn có thể tìm trên keys.openpgp.org, nhưng trang này sẽ biết bạn tìm khoá của ai.
    }
compose-openpgp-none-on-server =
    { $count ->
       *[other] keys.openpgp.org cũng không có khoá của họ. Hãy nhờ họ gửi khoá cho bạn, hoặc tắt Mã hoá.
    }
compose-openpgp-search-server = Tìm trên keys.openpgp.org
compose-openpgp-search-failed = Không tìm được: { $error }
compose-openpgp-found = Đã tìm thấy khoá. Giờ bạn có thể gửi thư mã hoá.
# Under a link the cursor is in: where it goes (the address follows), and its buttons.
compose-editor-link-go = Đi tới liên kết:
compose-editor-link-change = Đổi
compose-editor-link-remove = Gỡ
# Under a picture in the message, once it is clicked or just put in: its sizes (Small,
# Best fit for the message's width, its own size, the message's full width), in a
# signature whether it stands beside the text after it or in line with it, its
# description for people who can't see it (the file's name until it is edited), and
# taking it out.
compose-image-small = Nhỏ
compose-image-fit = Vừa khung
compose-image-original = Cỡ gốc
compose-image-full = Hết chiều rộng
compose-image-beside = Cạnh văn bản
compose-image-inline = Cùng dòng
compose-image-alt = Văn bản thay thế
compose-image-alt-edit = Sửa văn bản thay thế
compose-image-alt-placeholder = Mô tả ảnh cho người không nhìn thấy
compose-image-remove = Gỡ

# The reminder when Send finds an attachment mentioned and nothing attached.
# { $word } is the word it found, as written in the list below.
compose-forgot-attachment = Bạn đã viết “{ $word }” nhưng chưa đính kèm gì. Bạn có quên đính kèm tệp không?
compose-send-anyway = Vẫn gửi
# Words and phrases that say a file comes with the message, separated by commas, matched
# as whole words in any case. Keep it short and sure: a word that often means something
# else asks for nothing. End a word with * to match it as a stem (anhäng* for angehängt is
# not a stem: write the forms people use). English is always checked too.
compose-attachment-words = tệp đính kèm, file đính kèm, đính kèm, gửi kèm, file kèm, kèm file, kèm tệp
# The composer's switch on a reply or forward: the sender alone, everyone on the message, or
# the message passed on to someone new.
compose-answer-reply = Trả lời
compose-answer-reply-all = Trả lời tất cả
compose-answer-forward = Chuyển tiếp
compose-answer-tip = Trả lời, trả lời tất cả hoặc chuyển tiếp

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Nội dung thư
compose-toolbar-a11y = Định dạng
compose-remove-recipient-a11y = Gỡ { $address }
compose-attachments-a11y = Tệp đính kèm
compose-suggestions-a11y = Gợi ý
compose-signature-a11y = Chữ ký
compose-quoted-a11y = Thư được trích dẫn
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } trên { $count }
compose-suggestion-address-a11y = { $address }, { $position } trên { $count }

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Mẫu thư
compose-templates-search = Tìm mẫu thư
compose-templates-none = Chưa lưu mẫu thư nào
compose-templates-save = Lưu làm mẫu thư…
compose-templates-manage = Quản lý mẫu thư…
compose-templates-save-title = Lưu làm mẫu thư
compose-templates-save-detail = Lưu tiêu đề và nội dung thư. Không gồm người nhận, tệp đính kèm, chữ ký và phần trích dẫn.
compose-templates-name = Tên mẫu thư
# The name a template gets when none is typed.
compose-templates-untitled = Chưa đặt tên
compose-templates-replace = Thay thế
compose-templates-do-save = Lưu
compose-templates-replaces = Đã có mẫu thư trùng tên. Bạn muốn thay thế?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Để thay thế một mẫu thư có sẵn, hãy nhập tên của mẫu đó.
compose-templates-saved = Đã lưu làm mẫu thư “{ $name }”
compose-templates-empty = Hãy viết nội dung thư trước khi lưu thành mẫu.
compose-templates-too-large = Quá lớn để làm mẫu thư. Hãy bỏ bớt ảnh rồi thử lại.
compose-templates-full = Bạn có thể có tối đa { $n } mẫu thư. Hãy xoá bớt trong Cài đặt › Soạn thư.
# All the templates together are as large as they may be.
compose-templates-no-room = Đã hết chỗ cho mẫu thư. Hãy xoá bớt trong Cài đặt › Soạn thư.
compose-templates-taken = Tên này đã được dùng cho một mẫu thư khác.
scam-reply-note = Thư này được gửi từ { $name } <{ $address }>, nhưng thư trả lời sẽ đến { $reply }, một địa chỉ bạn chưa từng viết thư.
# In place of `scam-reply-note`, when the message answered has a red scam warning.
scam-reply-warned = Thư bạn đang trả lời có thể là lừa đảo. Thư trả lời sẽ đến { $reply }, một địa chỉ bạn chưa từng viết thư, chứ không phải { $address }.
scam-reply-instead = Trả lời { $address }

compose-show-addresses = Hiện các ô địa chỉ
compose-hide-addresses = Ẩn các ô địa chỉ
compose-forgot-subject = Thư này chưa có tiêu đề.
compose-add-subject = Thêm tiêu đề
compose-templates-none-yet = Chưa có mẫu thư. Tạo mẫu bằng “Mẫu thư mới” trong Cài đặt › Soạn thư, hoặc bằng “Lưu làm mẫu thư” khi đang viết thư.

compose-urgent = Mức quan trọng cao
