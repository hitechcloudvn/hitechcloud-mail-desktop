## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Thao tác
queue-cancel = Huỷ
queue-cancel-all = Huỷ tất cả
queue-retry = Thử lại
# How far an action is: conversations with an answer, of all of them.
queue-count = { $done }/{ $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Bắt đầu sau “{ $name }”
queue-waiting-online = Đang chờ kết nối mạng
queue-empty = Không có gì đang chờ.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done }/{ $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } thao tác · { $done }/{ $total }
# Conversations the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
       *[other] { $n } không chuyển được
    }
queue-failed-change =
    { $n ->
       *[other] { $n } không thay đổi được
    }
# Action names; { $name } is a label or folder.
queue-move-to = Chuyển đến “{ $name }”
queue-label = Gắn nhãn “{ $name }”
queue-unlabel = Gỡ “{ $name }”
# A finished action, under its name; { $n } is how many conversations.
queue-done-read = { $n } được đánh dấu đã đọc
queue-done-unread = { $n } được đánh dấu chưa đọc
queue-done-starred = { $n } được gắn sao
queue-done-unstarred = { $n } đã bỏ sao
queue-done-moved = { $n } đã chuyển đến “{ $name }”
# An action's conversations, opened from its row in Actions.
# The button back to the list of actions (a tooltip).
queue-back = Quay lại Thao tác
# The ✕ on a conversation still waiting its turn (a tooltip).
queue-thread-cancel = Huỷ cuộc trò chuyện này
# A conversation cancelled before it went out: it is back where it was.
queue-put-back = Đã trả về chỗ cũ
# Where an action's conversations are; { $n } is how many.
queue-sum-moved = { $n } đã chuyển
queue-sum-done = { $n } đã xong
queue-sum-waiting = { $n } đang chờ
queue-sum-cancelled = { $n } đã huỷ
# Under an action's conversations: what Cancel and Undo do; { $n } is how many conversations.
queue-footer-cancel = Huỷ sẽ dừng phần còn lại.
queue-footer-undo = Hoàn tác sẽ đưa cả { $n } về như cũ.
# When a finished action ended, after its line ("580 marked done · 2 min ago").
queue-ago-now = vừa xong
queue-ago-minutes = { $n } phút trước

# For screen readers: where one of an action's conversations is.
queue-item-waiting-a11y = Đang chờ
queue-item-sending-a11y = Đang thực hiện
queue-item-done-a11y = Xong
queue-item-failed-a11y = Không thực hiện được
