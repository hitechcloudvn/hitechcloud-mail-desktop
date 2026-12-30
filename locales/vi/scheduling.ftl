# Send later and Scheduled: mail sent from this computer at a time picked.

# The times Send later offers.
scheduling-in-an-hour = Sau một giờ
scheduling-this-evening = Tối nay
scheduling-tomorrow-morning = Sáng mai
scheduling-monday-morning = Sáng thứ Hai

# { $when } is a day and time, like "tomorrow at 9:00 AM".
scheduling-notice = Đã hẹn gửi { $when }. Đừng thoát HiTechCloud Mail để thư được gửi đúng giờ.
scheduling-sample-mode = Chế độ thư mẫu: không có thư nào được hẹn gửi.
scheduling-sample-mode-send = Chế độ thư mẫu: không có thư nào được gửi.
# { $subject } is the message's subject, shortened.
scheduling-not-scheduled = Chưa hẹn gửi được “{ $subject }”. Thư nằm trong Thư nháp.
scheduling-sent = Đã gửi thư hẹn gửi: { $subject }
scheduling-sent-now = Đã gửi: { $subject }
scheduling-gone = “{ $subject }” không còn trong Thư nháp: hãy xem trong mục Đã gửi để biết thư đã đi chưa.
scheduling-not-sent = Chưa gửi được “{ $subject }”. Thư vẫn được hẹn gửi và sẽ thử lại đúng giờ.
scheduling-not-saved = Không thể lưu lịch gửi.
scheduling-not-cancelled = Không thể huỷ lịch gửi.
scheduling-cancelled = Đã huỷ lịch gửi. Thư nằm trong Thư nháp.
scheduling-being-sent = Thư đang được gửi.
scheduling-no-longer = Thư không còn được hẹn gửi.
scheduling-not-connected = Tài khoản này hiện chưa kết nối.
# { $when } is a full date and time.
scheduling-rescheduled = Đã hẹn lại { $when }.
scheduling-opened-draft = Thư này được hẹn gửi { $when }. Bạn sửa thư thì giờ gửi vẫn giữ nguyên; nhấn Gửi để gửi ngay.

# A scheduled message's row and toolbar. { $when } is a day and time, like "Mon 9:00 AM".
scheduling-sends = Gửi { $when }
# Who it goes to, on its row: { $names } is a list of names.
scheduling-to = Đến: { $names }
scheduling-to-nobody = Đến: (chưa có người nhận)
# Its recipients are not read yet.
scheduling-to-unknown = Đến: …
scheduling-send-now = Gửi ngay
scheduling-sending = Đang gửi…
scheduling-send-it-now = Gửi ngay bây giờ
scheduling-change-time = Đổi giờ
scheduling-change-time-tip = Đổi giờ gửi
scheduling-cancel = Huỷ lịch gửi
scheduling-cancel-tip = Huỷ lịch gửi: thư vẫn ở trong Thư nháp

# The Snooze menu, also used for Send later and Change time.
snooze-menu-title = Tạm ẩn
snooze-menu-title-send-later = Gửi sau
snooze-menu-title-reschedule = Đổi giờ
# The button under the calendar.
snooze-menu-confirm = Tạm ẩn
snooze-menu-confirm-send-later = Hẹn gửi
snooze-menu-confirm-reschedule = Hẹn lại
snooze-menu-pick-later = Hãy chọn một giờ muộn hơn
snooze-menu-later-today = Lát nữa hôm nay
snooze-menu-in-three-hours = Sau ba giờ
snooze-menu-tomorrow = Ngày mai
snooze-menu-tomorrow-evening = Tối mai
snooze-menu-this-weekend = Cuối tuần này
snooze-menu-next-week = Tuần sau
# { $time } is a time of day, like "4:45 PM".
snooze-menu-today = Hôm nay, { $time }
snooze-menu-pick-date = Chọn ngày
# A switch: bring the conversation back only if nobody has answered by then.
snooze-menu-no-reply = Chỉ khi không ai trả lời
snooze-menu-quick-times = Chọn nhanh
snooze-menu-time = Giờ
snooze-menu-time-placeholder = Giờ bất kỳ, ví dụ 16:45
snooze-menu-not-a-time = Giờ không hợp lệ
# The field at the top of the Snooze, Send later and Change time menus, to type a time in.
# { $examples } is filled in by the app with forms that can be typed (like 7d, 16:30):
# keep it as is.
snooze-menu-type-placeholder = Nhập thời gian, ví dụ { $examples }
# What a screen reader calls that field.
snooze-menu-type-label = Nhập thời gian
# Under the field while it is empty, or what is typed is not a time. { $examples } is
# filled in by the app (like 7d, 2w, 1h, 30min, 16:30, 2027-01-15): keep it as is.
snooze-menu-type-hint = Thử { $examples }
# What the typed time was understood as, shown above the quick times.
# { $day } is a weekday's full name, like "Monday".
snooze-guess-next-day = { $day } tuần sau
snooze-guess-next-weekend = Cuối tuần sau
snooze-guess-next-month = Tháng sau
snooze-guess-next-year = Năm sau
# { $time } is a time of day, like "4:45 PM".
snooze-guess-tomorrow-at = Ngày mai, { $time }
snooze-guess-tonight = Đêm nay
snooze-guess-this-evening = Tối nay
snooze-guess-this-afternoon = Chiều nay
snooze-guess-end-of-day = Cuối ngày
snooze-guess-end-of-week = Cuối tuần
snooze-guess-end-of-month = Cuối tháng
# { $n } is a number of minutes.
snooze-guess-in-minutes =
    { $n ->
       *[other] Sau { $n } phút
    }
# { $n } is a number of hours.
snooze-guess-in-hours =
    { $n ->
       *[other] Sau { $n } giờ
    }
# { $h } is a number of hours and { $m } a number of minutes, short: "In 1h 30min".
snooze-guess-in-hours-minutes = Sau { $h } giờ { $m } phút
# { $n } is a number of days.
snooze-guess-in-days =
    { $n ->
       *[other] Sau { $n } ngày
    }
# { $n } is a number of weeks.
snooze-guess-in-weeks =
    { $n ->
       *[other] Sau { $n } tuần
    }
# { $n } is a number of months.
snooze-guess-in-months =
    { $n ->
       *[other] Sau { $n } tháng
    }
# { $n } is a number of years.
snooze-guess-in-years =
    { $n ->
       *[other] Sau { $n } năm
    }
# The calendar's column heads, one letter each, the week starting on Monday.
snooze-menu-monday = T2
snooze-menu-tuesday = T3
snooze-menu-wednesday = T4
snooze-menu-thursday = T5
snooze-menu-friday = T6
snooze-menu-saturday = T7
snooze-menu-sunday = CN
