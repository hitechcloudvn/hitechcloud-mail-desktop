# Triển khai HiTechCloud Mail cho tổ chức

Tài liệu dành cho người quản trị cài bản Mac, Windows và Linux trên nhiều máy. Nội dung ứng với phiên bản 1.1.0, viết theo tệp đóng gói trong kho mã này.

Người dùng tự cài một máy thì xem [Hướng dẫn sử dụng](HUONG-DAN-SU-DUNG.md).

## Điều cần biết trước

- **Không có máy chủ phải dựng.** HiTechCloud Mail là ứng dụng trên máy người dùng, nối thẳng tới máy chủ thư bạn đang có. Kho này không có dịch vụ nào chạy trên máy chủ Linux.
- **Gói là bản tự ký.** Bản Mac chỉ có chữ ký tạm (ad hoc) và chưa qua kiểm duyệt của Apple. Bộ cài Windows không có chữ ký Authenticode. Tệp `.deb` và `.rpm` không có chữ ký GPG. Hãy kiểm tra mã SHA-256 trước khi phân phát.
- **Không có bản MSI, không có gói winget riêng, không có kho apt hay dnf.** Cách cài là các tệp trong bảng dưới.
- **Chưa có chính sách quản trị.** Ứng dụng không đọc Group Policy, hồ sơ cấu hình MDM hay tệp cấu hình trong `/etc`. Bạn không khoá được cài đặt của người dùng.
- **Chưa tự cập nhật.** Bạn tự phân phát từng bản mới.
- **Mỗi người dùng tự thêm tài khoản thư.** Không có cách nạp sẵn mật khẩu.

Các lệnh dưới đây được viết theo mã đóng gói. Chúng chưa được thử trên từng công cụ quản trị như Intune, SCCM, Jamf hay Ansible. Hãy thử trên vài máy trước.

## Chọn tệp

Tải ở [trang phát hành](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases).

| Hệ điều hành | Tệp | Cài cho | Yêu cầu |
| --- | --- | --- | --- |
| Windows 64 bit | `HiTechCloudMail-Setup-1.1.0.exe` | Người dùng đang đăng nhập | Windows 10 hoặc 11, x64 |
| Windows, không cài | `HiTechCloudMail-Portable-1.1.0.zip` | Một thư mục | Như trên |
| Mac chip Apple | `HiTechCloudMail-1.1.0.dmg` | Cả máy | macOS 12 trở lên |
| Mac chip Intel | `HiTechCloudMail-Intel-1.1.0.dmg` | Cả máy | macOS 12 trở lên |
| Ubuntu, Debian | `hitechcloud_mail_1.1.0_amd64.deb`, `_arm64.deb` | Cả máy | glibc 2.39 trở lên (Ubuntu 24.04) |
| Fedora, openSUSE | `hitechcloud-mail-1.1.0-1.x86_64.rpm`, `.aarch64.rpm` | Cả máy | Fedora 40 trở lên, openSUSE Tumbleweed |
| Linux khác | `hitechcloud-mail-1.1.0-linux-<kiến trúc>.AppImage` | Một tệp | glibc 2.35 trở lên |
| Linux, không cần root | `hitechcloud-mail-1.1.0-linux-<kiến trúc>.tar.gz` | Một người dùng | glibc 2.39 trở lên |

Tệp `HiTechCloudMail-MicrosoftStore-1.1.0.msixupload` dành cho Partner Center. Không cài trực tiếp được.

## Kiểm tra tệp

Tải `SHA256SUMS.txt` cùng bản phát hành rồi so mã.

```sh
# Linux
sha256sum --check --ignore-missing SHA256SUMS.txt

# Mac
shasum -a 256 HiTechCloudMail-1.1.0.dmg
grep HiTechCloudMail-1.1.0.dmg SHA256SUMS.txt
```

