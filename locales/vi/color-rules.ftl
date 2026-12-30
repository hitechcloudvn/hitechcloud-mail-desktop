# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Tô màu { $color }

## The colors

color-rules-red = đỏ
color-rules-orange = cam
color-rules-yellow = vàng
color-rules-green = xanh lá
color-rules-teal = xanh ngọc
color-rules-blue = xanh dương
color-rules-purple = tím
color-rules-pink = hồng

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Tô màu thư tương tự…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Tô màu thư
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Thư cần tô màu
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Từ { $address }
color-rules-from-domain = Từ mọi người ở { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Có tiêu đề này…
# The name of that field, and its hint while it is empty.
color-rules-subject = Từ trong tiêu đề
# Over the eight colors.
color-rules-color = Màu
# Opens the full form for a rule.
color-rules-more = Tuỳ chọn khác…
color-rules-add = Thêm quy tắc
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Cập nhật quy tắc
color-rules-update-note = Thao tác này cập nhật quy tắc bạn đã có, bật quy tắc và đưa lên đầu danh sách.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Cách chọn thư
color-rules-form = Biểu mẫu
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Quy tắc màu mới
color-rules-title-edit = Sửa quy tắc màu
# The same words and signs as in HiTechCloud Mail's search, like from:dana.
color-rules-search = Cú pháp tìm kiếm
# Over the conditions: mail has to meet every one of them.
color-rules-all = Khớp tất cả điều kiện sau
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Điều kiện { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Mục cần kiểm tra
color-rules-match-a11y = Cách so khớp
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Miền người gửi
color-rules-field-sender = Người gửi
color-rules-field-subject = Tiêu đề
color-rules-field-label = Nhãn
color-rules-field-attachment = Tệp đính kèm
# Whether the mail is unread or read.
color-rules-field-status = Trạng thái
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = là
color-rules-is-not = không phải là
# Between "Subject" and words in it.
color-rules-contains = có chứa
color-rules-contains-not = không chứa
# After "Attachment": the mail has one, or has none.
color-rules-has = có
color-rules-has-none = không có
# After "Status": the mail is unread, or is read.
color-rules-unread = chưa đọc
color-rules-read = đã đọc
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = name@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Chọn nhãn
color-rules-no-labels = Chưa có nhãn nào
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Hãy nhập đầy đủ địa chỉ, ví dụ name@example.com. Để chọn mọi người trong một miền, hãy chọn Miền người gửi.
# Under a domain that is not one.
color-rules-not-a-domain = Hãy nhập một miền, ví dụ example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Gỡ điều kiện { $n }
color-rules-add-condition = Thêm điều kiện
# Over the field for search text, and its name.
color-rules-same-syntax = Cùng cú pháp với tìm kiếm
# Under that field.
color-rules-search-unread = Không hiểu được nội dung tìm kiếm này nên không thể lưu.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Tìm kiếm khớp cả một phần tên và địa chỉ, nên có thể tô màu nhiều thư hơn biểu mẫu.
color-rules-search-never = Có phần không thể kiểm tra từ danh sách, nên quy tắc này sẽ không tô màu thư nào.
color-rules-search-later = Một số hàng chỉ có màu sau khi thư được tải xong.
color-rules-search-partial = Các từ thông thường được tìm trong tên người, tiêu đề và phần xem trước, không phải toàn bộ thư.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Xem trước với thư đang có trong danh sách
# In their place when no conversation in the list matches.
color-rules-preview-none = Chưa có thư nào trong danh sách này khớp.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Quy tắc này sẽ thay thế một quy tắc khác khớp với cùng những thư đó.
color-rules-save = Lưu quy tắc

## Settings › Appearance › Color rules

settings-color-rules = Quy tắc màu
# Over the list of rules. The highest is the first in the list.
color-rules-order = Khi nhiều quy tắc cùng khớp, quy tắc cao nhất được áp dụng.
# Under "Color rules" on Appearance, and in place of the list while there are no rules.
color-rules-empty = Tô màu nền cho thư theo người gửi hoặc nội dung.
color-rules-new = Quy tắc mới
# The button on a rule in the list, which opens the full form.
color-rules-edit = Sửa
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Xoá…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Xoá quy tắc màu này?
color-rules-delete-confirm = Xoá quy tắc

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Miền người gửi là { $domain }
       *[later] miền người gửi là { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Miền người gửi không phải là { $domain }
       *[later] miền người gửi không phải là { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Người gửi là { $address }
       *[later] người gửi là { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Người gửi không phải là { $address }
       *[later] người gửi không phải là { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Tiêu đề có chứa “{ $text }”
       *[later] tiêu đề có chứa “{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] Tiêu đề không chứa “{ $text }”
       *[later] tiêu đề không chứa “{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Nhãn là { $label }
       *[later] nhãn là { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Nhãn không phải là { $label }
       *[later] nhãn không phải là { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Có tệp đính kèm
       *[later] có tệp đính kèm
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Không có tệp đính kèm
       *[later] không có tệp đính kèm
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Chưa đọc
       *[later] chưa đọc
    }
color-rules-words-read =
    { $place ->
        [first] Đã đọc
       *[later] đã đọc
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } và { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
