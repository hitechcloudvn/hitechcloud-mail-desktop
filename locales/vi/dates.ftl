# Dates and times (`when.rs`).

# A time ahead: "today at 7:29 PM".
date-today-at = hôm nay lúc { $time }
date-tomorrow-at = ngày mai lúc { $time }

# The list's groups (shown in capitals) and what a row says of yesterday.
date-today = Hôm nay
date-yesterday = Hôm qua
date-this-week = Tuần này
date-last-week = Tuần trước

# How dates are written on Windows and Linux (macOS spells them itself, in the language
# shown). chrono's strftime codes: %A weekday, %a short weekday, %B month, %b short month,
# %-d day, %Y year, %H:%M the 24-hour clock. Reorder them as the language writes dates.
date-format-time = %H:%M
date-format-time-seconds = %H:%M:%S
date-format-hour = %H
date-format-full-weekday = %A
date-format-day-month = %-d thg %-m
date-format-day-month-year = %-d thg %-m, %Y
date-format-full-weekday-day-month = %A, %-d tháng %-m
date-format-short-month = Thg %-m
date-format-month = Tháng %-m
date-format-weekday-time = %a, %H:%M
date-format-weekday-day-time = %a, %-d thg %-m, %H:%M
date-format-full-day = %A, %-d tháng %-m
date-format-month-year = Tháng %-m, %Y
date-format-long = %a, %-d thg %-m, %Y, %H:%M
date-format-long-seconds = %a, %-d thg %-m, %Y, %H:%M:%S
