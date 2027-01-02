# Reading an email: the conversation view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Xong
reading-delete = Xoá
reading-mark-done = Đánh dấu xong
reading-snooze = Tạm ẩn
reading-star = Gắn sao
reading-remove-star = Bỏ sao
reading-move-to = Chuyển đến
reading-move-to-trash = Chuyển vào thùng rác
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Bỏ thư nháp
reading-more-actions = Thao tác khác
reading-back-to-list = Về danh sách
reading-toggle-list = Hiện hoặc ẩn danh sách thư
reading-edit-draft = Sửa thư nháp
reading-edit-draft-tip = Mở thư nháp này để soạn tiếp
# The conversations kept open over the reading pane.
reading-tabs = Thẻ
reading-tab-close = Đóng thẻ
reading-previous-thread = Cuộc trò chuyện trước
reading-next-thread = Cuộc trò chuyện sau

## A message's header

reading-reply-to-message = Trả lời thư này
reading-reply-all-to-message = Trả lời tất cả cho thư này
reading-forward-message = Chuyển tiếp thư này
reading-text-size = Cỡ chữ
reading-message-actions = Thao tác khác cho thư này
# A snoozed conversation's chip; { $when } is a date and time.
reading-snoozed-until = Đến { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = đến { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = đến { $first }, { $second } và { $n } người khác
reading-to-you = đến bạn
reading-to-undisclosed = đến người nhận không được tiết lộ
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = tôi
# The sender, when it is one of the user's own addresses without a name.
reading-me = Tôi

## The details card under a message's header

reading-field-from = Từ
reading-field-to = Đến
reading-field-cc = Cc
reading-field-reply-to = Trả lời đến
reading-field-date = Ngày
reading-field-security = Bảo mật
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Từ: { $value }
reading-copied-to = Đến: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Trả lời đến: { $value }
reading-copied-date = Ngày: { $value }
# A pill beside the user's own address.
reading-you = Bạn
reading-copied = Đã sao chép
reading-copy-all = Sao chép tất cả
reading-copy-address = Sao chép địa chỉ
reading-copy-date = Sao chép ngày
# The card under the subject of a message that gives a sign-in or verification code.
reading-code = Mã xác minh
reading-copy-code = Sao chép mã

## Attachments

reading-quick-look = Xem nhanh
reading-show-in-folder = Hiện trong thư mục
# The button on a calendar invitation (.ics): opens it in the system's calendar app, which offers to add it.
reading-add-to-calendar = Thêm vào lịch
# The card over a conversation with a calendar invitation: an all-day event, a time span
# ("2:00 PM – 3:00 PM"), the mark on one called off, the button to join it online (a video
# call), and the phone number's tooltip (a click copies it).
reading-event-all-day = Cả ngày
reading-event-range = { $start } – { $end }
reading-event-cancelled = Đã huỷ
reading-event-join = Tham gia
reading-event-copy-phone = Sao chép số
reading-saved = Đã lưu
reading-save-ask = Lưu…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Đã lưu vào { $folder }
reading-save-to = Lưu vào { $folder }
reading-save-all = Lưu tất cả
# In Save all's place while some of a message's attachments are picked; { $n } is how many.
reading-save-picked = Lưu { $n }
# On the card under the pointer while several attachments are dragged.
reading-files-dragged = { $n ->
   *[other] { $n } tệp
}
reading-save-all-to = Lưu tất cả vào { $folder }
reading-drag-not-ready = { $name } vẫn đang tải về. Hãy kéo lại sau giây lát.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = TỆP
reading-attachments-need-account = Cần có tài khoản đang kết nối để tải tệp đính kèm.
reading-preview-failed = Không thể xem trước tệp: { $error }
reading-save-failed = Không thể lưu tệp đính kèm: { $error }
reading-ask-save-failed = Không thể hỏi nơi lưu: { $error }
reading-download-failed = Không thể tải tệp đính kèm: { $error }
reading-image-failed = Không thể tải ảnh: { $error }
reading-open-not-what-it-says = Tệp đính kèm này không đúng loại như tên của nó nên không được mở.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Không tìm thấy { $folder } nên tệp được lưu vào thư mục Tải về.

## The conversation

reading-remove-label = Gỡ nhãn
reading-in-trash-own-server = Đang ở Thùng rác. Máy chủ thư có thể xoá sau một thời gian.
reading-in-trash-gmail = Đang ở Thùng rác. Gmail sẽ xoá vĩnh viễn sau 30 ngày.
reading-restore = Khôi phục
reading-in-spam = Thư này nằm trong Thư rác. Hãy cẩn thận với liên kết và tệp đính kèm.
reading-not-spam = Không phải thư rác
reading-unsubscribe = Huỷ đăng ký
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Mở { $host } trong trình duyệt để huỷ đăng ký
reading-unsubscribe-opens-page = Mở trang của bản tin trong trình duyệt để huỷ đăng ký
reading-unsubscribe-prepares = Soạn sẵn thư huỷ đăng ký để bạn gửi
reading-unsubscribe-invalid = Địa chỉ huỷ đăng ký của bản tin này không hợp lệ.
reading-unsubscribe-busy = Hãy viết xong hoặc đóng thư đang soạn, rồi nhấp lại vào Huỷ đăng ký.
# Unsubscribe's tooltip when the list takes one click; { $host } is its website.
reading-unsubscribe-asks = Yêu cầu { $host } huỷ đăng ký cho bạn mà không cần mở trang
# The Unsubscribe button once the list has taken the request.
reading-unsubscribed = Đã huỷ đăng ký
reading-unsubscribe-sent = Đã yêu cầu { $host } huỷ đăng ký cho bạn.
reading-unsubscribe-refused = { $host } không chấp nhận yêu cầu. Nhấp lại vào Huỷ đăng ký để mở trang của họ.
reading-expand-all = Mở rộng tất cả
reading-collapse-all = Thu gọn tất cả
# The button on a reply's quoted history.
reading-quoted-show = Hiện nội dung đã thu gọn
reading-quoted-hide = Ẩn nội dung đã mở rộng
# Messages of a conversation set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
       *[other] { $n } thư không ở trong Thùng rác
    }
reading-aside-not-in-spam =
    { $n ->
       *[other] { $n } thư không ở trong Thư rác
    }
reading-aside-deleted =
    { $n ->
       *[other] { $n } thư đã xoá
    }
reading-aside-in-spam =
    { $n ->
       *[other] { $n } thư trong Thư rác
    }
reading-aside-in-trash-or-spam =
    { $n ->
       *[other] { $n } thư trong Thùng rác hoặc Thư rác
    }
reading-aside-show = Hiện
# On a message shown among the others although it is in Trash or Spam.
reading-message-deleted = Đã xoá
reading-message-in-spam = Trong Thư rác
# On a message of a conversation that was written but never sent.
reading-message-draft = Thư nháp
reading-aside-hide = Ẩn
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
       *[other] { $n } thư đang ẩn
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = từ { $names }
reading-senders-two = { $a } và { $b }
reading-senders-three = { $a }, { $b } và { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
       *[other] { $a }, { $b } và { $n } người khác
    }

## A message's body

reading-long-message = Thư này dài nên phần còn lại chưa được hiện.
reading-show-whole-message = Hiện toàn bộ thư
reading-images-hidden = Ảnh từ xa đang bị ẩn để bảo vệ quyền riêng tư của bạn.
reading-load-images = Tải ảnh
# The strip over an email's images when Settings leaves them out of reader mode (for plain reading, not privacy).
reading-images-off = Ảnh đang bị ẩn ở chế độ đọc.
# The strip's button: shows this conversation's images in reader mode.
reading-show-images = Hiện ảnh
# The strip over an email's images in reader mode while they are shown; its button hides them (for readability, not privacy).
reading-images-shown = Ảnh đang hiện ở chế độ đọc.
# The strip's button: hides this conversation's images in reader mode.
reading-hide-images = Ẩn ảnh
# A button by remote images held back: they load for every email from this sender from now on. $sender is an email address or a domain, such as news@example.com or example.com.
reading-images-always-from = Luôn tải từ { $sender }
# Under the Always from buttons, for an email whose sender couldn't be checked: its sender is trusted by address all the same.
reading-images-unverified = HiTechCloud Mail không xác minh được người gửi này.
# Over held images of an email that failed its sender's check (DMARC): why there are no Always from buttons.
reading-images-failed = Thư này không vượt qua bước kiểm tra người gửi nên ảnh sẽ không tự động tải.
# An image that is not shown, with its description.
reading-image-alt = Ảnh: { $alt }
reading-no-content = Không có nội dung
reading-load-failed = Không thể tải thư này.
reading-message-gone = Thư này không còn trên máy chủ.
reading-show-failed = Không thể hiện thư này.
reading-try-again = Thử lại
# The AI summary over a conversation, and how many messages it sums up.
reading-brief = Tóm tắt
reading-brief-from =
    { $n ->
       *[other] từ { $n } thư
    }

## Notices

reading-no-html = Thư này không có bản HTML để hiện.
reading-original-unavailable = Hệ thống này không hỗ trợ chế độ xem gốc.
reading-still-loading = Thư vẫn đang tải. Hãy thử lại sau giây lát.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = In từ HiTechCloud Mail ngày { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
       *[other] Cuộc trò chuyện · { $n } thư
    }
# One message of a conversation: its place, oldest first, of how many.
reading-print-message-of = Thư { $place }/{ $n }
reading-print-message = Thư
reading-print-no-subject = (không có tiêu đề)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = đến { $names }
reading-print-cc = cc { $names }
# Linux, where the desktop has no print dialog for apps: the pages opened in the
# PDF viewer instead.
reading-print-opened-pdf = Hệ thống này không có hộp thoại in nên thư được mở dưới dạng PDF. Hãy in từ đó.
# Linux: the pages could not be made into a PDF to print.
reading-print-failed = Không chuẩn bị được trang để in. Hãy thử lại sau giây lát.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Thư này quá lớn để hiện ở đây.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Đã ký số
reading-smime-signed-encrypted = Đã ký số và mã hoá
reading-smime-unverified = Chữ ký số chưa xác minh
reading-smime-mismatch = Người ký không khớp
reading-smime-invalid = Chữ ký số không hợp lệ
reading-smime-encrypted = Đã mã hoá
reading-smime-locked = Không giải mã được
reading-smime-trusted-detail = Chữ ký số hợp lệ và chứng chỉ đáng tin cậy. Thư không bị thay đổi từ khi được ký.
reading-smime-unverified-detail = Chữ ký số hợp lệ, nhưng chứng chỉ do một tổ chức mà { -device } này không tin cậy cấp.
reading-smime-mismatch-detail = Chữ ký số hợp lệ, nhưng chứng chỉ thuộc về một địa chỉ khác với địa chỉ của người gửi.
reading-smime-invalid-detail = Thư đã bị thay đổi sau khi ký, hoặc chữ ký số bị hỏng.
reading-smime-encrypted-detail = Thư này được mã hoá cho bạn và đã được giải mã trên { -device } này.
reading-smime-locked-detail = Thư này được mã hoá cho một chứng chỉ không có trên { -device } này. Hãy nhập chứng chỉ đó trong Cài đặt để đọc thư.
# A sender whose brand logo a certificate proves to be theirs. $issuer is the authority that
# checked it (DigiCert, Inc.), $organisation whose logo it is (PayPal, Inc.).
reading-verified = Người gửi đã xác minh
reading-verified-detail = { $issuer } đã kiểm tra rằng { $domain } và logo này thuộc về { $organisation }.
reading-openpgp-unverified = Đã ký số, khoá chưa xác minh
reading-openpgp-trusted-detail = Chữ ký số hợp lệ và bạn đã xác minh khoá OpenPGP này. Thư không bị thay đổi từ khi được ký.
reading-openpgp-unverified-detail = Chữ ký số hợp lệ. Để chắc chắn khoá là của người gửi, hãy đối chiếu dấu vân tay của khoá với họ, rồi đánh dấu là đã xác minh trong Cài đặt.
reading-openpgp-mismatch-detail = Chữ ký số hợp lệ, nhưng khoá OpenPGP thuộc về một địa chỉ khác với địa chỉ của người gửi.
reading-openpgp-locked-detail = Thư này được mã hoá bằng OpenPGP. Hãy thêm khoá OpenPGP của bạn trong Cài đặt để đọc thư.
reading-openpgp-changed = Khoá OpenPGP của { $address } đã thay đổi. Trước khi tin cậy, hãy hỏi lại họ xem dấu vân tay mới có đúng là của họ không.
reading-openpgp-changed-before = Trước đây: { $fingerprint }
reading-openpgp-changed-now = Hiện tại: { $fingerprint }
reading-openpgp-attached-key = Thư này có đính kèm một khoá OpenPGP. Thêm khoá để gửi thư mã hoá cho chủ của khoá.
reading-openpgp-add-key = Thêm khoá
reading-openpgp-key-added = Đã thêm khoá OpenPGP của { $address }.
reading-openpgp-key-not-added = Không thể thêm khoá đó.

reading-view-eml = Xem mã nguồn
reading-source-title = Mã nguồn thư
reading-source-tab-full = Toàn bộ thư
reading-source-tab-headers = Phần đầu thư
reading-source-copy-eml = Sao chép mã nguồn
reading-source-copy-headers = Sao chép phần đầu thư
reading-source-save-eml = Lưu mã nguồn
reading-source-loading = Đang tải mã nguồn…
reading-source-unavailable = Thư này không có mã nguồn để xem.
reading-source-failed = Không thể tải mã nguồn: { $error }
reading-source-truncated = Chỉ hiện 256 KB đầu tiên để ứng dụng chạy mượt. Dùng Sao chép mã nguồn hoặc Lưu mã nguồn để lấy toàn bộ thư.
reading-source-too-large = Thư này lớn hơn 10 MB nên không được chép vào bảng nhớ tạm. Hãy dùng Lưu mã nguồn.
reading-source-copied = Đã sao chép mã nguồn
reading-source-saved = Đã lưu { $name }

## A conversation's note (`note_card.rs`).
notes-add = Thêm ghi chú
notes-edit = Sửa ghi chú
notes-placeholder = Viết ghi chú cho riêng bạn…
notes-save = Lưu ghi chú
notes-delete = Xoá ghi chú
notes-deleted = Đã xoá ghi chú

## For screen readers (VoiceOver, Narrator, Orca)

# One message of a conversation: who sent it and when; { $when } is a date or time as the reader shows it.
reading-message-a11y = Thư từ { $sender }, { $when }
# The same for one that was written but never sent.
reading-message-draft-a11y = Thư nháp từ { $sender }, { $when }
# A message's attached files.
reading-attachments-a11y = Tệp đính kèm
# Over a message's text (Settings › Reading), the button after the attachments two lines
# hold: it shows the rest.
reading-more-files = +{ $n } tệp
reading-more-files-a11y =
    { $n ->
       *[other] Hiện thêm { $n } tệp đính kèm
    }
# The labels on a conversation, under its subject.
reading-labels-a11y = Nhãn

# On an open email that came to other accounts too. { $accounts } is their addresses, separated
# by commas.
reading-also-in = Cũng có trong { $accounts }

# The Screener: mail from someone the user does not know waits for a yes or a no.
# { $name } is the sender's name or address.
screener-ask = { $name } viết cho bạn lần đầu. Bạn có muốn nhận thư của họ?
screener-yes = Chấp nhận
screener-no = Chặn
screener-yes-tip = Chấp nhận: từ nay thư của họ vào hộp thư đến
screener-no-tip = Chặn: từ nay thư của họ vào mục Đã chặn
screener-let-in = Thư của { $name } sẽ vào hộp thư đến của bạn
screener-offline = Bạn đang ngoại tuyến. Cần có kết nối mạng để chặn người gửi.
screener-not-saved = Không thể thay đổi cài đặt này.

## Scam and look-alike warnings, over a message (`scam_card`). Each reason is a sentence of its
## own: a bullet under a red warning's title, or after `scam-careful` in the quiet line.
scam-careful = Hãy cẩn thận với thư này.
scam-title = Thư này có thể là lừa đảo
scam-title-company = Thư này có thể không phải từ { $company }
scam-look-alike = Thư được gửi từ { $domain }, trông giống { $like } nhưng là một trang khác.
scam-name-in-domain = Thư được gửi từ { $domain }, có dùng tên của { $like } nhưng là một trang khác.
scam-other-ending = Thư được gửi từ { $domain }, không phải { $like }.
scam-claims-company = Tên người gửi ghi là “{ $name }”, nhưng thư được gửi từ { $domain }.
scam-personal-mailbox = Tên người gửi ghi là “{ $name }”, nhưng thư được gửi từ một hộp thư cá nhân, { $address }.
scam-unreadable-sender = Tên người gửi ghi là “{ $name }”, nhưng không đọc được địa chỉ của họ.
scam-hosted-page = Có liên kết dẫn đến { $opens }, một dịch vụ mà ai cũng có thể tạo trang.
scam-link-mismatch = Có liên kết ghi { $shown } nhưng lại mở { $opens }.
scam-link-look-alike = Có liên kết ghi { $shown } nhưng lại mở { $opens }, chỉ trông giống trang đó.
scam-opens-look-alike = Có liên kết mở { $opens }, được làm cho giống { $like }.
scam-number-link = Có liên kết mở một địa chỉ toàn số, { $opens }.
scam-known-name = { $name } thường viết từ { $usual }, không phải { $address }.
scam-failed-checks = Thư tự nhận là từ { $domain }, nhưng không vượt qua các bước kiểm tra để chứng minh điều đó.
scam-address-in-name = Tên người gửi hiện một địa chỉ email không phải của họ: { $name }.
scam-risky-file = Tệp { $name } có thể gây hại cho máy tính của bạn.
scam-replies-elsewhere = Thư trả lời sẽ đến một địa chỉ khác, { $address }.
scam-first-from-domain = Bạn ít khi nhận được thư từ { $domain }.
scam-nameless = Thư được gửi từ { $domain }, nhưng liên kết trong thư dẫn đến { $opens }, và nội dung không nhắc đến cả hai.
scam-hidden-text = Thư giấu nhiều chữ, một mánh để lọt qua bộ lọc thư rác.
scam-impossible-address = Địa chỉ của người gửi, { $address }, không thể là địa chỉ thật.
scam-odd-letters = Có ký tự ẩn hoặc ký tự giả giống chữ thật trong “{ $text }”.
scam-your-name = Tên người gửi hiện là { $name }, chính là tên của bạn, nhưng thư được gửi từ nơi khác.
scam-mailbox-notice = Thư nói về hộp thư của bạn, nhưng không có gì cho thấy nhà cung cấp email của bạn đã gửi.
scam-greets-by-address = Thư chào bạn bằng địa chỉ email chứ không phải bằng tên.
scam-only-picture = Thư chỉ có một ảnh, và không có gì chứng minh ai đã gửi.
scam-to-spam = Chuyển vào thư rác
scam-trust = Tin cậy người gửi này
scam-link-title = Liên kết này dẫn đến nơi khác
scam-link-detail = Trên thư ghi { $shown }, nhưng liên kết lại mở { $opens }.
scam-link-stay = Không mở
scam-link-open = Vẫn mở

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Lịch sử thư với { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Hiện tất cả
reading-person-none = Không có cuộc trò chuyện khác
# In the place of that count when there is none: opens the sender's card.
reading-person-about = Về người gửi
# Under a sender's name: how many conversations there are with them besides the open one.
reading-person-count =
    { $n ->
       *[other] { $n } cuộc trò chuyện khác
    }
# As above, when there are more than were counted.
reading-person-count-over = Hơn { $n } cuộc trò chuyện khác
# Over Automatic and the inbox categories: where their mail goes, picked on the card.
reading-person-show-in = Luôn hiện trong
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }

reading-word-read = Đã đọc
reading-word-unread = Chưa đọc
reading-word-move = Chuyển
reading-labels = Nhãn
reading-tags = Thẻ
reading-find-placeholder = Tìm trong cuộc trò chuyện này
reading-find-count = { $at } / { $total }
reading-find-count-more = { $at } / { $total }+
reading-find-none = Không tìm thấy
reading-find-previous = Kết quả trước
reading-find-next = Kết quả sau
reading-find-close = Đóng
reading-find-unfold = Hiện kết quả trong phần đã thu gọn
reading-remove-tag = Gỡ thẻ
reply-later-title = Trả lời sau
reply-later-remove = Bỏ khỏi Trả lời sau
reply-later-added = { $n ->
    [one] Đã thêm vào Trả lời sau
   *[other] Đã thêm { $n } vào Trả lời sau
}
reply-later-removed = { $n ->
    [one] Đã bỏ khỏi Trả lời sau
   *[other] Đã bỏ { $n } khỏi Trả lời sau
}
reply-later-count = { $n } cần trả lời
reply-later-start = Trả lời lần lượt
reply-later-skip = Bỏ qua
reply-later-stop = Dừng
reply-later-all-answered = Đã trả lời hết
reply-later-empty-title = Không có gì cần trả lời
reply-later-empty-line = Những cuộc trò chuyện bạn đưa vào Trả lời sau sẽ chờ ở đây.

reading-urgent = Mức quan trọng cao
