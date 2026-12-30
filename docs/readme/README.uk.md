<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/icon-dark.png" />
    <img src="../../.github/assets/icon-light.png" alt="HiTechCloud Mail" width="128" height="128" />
  </picture>

  <h1>HiTechCloud Mail</h1>

  <p>
    <a href="../../README.md">English</a> ·
    <a href="README.vi.md">Tiếng Việt</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.pt-BR.md">Português (Brasil)</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <strong>Українська</strong> ·
    <a href="README.md">Більше</a>
  </p>

  <p><strong>Блискавично швидка пошта. Нічого зайвого.</strong></p>

  <p>
    Нативний поштовий клієнт для macOS, Windows і Linux, написаний на Rust і намальований на GPU за допомогою <a href="https://www.gpui.rs">GPUI</a>.<br />
    Кожна дія виконується однією клавішею, пошта залишається на вашому комп’ютері, і в програмі немає нічого, про що ви не просили.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 або новіша" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 і 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 або новіша" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3da639?style=flat" alt="Ліцензія GPL-3.0" /></a>
    <a href="https://support.hitechcloud.vn"><img src="https://img.shields.io/badge/support-HiTechCloud-0b6fb8?style=flat" alt="HiTechCloud Support" /></a>
  </p>

  <p>
    <a href="https://hitechcloud.vn"><strong>hitechcloud.vn</strong></a> ·
    <a href="#features">Можливості</a> ·
    <a href="#install">Встановлення</a> ·
    <a href="#keys">Клавіші</a> ·
    <a href="#privacy">Приватність</a> ·
    <a href="../../docs/guide.md">Посібник</a> ·
    <a href="../../CONTRIBUTING.md">Участь</a> ·
    <a href="https://support.hitechcloud.vn">Support</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/screens/en-inbox-dark.png" />
    <img src="../../.github/assets/screens/en-inbox-light.png" alt="Вікно HiTechCloud Mail: бічна панель із розділеними вхідними, поштовими скриньками й мітками, список ланцюжків і відкритий лист." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Можливості

