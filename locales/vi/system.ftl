# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Bản này không tự cập nhật.
system-update-not-here-notice = Bản này không tự cập nhật. Hãy tải HiTechCloud Mail từ hitechcloud.vn để có bản mới.
system-update-checking = Đang kiểm tra bản cập nhật…
# Linux: while the system installs the newer version.
system-update-installing = Đang cập nhật…
# $version is the new version's number, as "1.4.0".
system-update-ready = HiTechCloud Mail { $version } đã sẵn sàng.
system-update-available = Đã có HiTechCloud Mail { $version }.
system-update-current = HiTechCloud Mail đang là bản mới nhất.
system-update-check-failed = Không thể kiểm tra bản cập nhật.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Không thể kiểm tra bản cập nhật: { $error }.
system-update-install-failed = Không thể cập nhật.
system-update-install-failed-notice = Không thể cập nhật HiTechCloud Mail: { $error }.
# The update's card.
system-update-card-checking = Đang kiểm tra bản cập nhật…
system-update-card-current = Đang là bản mới nhất
system-update-card-ready = HiTechCloud Mail { $version } đã sẵn sàng. Khởi động lại để cập nhật.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = số phiên bản của bản cập nhật không hợp lệ
system-update-error-not-ours = bản cập nhật không đến từ các bản phát hành của HiTechCloud Mail
system-update-error-no-checksum = bản cập nhật không có mã kiểm tra hợp lệ
system-update-error-not-here = bản này không tự cập nhật
system-update-error-not-bundle = ứng dụng không chạy từ HiTechCloudMail.app
system-update-error-asking = không hỏi được phiên bản mới nhất
system-update-error-reading = không đọc được thông tin phiên bản mới nhất
system-update-error-no-folder = không có thư mục
system-update-error-folder = HiTechCloud Mail không thể tự cập nhật trong { $folder }
system-update-error-no-home = không có thư mục chính của người dùng
system-update-error-making-folder = không tạo được thư mục cập nhật
system-update-error-too-large = bản cập nhật quá lớn
system-update-error-damaged = bản cập nhật bị hỏng (mã kiểm tra không khớp)
system-update-error-not-signed = bản cập nhật không có chữ ký số của HiTechCloud Mail
system-update-error-not-notarized = bản cập nhật chưa được Apple công chứng
system-update-error-wrong-version = bản cập nhật không phải phiên bản { $version }
system-update-error-quarantine = không gỡ được trạng thái cách ly của bản cập nhật
system-update-error-system-installs = hệ thống này tự cài đặt các bản cập nhật
system-update-error-downloading = không tải được bản cập nhật
system-update-error-saving = không lưu được bản cập nhật
system-update-error-not-deb = chỉ HiTechCloud Mail cài từ gói .deb mới cài được bản cập nhật
system-update-error-reaching-system = không liên lạc được với hệ thống
system-update-error-not-in-source = HiTechCloud Mail { $version } chưa có trong nguồn gói phần mềm. Hãy thử lại sau vài phút
system-update-error-not-installed = hệ thống chưa cài được HiTechCloud Mail { $version }
system-update-error-no-packagekit = không dùng được PackageKit ({ $error }). Hãy cập nhật HiTechCloud Mail bằng Trình cập nhật phần mềm
system-update-error-asking-packagekit = không gửi được yêu cầu đến PackageKit
system-update-error-listening-packagekit = không nhận được phản hồi từ PackageKit
system-update-error-asking-packagekit-to = không yêu cầu được PackageKit thực hiện { $method }
system-update-error-reading-packagekit = không đọc được dữ liệu từ PackageKit
system-update-error-unfinished = hệ thống chưa hoàn tất cập nhật
system-update-error-packagekit-stopped = PackageKit đã dừng trước khi cập nhật xong
system-update-error-reaching-packagekit = không kết nối được với PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Liên kết email này không hợp lệ.
system-mailto-busy = Hãy viết xong hoặc đóng thư đang soạn, rồi mở lại liên kết.
# A link to an email (`hitechcloud-mail://message/…`) opened from another app: no account has that
# email, or the link is not one this version reads.
system-link-not-found = HiTechCloud Mail không tìm thấy thư đó trong các tài khoản của bạn.
system-link-not-understood = HiTechCloud Mail không mở được liên kết đó.
# An .eml file opened from the file manager, or a message attached to another, that
# can't be shown. { $name } is the file's name.
system-eml-unreadable = HiTechCloud Mail không mở được { $name }: đây không phải là tệp email mà HiTechCloud Mail đọc được.
system-eml-too-big = { $name } quá lớn để mở dưới dạng thư.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Mở
system-notification-archive = Lưu trữ
system-notification-mark-read = Đánh dấu đã đọc
system-notification-trash = Xoá
system-notification-mark-read-failed = Không thể đánh dấu thư là đã đọc.
system-notification-archive-failed = Không thể lưu trữ thư.
system-notification-trash-failed = Không thể xoá thư.
# Said once the Copy code button of a new mail's notification was clicked.
system-notification-code-copied = Đã sao chép mã xác minh
system-notification-code-failed = Không thể sao chép mã.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] HiTechCloud Mail không giữ được thư chưa gửi của bạn vì không đọc được khoá trong Chuỗi khoá. Nếu thoát lần nữa, bạn sẽ mất thư này.
        [windows] HiTechCloud Mail không giữ được thư chưa gửi của bạn vì không đọc được khoá trong Trình quản lý thông tin xác thực. Nếu thoát lần nữa, bạn sẽ mất thư này.
       *[linux] HiTechCloud Mail không giữ được thư chưa gửi của bạn vì không đọc được khoá trong vòng khoá đăng nhập. Nếu thoát lần nữa, bạn sẽ mất thư này.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Tính năng mở khi đăng nhập máy chỉ hoạt động khi chạy từ HiTechCloudMail.app.
