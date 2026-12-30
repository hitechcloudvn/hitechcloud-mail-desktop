# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Không gian mới
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Trang chính
spaces-home-a11y = Trang chính, tất cả tài khoản
spaces-hide-switcher = Ẩn nút chuyển Không gian
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Cá nhân
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Không gian { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Chưa có tài khoản
       *[other] { $n } tài khoản
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Công việc
spaces-sample-side = Dự án riêng
# The command palette, in the sample mail with Spaces only: its next new message now.
palette-deliver-sample = Nhận thư mẫu

## New Space and Edit Space

spaces-new-title = Không gian mới
spaces-edit-title = Sửa Không gian
spaces-name-placeholder = Tên
spaces-icon = Biểu tượng
spaces-color = Màu
spaces-accounts = Tài khoản
spaces-accounts-note = Các tài khoản được chọn sẽ chuyển từ Không gian hiện tại sang đây.
spaces-create = Tạo
spaces-save = Lưu

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Thiết lập { $name } theo ý bạn.
spaces-empty-list = Không gian này chưa có tài khoản nào.
spaces-empty-sidebar = Chưa có tài khoản
spaces-empty-line = Mỗi Không gian có hộp thư đến, tìm kiếm và menu Từ riêng, tách biệt với các Không gian khác. Hãy thêm tài khoản hoặc chuyển một tài khoản sang đây.
# Overlines over the two columns, upper-cased in the app.
spaces-empty-add = Thêm tài khoản
spaces-empty-move-heading = Hoặc chuyển sang đây
spaces-empty-move = Chuyển sang đây
# For screen readers: a "Move here" row. { $address } is the account, { $space } the Space shown.
spaces-empty-move-a11y = Chuyển { $address } sang { $space }
spaces-empty-show-all = Hiện tất cả { $n }
# Under an empty Space. { $first } and { $last } are drawn as keys (⌃1, ⌃4).
spaces-empty-keys = Chuyển Không gian bằng { $first } đến { $last }

## A Space's right-click menu

spaces-menu-rename = Đổi tên…
spaces-menu-icon = Biểu tượng
spaces-menu-color = Màu
spaces-menu-mute = Tắt thông báo
spaces-menu-unmute = Bật lại thông báo
spaces-menu-badge-hide = Không tính vào số trên biểu tượng
spaces-menu-badge-show = Tính vào số trên biểu tượng
spaces-menu-delete = Xoá Không gian…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
       *[other] { $name }, { $n } chưa đọc
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
       *[other] { $name }, { $n } chưa đọc, đã tắt thông báo
    }
# The handle a row is dragged by.
spaces-reorder = Sắp xếp lại
spaces-color-none = Không màu
spaces-color-red = Đỏ
spaces-color-orange = Cam
spaces-color-yellow = Vàng
spaces-color-green = Xanh lá
spaces-color-mint = Xanh bạc hà
spaces-color-teal = Xanh mòng két
spaces-color-blue = Xanh dương
spaces-color-purple = Tím
spaces-color-pink = Hồng
spaces-color-gray = Xám
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Chữ cái
spaces-icon-house = Ngôi nhà
spaces-icon-briefcase = Cặp tài liệu
spaces-icon-user = Một người
spaces-icon-users = Nhiều người
spaces-icon-heart = Trái tim
spaces-icon-star = Ngôi sao
spaces-icon-rocket = Tên lửa
spaces-icon-code = Mã lập trình
spaces-icon-book-open = Sách
spaces-icon-sparkles = Lấp lánh
spaces-icon-layers = Các lớp
spaces-icon-zap = Tia chớp
spaces-icon-mail = Thư
spaces-icon-palette = Bảng màu

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Xoá “{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Các tài khoản trong đó chuyển sang { $first }. Không có thư nào bị xoá.
spaces-delete-confirm = Xoá Không gian

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Đi đến Không gian { $name }
shortcuts-action-next-space = Không gian sau
shortcuts-action-prev-space = Không gian trước
shortcuts-fixed-go-space = Đi đến một Không gian

## Settings › Spaces

settings-tab-spaces = Không gian
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Tách công việc khỏi đời sống riêng: mỗi Không gian gom một nhóm tài khoản, và thanh bên mỗi lúc chỉ hiện một Không gian.
settings-spaces-point-inbox = Hộp thư đến riêng
settings-spaces-point-inbox-detail = Thanh bên, Tất cả hộp thư đến, tìm kiếm và menu Từ chỉ hiện các tài khoản của Không gian.
settings-spaces-point-switch = Chuyển trong chớp mắt
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Ở cuối thanh bên, bằng { $first } đến { $last }, hoặc vuốt bằng hai ngón tay.
settings-spaces-point-mute = Yên tĩnh khi tắt thông báo
settings-spaces-point-mute-detail = Không gian đã tắt thông báo không gửi thông báo, không hiện số, chỉ có một chấm xám.
# Beside New Space.
settings-spaces-new-note = Chọn tài khoản khi tạo. Các tài khoản còn lại giữ nguyên.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Mỗi Không gian có hộp thư đến, tìm kiếm và menu Từ riêng. Chuyển ở cuối thanh bên, bằng { $first } đến { $last }, hoặc vuốt bằng hai ngón tay.
settings-spaces-switcher = Hiện nút chuyển Không gian
settings-spaces-switcher-detail = Hiện ở cuối thanh bên, kể cả khi bạn chưa tạo Không gian nào.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Khi đã có Không gian, nút này luôn hiện. Nếu tắt, nút chỉ ẩn khi chưa có Không gian nào.
settings-spaces-count =
    { $n ->
        [0] Chưa có tài khoản
       *[other] { $n } tài khoản
    }
settings-spaces-muted = Đã tắt thông báo
settings-spaces-off-badge = Không tính vào số trên biểu tượng
settings-spaces-empty = Kéo tài khoản vào đây.

## An account's page in Settings › Accounts

settings-account-space = Không gian
settings-account-space-detail = Thư của tài khoản chỉ hiện khi Không gian này đang mở.