- **Швидкий за природою.** Нативний Rust на GPU, без Electron.
- **Одна клавіша на все.** `E` готово, `H` відкласти, `R` відповісти, `⌘K` будь-яка дія.
- **Усі акаунти, одні вхідні.** Gmail, Microsoft, IMAP і JMAP, один пошук.
- **[Простори](https://hitechcloud.vn/).** «Робота», «Особисте» та інші, кожен зі своїми вхідними.
- **Розділені вхідні.** Основні, Оновлення, Промоакції, Соцмережі, з лічильником.
- **Відкладені листи й нагадування,** скасування й відкладене надсилання.
- **Приватно.** Пошта лишається на вашому комп’ютері, зашифрована, і офлайн.
- **[Допомога в письмі з ШІ](https://hitechcloud.vn/).** З обраною вами моделлю, вимкнена, доки не потрібна.
- **[Асистенти](https://hitechcloud.vn/).** Claude, Cursor або MCP-застосунок, у дозволених записах.
- **Світлі й темні [теми](https://hitechcloud.vn/),** а також [теми спільноти](https://hitechcloud.vn/).
- **Говорить вашою мовою,** слідом за системою.
- **[Доступно кожному](https://hitechcloud.vn/).** Екранні читачі та клавіатура, всюди.

[Усе, що він уміє](../../docs/guide.md#features)

## Теми

Десять наборів кольорів, кожен у світлому й темному варіанті, і список, розташований так, як вам зручно: поруч із панеллю читання або на все вікно, з трьома варіантами щільності. Усе це в Параметри › Оформлення.

## Облікові записи

| Обліковий запис | Як підключається HiTechCloud Mail |
| --- | --- |
| Gmail, Google Workspace | IMAP і SMTP з [паролем застосунку](https://support.hitechcloud.vn), поки Google перевіряє HiTechCloud Mail; облікові записи, які раніше ввійшли через Google, залишаються на Gmail API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP і SMTP, вхід через Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, будь-який сервер JMAP | JMAP, із токеном API або паролем |
| iCloud, Yahoo, Zoho, будь-який інший | IMAP і SMTP, з паролем або паролем застосунку |

Нова пошта надходить одразу, якщо сервер це підтримує (IMAP IDLE, JMAP push), і завантажується лише те, що змінилося (CONDSTORE). Паролі й дані входу зберігаються у в’язці ключів вашої системи. Поки не підтримуються: POP3 і сервери Exchange через EWS або ActiveSync. Подробиці в розділі [Підключення пошти](../../docs/accounts.md).

<a id="install"></a>

## Встановлення

- **Mac** (macOS 12+): [`HiTechCloudMail.dmg`](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest) або `brew install --cask hitechcloudvn/tap/hitechcloud-mail`
- **Windows** (10 і 11): [`HiTechCloudMail-Setup.exe`](https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest). Windows може попередити про невідомого видавця: виберіть **Докладніше**, потім **Усе одно запустити**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 і arm64): `sudo apt install ./hitechcloud_mail_<version>_<arch>.deb`
- **Fedora 40+, openSUSE Tumbleweed:** `sudo dnf install ./hitechcloud-mail-<version>-1.<arch>.rpm` (`zypper install` в openSUSE)
- **Будь-який дистрибутив, нічого не встановлюючи:** AppImage із релізу (`hitechcloud-mail-<version>-linux-<arch>.AppImage`, з WPE WebKit усередині): зробіть його виконуваним через `chmod +x` і запустіть. Потрібна glibc 2.35 або новіша (Ubuntu 22.04, Debian 12, Fedora 36 і новіші).
- **Або** tar-архів із релізу, потім `./install.sh` (у `~/.local`, без root).

Це альфа-версія: можливі шорсткості. У розділі [Підключення пошти](../../docs/accounts.md) описано Gmail, Microsoft, IMAP і JMAP, у [CHANGELOG.md](../../CHANGELOG.md) зібрано новинки, а в [Розробці HiTechCloud Mail](../../docs/development.md) розповідається, як зібрати її самостійно.

<a id="keys"></a>

## Клавіші

| Клавіша | Дія |
| --- | --- |
| `J` / `K` | Наступний / попередній ланцюжок |
| `E` | Позначити як готове |
| `H` | Відкласти |
| `R` / `C` | Відповісти / новий лист |
| `/` | Пошук |
| `⌘K` | Будь-яка дія, за назвою |
| `?` | Усі скорочення |

Будь-яку клавішу можна змінити в **Параметри › Скорочення**. Повний список у [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Приватність

- **Жодного сервера HiTechCloud Mail.** HiTechCloud Mail звертається напряму до ваших поштових серверів.
- **Дані на диску зашифровано,** а дані входу й ключ зберігаються у в’язці ключів (у Диспетчері облікових даних у Windows, у в’язці ключів входу в Linux).
- **Листи під замком:** жодних скриптів, нічого зовнішнього, крім зображень, а в режимі читача зображення завантажуються, лише коли ви попросите.
- **Асистенти лише з вашої згоди.** Типово вимкнені й працюють лише локально; листи, які читає асистент, ідуть до його постачальника.
- **Лише анонімна статистика використання:** скільки комп’ютерів щодня відкривають HiTechCloud Mail, із версіями програми та системи. Нічого про вас чи вашу пошту. Вимкнути можна в **Параметри › Приватність і безпека**; увесь код міститься в [`src/usage.rs`](../../src/usage.rs).

Усі подробиці, зокрема подію телеметрії, наведено в розділі [Приватність і безпека](../../docs/privacy.md).

## Документація

- [Як користуватися HiTechCloud Mail](../../docs/guide.md): читання, впорядкування, відкладання, блокування, написання листів
- [Клавіатурні скорочення](../../docs/keys.md)
- [Підключення пошти](../../docs/accounts.md)
- [Приватність і безпека](../../docs/privacy.md)
- [Асистенти (MCP)](../../docs/assistants.md)
- [Розробка HiTechCloud Mail](../../docs/development.md) і [тестування](../../docs/testing.md)

## Участь

Виправлення помилок вітаються; якщо хочете зробити щось більше, спершу почніть обговорення. У [CONTRIBUTING.md](../../CONTRIBUTING.md) описано, як запустити проєкт і якою має бути добра зміна, а в розділі [Переклади](../../CONTRIBUTING.md#translations) розповідається, як допомогти з перекладом. Знайшли проблему з безпекою? Повідомте про неї приватно: див. [SECURITY.md](../../SECURITY.md). Питання чи ідеї? Пишіть нам у [HiTechCloud Support](https://support.hitechcloud.vn).

## Ліцензія

HiTechCloud Mail є вільним програмним забезпеченням за ліцензією GNU General Public License v3.0 або новішою ([LICENSE](../../LICENSE)), з додатковим дозволом для магазинів застосунків ([APP_STORE_EXCEPTION.md](../../APP_STORE_EXCEPTION.md)): будь-хто може поширювати HiTechCloud Mail або її форк через App Store, Google Play чи Microsoft Store, якщо її вихідний код залишається доступним за тією самою ліцензією. Версії, випущені до цієї зміни, мали ліцензію MIT ([../license-history/MIT-LICENSE.txt](../license-history/MIT-LICENSE.txt)).
