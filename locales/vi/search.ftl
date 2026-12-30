# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = GẦN ĐÂY
search-tips = MẸO TÌM KIẾM
search-people = NGƯỜI
search-conversations = CUỘC TRÒ CHUYỆN
search-places = THƯ MỤC VÀ NHÃN

# Empties the list of recent searches.
search-clear-recent = Xoá tất cả
search-forget-recent = Xoá khỏi mục gần đây

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Từ một người
search-tip-subject = Trong tiêu đề
search-tip-in = Trong thư mục hoặc nhãn
search-tip-attachment = Có tệp đính kèm
search-tip-note = Có ghi chú
search-tip-unread = Chỉ thư chưa đọc
search-tip-after = Từ một ngày trở đi: 2026, 2026-03-15, 3/2026
search-tip-combine = Loại bỏ một từ, hoặc tìm một trong hai
# What to type for the tip above: any word after the "-". OR stays as it is.
search-tip-combine-words = -từ  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Tất cả kết quả cho “{ $query }”
# Tooltip on a person found.
search-person-tip = Mọi thư đã trao đổi với họ

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Không có kết quả cho “{ $query }”

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Xem 1 kết quả cho “{ $query }”
search-see-count =
    { $n ->
       *[other] Xem tất cả { $count } kết quả cho “{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
       *[other] Xem khoảng { $count } kết quả cho “{ $query }”
    }
search-see-all = Xem tất cả kết quả cho “{ $query }”

search-nothing-yet = Chưa tìm thấy gì. Nhấn Return để xem tất cả kết quả.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Tất cả tài khoản
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Tìm trong tất cả thư
search-searching = Đang tìm thư
search-clear = Xoá

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Di chuyển
search-hint-open = Mở
search-hint-account = Tài khoản
search-hint-close = Đóng
search-trash-and-spam = Thùng rác và Thư rác
search-trash-and-spam-tip = Tìm cả trong Thùng rác và Thư rác

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Tìm thư
search-results-a11y = Kết quả
search-count-a11y =
    { $n ->
       *[other] Tìm thấy { $n } cuộc trò chuyện
    }
