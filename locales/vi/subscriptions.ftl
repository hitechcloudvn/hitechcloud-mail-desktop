# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Đăng ký nhận thư
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Quản lý đăng ký nhận thư
subscriptions-reading = Đang xem qua thư của bạn…
subscriptions-none = Không có bản tin nào trong thư lưu trên máy tính này.

## The page's parts

subscriptions-by-hand = Cần tự hoàn tất
subscriptions-waiting = Đang xử lý
subscriptions-left = Đã huỷ đăng ký
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left }/{ $n }
subscriptions-left-before = Đã huỷ đăng ký trước đây
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Chưa từng mở
subscriptions-part-others = Khác
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Hộp thư đang hiện

## The senders, to tick

subscriptions-picked =
    { $n ->
       *[other] Đã chọn { $n }
    }
subscriptions-pick-none = Bỏ chọn tất cả
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when HiTechCloud Mail began to count.
subscriptions-emails =
    { $n ->
       *[other] { $n } thư
    }
subscriptions-opened = Đã mở { $opened }/{ $n }
subscriptions-marked-read = { $read }/{ $n } được đánh dấu đã đọc
subscriptions-keep = Giữ lại
subscriptions-kept = Đã giữ lại

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
       *[other] Đã chọn { $n } người gửi
    }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $n } trong { $account }
subscriptions-in-mailboxes =
    { $n ->
       *[other] trong { $n } hộp thư
    }
subscriptions-ask =
    { $n ->
       *[other] Huỷ đăng ký nhận thư từ { $n } người gửi?
    }
subscriptions-ask-now =
    { $n ->
       *[other] { $n } yêu cầu được gửi đi ngay.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand =
    { $n ->
       *[other] { $n } yêu cầu bạn phải tự hoàn tất.
    }
subscriptions-archive =
    { $n ->
       *[other] Lưu trữ luôn { $n } cuộc trò chuyện của họ trong hộp thư đến
    }
# How many senders have answered, of all those asked.
subscriptions-answers =
    { $n ->
       *[other] { $n }/{ $all } đã trả lời
    }

## What came of it, beside a sender

subscriptions-sent = Đã gửi yêu cầu
subscriptions-accepted = Yêu cầu được chấp nhận
subscriptions-done-by-hand = Đã tự hoàn tất
subscriptions-watch = Người gửi nào sau ba ngày vẫn gửi thư cho bạn sẽ hiện lại ở đầu danh sách.

## To finish by hand: why, and the buttons

subscriptions-why-page = Chỉ nhận yêu cầu trên trang web
subscriptions-why-email = Chỉ nhận yêu cầu qua email
subscriptions-why-refused = Đã từ chối yêu cầu tự động
subscriptions-why-unreached = HiTechCloud Mail không kết nối được
subscriptions-why-unsure = HiTechCloud Mail đã đóng trước khi có trả lời
subscriptions-why-still-writes = Vẫn gửi thư cho bạn sau khi bạn huỷ đăng ký
subscriptions-opened-page = Bạn đã mở trang của họ. Đã huỷ xong chưa?
subscriptions-opened-email = Bạn đã soạn thư huỷ đăng ký. Đã gửi chưa?
subscriptions-open-page = Mở trang
subscriptions-reopen-page = Mở lại
subscriptions-prepare-email = Soạn thư
subscriptions-again = Thử lại
subscriptions-done = Đã xong
subscriptions-stay = Tiếp tục nhận thư từ { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
       *[other] { $n } người gửi đã chấp nhận yêu cầu huỷ đăng ký của bạn.
    }
subscriptions-not-left-many =
    { $n ->
       *[other] Còn { $n } người gửi bạn cần tự hoàn tất, trong mục Đăng ký nhận thư.
    }