system-login-item-needs-macos-13 = Tính năng mở khi đăng nhập máy cần macOS 13 trở lên.
system-login-item-unavailable = Không dùng được tính năng mở khi đăng nhập máy.
system-login-item-refused-macos = macOS không cho phép HiTechCloud Mail mở khi đăng nhập máy. Hãy kiểm tra Cài đặt hệ thống › Cài đặt chung › Mục đăng nhập.
system-login-item-off-failed = Không thể tắt tính năng mở khi đăng nhập máy.
system-login-item-macos-only = Hiện tính năng mở khi đăng nhập máy chỉ có trên macOS.
# Linux.
system-login-item-no-settings-folder = Không tìm thấy thư mục cài đặt của bạn.
system-login-item-no-program = Không tìm thấy tệp chương trình của HiTechCloud Mail.
system-login-item-save-failed = Không thể lưu mục đăng nhập.

# Linux: making HiTechCloud Mail the app for email links.
system-mail-app-not-installed = HiTechCloud Mail chưa được cài đặt trên hệ thống này.
system-mail-app-failed = Không thể đặt HiTechCloud Mail làm ứng dụng thư mặc định.

# Windows: what the taskbar button's badge says to a screen reader, and the tray icon's tooltip, under HiTechCloud Mail; macOS: the menu bar icon's tooltip, under HiTechCloud Mail. $n is the unread count.
system-taskbar-unread = { $n } chưa đọc

# HiTechCloud Mail › About HiTechCloud Mail: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. HiTechCloud Mail là phần mềm tự do theo Giấy phép Công cộng GNU (GNU General Public License) phiên bản 3.0 trở lên, HOÀN TOÀN KHÔNG CÓ BẢO HÀNH. Mã nguồn có tại liên kết bên dưới. Ứng dụng được xây dựng trên GPUI và các thư viện mã nguồn mở khác, mỗi thư viện có giấy phép riêng.
system-about-source-code = Mã nguồn
system-about-license = Giấy phép
system-about-changelog = Nhật ký thay đổi

# A mailbox that took more than a minute to load.
system-checking-too-slow = Máy chủ thư phản hồi quá lâu. Tải lại để thử lần nữa.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Mở HiTechCloud Mail
tray-check = Kiểm tra thư mới
tray-quit = Thoát HiTechCloud Mail

# Linux, on a desktop with no tray: a notification, the first time the window is closed.
tray-still-running = HiTechCloud Mail vẫn đang chạy
tray-still-running-detail = Ứng dụng tiếp tục kiểm tra thư và thông báo cho bạn. Mở lại HiTechCloud Mail để hiện cửa sổ, hoặc nhấn { -mod }Q trong ứng dụng để thoát.
