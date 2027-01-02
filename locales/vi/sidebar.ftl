# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Hiện hoặc ẩn thanh bên
# The same button while the sidebar is shrunk to its icons.
sidebar-show-names = Hiện tên ở thanh bên
# The setting, as an assistant asks to change it ("Sidebar as icons: Off → On").
sidebar-icons-only = Thanh bên chỉ có biểu tượng
sidebar-back = Quay lại
sidebar-forward = Tiến tới
sidebar-check-mail = Kiểm tra thư mới

## Offline

sidebar-offline = Ngoại tuyến
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
       *[other] Ngoại tuyến · { $n } thao tác đang chờ
    }
sidebar-offline-detail = Các thay đổi được lưu lại và gửi đi khi có kết nối trở lại
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } phản hồi chậm
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
       *[other] { $n } thao tác đang chờ
    }
sidebar-waiting-detail = Các thay đổi được lưu lại và gửi đi ngay khi máy chủ phản hồi

## Search field

sidebar-search = Tìm thư
sidebar-clear-search = Xoá nội dung tìm kiếm
# For screen readers: the sidebar's sections, mailboxes, labels and accounts, under its search field.
sidebar-tree-a11y = Hộp thư

## Section titles, drawn in capitals

sidebar-section-split = NHÓM HỘP THƯ ĐẾN
sidebar-section-accounts = TÀI KHOẢN
sidebar-section-mailbox = HỘP THƯ
sidebar-section-labels = NHÃN
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = THƯ MỤC
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = THẺ
# The mailboxes an account can open beside its own, such as a team's or another person's.
sidebar-section-shared = DÙNG CHUNG

## Rows

sidebar-all-inboxes = Tất cả hộp thư đến
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } mục đang ẩn
sidebar-hide-again = Ẩn lại
sidebar-new-label = Nhãn mới
sidebar-new-folder = Thư mục mới
sidebar-new-tag = Thẻ mới
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Hiện các nhãn bên trong
sidebar-show-folders-inside = Hiện các thư mục bên trong
sidebar-hide-labels-inside = Ẩn các nhãn bên trong
sidebar-hide-folders-inside = Ẩn các thư mục bên trong

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Nhóm
sidebar-demo-calendar = Lịch
sidebar-demo-newsletters = Bản tin
sidebar-demo-other = Khác
sidebar-demo-product = Sản phẩm
sidebar-demo-design = Thiết kế
sidebar-demo-finance = Tài chính
sidebar-demo-travel = Du lịch
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Công việc · 3 tài khoản

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Khởi động lại
sidebar-update-install = Cập nhật
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = HiTechCloud Mail { $version } đã sẵn sàng
sidebar-update-available = Đã có HiTechCloud Mail { $version }
sidebar-update-restart-detail = Khởi động lại HiTechCloud Mail để cập nhật
sidebar-update-install-detail = Cài đặt bản cập nhật
# $version is the version just installed.
sidebar-just-updated = Vừa cập nhật lên HiTechCloud Mail { $version }
sidebar-read-changelog = Xem nhật ký thay đổi
sidebar-open-release-notes = Mở ghi chú phát hành
sidebar-dismiss = Bỏ qua

## The Settings row at the bottom

sidebar-settings = Cài đặt
# Under Settings before any account is added; the row opens Settings › Accounts.
sidebar-add-account = Thêm tài khoản
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
       *[other] { $n } tài khoản
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Đang tải thư
# Before that, while its conversations are found and counted (no percent yet).
sidebar-counting = Đang đếm thư
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = Đang lưu thư trên máy tính này để mở và tìm kiếm mà không cần máy chủ
sidebar-downloaded = Đã tải xong thư

sidebar-account-folders-a11y = { $account }, thư mục
sidebar-account-labels-a11y = { $account }, nhãn
sidebar-new-folder-in = Thư mục mới trong { $account }
sidebar-new-label-in = Nhãn mới trong { $account }
