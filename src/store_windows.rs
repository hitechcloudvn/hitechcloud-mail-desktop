//! HiTechCloud Mail from the Microsoft Store: the same program inside an MSIX package
//! (`windows/store/`), which Windows treats differently.
//!
//! - **Its own folders.** Windows shows a packaged app the user's real `%APPDATA%` merged
//!   with a private copy: new files go to the private one, existing ones are changed in
//!   place. Beside an installer's copy, one encrypted store would end up in two halves. So
//!   the package keeps everything in its own `LocalState` (`folders`), which is not merged.
//! - **What it registers is in the manifest.** The registry a package writes is its own, and
//!   Windows never reads it: links, `.eml` files, toasts and opening at login are declared in
//!   `windows/store/AppxManifest.xml`.
//! - **The Store updates it.** It has no uninstaller beside it and is never portable, so
//!   `update_windows` leaves it alone; Check for Updates opens the Store.

use std::path::PathBuf;
use std::sync::OnceLock;

use windows::ApplicationModel::Activation::ActivationKind;
use windows::ApplicationModel::{AppInstance, StartupTask, StartupTaskState};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName;
use windows::core::{HSTRING, PWSTR};

/// The Store's own updates page.
pub const UPDATES_PAGE: &str = "ms-windows-store://downloadsandupdates";

/// The login entry's id in the manifest.
const LOGIN_TASK: &str = "OpenAtLogin";

/// The package this runs from ("HiTechCloud.Mail_abc123"), if it is the Store's.
fn family() -> Option<&'static str> {
    static FAMILY: OnceLock<Option<String>> = OnceLock::new();
    FAMILY
        .get_or_init(|| {
            // Longer than any family name (PACKAGE_FAMILY_NAME_MAX_LENGTH is 64).
            let mut name = [0u16; 128];
            let mut length = name.len() as u32;
            // SAFETY: the buffer and its length in characters live through the call.
            let found =
                unsafe { GetCurrentPackageFamilyName(&mut length, Some(PWSTR(name.as_mut_ptr()))) };
            // The length counts the final zero. Not packaged is an error of its own.
            (found == ERROR_SUCCESS && length > 1)
                .then(|| String::from_utf16_lossy(&name[..length as usize - 1]))
        })
        .as_deref()
}

/// Whether this is the Microsoft Store's copy.
pub fn packaged() -> bool {
    family().is_some()
}

/// The id Windows knows the packaged app by: the package, and the manifest's `Application`.
pub fn app_id() -> Option<String> {
    family().map(|family| format!("{family}!App"))
}

/// The package's own folder for its files, which Windows removes with it.
pub fn folder() -> Option<PathBuf> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    Some(local.join("Packages").join(family()?).join("LocalState"))
}

/// The assistants' helper, by the name the manifest gives it on the user's path: the
/// package's own folder is closed to other programs, and moves with each version.
pub fn helper() -> Option<PathBuf> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    packaged().then(|| local.join(r"Microsoft\WindowsApps\hitechcloud-mail-mcp.exe"))
}

/// Whether Windows started it at sign-in. A package's login entry takes no arguments, so
/// `tray::AT_LOGIN` is not there to say so.
pub fn opened_at_login() -> bool {
    packaged()
        && AppInstance::GetActivatedEventArgs()
            .and_then(|args| args.Kind())
            .is_ok_and(|kind| kind == ActivationKind::StartupTask)
}

/// Runs `ask` on the package's login entry, off the UI's thread: it waits for Windows.
fn login_task(
    ask: impl FnOnce(&StartupTask) -> windows::core::Result<()> + Send,
) -> Option<StartupTaskState> {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let task = StartupTask::GetAsync(&HSTRING::from(LOGIN_TASK))?.join()?;
                ask(&task)?;
                task.State()
            })
            .join()
            .ok()?
            .map_err(|error| eprintln!("hitechcloud-mail: login entry ({error})"))
            .ok()
    })
}

fn is_on(state: StartupTaskState) -> bool {
    state == StartupTaskState::Enabled || state == StartupTaskState::EnabledByPolicy
}

pub fn opens_at_login() -> bool {
    login_task(|_| Ok(())).is_some_and(is_on)
}

/// Turns the login entry on or off; whether it is now as asked. Windows refuses to turn on
/// one the user turned off in Settings › Apps › Startup.
pub fn set_open_at_login(on: bool) -> bool {
    let state = login_task(|task| {
        if on {
            task.RequestEnableAsync()?.join().map(|_| ())
        } else {
            task.Disable()
        }
    });
    state.is_some_and(|state| is_on(state) == on)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_that_is_not_packaged_stays_as_it_was() {
        assert!(!packaged());
        assert_eq!(app_id(), None);
        assert_eq!(folder(), None);
        assert_eq!(helper(), None);
        assert!(!opened_at_login());
    }

    #[test]
    fn the_manifest_names_what_the_program_asks_for() {
        let manifest = include_str!("../windows/store/AppxManifest.xml");
        for part in [
            format!("TaskId=\"{LOGIN_TASK}\""),
            "<Application Id=\"App\"".into(),
            "Alias=\"hitechcloud-mail-mcp.exe\"".into(),
            "ToastActivatorCLSID=\"8B3E6D14-2C9A-4F70-B5D2-7E1A9C04F68B\"".into(),
        ] {
            assert!(manifest.contains(&part), "{part}");
        }
    }
}
