# HiTechCloud Mail's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons HiTechCloud Mail has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Đang xem qua thư của bạn…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Lưu trữ tất cả
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Mở { $file }
# How many more emails, before the names of who they are from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
       *[other] { $n } thư khác:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Hộp thư
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Người gửi mới
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
       *[other] và { $n } thư nữa
    }
# { $name } is a person or a company.
mcp-view-blocked = Đã chặn: { $name }
mcp-view-left-list = Đã huỷ đăng ký nhận thư từ { $name }
# HiTechCloud Mail is asking in a small window of its own.
mcp-view-answer-there = Hãy trả lời trong cửa sổ của HiTechCloud Mail.
# The user said no there.
mcp-view-nothing-changed = Không có gì thay đổi.
mcp-view-mailbox-empty = Hộp thư này không còn gì.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Đã xử lý hết
mcp-view-nothing-left = Ở đây không còn gì.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
       *[other] { $n } thư sẽ hiện lại sau.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Đã lưu trữ: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } sẽ hiện lại { $when }
mcp-view-archived-all =
    { $n ->
       *[other] Đã lưu trữ { $n } thư
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Một số thư không lưu trữ được.
mcp-view-file-opened = { $file } đang mở trên máy tính của bạn.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Hãy trả lời thư tôi đã chọn trong danh sách của HiTechCloud Mail
# The assistant's app can't take that message.
mcp-view-ask-yourself = Hãy yêu cầu trợ lý trả lời thư này ngay trong cuộc trò chuyện.
mcp-view-opening = Đang mở…
mcp-view-cut = Xem phần cuối của thư này trong HiTechCloud Mail.

## The draft

mcp-view-writing = Đang viết thư nháp…
mcp-view-no-subject = Không có tiêu đề
# For screen readers: the text field.
mcp-view-draft-text = Nội dung thư nháp
# { $address } is the account it is sent from.
mcp-view-from = Từ { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Gỡ { $name }
# A button, for screen readers and as a tooltip: opens the draft in HiTechCloud Mail's composer.
mcp-view-open-in-hitechcloud-mail = Mở trong HiTechCloud Mail
mcp-view-opened-in-hitechcloud-mail = Đang mở trong khung soạn thư của HiTechCloud Mail.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Sửa tại đây
# Under the text: what HiTechCloud Mail adds below it.
mcp-view-signed-quoted = Chữ ký và thư được trích dẫn sẽ nằm bên dưới.
mcp-view-signed = Chữ ký sẽ nằm bên dưới.
mcp-view-quoted = Thư được trích dẫn sẽ nằm bên dưới.
# What became of the draft.
mcp-view-made = Đã tạo thư nháp, có sẵn trong HiTechCloud Mail.
# This account doesn't let assistants ask to send.
mcp-view-send-from-hitechcloud-mail = Đã tạo thư nháp, hãy gửi từ HiTechCloud Mail.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Đã tạo thư nháp, hãy gửi từ HiTechCloud Mail trên máy tính.
mcp-view-edits = Các thay đổi của bạn sẽ được gửi cùng thư. Mở thư để giữ chúng trong HiTechCloud Mail.
mcp-view-edited = Đã sửa tại đây
mcp-view-confirm-there = Đang chờ bạn xác nhận trong HiTechCloud Mail…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Đã xác nhận: HiTechCloud Mail đang gửi thư.
mcp-view-sent = Đã gửi.
mcp-view-not-sent = Chưa gửi.
mcp-view-deleted = Đã xoá thư nháp.
mcp-view-gone = Thư nháp này đã được gửi, bị xoá hoặc đang được soạn tiếp trong HiTechCloud Mail.
mcp-view-scheduled = Đã hẹn gửi trong HiTechCloud Mail: huỷ lịch ở đó nếu muốn sửa.
# The draft was changed in HiTechCloud Mail or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Trong lúc đó, thư nháp này đã được sửa ở nơi khác.
mcp-view-see-theirs = Xem bản mới
mcp-view-keep-mine = Giữ bản của tôi

## When something doesn't work

mcp-view-failed = Chưa thực hiện được. Hãy thử lại sau giây lát hoặc thao tác trong HiTechCloud Mail.
mcp-view-error-level = Tài khoản này không cho phép việc này. Bạn có thể thay đổi trong Cài đặt › Trợ lý MCP.
mcp-view-error-busy = HiTechCloud Mail đang bận. Hãy thử lại sau giây lát.
mcp-view-error-too-many = Quá nhiều yêu cầu cùng lúc. Hãy thử lại sau một phút.
mcp-view-error-asking = HiTechCloud Mail đang hỏi bạn việc khác. Hãy trả lời trước đã.
mcp-view-error-open = HiTechCloud Mail đang mở một việc khác. Hãy hoàn tất hoặc đóng lại trước.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Không còn ai chờ bạn quyết định ở đó nữa.