```powershell
# Windows
$tep = 'HiTechCloudMail-Setup-1.1.0.exe'
$dung = ((Select-String -Path SHA256SUMS.txt -SimpleMatch $tep).Line -split '\s+')[0]
(Get-FileHash $tep -Algorithm SHA256).Hash -eq $dung   # phải là True
```

Mã SHA-256 cho biết tệp không bị hỏng. Để biết tệp do đúng kho mã này dựng ra, dùng công cụ `gh` của GitHub:

```sh
gh attestation verify HiTechCloudMail-Setup-1.1.0.exe \
  --repo hitechcloudvn/hitechcloud-mail-desktop
```

Lệnh này dùng được cho `.exe`, `.zip`, `.dmg`, `.deb`, `.rpm`, `.AppImage` và `.tar.gz`. Nên chép tệp đã kiểm tra vào kho nội bộ rồi phân phát từ đó.

## Windows

### Cài không hiện cửa sổ

```powershell
.\HiTechCloudMail-Setup-1.1.0.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG="$env:TEMP\hitechcloud-mail-setup.log"
```

Thêm `/TASKS="desktopicon"` nếu muốn có biểu tượng trên màn hình nền.

| Việc | Giá trị |
| --- | --- |
| Nơi cài | `%LOCALAPPDATA%\Programs\HiTechCloud Mail` |
| Thư và cài đặt | `%APPDATA%\HiTechCloud Mail` |
| Quyền quản trị | Không cần |
| Dấu hiệu đã cài | Tệp `hitechcloud-mail.exe` trong nơi cài |
| Mục gỡ cài đặt | `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{5D7C1E0B-6A2F-4C38-9E41-2B8F0A6D93C7}_is1`, giá trị `DisplayVersion` |

**Chạy lệnh dưới tài khoản của người dùng, không chạy bằng SYSTEM.** Bộ cài chỉ cài cho người đang chạy nó. Trong công cụ quản trị, chọn kiểu cài theo người dùng (user context). Máy có nhiều người dùng thì mỗi người cài một lần.

Ứng dụng cần WebView2 để hiện thư. Windows 11 có sẵn. Trên Windows 10 thiếu WebView2, bộ cài chạy chương trình cài của Microsoft, và chương trình đó cần mạng.

### Cảnh báo của Windows

Vì bộ cài chưa có chữ ký, SmartScreen có thể chặn khi người dùng tự tải và mở. Nếu tổ chức dùng AppLocker hoặc App Control, hãy cho phép theo mã băm của `HiTechCloudMail-Setup-1.1.0.exe`, `hitechcloud-mail.exe` và `hitechcloud-mail-mcp.exe`. Không dùng được quy tắc theo nhà phát hành. Mỗi bản mới có mã băm mới.

### Ứng dụng thư mặc định

Bộ cài đăng ký HiTechCloud Mail cho liên kết `mailto:` và tệp `.eml`, nhưng Windows chỉ cho người dùng tự chọn mặc định. Họ chọn ở **Cài đặt › Chung** trong ứng dụng, hoặc ở phần Default apps của Windows.

### Gỡ

```powershell
& "$env:LOCALAPPDATA\Programs\HiTechCloud Mail\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
```

