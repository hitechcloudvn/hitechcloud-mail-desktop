# Settings › General › Backup

settings-backup = Sao lưu
settings-backup-title = Sao lưu cài đặt
# Shown under the buttons until one is used.
settings-backup-detail = Tuỳ chọn, tài khoản, chữ ký, mẫu thư, bộ lọc, địa chỉ, ghi chú, màu nhãn, quy tắc màu, hộp thư thông minh, phím tắt, thao tác nhanh và thao tác vuốt, gói trong một tệp. Quy tắc màu và hộp thư thông minh có chứa các địa chỉ và từ ngữ mà bạn đã nhập. Mật khẩu, thông tin đăng nhập và thư không nằm trong tệp. Tệp không được mã hoá.
settings-backup-export = Xuất…
settings-backup-import = Nhập…
# The button of the system's Open dialog.
settings-backup-import-prompt = Nhập
# { $error } is the system's reason, in English.
settings-backup-not-made = Không tạo được bản sao lưu: { $error }
# { $name } is the file's name.
settings-backup-saved = Đã lưu thành “{ $name }”. Hãy cất tệp ở nơi an toàn.
# Follows that sentence. { $accounts } lists the accounts whose filters could not be read.
settings-backup-saved-without-filters = Không đọc được bộ lọc của { $accounts } nên tệp không có các bộ lọc này.
settings-backup-not-saved = Không lưu được “{ $name }”: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Không mở được tệp: { $error }
settings-backup-not-read = Không đọc được tệp: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Đã nhập từ “{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Hãy đăng nhập vào { $accounts } từ thanh bên.
# Follows the sentences after importing: { $n } is how many templates were not valid, or too
# many or too large to keep.
settings-backup-imported-templates-skipped = Không thêm được { $n } mẫu thư.
# Follows the sentences after importing: { $n } is how many filters were not valid, or too
# many.
settings-backup-imported-filters-skipped = Không thêm được { $n } bộ lọc.
# The same, for accounts whose filters could not be written. { $accounts } lists them.
settings-backup-imported-filters-failed = Không thêm được bộ lọc của { $accounts }.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
       *[other] Đã nhập từ “{ $name }”. Hãy thêm { $accounts } rồi nhập lại để khôi phục chữ ký.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by the
# separator below.
settings-backup-list = { $rest } và { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Thay cài đặt của bạn?
settings-backup-replace = Thay
# { $name } is the file's name.
settings-backup-replace-detail = Tuỳ chọn, quy tắc màu, hộp thư thông minh, phím tắt, thao tác nhanh và thao tác vuốt của bạn sẽ được thay bằng nội dung trong “{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Tuỳ chọn, quy tắc màu, hộp thư thông minh, phím tắt, thao tác nhanh và thao tác vuốt của bạn sẽ được thay bằng nội dung trong “{ $name }”, cùng với chữ ký, địa chỉ và màu nhãn của { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
       *[other] { $accounts } chưa có trên { -device } này: hãy thêm vào rồi nhập lại để khôi phục chữ ký.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Tệp cũng thêm { $accounts } ở trạng thái chưa đăng nhập: hãy đăng nhập sau khi nhập xong.
# Follows the sentences above, when the file has Spaces: they replace this
# device's. { $n } is how many.
settings-backup-replace-spaces = { $n } Không gian trong tệp sẽ thay các Không gian của bạn.
# Follows the sentences above, when the file has templates this device does not: they are
# added, and this device's stay. { $n } is how many.
settings-backup-replace-templates = Tệp sẽ thêm { $n } mẫu thư, các mẫu thư sẵn có vẫn giữ nguyên.
# Follows the sentences above, when the file has filters this device does not: they are
# added, and this device's stay. { $n } is how many.
settings-backup-replace-filters = Tệp sẽ thêm { $n } bộ lọc, các bộ lọc sẵn có vẫn giữ nguyên.
# Follows that sentence: { $n } is how many of the filters added move mail to Trash.
settings-backup-replace-filters-trash = Trong đó, { $n } bộ lọc chuyển thư vào Thùng rác.

settings-file-title = Tệp cài đặt
settings-file-detail = Tuỳ chọn và phím tắt của bạn ở dạng JSON, để sửa hoặc giữ cùng các tệp cấu hình khác. Những gì bạn sửa có hiệu lực khi bạn quay lại HiTechCloud Mail. Tệp không chứa tài khoản.
settings-file-open = Mở tệp
settings-file-not-an-object = tệp không chứa cài đặt nào
settings-file-not-read = Không đọc được tệp cài đặt, và chưa có gì thay đổi: { $error }
settings-file-not-made = Không tạo được tệp cài đặt: { $error }
settings-file-not-saved = Không lưu được tệp cài đặt, nên các thay đổi trong Cài đặt chưa có trong tệp: { $error }
