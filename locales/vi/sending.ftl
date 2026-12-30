# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Đang gửi…
sending-recovery-incomplete = HiTechCloud Mail không kiểm tra được hết các thư đang chờ. Hãy xem mục Đã gửi và Thư nháp trước khi gửi lại.
sending-sent = Đã gửi thư.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Đã gửi thư đang chờ “{ $subject }”.
# Added after a notice that mail was sent, when its copy is not in Sent yet: the server
# (IMAP) did not take it there, so it is kept and filed later, or it could not be checked.
sending-copy-later = HiTechCloud Mail giữ một bản sao và sẽ lưu vào mục Đã gửi khi máy chủ cho phép.
sending-copy-unconfirmed = HiTechCloud Mail không kiểm tra được mục Đã gửi có bản sao hay chưa.
# Instead, when the account (IMAP) has no Sent folder at all: the copy waits until one is
# chosen in Settings › Accounts › the account › Mailbox behaviors. The notice's button opens it.
sending-copy-no-sent = Tài khoản này không có thư mục Đã gửi nên HiTechCloud Mail giữ một bản sao. Hãy chọn thư mục trong Cài đặt › Tài khoản để HiTechCloud Mail lưu bản sao vào đó.
sending-choose-sent = Chọn thư mục Đã gửi

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Tệp đính kèm vẫn đang được chuyển sang tài khoản bạn chọn. Hãy thử lại sau giây lát.
sending-empty = Hãy viết tiêu đề hoặc nội dung trước.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = “{ $address }” không phải là địa chỉ email hợp lệ.
sending-no-recipient = Hãy thêm ít nhất một người nhận.
sending-too-large = Tổng dung lượng tệp đính kèm tối đa là 25 MB.
sending-sample-mode = Chế độ thư mẫu: thư không được gửi đi đâu.
sending-not-connected = Tài khoản đó chưa kết nối. Hãy thử lại sau giây lát.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Chưa gửi được: { $error }

# Offline
sending-offline-queued = Bạn đang ngoại tuyến. Thư sẽ được gửi khi có kết nối trở lại.
sending-offline-not-kept = Bạn đang ngoại tuyến và không thể lưu thư trên { -device } này. Đừng thoát cho đến khi thư được gửi.
# The server had no room to take the message now; nothing went out, and the app sends it again by itself.
sending-busy-queued = Máy chủ thư đang bận. Thư sẽ được gửi sau giây lát.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Đã kết nối lại.
sending-back-online-kept =
    Đã kết nối lại. “{ $subject }” { $unsure ->
        [yes] có thể đã được gửi: hãy xem mục Đã gửi
       *[no] không gửi được
    }. { $saved ->
        [yes] Thư nằm trong Thư nháp.
       *[no] Thư được giữ trên { -device } này.
    }
sending-back-online-sent =
    { $n ->
       *[other] Đã kết nối lại. Đã gửi { $n } thư đang chờ.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
       *[other] Đã kết nối lại. { $n } thay đổi không thực hiện được trên máy chủ.
    }

# A message that could not be sent.
sending-maybe-sent = “{ $subject }” có thể đã được gửi: hãy xem mục Đã gửi trước khi gửi lại.
sending-not-sent = Chưa gửi được “{ $subject }”.
# The same, for a forward whose forwarded message was moved or deleted on the server.
sending-forwarded-gone = Chưa gửi được “{ $subject }”: thư được chuyển tiếp không còn trên máy chủ nên tệp đính kèm của thư đó đã bị gỡ.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Thư nằm trong Thư nháp.
sending-why-kept = { $why } Thư được giữ trên { -device } này.
sending-why-lost = { $why } Không lưu được thư ở đâu cả, nên nếu thoát bạn sẽ mất thư này.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Thư bạn đang viết sẽ có trong Thư nháp sau khi bạn đăng nhập.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
       *[other] Thư sẽ không được gửi, mà chuyển vào Thư nháp khi có kết nối trở lại.
    }

# A message found unfinished when HiTechCloud Mail opens. { $what } is "A message" or the quoted subject.
sending-a-message = Một thư
sending-quoted-subject = “{ $subject }”
sending-quit-writing = { $what } đang viết dở.
sending-quit-unscheduled = { $what } chưa kịp hẹn gửi khi HiTechCloud Mail thoát.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Thư đã được lưu trên máy và sẽ vào Thư nháp khi máy chủ phản hồi.