Thư và cài đặt vẫn còn trong `%APPDATA%\HiTechCloud Mail`. Xem [Xoá dữ liệu](#xoá-dữ-liệu-khi-thu-hồi-máy).

## Mac

Chép ứng dụng từ ảnh đĩa vào `/Applications`:

```sh
diem=$(mktemp -d)
hdiutil attach HiTechCloudMail-1.1.0.dmg -nobrowse -readonly -mountpoint "$diem"
sudo ditto "$diem/HiTechCloudMail.app" /Applications/HiTechCloudMail.app
hdiutil detach "$diem"
```

Máy Intel dùng tệp `HiTechCloudMail-Intel-1.1.0.dmg`.

Tệp tải bằng trình duyệt có dấu cách ly (quarantine) nên macOS chặn lần mở đầu, vì ứng dụng chưa qua kiểm duyệt của Apple. Có hai cách:

1. Người dùng mở System Settings › Privacy & Security rồi chọn **Open Anyway**.
2. Người quản trị gỡ dấu cách ly, chỉ sau khi đã kiểm tra mã SHA-256:

   ```sh
   sudo xattr -dr com.apple.quarantine /Applications/HiTechCloudMail.app
   ```

Nếu chính sách của tổ chức chỉ cho chạy ứng dụng có Developer ID, bản này không chạy được.

Người dùng có Homebrew cũng cài được bằng `brew install --cask hitechcloudvn/tap/hitechcloud-mail`. Kiểm tra số phiên bản của cask trước, vì cask được cập nhật riêng sau mỗi bản phát hành.

Gỡ: thoát ứng dụng rồi xoá `/Applications/HiTechCloudMail.app`.

## Linux

Đây là cách cài thẳng lên máy Linux, không qua Docker. Máy cần có màn hình làm việc (Wayland hoặc X11) và một kho khoá như GNOME Keyring hoặc KWallet.

### Ubuntu và Debian

```sh
sudo apt-get update
sudo apt-get install -y ./hitechcloud_mail_1.1.0_amd64.deb
```

`apt` tự lấy các gói cần thêm, gồm `bubblewrap` và `xdg-dbus-proxy` để chạy phần hiện thư trong hộp cát. Gói cũng đặt một hồ sơ AppArmor ở `/etc/apparmor.d/hitechcloud-mail`. Gỡ bằng `sudo apt-get remove hitechcloud-mail`.

### Fedora và openSUSE

```sh
sudo dnf install -y ./hitechcloud-mail-1.1.0-1.x86_64.rpm
# openSUSE
sudo zypper install --allow-unsigned-rpm ./hitechcloud-mail-1.1.0-1.x86_64.rpm
```

Gói chưa có chữ ký GPG. Nếu `dnf` của bạn bắt buộc chữ ký với tệp cài từ máy, hãy kiểm tra mã SHA-256 rồi thêm `--nogpgcheck` cho riêng lệnh này. Gỡ bằng `sudo dnf remove hitechcloud-mail`.

### AppImage và tarball

```sh
chmod +x hitechcloud-mail-1.1.0-linux-x86_64.AppImage
./hitechcloud-mail-1.1.0-linux-x86_64.AppImage
```

Với tarball, giải nén rồi chạy `./install.sh` bằng tài khoản của người dùng. Ứng dụng nằm trong `~/.local`. Gỡ bằng `./uninstall.sh` trong cùng thư mục.

### Cài nhiều máy qua SSH

`may.txt` có mỗi dòng một tên máy Ubuntu. Tài khoản SSH cần chạy được `sudo` không hỏi mật khẩu.

```sh
tep=hitechcloud_mail_1.1.0_amd64.deb
sha256sum --check --ignore-missing SHA256SUMS.txt || exit 1
while read -r may; do
  scp "$tep" "$may:/tmp/$tep" &&
  ssh -n "$may" "sudo apt-get install -y /tmp/$tep; kq=\$?; rm -f /tmp/$tep; exit \$kq" ||
  echo "Lỗi: $may"
done < may.txt
```

## Mạng

Cho phép máy người dùng kết nối ra:

| Tới | Cổng thường dùng | Khi nào |
| --- | --- | --- |
| Máy chủ IMAP của bạn | 993 | Luôn cần với tài khoản IMAP |
| Máy chủ SMTP của bạn | 465 hoặc 587 | Gửi thư |
| Máy chủ JMAP | 443 | Tài khoản JMAP |
| `iam.hitechcloud.vn` | 443 | Chỉ khi đăng nhập Google hoặc Microsoft qua HiTechCloud ID |
| Trang web của người gửi | 443 | Ảnh từ xa trong thư |

Không cần mở cổng vào. REST API tắt theo mặc định và chỉ nghe ở `127.0.0.1:47823`. Danh sách đầy đủ ở [Kỹ thuật](KY-THUAT.md#kết-nối-ra-ngoài).

Tên miền riêng nên công bố cấu hình thư (autoconfig hoặc bản ghi SRV) để ứng dụng tự tìm máy chủ. Nếu không, hãy gửi cho người dùng tên máy chủ và cổng.

Cách đăng nhập hiện dùng được cho từng loại hộp thư nằm ở [Giới thiệu](GIOI-THIEU.md#loại-tài-khoản-dùng-được). Microsoft 365 cần HiTechCloud bật đăng nhập ở máy chủ trước.

## Đặt sẵn tuỳ chọn

Không có chính sách bắt buộc, nhưng ứng dụng đọc tệp `preferences.json` khi mở. Bạn có thể đặt tệp này trước lần mở đầu tiên để mọi người có cùng cách bố trí.

1. Trên một máy mẫu, chỉnh ứng dụng theo ý muốn.
2. Mở **Cài đặt › Chung › Sao lưu › Tệp cài đặt** và chép tệp `preferences.json`.
3. Chép tệp vào thư mục dữ liệu của từng người dùng:

| Hệ điều hành | Thư mục |
| --- | --- |
| Windows | `%APPDATA%\HiTechCloud Mail` |
| Mac | `~/Library/Application Support/HiTechCloud Mail` |
| Linux | `~/.local/share/hitechcloud-mail` |

Trên Mac và Linux, tệp phải thuộc về người dùng đó. Người dùng vẫn đổi được mọi tuỳ chọn. Tài khoản, chữ ký, mẫu thư và mật khẩu không có trong tệp. Xem trước nội dung, vì thao tác nhanh có thể ghi tên thư mục của bạn.

## Cập nhật

1. Đọc [nhật ký thay đổi](../../CHANGELOG.md).
2. Tải bản mới, kiểm tra mã và thử trên vài máy.
3. Chạy lại đúng lệnh cài ở trên với tệp mới. Thư và cài đặt được giữ nguyên.
4. Kiểm tra số phiên bản.

| Hệ điều hành | Xem phiên bản đang cài |
| --- | --- |
| Windows | `DisplayVersion` ở mục gỡ cài đặt trong bảng phía trên |
| Mac | `defaults read /Applications/HiTechCloudMail.app/Contents/Info CFBundleShortVersionString` |
| Ubuntu, Debian | `dpkg-query -W hitechcloud-mail` |
| Fedora, openSUSE | `rpm -q hitechcloud-mail` |

Trên Windows, bộ cài yêu cầu ứng dụng đang chạy thoát trước khi thay tệp. Trên Mac và Linux, hãy báo người dùng thoát ứng dụng rồi mở lại. Nên thông báo trước để họ gửi xong thư đang soạn.

Từ `0.1.91-hitechcloud.5` lên `1.1.0` thì cài đè như bình thường. Chưa có quy trình hạ về bản cũ; nên sao lưu cài đặt trước khi nâng cấp.

## Xoá dữ liệu khi thu hồi máy

Gỡ ứng dụng không xoá thư đã lưu. Làm theo thứ tự:

1. Trong ứng dụng, đăng xuất từng tài khoản. Việc này xoá thư đã lưu và khoá giải mã của tài khoản.
2. Gỡ ứng dụng.
3. Xoá thư mục dữ liệu ở bảng trong mục [Đặt sẵn tuỳ chọn](#đặt-sẵn-tuỳ-chọn).
4. Thu hồi mật khẩu ứng dụng ở nhà cung cấp thư.

Nếu không mở được ứng dụng, hãy xoá thư mục dữ liệu và thu hồi mật khẩu. Thư trên đĩa được mã hoá, khoá nằm trong kho khoá của hệ điều hành.

## Microsoft Store

Cách này cho phép Microsoft ký gói và tự cập nhật cho người dùng, sau khi ứng dụng được duyệt. Tài liệu này không xác nhận ứng dụng đã có trên Store hay chưa; hãy xem trạng thái ở Partner Center.

### Đã có trong kho mã

- [x] Tên và nhà phát hành trong `windows/store/identity.json`: `HiTechCloudVN.HiTechCloudMail`, tên hiển thị `HiTechCloud VN`.
- [x] Mã ứng dụng trên Store: `9NHSDLX3BVML`.
- [x] Gói `HiTechCloudMail-MicrosoftStore-<phiên bản>.msixupload` được `store.yml` dựng, cài thử trên Windows rồi thêm vào bản phát hành.
- [x] Số phiên bản cho Store: bản 1.1.0 là `2.1.0.0`, cao hơn `1.1.9105.0` của bản trước. Store yêu cầu số sau luôn cao hơn.

### Mỗi lần nộp bản mới

- [ ] Tải tệp `.msixupload` ở trang phát hành. Không cần ký.
- [ ] Đăng nhập [Partner Center](https://partner.microsoft.com/dashboard), mở HiTechCloud Mail và tạo bản nộp (submission) mới.
- [ ] Ở Product management › Product identity, so tên và nhà phát hành với `identity.json`. Phải giống từng ký tự.
- [ ] Ở **Packages**, tải tệp `.msixupload` lên và kiểm tra số phiên bản hiện `2.1.0.0`.
- [ ] Trả lời lý do dùng `runFullTrust` bằng đoạn tiếng Anh trong [Platforms](../platforms.md#microsoft-store).
- [ ] Điền địa chỉ chính sách quyền riêng tư: `https://github.com/hitechcloudvn/hitechcloud-mail-desktop/blob/main/docs/privacy-policy.md`.
- [ ] Thêm mô tả, kèm liên kết mã nguồn `https://github.com/hitechcloudvn/hitechcloud-mail-desktop`, như `APP_STORE_EXCEPTION.md` yêu cầu.
- [ ] Thêm ảnh chụp màn hình. Ảnh thật của ứng dụng nằm ở `.github/assets/screens`; kiểm tra lại kích thước theo yêu cầu đang hiện trên Partner Center.
- [ ] Trả lời bảng câu hỏi độ tuổi, chọn thị trường và giá.
- [ ] Tạo một hộp thư thử cho người duyệt và ghi cách đăng nhập ở phần ghi chú. Không dùng hộp thư thật. Không đưa mật khẩu vào kho mã.
- [ ] Gửi duyệt, rồi cài thử bản trên Store trước khi báo cho người dùng.

Người quản trị cần làm các bước này bằng tài khoản Partner Center của HiTechCloud. Kho mã không tự nộp bản lên Store.

### Khác với bộ cài EXE

- Dữ liệu nằm riêng trong `%LOCALAPPDATA%\Packages\<tên gói>\LocalState`. Tài khoản ở bản EXE không tự chuyển sang; dùng **Cài đặt › Chung › Sao lưu**.
- Windows xoá thư đã lưu khi gỡ bản Store.
- Gói không cài được WebView2. Windows 11 có sẵn.
- Không nên cài cả hai bản trên cùng một máy.

## Danh sách kiểm tra khi triển khai

- [ ] Đã kiểm tra SHA-256 và chép tệp vào kho nội bộ.
- [ ] Đã thử cài, mở, nhận thư, gửi thư và gỡ trên một máy mẫu của mỗi hệ điều hành.
- [ ] Đã cho phép ứng dụng trong công cụ bảo mật của tổ chức, nếu có.
- [ ] Đã mở đường mạng tới máy chủ thư.
- [ ] Đã gửi người dùng địa chỉ máy chủ, cách tạo mật khẩu ứng dụng và [Hướng dẫn sử dụng](HUONG-DAN-SU-DUNG.md).
- [ ] Đã có người theo dõi bản mới và lịch cập nhật.

Khi cần hỗ trợ, người dùng mở **Cài đặt › Chẩn đoán**, sao chép báo cáo và gửi tới [support.hitechcloud.vn](https://support.hitechcloud.vn).
