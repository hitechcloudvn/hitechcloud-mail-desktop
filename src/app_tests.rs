//! The app itself in GPUI's test app: `HiTechCloud Mail` in a window of its own, on the sample mail
//! or signed in to a mail server in memory (`hitechcloud_mail_core::testing::Fake`), with its files in
//! the tests' folders and its secrets in the tests' keychain (`folders::sandbox`). Nothing
//! reaches the network, the keychain or the user's own settings.

use super::*;
use hitechcloud_mail_core::testing::Fake;
use std::sync::{Mutex, MutexGuard};

/// Held by a test while its app is open: the app's files are the run's (its settings, its
/// stores), so one app at a time, each on folders as a new install has them. Dropped, it
/// closes the app.
pub(super) struct OneApp {
    app: Option<gpui::TestAppContext>,
    _one: MutexGuard<'static, ()>,
}

impl OneApp {
    /// `app` is closed with this. Left open, GPUI keeps a test's windows until the process
    /// ends, and they keep their accounts' databases: over a thousand of them, past the
    /// files macOS lets a process have open.
    fn closes(&mut self, app: &gpui::TestAppContext) {
        self.app = Some(app.clone());
    }
}

impl Drop for OneApp {
    fn drop(&mut self) {
        // A failed test has said why: a second panic here would end the whole run.
        if std::thread::panicking() {
            return;
        }
        let Some(app) = self.app.take() else {
            return;
        };
        // The windows first, so that no app is left to wait for its mail as it quits.
        app.update(|cx| {
            for window in cx.windows() {
                let _ = window.update(cx, |_, window, _| window.remove_window());
            }
        });
        app.quit();
    }
}

/// The app's window, as `main` opens it, on the sample mail.
pub(super) fn open(
    app: &mut gpui::TestAppContext,
) -> (
    OneApp,
    Entity<HiTechCloudMail>,
    &mut gpui::VisualTestContext,
) {
    let mut one = one_app();
    one.closes(app);
    let (hitechcloudmail, cx) = window(app);
    (one, hitechcloudmail, cx)
}

/// The app's window, as `main` opens it on what the tests' folders hold.
pub(super) fn window(
    app: &mut gpui::TestAppContext,
) -> (Entity<HiTechCloudMail>, &mut gpui::VisualTestContext) {
    app.update(crate::apply_shortcuts);
    let (hitechcloudmail, cx) = app.add_window_view(|window, cx| {
        let hitechcloudmail = HiTechCloudMail::new(cx);
        window.focus(&hitechcloudmail.focus_handle(), cx);
        hitechcloudmail
    });
    cx.run_until_parked();
    (hitechcloudmail, cx)
}

/// The sign-ins saved for the tests' accounts: what reading an account's sign-in from the
/// keychain answers in tests (`accounts::stored_connection`).
static SIGN_INS: Mutex<Vec<(String, Arc<mail::Client>)>> = Mutex::new(Vec::new());

fn sign_ins() -> MutexGuard<'static, Vec<(String, Arc<mail::Client>)>> {
    SIGN_INS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Every saved sign-in but `account`'s gone, as when the keychain has not answered for
/// them yet.
pub(super) fn forget_sign_ins_but(account: &str) {
    sign_ins().retain(|(id, _)| id == account);
}

/// `account`'s saved sign-in now `client`: what a connection built again reads.
pub(super) fn sign_in_anew(account: &str, client: Arc<mail::Client>) {
    let mut sign_ins = sign_ins();
    sign_ins.retain(|(id, _)| id != account);
    sign_ins.push((account.to_string(), client));
}

/// `account`'s saved sign-in, if a test saved one.
pub(super) fn sign_in_of(account: &str) -> Option<Arc<mail::Client>> {
    let sign_ins = sign_ins();
    let (_, client) = sign_ins.iter().find(|(id, _)| id == account)?;
    Some(client.clone())
}

/// The addresses a test's mail servers know, each with its password: what the sign-in form
/// is answered (`add_account::find_and_check`), without a network.
static PASSWORDS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// `email`'s servers take `password` alone from now on, and `client` is what it signs in to.
pub(super) fn takes_password(email: &str, password: &str, client: Arc<mail::Client>) {
    let mut passwords = PASSWORDS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    passwords.retain(|(known, _)| known != email);
    passwords.push((email.into(), password.into()));
    sign_in_anew(email, client);
}

/// Whether `password` is `email`'s, for an address a test gave one (`takes_password`).
pub(super) fn password_taken(email: &str, password: &str) -> Option<bool> {
    let passwords = PASSWORDS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (_, right) = passwords.iter().find(|(known, _)| known == email)?;
    Some(right == password)
}

/// An account of the settings, with `servers` for one with its own (IMAP), or none for
/// Gmail.
pub(super) fn account(
    id: &str,
    email: &str,
    servers: Option<crate::servers::Servers>,
) -> crate::settings::AccountRef {
    crate::settings::AccountRef {
        mailboxes: Default::default(),
        default_from: String::new(),
        shared_mailboxes: Vec::new(),
        space: None,
        nickname: String::new(),
        color: None,
        id: id.to_string(),
        email: email.to_string(),
        name: String::new(),
        servers,
        oauth: None,
        aliases: Vec::new(),
        jmap: None,
        own: Default::default(),
    }
}

/// The servers of an account that signs in with a password (IMAP and SMTP).
pub(super) fn imap_servers(email: &str) -> crate::servers::Servers {
    use crate::servers::{Security, Server, Servers};
    Servers {
        username: email.to_string(),
        imap: Server::new("imap.example.com", 993, Security::Tls),
        smtp: Server::new("smtp.example.com", 465, Security::Tls),
    }
}

/// What Microsoft answers the tests when a shared mailbox is checked (`accounts::
/// check_shared_mailbox`): it lets the user into every one but those at `noaccess@`.
pub(super) fn shared_mailbox_answer(address: &str) -> anyhow::Result<()> {
    if address.starts_with("noaccess@") {
        return Err(hitechcloud_mail_core::delegated::Unavailable {
            address: address.to_string(),
        }
        .into());
    }
    Ok(())
}

/// Makes the account shown a Microsoft one (its servers and sign-in Microsoft's, and
/// Microsoft's sign-in set up here), still connected to the server in memory it was
/// launched on. Its id.
pub(super) fn as_microsoft(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> String {
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.microsoft =
            crate::microsoft::Config::new(crate::microsoft::Config::PLACEHOLDER);
        let id = hitechcloudmail.account_id.clone();
        let entry = hitechcloudmail
            .settings
            .accounts
            .iter_mut()
            .find(|a| a.id == id)
            .expect("the account shown");
        entry.servers = Some(crate::microsoft::servers(&entry.email));
        entry.oauth = Some(crate::microsoft::PROVIDER.to_string());
        hitechcloudmail.save_settings(cx);
        id
    })
}

/// Makes the account shown Gmail's with an app password (over IMAP, its servers Gmail's),
/// still connected to the server in memory it was launched on. Its id.
pub(super) fn as_gmail_imap(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> String {
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let id = hitechcloudmail.account_id.clone();
        let entry = hitechcloudmail
            .settings
            .accounts
            .iter_mut()
            .find(|a| a.id == id)
            .expect("the account shown");
        entry.servers = Some(crate::servers::gmail(&entry.email));
        hitechcloudmail.save_settings(cx);
        id
    })
}

/// The app launched with an account for each of `servers`, as an earlier run saved them:
/// accounts of their own servers (IMAP), each with its sign-in saved, the first shown. Their
/// ids, in that order.
pub(super) fn launched_with<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
) -> (
    OneApp,
    Vec<String>,
    Entity<HiTechCloudMail>,
    &'a mut gpui::VisualTestContext,
) {
    launched_after(app, servers, |_| {})
}

/// The same, with `before` run on the accounts' ids once they are saved and before the app
/// opens: what an earlier run left besides them (where the window was, say).
pub(super) fn launched_after<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
    before: impl FnOnce(&[String]),
) -> (
    OneApp,
    Vec<String>,
    Entity<HiTechCloudMail>,
    &'a mut gpui::VisualTestContext,
) {
    let mut one = one_app();
    one.closes(app);
    let mut settings = crate::settings::Settings::default();
    let mut ids = Vec::new();
    for fake in servers {
        let id = mail::new_account_id().expect("an account id");
        settings
            .accounts
            .push(account(&id, &fake.email, Some(imap_servers(&fake.email))));
        sign_ins().push((id.clone(), fake.clone()));
        ids.push(id);
    }
    settings.active = ids.first().cloned().unwrap_or_default();
    crate::settings::save(&settings).expect("the tests' settings");
    crate::settings::flush();
    before(&ids);
    let (hitechcloudmail, cx) = window(app);
    (one, ids, hitechcloudmail, cx)
}

/// Waits for the app open before (`OneApp`), then empties the tests' folders, once what
/// it handed over to be written is on disk.
pub(super) fn one_app() -> OneApp {
    static ONE: Mutex<()> = Mutex::new(());
    let one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = crate::folders::sandbox();
    crate::settings::flush();
    crate::store::flush(std::time::Instant::now() + Duration::from_secs(3));
    for folder in ["data", "cache"] {
        let folder = dir.join(folder);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("the tests' folders");
    }
    // The AI keys' store was in the folder just emptied: opened again when next used.
    crate::ai::settings::forget_store();
    sign_ins().clear();
    PASSWORDS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clear();
    // Keys a test changed in Settings › Shortcuts are the process's own: back to the defaults.
    crate::shortcuts::set_current(Default::default());
    crate::quick_actions::set_current(Default::default());
    OneApp {
        app: None,
        _one: one,
    }
}

#[test]
fn an_app_closes_with_its_test() {
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (one, _ids, hitechcloudmail, _cx) = launched_with(&mut app, &[server]);
    let left = hitechcloudmail.downgrade();
    drop(hitechcloudmail);
    drop(one);
    assert!(left.upgrade().is_none());
}

/// The app's window signed in to `fake`'s account, as it is at launch once the keychain
/// answered with its sign-in (`connected`).
pub(super) fn signed_in(
    app: &mut gpui::TestAppContext,
    fake: Arc<Fake>,
) -> (
    OneApp,
    Entity<HiTechCloudMail>,
    &mut gpui::VisualTestContext,
) {
    let email = fake.email.clone();
    signed_in_to(app, &email, fake)
}

/// The same, connected to `client` for `email`'s account.
pub(super) fn signed_in_to<'a>(
    app: &'a mut gpui::TestAppContext,
    email: &str,
    client: Arc<mail::Client>,
) -> (
    OneApp,
    Entity<HiTechCloudMail>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, hitechcloudmail, cx) = open(app);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let id = mail::new_account_id().expect("an account id");
        hitechcloudmail
            .settings
            .accounts
            .push(account(&id, email, None));
        hitechcloudmail.reset_account(id.clone(), cx);
        let generation = hitechcloudmail.account_gen;
        hitechcloudmail.connected(generation, &id, Ok(Some(client)), false, cx);
    });
    cx.run_until_parked();
    (one, hitechcloudmail, cx)
}

/// The `mail::Provider` methods a wrapper around `Fake` (`self.0`) hands on to it as they
/// are, but for drafts and sending, which each wrapper writes. `(but threads and downloads)`
/// leaves reading a thread and downloading its files to the wrapper too.
macro_rules! fake_provider {
    () => {
        fake_provider!(but threads and downloads);
        fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
            self.0.thread(id)
        }
        fn download(&self, message_id: &str, attachment_id: &str) -> anyhow::Result<Vec<u8>> {
            self.0.download(message_id, attachment_id)
        }
    };
    (but threads and downloads) => {
        fn profile(&self) -> anyhow::Result<(String, String)> {
            self.0.profile()
        }
        fn writes(&self) -> u64 {
            self.0.writes()
        }
        fn forget_rows(&self) {
            self.0.forget_rows()
        }
        fn keep_rows_in(&self, store: &Arc<crate::store::Store>) {
            self.0.keep_rows_in(store)
        }
        fn history(&self, start: &str) -> anyhow::Result<mail::Changes> {
            self.0.history(start)
        }
        fn wait_for_change(&self, timeout: Duration) -> bool {
            self.0.wait_for_change(timeout)
        }
        fn attachment_flags(
            &self,
            view: View,
            label_id: Option<&str>,
            ids: &[String],
            newest_ms: i64,
        ) -> anyhow::Result<Vec<mail::Attached>> {
            self.0.attachment_flags(view, label_id, ids, newest_ms)
        }
        fn search_count(&self, query: &str) -> anyhow::Result<Option<mail::SearchCount>> {
            self.0.search_count(query)
        }
        fn threads_page(
            &self,
            view: View,
            label_id: Option<&str>,
            limit: usize,
            page: Option<&str>,
        ) -> anyhow::Result<(Vec<mail::Summary>, Option<String>)> {
            self.0.threads_page(view, label_id, limit, page)
        }
        fn lists_messages(&self) -> bool {
            self.0.lists_messages()
        }
        fn lists_messages_cheaply(&self) -> bool {
            self.0.lists_messages_cheaply()
        }
        fn fill_page(&self) -> usize {
            self.0.fill_page()
        }
        fn messages_page(
            &self,
            view: View,
            label_id: Option<&str>,
            limit: usize,
            page: Option<&str>,
        ) -> anyhow::Result<(Vec<mail::Summary>, Option<String>)> {
            self.0.messages_page(view, label_id, limit, page)
        }
        fn message_rows(
            &self,
            threads: &[String],
            recipient: bool,
        ) -> anyhow::Result<Vec<Option<Vec<mail::Summary>>>> {
            self.0.message_rows(threads, recipient)
        }
        fn message(&self, id: &str) -> anyhow::Result<mail::Message> {
            self.0.message(id)
        }
        fn page_after(
            &self,
            view: View,
            label_id: Option<&str>,
            count: usize,
        ) -> anyhow::Result<Option<String>> {
            self.0.page_after(view, label_id, count)
        }
        fn summary(&self, id: &str, recipient: bool) -> anyhow::Result<mail::Summary> {
            self.0.summary(id, recipient)
        }
        fn change(&self, id: &str, change: mail::Change) -> anyhow::Result<()> {
            self.0.change(id, change)
        }
        fn draft_for_thread(&self, thread_id: &str) -> anyhow::Result<mail::Draft> {
            self.0.draft_for_thread(thread_id)
        }
        fn draft(&self, id: &str) -> anyhow::Result<mail::Draft> {
            self.0.draft(id)
        }
        fn send_saved_draft(&self, id: &str) -> anyhow::Result<()> {
            self.0.send_saved_draft(id)
        }
        fn delete_draft(&self, id: &str) -> anyhow::Result<()> {
            self.0.delete_draft(id)
        }
        fn delete_thread(&self, id: &str) -> anyhow::Result<()> {
            self.0.delete_thread(id)
        }
        fn labels(&self) -> anyhow::Result<Vec<mail::Label>> {
            self.0.labels()
        }
        fn create_label(&self, name: &str) -> anyhow::Result<mail::Label> {
            self.0.create_label(name)
        }
        fn rename_label(&self, id: &str, name: &str) -> anyhow::Result<()> {
            self.0.rename_label(id, name)
        }
        fn delete_label(&self, id: &str) -> anyhow::Result<()> {
            self.0.delete_label(id)
        }
        fn add_label(&self, id: &str, label_id: &str) -> anyhow::Result<()> {
            self.0.add_label(id, label_id)
        }
        fn remove_label(&self, id: &str, label_id: &str) -> anyhow::Result<()> {
            self.0.remove_label(id, label_id)
        }
        fn relabel(&self, id: &str, add: &[&str], remove: &[&str]) -> anyhow::Result<()> {
            self.0.relabel(id, add, remove)
        }
        fn counts(&self, label_ids: &[String]) -> HashMap<String, (u32, u32)> {
            self.0.counts(label_ids)
        }
        fn count_clock(&self) -> Option<&hitechcloud_mail_core::listing::CountClock> {
            self.0.count_clock()
        }
        fn unread_elsewhere(&self) -> anyhow::Result<u32> {
            self.0.unread_elsewhere()
        }
    };
}
pub(super) use fake_provider;

/// `Fake` on a server where the message being forwarded is gone: a draft or a message with
/// files read from the server (`kept`) is neither saved nor sent, as an IMAP account answers
/// then (`mail::ForwardedGone`). Everything else is the fake's.
pub(super) struct ForwardGone(pub(super) Arc<Fake>);

impl ForwardGone {
    fn refuse(outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        if outgoing.kept.is_empty() {
            Ok(())
        } else {
            Err(mail::ForwardedGone.into())
        }
    }
}

impl mail::Provider for ForwardGone {
    fake_provider!();

    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        Self::refuse(outgoing)?;
        self.0.save_draft(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        Self::refuse(outgoing)?;
        self.0.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        Self::refuse(outgoing)?;
        self.0.keep_as_draft(id, outgoing)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        Self::refuse(outgoing)?;
        self.0.send_message(outgoing)
    }
}

/// `Fake` as an IMAP account's server files the copies in Sent it kept
/// (`retry_sent_copies`, which answers `Filing::filed` and counts), with the folders
/// `Filing::roles` doing Sent and the rest (`role_folders`), and with
/// `Filing::unanswered` as one whose answer to a saved draft's send never comes
/// (`mail::MayHaveArrived`). Everything else is the fake's.
pub(super) struct Filing(pub(super) Arc<Fake>, pub(super) Filed);

#[derive(Default)]
pub(super) struct Filed {
    pub(super) filed: Mutex<Option<mail::SentCopy>>,
    pub(super) retried: std::sync::atomic::AtomicUsize,
    pub(super) unanswered: std::sync::atomic::AtomicBool,
    /// Saved drafts asked to be sent.
    pub(super) sends: std::sync::atomic::AtomicUsize,
    pub(super) roles: Mutex<Vec<(mail::Role, mail::Label)>>,
    /// Folders another client made since `labels` read them (`fresh_labels`).
    pub(super) made_elsewhere: Mutex<Vec<mail::Label>>,
}

impl mail::Provider for Filing {
    fake_provider!();

    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.save_draft(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.keep_as_draft(id, outgoing)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_message(outgoing)
    }
    fn send_saved_with_copy(&self, id: &str) -> anyhow::Result<mail::SentCopy> {
        use std::sync::atomic::Ordering;
        self.1.sends.fetch_add(1, Ordering::SeqCst);
        if self.1.unanswered.load(Ordering::SeqCst) {
            return Err(anyhow::anyhow!("connection reset").context(mail::MayHaveArrived));
        }
        self.0.send_saved_with_copy(id)
    }
    fn send_with_copy(
        &self,
        draft: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SentCopy> {
        self.0.send_with_copy(draft, outgoing)
    }
    fn retry_sent_copies(&self) -> Option<mail::SentCopy> {
        self.1
            .retried
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        *self.1.filed.lock().unwrap()
    }
    fn role_folders(&self) -> Vec<(mail::Role, mail::Label)> {
        self.1.roles.lock().unwrap().clone()
    }
    fn fresh_labels(&self) -> anyhow::Result<Vec<mail::Label>> {
        let mut listed = self.0.labels()?;
        listed.extend(self.1.made_elsewhere.lock().unwrap().iter().cloned());
        Ok(listed)
    }
}

#[test]
fn the_app_opens_on_the_sample_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let (demo, rows, accounts) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let accounts = hitechcloudmail.settings.accounts.len();
        (
            hitechcloudmail.is_demo(),
            hitechcloudmail.mails.len(),
            accounts,
        )
    });
    assert_eq!(
        accounts, 0,
        "a new install, whatever the app before it signed in to"
    );
    assert!(demo, "no account in the tests' folders: the sample mail");
    assert!(rows > 0);
}

#[test]
fn j_and_k_move_through_the_list() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    // The first J opens the top thread; the next ones move.
    cx.simulate_keystrokes("j");
    let first = hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.selected);
    cx.simulate_keystrokes("j");
    let next = hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.selected);
    assert_ne!(next, first);
    cx.simulate_keystrokes("k");
    assert_eq!(
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.selected),
        first
    );
}

#[test]
fn the_keys_come_back_to_the_list_when_the_email_that_had_them_goes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    cx.simulate_keystrokes("j");
    let first = hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.selected);
    // An email clicked has the keyboard; opening another conversation drops its view.
    let email = cx.update(|window, cx| {
        let email = cx.focus_handle();
        window.focus(&email, cx);
        email
    });
    drop(email);
    hitechcloudmail.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    cx.simulate_keystrokes("j");
    assert_ne!(
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.selected),
        first
    );
}

#[test]
fn e_marks_the_open_thread_done() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let before =
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.visible().len());
    // Nothing open yet: the first E opens the top thread, to be seen before it goes.
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.visible().len()),
        before
    );
    assert!(!hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.reader_waits()));
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.visible().len()),
        before - 1
    );
}

#[test]
fn nothing_opens_until_asked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let (waits, top) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        (
            hitechcloudmail.reader_waits(),
            hitechcloudmail.visible().first().copied(),
        )
    });
    assert!(waits, "the reader waits until a thread is opened");
    // J opens the top thread, not the one after it.
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    let (waits, open) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        (hitechcloudmail.reader_waits(), hitechcloudmail.selected)
    });
    assert!(!waits);
    assert_eq!(Some(open), top);
    // Esc closes it again.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.reader_waits()));
}

#[test]
fn a_remote_image_that_failed_is_asked_for_again_once_a_conversation_opens() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let url = "https://images.example.com/logo.png".to_string();
    let state = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| {
            (
                n.image_requests.contains(&url),
                n.image_failed.contains(&url),
            )
        })
    };
    hitechcloudmail.update(cx, |n, cx| {
        n.image_requests.insert(url.clone());
        n.image_fetched(url.clone(), Err(anyhow::anyhow!("the server hung up")), cx);
    });
    // Not asked for again as the message is drawn again, nor taken for asked.
    assert_eq!(state(&hitechcloudmail, cx), (false, true));
    assert!(!hitechcloudmail.read_with(cx, |n, _| n.image_waits(&url)));
    // Opened again: it may load now.
    hitechcloudmail.update(cx, |n, cx| n.open_selected(cx));
    cx.run_until_parked();
    assert_eq!(state(&hitechcloudmail, cx), (false, false));
    assert!(hitechcloudmail.read_with(cx, |n, _| n.image_waits(&url)));
}

#[test]
fn remote_images_kept_past_their_limit_go_as_a_conversation_opens() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let keep = |hitechcloudmail: &Entity<HiTechCloudMail>,
                cx: &mut gpui::VisualTestContext,
                count: usize| {
        hitechcloudmail.update(cx, |n, cx| {
            for i in 0..count {
                let url = format!("https://images.example.com/{i}.png");
                let image = gpui::Image::from_bytes(gpui::ImageFormat::Png, Vec::new());
                n.image_requests.insert(url.clone());
                n.images.insert(url, Arc::new(image));
            }
            n.open_selected(cx);
        });
        cx.run_until_parked();
        hitechcloudmail.read_with(cx, |n, _| (n.images.len(), n.image_requests.len()))
    };
    assert_eq!(
        keep(&hitechcloudmail, cx, 10),
        (10, 10),
        "a few stay for when they show again"
    );
    // One drawn: GPUI keeps it decoded until it is let go.
    let drawn = hitechcloudmail
        .read_with(cx, |n, _| n.images.values().next().cloned())
        .expect("kept");
    struct Shown(Arc<gpui::Image>);
    impl Render for Shown {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::img(self.0.clone()).size(px(10.))
        }
    }
    let view = cx.update(|_, cx| cx.new(|_| Shown(drawn.clone())));
    cx.draw(
        gpui::point(px(0.), px(0.)),
        gpui::size(px(10.), px(10.)),
        |_, _| view.into_any_element(),
    );
    cx.run_until_parked();
    assert!(cx.update(|_, cx| drawn.is_asset_cached(cx)));
    assert_eq!(
        keep(&hitechcloudmail, cx, 500),
        (0, 0),
        "past the limit they go"
    );
    assert!(
        !cx.update(|_, cx| drawn.is_asset_cached(cx)),
        "and what was decoded of them"
    );
}

#[test]
fn c_opens_the_composer() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    cx.simulate_keystrokes("c");
    cx.run_until_parked();
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.compose.is_some()));
}

#[test]
fn signed_in_the_inbox_lists_the_accounts_mail() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX", "UNREAD"], 2_000));
    fake.add(Fake::thread("t2", &["INBOX"], 1_000));
    fake.add(Fake::thread("t3", &["SENT"], 3_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    let (ready, ids) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let ids: Vec<String> = hitechcloudmail
            .visible()
            .into_iter()
            .filter_map(|row| hitechcloudmail.mails[row].id.clone())
            .collect();
        (matches!(hitechcloudmail.status, Status::Ready), ids)
    });
    assert!(ready, "signed in, and the inbox listed");
    assert_eq!(ids, ["t1", "t2"]);
}

/// A new message, written as a user does: `c`, the address, Tab to
/// the subject, Tab to the text.
pub(super) fn write_new(cx: &mut gpui::VisualTestContext, to: &str, subject: &str, text: &str) {
    cx.simulate_keystrokes("c");
    cx.simulate_input(to);
    cx.simulate_keystrokes("tab");
    cx.simulate_input(subject);
    cx.simulate_keystrokes("tab");
    cx.simulate_input(text);
    cx.run_until_parked();
}

/// Lets `time` pass on the app's clock, and what it started run.
pub(super) fn wait(cx: &mut gpui::VisualTestContext, time: Duration) {
    cx.executor().advance_clock(time);
    cx.run_until_parked();
}

/// Waits until no account's older mail is being downloaded. A test calls it before it says
/// that mail changed (`Fake::changes`): a download reads the change feed too before it ends
/// (`Backfill::start_eager`), and the server in memory tells each change only once, so the
/// app's own check would miss it. Mail that came starts another download: call it each time.
pub(super) fn downloaded(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) {
    // The downloads run on threads of their own, by the real clock.
    let started = std::time::Instant::now();
    loop {
        cx.run_until_parked();
        if hitechcloudmail.read_with(cx, |n, _| {
            n.fills_starting.is_empty() && n.fills.values().all(|f| !f.progress().running)
        }) {
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "they end");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// How long a sent message can be taken back (Settings › Composing).
pub(super) fn undo_time(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Duration {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        crate::outbox::undo_delay(hitechcloudmail.settings.undo_send)
    })
}

/// (to, subject, text) of each message the server took.
pub(super) fn sent(fake: &Fake) -> Vec<(String, String, String)> {
    fake.sent
        .lock()
        .unwrap()
        .iter()
        .map(|mail| (mail.to.clone(), mail.subject.clone(), mail.body.clone()))
        .collect()
}

fn mira() -> Vec<(String, String, String)> {
    vec![(
        "mira@example.com".into(),
        "Lunch".into(),
        "See you at noon".into(),
    )]
}

#[test]
fn a_message_sent_reaches_the_server_once_it_can_no_longer_be_taken_back() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.compose.is_none()));
    assert!(sent(&fake).is_empty(), "it can still be taken back");
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake), mira());
}

#[test]
fn undo_brings_the_message_back_and_nothing_is_sent() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    cx.simulate_keystrokes("secondary-z");
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo * 2);
    assert!(sent(&fake).is_empty());
    let subject = hitechcloudmail.read_with(cx, |hitechcloudmail, cx| {
        let composer = hitechcloudmail.compose.as_ref()?;
        Some(composer.subject.read(cx).text())
    });
    assert_eq!(subject.as_deref(), Some("Lunch"));
}

#[test]
fn offline_a_message_waits_and_goes_once_the_server_answers_again() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    let (offline, waiting) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        (hitechcloudmail.offline, hitechcloudmail.queue.len())
    });
    assert!(offline);
    assert_eq!(waiting, 1, "it waits to be sent");
    assert!(sent(&fake).is_empty());
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(sent(&fake), mira());
    let (offline, waiting) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        (hitechcloudmail.offline, hitechcloudmail.queue.len())
    });
    assert!(!offline);
    assert_eq!(waiting, 0);
}

#[test]
fn a_slow_server_is_not_called_offline_in_the_pill() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let change = || {
        vec![(
            "t1".to_string(),
            crate::outbox::Action::from(mail::Change::Star),
        )]
    };
    let slow = anyhow::Error::new(mail::Offline).context(mail::NoAnswer {
        host: "imap.gmail.com".into(),
    });
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        // Nothing heard yet, as right after launch: only what waits.
        assert!(n.keep_for_later(&account, change(), None, cx));
        assert_eq!(
            n.queue_pill(),
            Some(queue::Pill::Waiting("1 action waiting".into()))
        );
        assert!(n.queue_rows().why.is_empty());
        // The server took too long.
        assert!(n.keep_for_later(&account, change(), Some(&slow), cx));
        assert_eq!(
            n.queue_pill(),
            Some(queue::Pill::Waiting(
                "Gmail is slow to respond · 2 actions waiting".into()
            ))
        );
        assert_eq!(n.queue_rows().why, "Gmail is slow to respond");
        // Then the network went.
        n.heard_why(&account, &mail::Offline.into());
        assert_eq!(
            n.queue_pill(),
            Some(queue::Pill::Offline("Offline · 2 actions waiting".into()))
        );
    });
    // It answers: nothing waits, and nothing is said.
    wait(cx, crate::outbox::RETRY_EVERY);
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(!n.offline);
        assert!(n.unreached.is_empty());
        assert_eq!(n.queue_pill(), None);
    });
}

#[test]
fn actions_open_on_what_waited_closes_once_back_online() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    cx.update(|window, cx| {
        hitechcloudmail.update(cx, |hitechcloudmail, cx| {
            hitechcloudmail.toggle_menu(Menu::Queue, window, cx)
        })
    });
    cx.run_until_parked();
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, cx| hitechcloudmail.queue_open(cx)));
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    let (offline, open) = hitechcloudmail.read_with(cx, |hitechcloudmail, cx| {
        (hitechcloudmail.offline, hitechcloudmail.queue_open(cx))
    });
    assert!(!offline);
    assert!(
        !open,
        "nothing left to show: the back-online notice takes its place"
    );
}

#[test]
fn an_invitation_that_could_not_be_read_is_read_again_on_reload() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let att = mail::Attachment {
        message_id: "m1".into(),
        attachment_id: "a1".into(),
        name: "invite.ics".into(),
        mime: "text/calendar".into(),
        size: 4,
        rfc_message_id: None,
    };
    let key = ("m1".to_string(), "a1".to_string());
    let read = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |hitechcloudmail, cx| {
            hitechcloudmail.read_invite(att.clone(), None, cx)
        });
        cx.run_until_parked();
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            hitechcloudmail.invites.get(&key).map(Option::is_some)
        })
    };
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(read(cx), Some(false), "offline, it could not be read");
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.reload(cx));
    cx.run_until_parked();
    assert_eq!(read(cx), Some(true), "Reload reads it again");
}

#[test]
fn a_reload_asks_the_server_for_its_folders_and_a_launch_takes_those_just_listed() {
    let fake = Fake::new("me@example.com");
    mail::Client::create_label(&*fake, "Projects").expect("a folder");
    let server = Arc::new(Filing(fake.clone(), Filed::default()));
    let made = mail::Label::new("receipts", "Receipts");
    server.1.made_elsewhere.lock().unwrap().push(made);
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) =
        launched_after(&mut app, &[fake], |ids| sign_in_anew(&ids[0], server));
    let folders = |cx: &mut gpui::VisualTestContext| -> Vec<String> {
        hitechcloudmail.read_with(cx, |n, _| n.labels.iter().map(|l| l.name.clone()).collect())
    };
    wait(cx, Duration::from_secs(1));
    assert_eq!(
        folders(cx),
        ["Projects"],
        "a launch takes the list just read"
    );
    hitechcloudmail.update(cx, |n, cx| n.reload(cx));
    cx.run_until_parked();
    assert_eq!(folders(cx), ["Projects", "Receipts"]);
}

#[test]
fn a_message_the_busy_server_had_no_room_for_waits_and_goes_at_the_next_try() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    fake.busy.store(true, std::sync::atomic::Ordering::SeqCst);
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    let now = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            (
                hitechcloudmail.offline,
                hitechcloudmail.queue.len(),
                hitechcloudmail.compose.is_some(),
                hitechcloudmail
                    .notice
                    .as_ref()
                    .map(|notice| notice.to_string()),
            )
        })
    };
    // Nothing left (`sending.rs` keeps it held): it waits, and the app is not offline.
    let busy = Some(t!("sending-busy-queued").to_string());
    assert_eq!(now(cx), (false, 1, false, busy));
    assert!(sent(&fake).is_empty());
    fake.busy.store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(sent(&fake), mira());
    let gone = Some(t!("sending-sent").to_string());
    assert_eq!(now(cx), (false, 0, false, gone));
}

#[test]
fn a_draft_deleted_elsewhere_comes_back_to_be_sent_again_as_a_new_message() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // Saved as a draft as it is written.
    wait(cx, Duration::from_secs(5));
    assert_eq!(fake.drafts.lock().unwrap().len(), 1, "saved as a draft");
    fake.drafts.lock().unwrap().clear();
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert!(sent(&fake).is_empty());
    let (error, draft) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let composer = hitechcloudmail.compose.as_ref();
        (
            composer.and_then(|c| c.error.clone()),
            composer.and_then(|c| c.draft_id.clone()),
        )
    });
    assert_eq!(error, Some(super::composer::draft_gone_on_send()));
    assert_eq!(draft, None, "sent again, it goes as a new message");
}

#[test]
fn a_message_closed_before_its_account_connects_is_saved_once_it_does() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    // The account is opening, its sign-in not read yet (as just after launch).
    let (id, generation) = hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let id = mail::new_account_id().expect("an account id");
        hitechcloudmail
            .settings
            .accounts
            .push(account(&id, "me@example.com", None));
        hitechcloudmail.reset_account(id.clone(), cx);
        (id, hitechcloudmail.account_gen)
    });
    cx.run_until_parked();
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // Closed with Save before it could be saved.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        assert!(hitechcloudmail.connection.is_none());
        if let Some(composer) = &mut hitechcloudmail.compose {
            composer.keep_draft = true;
        }
        hitechcloudmail.close_compose(cx);
    });
    cx.run_until_parked();
    let (waiting, warns) = hitechcloudmail.read_with(cx, |hitechcloudmail, cx| {
        (hitechcloudmail.parked.len(), hitechcloudmail.would_lose(cx))
    });
    assert_eq!(waiting, 1, "kept until it can be saved, not dropped");
    assert!(warns, "quitting now would lose it");
    assert!(fake.drafts.lock().unwrap().is_empty());
    // The sign-in is read: the message is saved to Drafts.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.connected(generation, &id, Ok(Some(fake.clone())), false, cx);
    });
    wait(cx, Duration::from_secs(5));
    assert_eq!(fake.drafts.lock().unwrap().len(), 1, "saved as a draft");
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.parked.is_empty()));
}

#[test]
fn a_message_from_another_connected_account_is_saved_as_it_closes() {
    let shown = Fake::new("me@example.com");
    let other = Fake::new("work@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, shown.clone());
    let work = mail::new_account_id().expect("an account id");
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        hitechcloudmail
            .settings
            .accounts
            .push(account(&work, "work@example.com", None));
        hitechcloudmail.others.insert(work.clone(), other.clone());
        // The account shown is between connections.
        hitechcloudmail.connection = None;
    });
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        if let Some(composer) = &mut hitechcloudmail.compose {
            composer.account = Some(work.clone());
            composer.keep_draft = true;
        }
        hitechcloudmail.close_compose(cx);
    });
    wait(cx, Duration::from_secs(5));
    assert_eq!(
        other.drafts.lock().unwrap().len(),
        1,
        "saved in its own account"
    );
    assert!(shown.drafts.lock().unwrap().is_empty());
}

#[test]
fn a_message_sent_later_goes_at_the_first_check_once_it_is_due() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // Due as soon as it is in the list (the schedule is read on the system's clock).
    let now = chrono::Utc::now().timestamp_millis();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.schedule_send(now, cx)
    });
    cx.run_until_parked();
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.compose.is_none()));
    wait(cx, Duration::from_secs(20));
    assert_eq!(sent(&fake), mira());
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.scheduled.is_empty()
    }));
}

/// An inbox of three threads, newest first: t1 read, t2 unread, t3 read; and a label,
/// Work.
pub(super) fn inbox() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], 3_000));
    fake.add(Fake::thread("t2", &["INBOX", "UNREAD"], 2_000));
    fake.add(Fake::thread("t3", &["INBOX"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    fake
}

/// The list's rows, as thread ids, with `*` after an unread one and `+` after a starred one.
pub(super) fn rows(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Vec<String> {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail
            .visible()
            .into_iter()
            .map(|row| {
                let mail = &hitechcloudmail.mails[row];
                let mut id = mail.id.clone().unwrap_or_default();
                if mail.unread {
                    id.push('*');
                }
                if mail.starred {
                    id.push('+');
                }
                id
            })
            .collect()
    })
}

/// J with nothing open yet: the top thread opens, as it must before a key acts on it.
pub(super) fn open_the_top(cx: &mut gpui::VisualTestContext) {
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
}

/// What the server was asked to do to thread `id`.
pub(super) fn asked_of(fake: &Fake, id: &str) -> Vec<String> {
    fake.asked()
        .into_iter()
        .filter(|(thread, _)| thread == id)
        .map(|(_, change)| change)
        .collect()
}

#[test]
fn moving_to_an_unread_thread_reads_it_here_and_on_the_server() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    assert_eq!(rows(&hitechcloudmail, cx), ["t1", "t2*", "t3"]);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t1", "t2", "t3"]);
    assert_eq!(asked_of(&fake, "t2"), ["MarkRead"]);
    assert!(!fake.labels_of("t2").contains(&"UNREAD".to_string()));
}

#[test]
fn e_marks_the_thread_done_and_z_brings_it_back() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    // The next thread opens in its place, and is read.
    assert_eq!(rows(&hitechcloudmail, cx), ["t2", "t3"]);
    assert_eq!(
        fake.labels_of("t1"),
        Vec::<String>::new(),
        "out of the inbox"
    );
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t1", "t2", "t3"]);
    assert_eq!(asked_of(&fake, "t1"), ["Archive", "Unarchive"]);
    assert_eq!(fake.labels_of("t1"), ["INBOX"]);
}

#[test]
fn backspace_puts_the_thread_in_the_trash() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("backspace");
    cx.run_until_parked();
    // The next thread opens in its place, and is read.
    assert_eq!(rows(&hitechcloudmail, cx), ["t2", "t3"]);
    assert_eq!(asked_of(&fake, "t1"), ["Trash"]);
    assert_eq!(fake.labels_of("t1"), ["TRASH"]);
}

#[test]
fn picked_threads_trashed_with_nothing_open_leave_the_next_unread_and_unopened() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    // Nothing opened: t1 and t3 picked by their checkboxes, then trashed.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let visible = hitechcloudmail.visible();
        hitechcloudmail.toggle_pick(visible[0], cx);
        hitechcloudmail.toggle_pick(visible[2], cx);
        hitechcloudmail.remove_selected(mail::Change::Trash, cx);
    });
    cx.run_until_parked();
    assert_eq!(asked_of(&fake, "t1"), ["Trash"]);
    assert_eq!(asked_of(&fake, "t3"), ["Trash"]);
    // The one left is neither opened nor read: nobody opened it.
    assert!(asked_of(&fake, "t2").is_empty());
    assert_eq!(rows(&hitechcloudmail, cx), ["t2*"]);
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.reader_waits()));
}

#[test]
fn s_stars_the_thread_and_again_takes_the_star_off() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("s");
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t1+", "t2*", "t3"]);
    cx.simulate_keystrokes("s");
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t1", "t2*", "t3"]);
    assert_eq!(asked_of(&fake, "t1"), ["Star", "Unstar"]);
}

#[test]
fn ctrl_shift_c_copies_the_senders_address() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("ctrl-shift-c");
    cx.run_until_parked();
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("t1@example.com")
    );
    assert_eq!(
        notice(&hitechcloudmail, cx).as_deref(),
        Some("Address copied")
    );
    // Copying changes nothing on the server.
    assert!(asked_of(&fake, "t1").is_empty());
}

#[test]
fn u_marks_a_read_thread_unread() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("u");
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t1*", "t2*", "t3"]);
    assert_eq!(asked_of(&fake, "t1"), ["MarkUnread"]);
}

#[test]
fn bang_reports_the_thread_as_spam() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("!");
    cx.run_until_parked();
    // The next thread opens in its place, and is read.
    assert_eq!(rows(&hitechcloudmail, cx), ["t2", "t3"]);
    assert_eq!(asked_of(&fake, "t1"), ["Spam"]);
    assert_eq!(fake.labels_of("t1"), ["SPAM"]);
}

#[test]
fn v_moves_the_thread_to_a_label_typed_in_the_palette() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("v");
    cx.simulate_input("Work");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    // The next thread opens in its place, and is read.
    assert_eq!(rows(&hitechcloudmail, cx), ["t2", "t3"]);
    assert_eq!(
        asked_of(&fake, "t1"),
        ["relabel +[\"Label_9\"] -[]", "Archive"]
    );
    assert_eq!(fake.labels_of("t1"), ["Label_9"]);
}

#[test]
fn offline_a_move_to_a_label_waits_and_goes_in_order_once_the_server_answers_again() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    cx.simulate_keystrokes("v");
    cx.simulate_input("Work");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t2", "t3"]);
    assert!(asked_of(&fake, "t1").is_empty());
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(
        asked_of(&fake, "t1"),
        ["relabel +[\"Label_9\"] -[]", "Archive"]
    );
    assert_eq!(fake.labels_of("t1"), ["Label_9"]);
}

#[test]
fn h_snoozes_the_thread_until_the_time_picked() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = hitechcloudmail
        .read_with(cx, |hitechcloudmail, _| hitechcloudmail.snooze_window)
        .expect("the snooze menu opens");
    // Its first time.
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    // The next thread opens in its place, and is read.
    assert_eq!(rows(&hitechcloudmail, cx), ["t2", "t3"]);
    let snoozed: Vec<String> = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail
            .snoozed
            .iter()
            .map(|s| s.thread_id.clone())
            .collect()
    });
    assert_eq!(snoozed, ["t1"]);
    assert_eq!(
        fake.labels_of("t1"),
        Vec::<String>::new(),
        "out of the inbox"
    );
}

#[test]
fn a_reply_ends_a_snooze_while_another_mailbox_is_open() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = hitechcloudmail
        .read_with(cx, |hitechcloudmail, _| hitechcloudmail.snooze_window)
        .expect("the snooze menu opens");
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    // Away from the inbox, a reply comes in and the check puts it there.
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Starred, cx));
    cx.run_until_parked();
    let reply = Fake::thread("t1", &["INBOX", "UNREAD"], 9_000);
    fake.add(reply.clone());
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.arrived(&account, vec![Mail::from_summary(reply)], cx)
    });
    cx.run_until_parked();
    // Its snooze is over: it never comes back a second time.
    let snoozed = hitechcloudmail.read_with(cx, |n, _| n.snoozed.len());
    assert_eq!(snoozed, 0);
}

/// An account's server with one thread in its inbox, `id`.
pub(super) fn server_with(email: &str, id: &str) -> Arc<Fake> {
    let fake = Fake::new(email);
    fake.add(Fake::thread(id, &["INBOX"], 1_000));
    fake
}

/// The account shown, and its list's rows.
fn shown(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> (String, Vec<String>) {
    let account =
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.account_id.clone());
    (account, rows(hitechcloudmail, cx))
}

#[test]
fn launched_with_two_accounts_the_one_shown_last_is_signed_in() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    let ready = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        matches!(hitechcloudmail.status, Status::Ready)
    });
    assert!(ready);
    assert_eq!(
        shown(&hitechcloudmail, cx),
        (ids[0].clone(), vec!["w1".to_string()])
    );
}

#[test]
fn choosing_the_other_account_in_the_sidebar_shows_its_mail_and_back() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    // What Return or a click on the account's row in the sidebar does.
    let go =
        |id: &str, hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
            hitechcloudmail.update(cx, |hitechcloudmail, cx| {
                hitechcloudmail.go_to_row(SidebarRow::Account(id.to_string()), cx)
            });
            cx.run_until_parked();
        };
    go(&ids[1], &hitechcloudmail, cx);
    assert_eq!(
        shown(&hitechcloudmail, cx),
        (ids[1].clone(), vec!["h1".to_string()])
    );
    go(&ids[0], &hitechcloudmail, cx);
    assert_eq!(
        shown(&hitechcloudmail, cx),
        (ids[0].clone(), vec!["w1".to_string()])
    );
}

/// Where an earlier run left the window: All inboxes, with `account` shown.
pub(super) fn left_on_all_inboxes(account: &str) {
    let place = crate::place::Place::of(account, View::ALL_INBOXES, None).expect("a place");
    crate::place::save(place);
}

#[test]
fn a_launch_left_on_all_inboxes_opens_there_at_once() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) =
        launched_after(&mut app, &[work, home], |ids| left_on_all_inboxes(&ids[0]));
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.mailbox),
        View::ALL_INBOXES
    );
    let mut listed = rows(&hitechcloudmail, cx);
    listed.sort();
    assert_eq!(listed, ["h1", "w1"]);
}

#[test]
fn a_launch_left_on_a_category_no_account_has_opens_all_inboxes() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_after(&mut app, &[work, home], |ids| {
        let people = View::every(View::Primary);
        let place = crate::place::Place::of(&ids[0], people, None).expect("a place");
        crate::place::save(place);
    });
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.mailbox),
        View::ALL_INBOXES
    );
    let mut listed = rows(&hitechcloudmail, cx);
    listed.sort();
    assert_eq!(listed, ["h1", "w1"]);
}

#[test]
fn undo_in_all_inboxes_puts_back_each_accounts_copy_of_the_same_thread() {
    // One email to both addresses: an IMAP thread id is the root message's, the same in both.
    let (work, home) = (
        server_with("me@work.example", "t1"),
        server_with("me@home.example", "t1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) =
        launched_after(&mut app, &[work.clone(), home.clone()], |ids| {
            left_on_all_inboxes(&ids[0])
        });
    let row_of = |hitechcloudmail: &Entity<HiTechCloudMail>,
                  cx: &mut gpui::VisualTestContext,
                  account: &str| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            (0..hitechcloudmail.mails.len())
                .find(|&i| {
                    hitechcloudmail.mails[i].id.as_deref() == Some("t1")
                        && hitechcloudmail.account_of(&hitechcloudmail.mails[i]) == account
                })
                .expect("its copy is listed")
        })
    };
    // Work's copy to the Trash, then home's archived.
    for (account, change) in [
        (&ids[0], mail::Change::Trash),
        (&ids[1], mail::Change::Archive),
    ] {
        let row = row_of(&hitechcloudmail, cx, account);
        hitechcloudmail.update(cx, |hitechcloudmail, cx| {
            hitechcloudmail.selected = row;
            hitechcloudmail.remove_selected(change, cx);
        });
        cx.run_until_parked();
    }
    // Both undone: each copy goes back from where it went.
    for _ in 0..2 {
        hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.undo(cx));
        cx.run_until_parked();
    }
    wait(cx, Duration::from_secs(10));
    assert_eq!(asked_of(&work, "t1"), ["Trash", "Untrash"]);
    assert_eq!(asked_of(&home, "t1"), ["Archive", "Unarchive"]);
}

#[test]
fn an_account_that_opens_late_fills_in_all_inboxes() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    // The other account's sign-in is not there yet at launch.
    let (_one, ids, hitechcloudmail, cx) = launched_after(&mut app, &[work, home.clone()], |ids| {
        left_on_all_inboxes(&ids[0]);
        sign_ins().retain(|(id, _)| *id == ids[0]);
    });
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.mailbox),
        View::ALL_INBOXES
    );
    assert_eq!(rows(&hitechcloudmail, cx), ["w1"]);
    // Its sign-in found: its store opens, and its mail joins the list on screen.
    sign_ins().push((ids[1].clone(), home));
    hitechcloudmail.update(cx, |n, cx| n.connect_others(cx));
    cx.run_until_parked();
    let mut listed = rows(&hitechcloudmail, cx);
    listed.sort();
    assert_eq!(listed, ["h1", "w1"]);
}

#[test]
fn all_inboxes_entered_again_lists_an_account_whose_inbox_is_not_on_disk() {
    // Their mail is older than what the kept mail holds, and the other account was never
    // shown on its own: nothing of its Inbox is on disk.
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    let all_inboxes = |hitechcloudmail: &Entity<HiTechCloudMail>,
                       cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |hitechcloudmail, cx| {
            hitechcloudmail.select_mailbox(View::ALL_INBOXES, cx)
        });
        cx.run_until_parked();
        let mut listed = rows(hitechcloudmail, cx);
        listed.sort();
        listed
    };
    assert_eq!(all_inboxes(&hitechcloudmail, cx), ["h1", "w1"]);
    // Back to the Inbox, and All inboxes no longer kept in memory (as when an account is
    // turned on or off): read from disk again, which has only the account shown's.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::Inbox, cx)
    });
    cx.run_until_parked();
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        hitechcloudmail.cache.retain(|view, _| !view.is_every())
    });
    assert_eq!(all_inboxes(&hitechcloudmail, cx), ["h1", "w1"]);
}

#[test]
fn all_inboxes_entered_after_an_account_is_turned_on_lists_its_new_mail() {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("after 1970")
        .as_millis();
    let now = i64::try_from(now).expect("a date");
    let servers = ["work", "home", "play"].map(|name| {
        let fake = Fake::new(&format!("me@{name}.example"));
        fake.add(Fake::thread(&name[..1], &["INBOX"], now - 3_600_000));
        fake
    });
    let play = servers[2].clone();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &servers);
    let all_inboxes = |hitechcloudmail: &Entity<HiTechCloudMail>,
                       cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |hitechcloudmail, cx| {
            hitechcloudmail.select_mailbox(View::ALL_INBOXES, cx)
        });
        cx.run_until_parked();
        let mut listed = rows(hitechcloudmail, cx);
        listed.sort();
        hitechcloudmail.update(cx, |hitechcloudmail, cx| {
            hitechcloudmail.select_mailbox(View::Inbox, cx)
        });
        cx.run_until_parked();
        listed
    };
    assert_eq!(all_inboxes(&hitechcloudmail, cx), ["h", "p", "w"]);
    downloaded(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.turn_account_off(ids[2].clone(), cx)
    });
    cx.run_until_parked();
    assert_eq!(all_inboxes(&hitechcloudmail, cx), ["h", "w"]);
    // Mail for it while it is off, and back on from the Inbox.
    play.add(Fake::thread("p2", &["INBOX"], now - 60_000));
    play.changes.lock().unwrap().threads = vec!["p2".to_string()];
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.turn_account_on(ids[2].clone(), cx)
    });
    cx.run_until_parked();
    assert_eq!(all_inboxes(&hitechcloudmail, cx), ["h", "p", "p2", "w"]);
}

/// The names of every account's labels, as All inboxes has them (`every_labels`).
fn every_label_names(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Vec<String> {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let mut names: Vec<String> = hitechcloudmail
            .every_labels
            .iter()
            .map(|l| l.name.clone())
            .collect();
        names.sort();
        names
    })
}

#[test]
fn another_accounts_labels_kept_in_its_store_are_in_all_inboxes_from_launch() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let travel = mail::Client::create_label(&*home, "Travel").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_after(&mut app, &[work, home], |ids| {
        left_on_all_inboxes(&ids[0]);
        // What its store kept when it was last shown.
        let store = crate::store::Store::open(&ids[1]).expect("its store");
        let meta = hitechcloud_mail_core::listing::Meta {
            account: "me@home.example".to_string(),
            labels: vec![travel],
            ..Default::default()
        };
        store.save("meta", &meta).expect("its meta");
    });
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.mailbox),
        View::ALL_INBOXES
    );
    assert!(every_label_names(&hitechcloudmail, cx).contains(&"Travel".to_string()));
}

#[test]
fn an_account_left_for_another_brings_its_labels_to_all_inboxes() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    mail::Client::create_label(&*work, "Projects").expect("a label");
    mail::Client::create_label(&*home, "Travel").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    for id in [&ids[1], &ids[0]] {
        hitechcloudmail.update(cx, |hitechcloudmail, cx| {
            hitechcloudmail.go_to_row(SidebarRow::Account(id.to_string()), cx)
        });
        cx.run_until_parked();
    }
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    assert_eq!(
        every_label_names(&hitechcloudmail, cx),
        ["Projects", "Travel"]
    );
}

#[test]
fn an_account_left_before_its_labels_were_read_keeps_those_known_in_all_inboxes() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    mail::Client::create_label(&*home, "Travel").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    let go =
        |id: &str, hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
            hitechcloudmail.update(cx, |hitechcloudmail, cx| {
                hitechcloudmail.go_to_row(SidebarRow::Account(id.to_string()), cx)
            });
            cx.run_until_parked();
        };
    // Shown once: its labels listed, and handed over as it is left.
    go(&ids[1], &hitechcloudmail, cx);
    go(&ids[0], &hitechcloudmail, cx);
    // Shown again, and left with none listed (offline, its store not read for them).
    go(&ids[1], &hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        hitechcloudmail.labels.clear();
        hitechcloudmail.labels_listed = false;
    });
    go(&ids[0], &hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    assert_eq!(every_label_names(&hitechcloudmail, cx), ["Travel"]);
}

#[test]
fn a_tag_being_deleted_is_never_called_a_folder() {
    let server = server_with("me@imap.example", "f1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, &[server]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.labels = vec![mail::Label::tag("k686f6d65", "home")];
        hitechcloudmail.menu_labels = hitechcloudmail.labels.clone();
        hitechcloudmail.run_side_action(
            Menu::Label(0),
            crate::app::keyboard_menus::SideAction::Delete,
            cx,
        );
        // Listed anew without it while the sheet asks.
        hitechcloudmail.labels.clear();
        let Some(Ask::DeleteLabel(label, name)) = &hitechcloudmail.confirm else {
            panic!("it asks first");
        };
        assert_eq!(name, "home");
        assert_eq!(
            hitechcloudmail.delete_label_words(label),
            (t!("app-delete-tag-body"), t!("app-delete-tag"))
        );
    });
}

#[test]
fn deleting_a_jmap_label_does_not_name_gmail() {
    let server = server_with("me@fastmail.example", "f1");
    let label = mail::Client::create_label(&*server, "Old").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[server]);
    let body = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            hitechcloudmail.delete_label_words(&label).0
        })
    };
    // The tests' accounts are IMAP ones, whose labels are folders: this one is Google's.
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        hitechcloudmail.settings.accounts[0].servers = None
    });
    assert_eq!(
        body(&hitechcloudmail, cx),
        t!("app-delete-label-body"),
        "Gmail's"
    );
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        let entry = hitechcloudmail
            .settings
            .accounts
            .iter_mut()
            .find(|a| a.id == ids[0])
            .expect("the account shown");
        entry.jmap = Some(crate::jmap::Server {
            login: None,
            session_url: "https://api.fastmail.com/jmap/session".into(),
            username: "me@fastmail.example".into(),
        });
    });
    assert_eq!(body(&hitechcloudmail, cx), t!("app-delete-jmap-label-body"));
}

#[test]
fn an_account_left_with_its_last_label_deleted_brings_none_to_all_inboxes() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let old = mail::Client::create_label(&*home, "Old").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    let go =
        |id: &str, hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
            hitechcloudmail.update(cx, |hitechcloudmail, cx| {
                hitechcloudmail.go_to_row(SidebarRow::Account(id.to_string()), cx)
            });
            cx.run_until_parked();
        };
    go(&ids[1], &hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.delete_label(old.id.clone(), cx)
    });
    cx.run_until_parked();
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.labels.is_empty()));
    go(&ids[0], &hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    assert!(every_label_names(&hitechcloudmail, cx).is_empty());
}

/// A tag's server may look in every folder for its mail: the sidebar does not wait.
#[test]
fn a_deleted_tag_goes_at_once_and_is_back_when_the_server_refuses() {
    let work = server_with("me@work.example", "w1");
    let home = server_with("me@home.example", "h1");
    for server in [&work, &home] {
        (server.labels.lock().unwrap()).push(mail::Label::tag("k6f6c64", "Old"));
        server.add(Fake::thread("tagged", &["INBOX", "k6f6c64"], 500));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work.clone(), home.clone()]);
    for id in [&ids[1], &ids[0]] {
        hitechcloudmail.update(cx, |n, cx| n.switch_account(id.clone(), cx));
        cx.run_until_parked();
    }
    let has = |n: &HiTechCloudMail, account: &str| {
        let tagged = |m: &Mail| n.account_of(m) == account && m.labels.contains(&"k6f6c64".into());
        (
            n.labels_of(account).iter().any(|l| l.id == "k6f6c64"),
            n.mails.iter().any(tagged),
        )
    };
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    // The account shown's, and another's.
    for (server, account) in [(&work, &ids[0]), (&home, &ids[1])] {
        let offline = |on| {
            server
                .offline
                .store(on, std::sync::atomic::Ordering::SeqCst)
        };
        assert_eq!(
            hitechcloudmail.read_with(cx, |n, _| has(n, account)),
            (true, true)
        );
        offline(true);
        hitechcloudmail.update(cx, |n, cx| {
            n.delete_label_in(account.clone(), "k6f6c64".into(), cx);
            assert_eq!(has(n, account), (false, false), "before the server says");
        });
        cx.run_until_parked();
        assert_eq!(
            hitechcloudmail.read_with(cx, |n, _| has(n, account)),
            (true, true)
        );
        offline(false);
        hitechcloudmail.update(cx, |n, cx| {
            n.delete_label_in(account.clone(), "k6f6c64".into(), cx);
            assert_eq!(has(n, account), (false, false));
            assert_eq!(n.notice, Some(t!("labels-tag-deleted")));
        });
        cx.run_until_parked();
        assert!(!hitechcloudmail.read_with(cx, |n, _| has(n, account).0));
        assert!(server.labels.lock().unwrap().is_empty());
    }
}

/// So does a rename, with the labels inside it, their folds and their order.
#[test]
fn a_renamed_label_says_so_at_once_and_is_back_when_the_server_refuses() {
    let work = server_with("me@work.example", "w1");
    let home = server_with("me@home.example", "h1");
    for server in [&work, &home] {
        for name in ["Old", "Old/In", "Older"] {
            mail::Client::create_label(&**server, name).expect("a label");
        }
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work.clone(), home.clone()]);
    for id in [&ids[1], &ids[0]] {
        hitechcloudmail.update(cx, |n, cx| n.switch_account(id.clone(), cx));
        cx.run_until_parked();
    }
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    let names = |n: &HiTechCloudMail, account: &str| {
        let mut names: Vec<String> = (n.labels_of(account).iter())
            .map(|l| l.name.clone())
            .collect();
        names.sort();
        names
    };
    let (before, after) = (["Old", "Old/In", "Older"], ["New", "New/In", "Older"]);
    for (server, account) in [(&work, &ids[0]), (&home, &ids[1])] {
        let offline = |on| {
            server
                .offline
                .store(on, std::sync::atomic::Ordering::SeqCst)
        };
        let fold = |name: &str| format!("fold:labels:{account}:{name}");
        let id = hitechcloudmail.update(cx, |n, _| {
            n.settings.collapsed = vec![fold("Old")];
            let old = n.labels_of(account).iter().find(|l| l.name == "Old");
            let id = old.expect("a label").id.clone();
            n.settings.set_label_color(account, &id, Some("#ff0000"));
            id
        });
        let rename = |n: &mut HiTechCloudMail, cx: &mut gpui::Context<HiTechCloudMail>| {
            let labels = vec![(account.clone(), id.clone())];
            n.edit_label(labels, "Old".into(), "New".into(), None, false, cx);
            assert_eq!(names(n, account), after, "before the server says");
            assert_eq!(n.settings.collapsed, [fold("New")]);
        };
        offline(true);
        hitechcloudmail.update(cx, rename);
        cx.run_until_parked();
        hitechcloudmail.read_with(cx, |n, _| {
            assert_eq!(names(n, account), before);
            assert_eq!(n.settings.collapsed, [fold("Old")]);
        });
        offline(false);
        hitechcloudmail.update(cx, rename);
        cx.run_until_parked();
        hitechcloudmail.read_with(cx, |n, _| {
            // The test server leaves the label inside where it was.
            assert_eq!(names(n, account)[0], "New");
            assert_eq!(n.settings.collapsed, [fold("New")]);
            let new = n.labels_of(account).iter().find(|l| l.name == "New");
            let new = &new.expect("the label").id;
            assert_eq!(n.settings.label_color(account, new), Some("#ff0000"));
        });
    }
}

/// A tag's id is its keyword, so a rename gives it another: its row stays as it is, and so do
/// its count and the conversations that have it.
#[test]
fn a_renamed_tag_stays_on_its_mail_and_does_not_come_in_anew() {
    let server = server_with("me@work.example", "w1");
    (server.labels.lock().unwrap()).push(mail::Label::tag("k6f6c64", "Old"));
    server.add(Fake::thread("tagged", &["INBOX", "k6f6c64"], 500));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[server.clone()]);
    hitechcloudmail.update(cx, |n, cx| {
        n.counts.insert("k6f6c64".into(), (1, 1));
        cx.notify();
    });
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| {
        let labels = vec![(ids[0].clone(), "k6f6c64".into())];
        n.edit_label(labels, "Old".into(), "New".into(), None, false, cx);
    });
    // As the server has it once it is done.
    *server.labels.lock().unwrap() = vec![mail::Label::tag("k6e6577", "New")];
    // Each time the window is told of a change, as it is then.
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let _watching = cx.update(|_, cx| {
        let seen = seen.clone();
        cx.observe(&hitechcloudmail, move |n, cx| {
            let n = n.read(cx);
            let label = &n.labels[0];
            let on = n.mails.iter().any(|m| n.labels_on(m).next().is_some());
            let count = n.counts.get(&label.id).copied();
            (seen.borrow_mut()).push((label.id.clone(), label.name.clone(), on, count));
        })
    });
    cx.run_until_parked();
    let seen = seen.borrow();
    assert!(seen.iter().any(|(id, ..)| id == "k6e6577"), "{seen:?}");
    for (_, name, on, count) in seen.iter() {
        assert_eq!((name.as_str(), on, count), ("New", &true, &Some((1, 1))));
    }
    hitechcloudmail.read_with(cx, |n, _| assert_eq!(n.label_arriving("k6e6577"), None));
}

#[test]
fn renaming_a_tag_under_all_inboxes_keeps_same_named_folder_and_other_account_untouched() {
    let work = server_with("me@work.example", "w1");
    work.labels
        .lock()
        .unwrap()
        .push(mail::Label::tag("k6f6c64", "Old"));
    work.add(Fake::thread("work_tagged", &["INBOX", "k6f6c64"], 600));

    let home = server_with("me@home.example", "h1");
    home.labels.lock().unwrap().extend([
        mail::Label::new("f_old", "Old"),
        mail::Label::new("f_old_sub", "Old/Sub"),
        mail::Label::tag("k6f6c64", "Old"),
    ]);
    home.add(Fake::thread("home_tagged", &["INBOX", "k6f6c64"], 500));

    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work.clone(), home.clone()]);
    for id in [&ids[1], &ids[0]] {
        hitechcloudmail.update(cx, |n, cx| n.switch_account(id.clone(), cx));
        cx.run_until_parked();
    }
    hitechcloudmail.update(cx, |n, cx| {
        n.select_mailbox(View::ALL_INBOXES, cx);
        let counts = n.account_counts.entry(ids[1].clone()).or_default();
        counts.insert("f_old".into(), (3, 1));
        counts.insert("k6f6c64".into(), (2, 2));
    });
    cx.run_until_parked();

    // Seed a cached mailbox containing a home_tagged row to verify cache remapping too.
    hitechcloudmail.update(cx, |n, _| {
        if let Some(home_row) = n
            .mails
            .iter()
            .find(|m| m.id.as_deref() == Some("home_tagged"))
            .cloned()
        {
            n.cache.insert(View::every(View::Starred), vec![home_row]);
        }
    });

    // Offline refusal rolls the tag back without touching the same-named folder.
    home.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    hitechcloudmail.update(cx, |n, cx| {
        let labels = vec![(ids[1].clone(), "k6f6c64".into())];
        n.edit_label(labels, "Old".into(), "New".into(), None, false, cx);
        // Optimistically only the tag renamed; the folder "Old" and "Old/Sub" stayed intact.
        let home_labels = n.labels_of(&ids[1]);
        assert!(
            home_labels
                .iter()
                .any(|l| l.id == "f_old" && l.name == "Old")
        );
        assert!(
            home_labels
                .iter()
                .any(|l| l.id == "f_old_sub" && l.name == "Old/Sub")
        );
        assert!(
            home_labels
                .iter()
                .any(|l| l.id == "k6f6c64" && l.name == "New")
        );
    });
    cx.run_until_parked();
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(
            n.labels_of(&ids[1])
                .iter()
                .any(|l| l.id == "k6f6c64" && l.name == "Old"),
            "refused tag rename rolled back"
        );
    });

    // Online rename succeeds: remaps home's tag count + listed/cached rows, leaves home's
    // folder "Old" and work's tag "k6f6c64" untouched.
    home.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    hitechcloudmail.update(cx, |n, cx| {
        let labels = vec![(ids[1].clone(), "k6f6c64".into())];
        n.edit_label(labels, "Old".into(), "New".into(), None, false, cx);
    });
    *home.labels.lock().unwrap() = vec![
        mail::Label::new("f_old", "Old"),
        mail::Label::new("f_old_sub", "Old/Sub"),
        mail::Label::tag("k6e6577", "New"),
    ];
    cx.run_until_parked();

    hitechcloudmail.read_with(cx, |n, _| {
        let counts = n.account_counts.get(&ids[1]).expect("home counts");
        assert_eq!(counts.get("f_old"), Some(&(3, 1)), "folder count untouched");
        assert_eq!(counts.get("k6e6577"), Some(&(2, 2)), "tag count moved");
        assert_eq!(counts.get("k6f6c64"), None);

        let home_row = n
            .mails
            .iter()
            .find(|m| m.id.as_deref() == Some("home_tagged"))
            .expect("home_tagged");
        assert!(home_row.labels.contains(&"k6e6577".to_string()));
        assert!(!home_row.labels.contains(&"k6f6c64".to_string()));

        let cached_home = n
            .cache
            .get(&View::every(View::Starred))
            .expect("cached starred");
        assert!(cached_home[0].labels.contains(&"k6e6577".to_string()));

        let work_row = n
            .mails
            .iter()
            .find(|m| m.id.as_deref() == Some("work_tagged"))
            .expect("work_tagged");
        assert!(
            work_row.labels.contains(&"k6f6c64".to_string()),
            "other account's same-id tag untouched"
        );
    });
}

#[test]
fn deleting_a_muted_label_unmutes_it() {
    let work = server_with("me@work.example", "w1");
    let old = mail::Client::create_label(&*work, "Old").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, &[work]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let account = hitechcloudmail.account_id.clone();
        hitechcloudmail.settings.mute_label(&account, &old.id, true);
        hitechcloudmail.delete_label(old.id.clone(), cx);
    });
    cx.run_until_parked();
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        assert!(hitechcloudmail.settings.muted_labels.is_empty())
    });
}

#[test]
fn a_label_made_in_another_account_stays_in_all_inboxes_when_it_lists_again() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home.clone()]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    // Made for one of its threads, from All inboxes: its store has not listed it.
    let made = mail::Client::create_label(&*home, "Receipts").expect("a label");
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        hitechcloudmail.learn_label(&ids[1], made)
    });
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.refresh(cx));
    cx.run_until_parked();
    assert_eq!(every_label_names(&hitechcloudmail, cx), ["Receipts"]);
}

/// The accounts saved on disk, by id.
fn saved_accounts() -> Vec<String> {
    crate::settings::flush();
    crate::settings::load()
        .accounts
        .into_iter()
        .map(|account| account.id)
        .collect()
}

pub(super) fn notice(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Option<SharedString> {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.notice.clone())
}

#[test]
fn signing_out_shows_the_other_account() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    // Settings › Accounts › Sign out, for the account shown.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.sign_out(cx));
    cx.run_until_parked();
    assert_eq!(
        shown(&hitechcloudmail, cx),
        (ids[1].clone(), vec!["h1".to_string()])
    );
    // Still said once the other account's list is in.
    assert_eq!(
        notice(&hitechcloudmail, cx),
        Some(t!("accounts-signed-out-other"))
    );
    assert_eq!(saved_accounts(), [ids[1].clone()]);
}

#[test]
fn signing_out_deletes_the_accounts_notes_and_keeps_the_others() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    crate::notes::load();
    crate::notes::set(&ids[0], "w1", "Goes", "");
    crate::notes::set(&ids[1], "h1", "Stays", "");
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.sign_out(cx));
    cx.run_until_parked();
    // On a thread of its own, with the rest of what is kept of the account.
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while crate::notes::get(&ids[0], "w1").is_some() {
        assert!(std::time::Instant::now() < until, "its note is still here");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(crate::notes::get(&ids[1], "h1").unwrap().text, "Stays");
}

#[test]
fn signing_out_of_the_last_account_leaves_nothing_of_its_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) =
        launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.sign_out(cx));
    cx.run_until_parked();
    let signed_out = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        matches!(hitechcloudmail.status, Status::SignedOut)
    });
    assert!(signed_out);
    assert!(rows(&hitechcloudmail, cx).is_empty());
    assert_eq!(
        notice(&hitechcloudmail, cx),
        Some(t!("accounts-signed-out"))
    );
    assert!(saved_accounts().is_empty());
}

#[test]
fn an_expired_sign_in_keeps_the_mail_kept_on_this_computer() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) =
        launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    hitechcloud_mail_core::store::Store::open(&ids[0])
        .unwrap()
        .save("kept-mark", &7u32)
        .unwrap();
    // Google ended the sign-in (Sign out on another device revoked it, say).
    let expired = anyhow::Error::new(mail::SignedOut {
        account: ids[0].clone(),
    });
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.fail(expired, cx));
    cx.run_until_parked();
    let signed_out = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        matches!(hitechcloudmail.status, Status::SignedOut)
    });
    assert!(signed_out);
    // Long enough for a wipe off the main thread, as it was done before.
    std::thread::sleep(std::time::Duration::from_millis(500));
    let kept = hitechcloud_mail_core::store::Store::open(&ids[0])
        .unwrap()
        .load::<u32>("kept-mark");
    assert_eq!(kept, Some(7), "signing in again finds the kept mail");
    assert_eq!(saved_accounts(), ids);
}

/// The sign-in of the account shown ended, as its server says.
pub(super) fn expire_shown(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) {
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        // Nor does what is saved sign it in again.
        sign_ins().retain(|(id, _)| *id != account);
        n.fail(anyhow::Error::new(mail::SignedOut { account }), cx);
    });
    cx.run_until_parked();
    assert!(hitechcloudmail.read_with(cx, |n, _| n.status == Status::SignedOut));
}

#[test]
fn an_expired_sign_in_says_that_what_was_being_written_will_be_in_drafts() {
    let expired = t!("app-google-expired");
    let later = t!("sending-why-drafts-later", why = expired.clone());
    for (written, said) in [(true, later), (false, expired)] {
        let mut app = gpui::TestAppContext::single();
        let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
        if written {
            write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        }
        expire_shown(&hitechcloudmail, cx);
        hitechcloudmail.read_with(cx, |n, _| {
            assert!(n.compose.is_none());
            assert_eq!(n.notice, Some(said));
        });
    }
}

#[test]
fn opening_scheduled_puts_away_the_notice_that_offers_to() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    hitechcloudmail.update(cx, |n, cx| {
        n.notice_action = Some(("Scheduled.".into(), NoticeAction::ViewScheduled));
        n.notice = Some("Scheduled.".into());
        n.select_mailbox(View::Scheduled, cx);
        assert_eq!(n.notice, None);
    });
}

#[test]
fn a_snooze_says_when_as_a_sentence_does() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    hitechcloudmail.update(cx, |n, cx| {
        let until = super::composer::now_local() + chrono::Duration::days(1);
        let choice = SnoozeChoice {
            icon: "clock",
            label: "Tomorrow".into(),
            hint: "Tomorrow, as the menu says it".into(),
            until_ms: until.timestamp_millis(),
            no_reply: false,
        };
        n.snooze(choice, cx);
        let when = crate::when::soon(until, super::composer::now_local());
        assert!(when.starts_with("tomorrow at "), "{when}");
        let said = t!("actions-snoozed-until", when = when);
        assert_eq!(n.undo_said, Some(said));
    });
}

#[test]
fn all_inboxes_opens_from_an_account_that_needs_signing_in_again() {
    // Left on its own Inbox or on All inboxes, with its sign-in ended or failed.
    for (on_all, failed) in [(false, false), (true, false), (false, true)] {
        let (work, home) = (
            server_with("me@work.example", "w1"),
            server_with("me@home.example", "h1"),
        );
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, hitechcloudmail, cx) = launched_after(&mut app, &[work, home], |ids| {
            if on_all {
                left_on_all_inboxes(&ids[0]);
            }
        });
        expire_shown(&hitechcloudmail, cx);
        hitechcloudmail.update(cx, |n, cx| {
            if failed {
                n.status = Status::Failed("no".into());
            }
            n.go_to_row(crate::keyboard::Row::AllInboxes, cx);
        });
        cx.run_until_parked();
        let (mailbox, ready) =
            hitechcloudmail.read_with(cx, |n, _| (n.mailbox, n.status == Status::Ready));
        assert_eq!(mailbox, View::ALL_INBOXES);
        assert!(ready);
        // Over the connected account, with its mail; the other keeps its place in the list.
        assert_eq!(
            shown(&hitechcloudmail, cx),
            (ids[1].clone(), vec!["h1".to_string()])
        );
        assert_eq!(saved_accounts(), ids);
    }
}

#[test]
fn all_inboxes_with_no_account_connected_stays_on_signing_in() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    expire_shown(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| {
        n.others.clear();
        n.select_mailbox(View::ALL_INBOXES, cx);
    });
    cx.run_until_parked();
    let (account, signed_out) = hitechcloudmail.read_with(cx, |n, _| {
        (n.account_id.clone(), n.status == Status::SignedOut)
    });
    assert_eq!(account, ids[0]);
    assert!(signed_out);
}

#[test]
fn removing_another_account_keeps_the_one_shown() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    // Settings › Accounts › Remove, for the account not shown.
    let home_id = ids[1].clone();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.remove_account(home_id, cx)
    });
    cx.run_until_parked();
    assert_eq!(
        shown(&hitechcloudmail, cx),
        (ids[0].clone(), vec!["w1".to_string()])
    );
    assert_eq!(
        notice(&hitechcloudmail, cx),
        Some(t!("accounts-removed", email = "me@home.example"))
    );
    assert_eq!(saved_accounts(), [ids[0].clone()]);
}

/// Three accounts in All inboxes, `w1`, `h1` to `h3` and `c1`: the second's threads first.
fn three_in_all_inboxes(
    app: &mut gpui::TestAppContext,
) -> (
    OneApp,
    Vec<String>,
    Entity<HiTechCloudMail>,
    &mut gpui::VisualTestContext,
) {
    let home = server_with("me@home.example", "h1");
    home.add(Fake::thread("h2", &["INBOX"], 3_000));
    home.add(Fake::thread("h3", &["INBOX"], 4_000));
    let servers = [
        server_with("me@work.example", "w1"),
        home,
        server_with("me@club.example", "c1"),
    ];
    launched_after(app, &servers, |ids| left_on_all_inboxes(&ids[0]))
}

/// The list's rows, by thread id.
fn sorted_rows(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Vec<String> {
    let mut listed = rows(hitechcloudmail, cx);
    listed.sort();
    listed
}

#[test]
fn an_account_that_goes_leaves_all_inboxes_at_once_and_for_good() {
    // Settings › Accounts › Sign out, then its switch, for an account not shown.
    for off in [false, true] {
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, hitechcloudmail, cx) = three_in_all_inboxes(&mut app);
        // Its newest thread done; the next one open, and in a window of its own.
        open_the_top(cx);
        cx.simulate_keystrokes("e");
        cx.run_until_parked();
        assert_eq!(sorted_rows(&hitechcloudmail, cx), ["c1", "h1", "h2", "w1"]);
        cx.simulate_keystrokes("o");
        cx.run_until_parked();
        let window = hitechcloudmail
            .read_with(cx, |n, _| n.message_windows.last().copied())
            .expect("the thread opens in a window of its own");
        let gone = ids[1].clone();
        // Whether a later list had any of its mail, cleared rows included.
        let back = std::rc::Rc::new(std::cell::Cell::new(false));
        let _watch = cx.update(|_, cx| {
            let (back, gone) = (back.clone(), gone.clone());
            cx.observe(&hitechcloudmail, move |hitechcloudmail, cx| {
                let n = hitechcloudmail.read(cx);
                if n.mails.iter().any(|mail| n.account_of(mail) == gone) {
                    back.set(true);
                }
            })
        });
        // Its server is being asked: that answer comes after it has gone.
        hitechcloudmail.update(cx, |n, cx| {
            n.refresh(cx);
            if off {
                n.turn_account_off(gone, cx);
            } else {
                n.remove_account(gone, cx);
            }
        });
        assert_eq!(
            sorted_rows(&hitechcloudmail, cx),
            ["c1", "w1"],
            "off: {off}"
        );
        let (waits, undoes) =
            hitechcloudmail.read_with(cx, |n, _| (n.reader_waits(), n.can_undo()));
        assert!(waits, "no other conversation opens in its place");
        assert!(!undoes, "Undo brings none of it back");
        cx.run_until_parked();
        assert_eq!(
            sorted_rows(&hitechcloudmail, cx),
            ["c1", "w1"],
            "off: {off}"
        );
        assert!(!back.get(), "a late answer brings none of it back");
        assert!(window.read_with(cx, |_, _| ()).is_err());
    }
}

#[test]
fn all_inboxes_left_before_an_account_goes_comes_back_without_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = three_in_all_inboxes(&mut app);
    hitechcloudmail.update(cx, |n, cx| n.switch_account(ids[2].clone(), cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| n.remove_account(ids[1].clone(), cx));
    cx.run_until_parked();
    // As it was left, before any server answers.
    hitechcloudmail.update(cx, |n, cx| n.switch_account(ids[0].clone(), cx));
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.mailbox),
        View::ALL_INBOXES
    );
    assert_eq!(sorted_rows(&hitechcloudmail, cx), ["c1", "w1"]);
}

#[test]
fn an_account_that_goes_leaves_another_accounts_snoozed() {
    use hitechcloud_mail_core::snooze::{LIST, Snooze};
    // Signed out, then turned off.
    for off in [false, true] {
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, hitechcloudmail, cx) = three_in_all_inboxes(&mut app);
        // One of the second account's, snoozed there, and one of the third's.
        let until = chrono::Utc::now().timestamp_millis() + 86_400_000;
        for (id, thread) in [(&ids[1], "h9"), (&ids[2], "c9")] {
            let store = hitechcloudmail.read_with(cx, |n, _| n.store_of(id));
            let row =
                hitechcloud_mail_core::listing::Row::from_summary(Fake::thread(thread, &[], 1_000));
            let snoozed = vec![Snooze::new(&row, until, false)];
            store
                .expect("its store")
                .save(LIST, &snoozed)
                .expect("snoozed");
            hitechcloudmail.update(cx, |n, cx| n.reread_snoozed_of(id.clone(), cx));
        }
        cx.run_until_parked();
        // The first account's own Snoozed lists every account's.
        hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Snoozed, cx));
        cx.run_until_parked();
        assert_eq!(sorted_rows(&hitechcloudmail, cx), ["c9", "h9"]);
        hitechcloudmail.update(cx, |n, cx| {
            if off {
                n.turn_account_off(ids[1].clone(), cx);
            } else {
                n.remove_account(ids[1].clone(), cx);
            }
        });
        assert_eq!(sorted_rows(&hitechcloudmail, cx), ["c9"], "off: {off}");
        // Nor does it come back with a check, or from what was kept.
        for view in [View::Snoozed, View::Inbox, View::Snoozed] {
            hitechcloudmail.update(cx, |n, cx| n.select_mailbox(view, cx));
            cx.run_until_parked();
        }
        assert_eq!(sorted_rows(&hitechcloudmail, cx), ["c9"], "off: {off}");
        if off {
            hitechcloudmail.update(cx, |n, cx| n.turn_account_on(ids[1].clone(), cx));
            cx.run_until_parked();
            assert_eq!(sorted_rows(&hitechcloudmail, cx), ["c9", "h9"], "on again");
        }
    }
}

/// Another language or another day says a row's time again: in Snoozed when it comes back,
/// not when it came in.
#[test]
fn snoozed_rows_keep_saying_when_they_come_back() {
    use hitechcloud_mail_core::snooze::{LIST, Snooze};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = three_in_all_inboxes(&mut app);
    let until = chrono::Utc::now().timestamp_millis() + 2 * 86_400_000;
    let store = hitechcloudmail.read_with(cx, |n, _| n.store_of(&ids[1]));
    let row = hitechcloud_mail_core::listing::Row::from_summary(Fake::thread("h9", &[], 1_000));
    let snoozed = vec![Snooze::new(&row, until, false)];
    store.expect("its store").save(LIST, &snoozed).unwrap();
    hitechcloudmail.update(cx, |n, cx| n.reread_snoozed_of(ids[1].clone(), cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Snoozed, cx));
    cx.run_until_parked();
    assert_eq!(sorted_rows(&hitechcloudmail, cx), ["h9"]);
    hitechcloudmail.update(cx, |n, _| {
        let back = threads::snooze_time(until);
        assert_eq!(n.mails[0].time, back);
        n.relabel_times();
        assert_eq!(n.mails[0].time, back);
        for mail in n.cache.get(&View::Snoozed).into_iter().flatten() {
            assert_eq!(mail.time, back);
        }
    });
}

#[test]
fn an_account_signed_out_leaves_what_another_store_keeps() {
    use hitechcloud_mail_core::listing::{Row, record};
    let store = crate::store::Store::temp();
    let row = |id: &str, account: Option<&str>| {
        let mut row = Row::from_summary(Fake::thread(id, &[], 1_000));
        row.account = account.map(Into::into);
        row
    };
    let rows = [
        row("own", None),
        row("h9", Some("gone")),
        row("c9", Some("left")),
    ];
    store.save(&record(View::Snoozed, None), &rows).unwrap();
    for account in ["gone", "left"] {
        let item = Scheduled {
            draft_id: account.into(),
            at_ms: 1,
            subject: "Later".into(),
            account: Some(account.into()),
        };
        scheduled::add(&store, item).unwrap();
    }
    store.save(crate::mail_views::KEPT_LOOK, &1).unwrap();
    accounts::forget_mail_in(&store, "gone").unwrap();
    let kept: Vec<Row> = store.load(&record(View::Snoozed, None)).unwrap();
    let kept: Vec<_> = kept.iter().filter_map(|row| row.id.as_deref()).collect();
    assert_eq!(kept, ["own", "c9"]);
    let later = scheduled::list(&store);
    let later: Vec<_> = later.iter().map(|item| item.draft_id.as_str()).collect();
    assert_eq!(later, ["left"]);
    // Never listed, it still has no record: it loads when it is first opened.
    let reminders: Option<Vec<Row>> = store.load(&record(View::Reminders, None));
    assert!(reminders.is_none());
    let look: Option<u8> = store.load(crate::mail_views::KEPT_LOOK);
    assert!(look.is_none());
}

/// The accounts saved as turned off, by id.
fn saved_off() -> Vec<String> {
    crate::settings::flush();
    crate::settings::load().off_accounts.into_iter().collect()
}

#[test]
fn an_account_turned_off_leaves_the_window_and_comes_back_when_on() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    // Settings › Accounts › its switch, for the account shown: the other one takes its place.
    let work_id = ids[0].clone();
    hitechcloudmail.update(cx, |n, cx| n.turn_account_off(work_id.clone(), cx));
    cx.run_until_parked();
    let (shown, connected) = hitechcloudmail.read_with(cx, |n, _| {
        (n.account_id.clone(), n.others.contains_key(&work_id))
    });
    assert_eq!(shown, ids[1]);
    assert!(!connected);
    assert_eq!(
        notice(&hitechcloudmail, cx),
        Some(t!("accounts-turned-off", email = "me@work.example"))
    );
    // Still listed, with its sign-in: only off.
    assert_eq!(saved_accounts(), ids);
    assert_eq!(saved_off(), std::slice::from_ref(&work_id));
    // The last account on stays on.
    let home_id = ids[1].clone();
    hitechcloudmail.update(cx, |n, cx| n.turn_account_off(home_id, cx));
    cx.run_until_parked();
    assert_eq!(saved_off(), std::slice::from_ref(&work_id));
    // On again, it is connected, as at launch.
    hitechcloudmail.update(cx, |n, cx| n.turn_account_on(work_id.clone(), cx));
    cx.run_until_parked();
    assert!(saved_off().is_empty());
    assert!(hitechcloudmail.read_with(cx, |n, _| n.others.contains_key(&work_id)));
}

#[test]
fn an_account_not_shown_turned_off_in_all_inboxes_leaves_the_one_shown() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) =
        launched_after(&mut app, &[work, home], |ids| left_on_all_inboxes(&ids[0]));
    let home_id = ids[1].clone();
    hitechcloudmail.update(cx, |n, cx| n.turn_account_off(home_id.clone(), cx));
    cx.run_until_parked();
    // With one account on, there is no All inboxes: its inbox instead.
    let (shown, mailbox, every, connected) = hitechcloudmail.read_with(cx, |n, _| {
        (
            n.account_id.clone(),
            n.mailbox,
            n.every_mode(),
            n.others.contains_key(&home_id),
        )
    });
    assert_eq!(shown, ids[0]);
    assert_eq!(mailbox, View::Inbox);
    assert!(!every && !connected);
    assert_eq!(saved_off(), [home_id]);
}

#[test]
fn signing_out_of_the_last_account_on_turns_another_on_and_shows_it() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    let home_id = ids[1].clone();
    hitechcloudmail.update(cx, |n, cx| n.turn_account_off(home_id, cx));
    cx.run_until_parked();
    // Settings › Accounts › Sign out, for the one account on: not Welcome, the other one.
    hitechcloudmail.update(cx, |n, cx| n.sign_out(cx));
    cx.run_until_parked();
    let (shown, signed_out) = hitechcloudmail.read_with(cx, |n, _| {
        (n.account_id.clone(), matches!(n.status, Status::SignedOut))
    });
    assert_eq!(shown, ids[1]);
    assert!(!signed_out);
    assert_eq!(
        notice(&hitechcloudmail, cx),
        Some(t!("accounts-signed-out-other"))
    );
    assert_eq!(saved_accounts(), [ids[1].clone()]);
    assert!(saved_off().is_empty());
}

#[test]
fn an_account_with_a_message_on_its_way_is_not_turned_off() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    let home_id = ids[1].clone();
    // A message of the account not shown, on its way.
    let client = Fake::new("me@home.example") as Arc<mail::Client>;
    let mail = QueuedMail {
        draft_id: None,
        outgoing: mail::Outgoing::default(),
    };
    let job = Job::new(home_id.clone(), 1, client, None, mail).unwrap();
    hitechcloudmail.update(cx, |n, cx| {
        n.sends.push(job);
        n.turn_account_off(home_id.clone(), cx);
    });
    assert_eq!(
        notice(&hitechcloudmail, cx),
        Some(t!("accounts-still-sending-off"))
    );
    assert!(saved_off().is_empty());
    // Once it is sent.
    hitechcloudmail.update(cx, |n, cx| {
        n.sends.clear();
        n.turn_account_off(home_id.clone(), cx);
    });
    assert_eq!(saved_off(), [home_id]);
}

#[test]
fn an_account_whose_message_is_on_its_way_signs_out_once_it_is_sent() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work.clone(), home]);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.sign_out(cx));
    cx.run_until_parked();
    assert_eq!(
        notice(&hitechcloudmail, cx),
        Some(t!("accounts-still-sending"))
    );
    assert_eq!(saved_accounts(), ids);
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(sent(&work), mira());
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.sign_out(cx));
    cx.run_until_parked();
    assert_eq!(saved_accounts(), [ids[1].clone()]);
}

/// An account's server whose inbox has a conversation of three messages, `t` (a, b and c,
/// c newest), and a conversation of one, `solo` (its message `s`), older than them: all from
/// the last minute, inside the window of mail kept on this computer.
fn conversation() -> Arc<Fake> {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add_message("solo", "s", &["INBOX"], now - 40_000);
    fake.add_message("t", "a", &["INBOX"], now - 30_000);
    fake.add_message("t", "b", &["INBOX"], now - 20_000);
    fake.add_message("t", "c", &["INBOX"], now - 10_000);
    fake
}

/// Settings › Appearance › Group messages into conversations, turned `on` or off.
fn group_conversations(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
    on: bool,
) {
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.set_conversations(on, cx)
    });
    cx.run_until_parked();
}

#[test]
fn by_default_a_conversation_is_one_row() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, &[fake]);
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.settings.conversations
    }));
    assert_eq!(rows(&hitechcloudmail, cx), ["t", "solo"]);
    let count = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.mails[0].thread.clone()
    });
    assert_eq!(count.as_deref(), Some("3"), "the message count pill");
}

#[test]
fn with_conversations_off_each_message_is_a_row_of_its_own() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group_conversations(&hitechcloudmail, cx, false);
    let (c, b, a, s) = (
        mail::message_row_id("t", "c"),
        mail::message_row_id("t", "b"),
        mail::message_row_id("t", "a"),
        mail::message_row_id("solo", "s"),
    );
    assert_eq!(rows(&hitechcloudmail, cx), [c.as_str(), &b, &a, &s]);
    let (pill, sender) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        (
            hitechcloudmail.mails[0].thread.clone(),
            hitechcloudmail.mails[0].sender.clone(),
        )
    });
    assert_eq!(pill, None, "no message count pill");
    assert_eq!(sender, "Sender c", "the message's own sender");

    // Opening one shows that message alone, none of its conversation's before it.
    open_the_top(cx);
    let (loaded, earlier, key) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let mail = &hitechcloudmail.mails[hitechcloudmail.selected];
        (mail.loaded, mail.earlier.len(), mail.header.key.clone())
    });
    assert!(loaded);
    assert_eq!(earlier, 0);
    assert_eq!(key, "c");

    // Archiving it changes that message alone, here and on the server.
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), [b.as_str(), &a, &s]);
    assert_eq!(asked_of(&fake, &c), ["Archive"]);
    assert!(
        asked_of(&fake, "t").is_empty(),
        "the conversation is not touched"
    );
    let inbox: Vec<bool> = fake
        .messages_of("t")
        .iter()
        .map(|m| m.labels.iter().any(|l| l == "INBOX"))
        .collect();
    assert_eq!(inbox, [true, true, false]);

    // Back on: the conversation, one row again, and no kept list of messages.
    group_conversations(&hitechcloudmail, cx, true);
    assert_eq!(rows(&hitechcloudmail, cx), ["t", "solo"]);
    let kept = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let db = hitechcloudmail
            .db_of(&hitechcloudmail.account_id)
            .expect("the kept mail");
        db.page_of(View::Inbox, None, None, 50, true)
            .expect("read")
            .rows
            .len()
    });
    assert_eq!(kept, 0, "the lists of messages are dropped");
}

#[test]
fn with_conversations_off_a_message_snoozes_and_wakes_with_its_conversation() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group_conversations(&hitechcloudmail, cx, false);
    let ids: Vec<String> = ["c", "b", "a"]
        .iter()
        .map(|m| mail::message_row_id("t", m))
        .collect();
    let solo = mail::message_row_id("solo", "s");
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = hitechcloudmail
        .read_with(cx, |hitechcloudmail, _| hitechcloudmail.snooze_window)
        .expect("the snooze menu opens");
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    // The whole conversation leaves the inbox, here and on the server, as one snooze.
    assert_eq!(rows(&hitechcloudmail, cx), [solo.as_str()]);
    let snoozed: Vec<String> = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail
            .snoozed
            .iter()
            .map(|s| s.thread_id.clone())
            .collect()
    });
    assert_eq!(snoozed, ["t"]);
    for id in &ids {
        assert_eq!(asked_of(&fake, id), ["Archive"], "{id}");
    }
    assert!(
        fake.messages_of("t")
            .iter()
            .all(|m| !m.labels.iter().any(|l| l == "INBOX"))
    );
    // Snoozed lists the conversation, once.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::Snoozed, cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t"]);
    // Its time comes: the conversation is back in the inbox, each of its messages a row.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::Inbox, cx)
    });
    cx.run_until_parked();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.snoozed[0].until_ms = 0;
        hitechcloudmail.wake_due(cx);
    });
    cx.run_until_parked();
    // The server's change feed says what the wake changed, at the next check.
    downloaded(&hitechcloudmail, cx);
    fake.changes.lock().unwrap().threads = vec!["t".to_string()];
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.refresh(cx));
    cx.run_until_parked();
    assert!(
        fake.messages_of("t")
            .iter()
            .all(|m| m.labels.iter().any(|l| l == "INBOX"))
    );
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.snoozed.is_empty()));
    let listed: Vec<String> = rows(&hitechcloudmail, cx)
        .into_iter()
        .map(|id| id.trim_end_matches('*').to_string())
        .collect();
    assert_eq!(listed, [ids[0].as_str(), &ids[1], &ids[2], &solo]);
}

/// The row open in the reading pane, if any.
fn opened(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Option<String> {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.opened.as_ref()?;
        hitechcloudmail
            .mails
            .get(hitechcloudmail.selected)?
            .id
            .clone()
    })
}

#[test]
fn a_notification_opens_what_it_is_about_in_either_kind_of_list() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[fake]);
    let account = ids[0].clone();
    // The change feed tells of conversations: in a list of messages, its newest one opens.
    group_conversations(&hitechcloudmail, cx, false);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.open_thread(format!("acct:{account}:t"), cx)
    });
    cx.run_until_parked();
    assert_eq!(
        opened(&hitechcloudmail, cx),
        Some(mail::message_row_id("t", "c"))
    );
    // A message's, in a list of conversations: its conversation opens.
    group_conversations(&hitechcloudmail, cx, true);
    let older = mail::message_row_id("t", "a");
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.open_thread(format!("acct:{account}:{older}"), cx)
    });
    cx.run_until_parked();
    assert_eq!(opened(&hitechcloudmail, cx).as_deref(), Some("t"));
    // And as always, a conversation's in a list of conversations.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.open_thread(format!("acct:{account}:solo"), cx)
    });
    cx.run_until_parked();
    assert_eq!(opened(&hitechcloudmail, cx).as_deref(), Some("solo"));
}

#[test]
fn with_conversations_off_a_kept_inbox_follows_the_change_feed_instead_of_listing_again() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group_conversations(&hitechcloudmail, cx, false);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.refresh(cx));
    cx.run_until_parked();
    let listed = rows(&hitechcloudmail, cx);
    // A message the feed has not told of yet: checks that read the kept mail do not see it,
    // however many there are.
    let now = chrono::Utc::now().timestamp_millis();
    fake.add_message("t", "d", &["INBOX"], now);
    for _ in 0..3 {
        hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.refresh(cx));
        cx.run_until_parked();
    }
    assert_eq!(
        rows(&hitechcloudmail, cx),
        listed,
        "not listed again from the server"
    );
    // Told of, its conversation's messages are read again, and the new one is listed.
    downloaded(&hitechcloudmail, cx);
    fake.changes.lock().unwrap().threads = vec!["t".to_string()];
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.refresh(cx));
    cx.run_until_parked();
    let d = mail::message_row_id("t", "d");
    assert!(
        rows(&hitechcloudmail, cx).contains(&d),
        "{:?}",
        rows(&hitechcloudmail, cx)
    );
}

#[test]
fn checks_asked_for_while_one_is_on_its_way_make_one_more_after_it() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group_conversations(&hitechcloudmail, cx, false);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.refresh(cx);
        // The feed, a timer and the window coming to the front, while it is on its way.
        for _ in 0..3 {
            hitechcloudmail.refresh(cx);
        }
        assert!(hitechcloudmail.fetching() && hitechcloudmail.sync_owed);
    });
    cx.run_until_parked();
    let (fetching, owed) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        (hitechcloudmail.fetching(), hitechcloudmail.sync_owed)
    });
    assert!(!fetching && !owed, "one more ran, and none is owed");
}

/// Picks the rows of these threads, as a click with ⌘ on each would.
fn pick(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext, ids: &[&str]) {
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        hitechcloudmail.picked = hitechcloudmail
            .mails
            .iter()
            .enumerate()
            .filter(|(_, m)| m.id.as_deref().is_some_and(|id| ids.contains(&id)))
            .map(|(row, _)| row)
            .collect();
    });
}

/// The action queue's pill, as it would show.
pub(super) fn queue_pill(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Option<queue::Pill> {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.queue_pill())
}

/// The action made last.
pub(super) fn last_job(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> u64 {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let rows = hitechcloudmail.queue_rows();
        rows.now
            .iter()
            .chain(&rows.done)
            .find_map(|row| match row.press {
                Some(queue::Press::Cancel(job) | queue::Press::Retry(job)) => Some(job),
                _ => None,
            })
            .expect("an action in the queue")
    })
}

#[test]
fn a_bulk_action_runs_as_one_action_and_finishes_with_undo_offered() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&hitechcloudmail, cx, &["t1", "t2"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.remove_selected(mail::Change::Archive, cx)
    });
    assert!(
        matches!(
            queue_pill(&hitechcloudmail, cx),
            Some(queue::Pill::Running { total: 2, .. })
        ),
        "the pill shows while it is on its way"
    );
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t3"]);
    assert_eq!(
        queue_pill(&hitechcloudmail, cx),
        None,
        "hidden once nothing is queued"
    );
    let finished =
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.queue_rows().done);
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].count, "2");
    assert_eq!(finished[0].press, Some(queue::Press::Undo));
}

#[test]
fn cancelling_an_action_before_its_turn_sends_nothing_and_puts_its_threads_back() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&hitechcloudmail, cx, &["t1", "t2"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.remove_selected(mail::Change::Archive, cx)
    });
    assert_eq!(rows(&hitechcloudmail, cx), ["t3"]);
    let job = last_job(&hitechcloudmail, cx);
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.undo_window.is_some()
    }));
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.queue_press(queue::Press::Cancel(job), cx)
    });
    cx.run_until_parked();
    assert!(
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail
            .undo_window
            .is_none()),
        "its Undo pill goes with it"
    );
    assert_eq!(rows(&hitechcloudmail, cx), ["t1", "t2*", "t3"]);
    assert!(asked_of(&fake, "t1").is_empty() && asked_of(&fake, "t2").is_empty());
    assert_eq!(fake.labels_of("t1"), ["INBOX"]);
    assert_eq!(queue_pill(&hitechcloudmail, cx), None);
    assert_eq!(notice(&hitechcloudmail, cx), None, "a cancel is not said");
    // What comes after it is not held up by it.
    pick(&hitechcloudmail, cx, &["t1", "t2"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.remove_selected(mail::Change::Archive, cx)
    });
    cx.run_until_parked();
    assert_eq!(asked_of(&fake, "t1"), ["Archive"]);
    assert_eq!(rows(&hitechcloudmail, cx), ["t3"]);
}

#[test]
fn a_thread_cancelled_alone_stays_and_the_rest_of_its_action_goes_with_the_undo_pill() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&hitechcloudmail, cx, &["t1", "t2", "t3"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.remove_selected(mail::Change::Archive, cx)
    });
    let job = last_job(&hitechcloudmail, cx);
    // The Undo pill this command offered follows the action.
    let toast_job = hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail
            .undo_window
            .as_ref()
            .and_then(|floating| floating.update(cx, |toast, _| toast.job))
    });
    assert_eq!(toast_job, Some(Some(job)));
    // Its threads, opened from its row, with t2's ✕.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.queue_press(queue::Press::Open(job), cx);
        let detail = hitechcloudmail.queue_rows().detail.expect("its threads");
        assert!(
            detail
                .items
                .iter()
                .all(|item| item.state == queue::ItemState::Waiting)
        );
        hitechcloudmail.queue_press(
            queue::Press::CancelThread(job, (hitechcloudmail.account_id.clone(), "t2".into())),
            cx,
        )
    });
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t2*"], "only t2 is back");
    assert!(asked_of(&fake, "t2").is_empty());
    assert_eq!(asked_of(&fake, "t1"), ["Archive"]);
    assert_eq!(asked_of(&fake, "t3"), ["Archive"]);
    let states = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let detail = hitechcloudmail.queue_rows().detail.expect("still open");
        detail
            .items
            .into_iter()
            .map(|item| (item.key.1, item.state))
            .collect::<Vec<_>>()
    });
    assert_eq!(
        states,
        [
            ("t2".to_string(), queue::ItemState::Cancelled),
            ("t1".to_string(), queue::ItemState::Sent),
            ("t3".to_string(), queue::ItemState::Sent),
        ]
    );
}

#[test]
fn a_cancelled_move_puts_its_threads_back_in_the_inbox_without_its_label() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&hitechcloudmail, cx, &["t1", "t2"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.move_selected(labels::MoveTarget::Label("Label_9".into()), cx)
    });
    let job = last_job(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.queue_press(queue::Press::Cancel(job), cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t1", "t2*", "t3"]);
    assert_eq!(fake.labels_of("t1"), ["INBOX"], "its label is off again");
    assert_eq!(fake.labels_of("t2"), ["INBOX", "UNREAD"]);
    let local = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail
            .mails
            .iter()
            .any(|m| m.labels.iter().any(|l| l == "Label_9"))
    });
    assert!(!local, "nor on the rows");
}

#[test]
fn threads_the_server_refused_are_put_back_said_once_and_go_again_with_retry() {
    let fake = inbox();
    *fake.refused_threads.lock().unwrap() = vec!["t1".into(), "t2".into()];
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&hitechcloudmail, cx, &["t1", "t2", "t3"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.remove_selected(mail::Change::Trash, cx)
    });
    cx.run_until_parked();
    assert_eq!(
        rows(&hitechcloudmail, cx),
        ["t1", "t2*"],
        "back where they were"
    );
    assert_eq!(
        queue_pill(&hitechcloudmail, cx),
        Some(queue::Pill::Failed {
            threads: 2,
            moves: true
        })
    );
    assert!(
        notice(&hitechcloudmail, cx).is_some(),
        "said, once for the action"
    );
    fake.refused_threads.lock().unwrap().clear();
    let job = last_job(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.queue_press(queue::Press::Retry(job), cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), Vec::<String>::new());
    assert_eq!(asked_of(&fake, "t1"), ["Trash"]);
    assert!(fake.labels_of("t2").contains(&"TRASH".to_string()));
    assert_eq!(queue_pill(&hitechcloudmail, cx), None);
}

/// Archives `picked` (the open one alone, or several at once), which the server refuses.
fn refuse_archiving(
    app: &mut gpui::TestAppContext,
    picked: &[&str],
    check: impl FnOnce(&Entity<HiTechCloudMail>, &mut gpui::VisualTestContext),
) {
    let fake = inbox();
    *fake.refused_threads.lock().unwrap() = vec!["t1".into(), "t2".into()];
    let (_one, hitechcloudmail, cx) = signed_in(app, fake.clone());
    open_the_top(cx);
    if picked.len() > 1 {
        pick(&hitechcloudmail, cx, picked);
    }
    hitechcloudmail.update(cx, |n, cx| n.remove_selected(mail::Change::Archive, cx));
    cx.run_until_parked();
    check(&hitechcloudmail, cx);
}

/// Refused, it never left the inbox: listed again right after, it is still there.
#[test]
fn a_thread_whose_archive_was_refused_is_still_there_when_the_inbox_is_listed_again() {
    for picked in [&["t1"][..], &["t1", "t2"]] {
        let mut app = gpui::TestAppContext::single();
        refuse_archiving(&mut app, picked, |hitechcloudmail, cx| {
            // Opening the next one reads it: not looked at here.
            let ids = |cx: &mut gpui::VisualTestContext| -> Vec<String> {
                let rows = rows(hitechcloudmail, cx);
                rows.iter().map(|r| r.replace('*', "")).collect()
            };
            let all = ["t1", "t2", "t3"];
            assert_eq!(ids(cx), all, "back where they were");
            hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
            cx.run_until_parked();
            assert_eq!(ids(cx), all, "listed again");
            hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Starred, cx));
            cx.run_until_parked();
            hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Inbox, cx));
            cx.run_until_parked();
            assert_eq!(ids(cx), all, "shown again");
        });
    }
}

/// Listing the mailbox again, as happens right after a change, leaves what was refused on
/// screen.
#[test]
fn a_refused_archive_is_still_said_when_the_inbox_is_listed_again() {
    let mut app = gpui::TestAppContext::single();
    refuse_archiving(&mut app, &["t1"], |hitechcloudmail, cx| {
        let said = notice(hitechcloudmail, cx);
        assert!(said.is_some());
        hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
        cx.run_until_parked();
        assert_eq!(notice(hitechcloudmail, cx), said);
    });
}

/// Refused as spam from Starred: it was never in the inbox, and does not show there.
#[test]
fn a_starred_thread_whose_spam_was_refused_does_not_come_into_the_inbox() {
    let fake = inbox();
    fake.add_message("t9", "m9", &["STARRED"], 9_000);
    *fake.refused_threads.lock().unwrap() = vec!["t9".into()];
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let has = |cx: &mut gpui::VisualTestContext| {
        let rows = rows(&hitechcloudmail, cx);
        rows.iter().any(|r| r.starts_with("t9"))
    };
    assert!(!has(cx), "not in the inbox");
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Starred, cx));
    cx.run_until_parked();
    assert!(has(cx), "starred");
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t9", cx), "t9 is listed");
        n.remove_selected(mail::Change::Spam, cx)
    });
    cx.run_until_parked();
    assert!(notice(&hitechcloudmail, cx).is_some(), "refused, and said");
    assert!(has(cx), "back in Starred");
    // Shown from memory first, before it is listed again.
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Inbox, cx));
    assert!(!has(cx), "shown at once");
    cx.run_until_parked();
    assert!(!has(cx), "listed again");
}

/// A mailbox that did not load says so until it loads, though a refused change said the
/// same before.
#[test]
fn a_mailbox_s_error_goes_once_it_loads_though_a_refused_change_said_the_same() {
    let mut app = gpui::TestAppContext::single();
    refuse_archiving(&mut app, &["t1"], |hitechcloudmail, cx| {
        hitechcloudmail.update(cx, |n, cx| {
            n.fail_change(anyhow::anyhow!("busy"), cx);
            assert_eq!(n.notice.as_deref(), Some("busy"));
            n.fail(anyhow::anyhow!("busy"), cx);
        });
        hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
        cx.run_until_parked();
        assert_eq!(notice(hitechcloudmail, cx), None);
    });
}

/// A conversation that cannot be read says why in its own place: the mailbox did load, so
/// nothing is said over it. One too large is not asked for again at each listing.
#[test]
fn a_conversation_too_large_is_said_in_its_place_and_not_asked_for_again() {
    let fake = inbox();
    fake.fail_thread(
        "t1",
        hitechcloud_mail_core::testing::Failure::TooLarge,
        usize::MAX,
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let asked = || {
        let read = fake.threads_read();
        read.iter().filter(|(id, _)| id == "t1").count()
    };
    hitechcloudmail.update(cx, |n, cx| {
        let row = n.row_of("t1", &n.account_id.clone()).expect("t1 is listed");
        n.selected = row;
        n.open_selected(cx);
        n.load_selected(cx);
    });
    cx.run_until_parked();
    let before = asked();
    assert!(before > 0, "it was asked for");
    hitechcloudmail.read_with(cx, |n, _| {
        let key = ("t1".to_string(), n.account_id.clone());
        assert!(n.body_failed.contains(&key));
        assert_eq!(n.body_why.get(&key), Some(&mailbox::BodyFailure::TooLarge));
    });
    assert_eq!(notice(&hitechcloudmail, cx), None, "the mailbox did load");
    hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    assert_eq!(asked(), before, "not asked for again");
    assert_eq!(notice(&hitechcloudmail, cx), None);
}

#[test]
fn retry_sends_again_threads_no_longer_in_the_list_shown() {
    let fake = inbox();
    *fake.refused_threads.lock().unwrap() = vec!["t1".into(), "t2".into()];
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&hitechcloudmail, cx, &["t1", "t2", "t3"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.remove_selected(mail::Change::Trash, cx)
    });
    cx.run_until_parked();
    fake.refused_threads.lock().unwrap().clear();
    // Another list is shown by now: t1 isn't in it.
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        let row = hitechcloudmail
            .row_of("t1", &hitechcloudmail.account_id.clone())
            .unwrap();
        hitechcloudmail.mails.remove(row);
        hitechcloudmail.done.remove(row);
    });
    let job = last_job(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.queue_press(queue::Press::Retry(job), cx)
    });
    cx.run_until_parked();
    assert_eq!(asked_of(&fake, "t1"), ["Trash"], "sent by its id");
    assert!(fake.labels_of("t1").contains(&"TRASH".to_string()));
    assert!(fake.labels_of("t2").contains(&"TRASH".to_string()));
    assert_eq!(queue_pill(&hitechcloudmail, cx), None);
}

#[test]
fn offline_cancel_takes_a_kind_of_change_out_of_the_queue_and_puts_it_back() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    pick(&hitechcloudmail, cx, &["t1", "t2"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.toggle_star(cx));
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t1+", "t2*+", "t3"]);
    assert!(matches!(
        queue_pill(&hitechcloudmail, cx),
        Some(queue::Pill::Offline(_))
    ));
    let waiting =
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.queue_rows().now);
    assert_eq!(
        waiting.len(),
        1,
        "one row for the kind waiting: {waiting:?}"
    );
    assert_eq!(waiting[0].count, "0 of 2");
    let press = waiting[0].press.clone().expect("it can be cancelled");
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.queue_press(press, cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), ["t1", "t2*", "t3"]);
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.outbox.changes.is_empty()
    }));
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert!(asked_of(&fake, "t1").is_empty(), "nothing goes out");
}

/// The row Actions lists for what waits in `account`'s offline queue, if any.
fn waiting_row_of(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
    account: &str,
) -> Option<queue::Row> {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.queue_rows().now.into_iter().find(|row| {
            matches!(&row.press, Some(queue::Press::CancelWaiting(whose, _)) if whose == account)
        })
    })
}

/// `waiting_row_of` once it says `count`, or is gone (`None`). Another account's queue is
/// written and read back on its store's own thread, a change at a time, which
/// `run_until_parked` does not wait for: a slow machine answers after it returns.
fn waiting_row_once(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
    account: &str,
    count: Option<&str>,
) -> Option<queue::Row> {
    for _ in 0..500 {
        cx.run_until_parked();
        let row = waiting_row_of(hitechcloudmail, cx, account);
        if row.as_ref().map(|row| row.count.as_ref()) == count {
            return row;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    waiting_row_of(hitechcloudmail, cx, account)
}

#[test]
fn a_slow_offline_queue_does_not_hold_up_other_inboxes() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
        server_with("me@club.example", "c1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &servers);
    cx.run_until_parked();
    // The change can go to the server, but its writer cannot acknowledge it yet.
    let (held, release) = crate::store::Store::temp_held();
    let mut outbox = Outbox::default();
    outbox
        .changes
        .push(("h1".into(), mail::Change::Archive.into()));
    held.save("outbox", &outbox).unwrap();
    hitechcloudmail.update(cx, |n, _| {
        n.other_stores.insert(ids[1].clone(), held.clone());
        n.away_waiting.insert(ids[1].clone());
        n.notify_feeds.remove(&ids[1]);
        n.notify_feeds.remove(&ids[2]);
    });
    wait(cx, Duration::from_secs(3));
    assert_eq!(asked_of(&servers[1], "h1"), ["Archive"]);
    assert!(hitechcloudmail.read_with(cx, |n, _| !n.notify_feeds.contains_key(&ids[1])));
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.notify_feeds.contains_key(&ids[2])),
        "the other inbox must be checked before the writer is released"
    );
    downloaded(&hitechcloudmail, cx);
    servers[2].add(Fake::thread("c2", &["INBOX", "UNREAD"], 2000));
    {
        let mut changes = servers[2].changes.lock().unwrap();
        changes.latest = "2".into();
        changes.new_unread_inbox.push("c2".into());
    }
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.notify_feeds.get(&ids[2]).cloned()),
        Some("2".into())
    );
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.account_unread.get(&ids[2]).copied()),
        Some(1)
    );
    release.send(()).unwrap();
    assert!(crate::store::flush_store(
        &held,
        std::time::Instant::now() + Duration::from_secs(5)
    ));
    cx.run_until_parked();
    assert_eq!(asked_of(&servers[1], "h1"), ["Archive"]);
    assert!(hitechcloudmail.read_with(cx, |n, _| n.notify_feeds.contains_key(&ids[1])));
}

#[test]
fn replacing_a_connection_during_catch_up_skips_its_old_feed() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &servers);
    cx.run_until_parked();
    let (held, release) = crate::store::Store::temp_held();
    hitechcloudmail.update(cx, |n, _| {
        n.other_stores.insert(ids[1].clone(), held.clone());
        n.away_waiting.insert(ids[1].clone());
        n.notify_feeds.remove(&ids[1]);
    });
    wait(cx, Duration::from_secs(3));
    let replacement = server_with("me@home.example", "h2");
    *replacement.latest.lock().unwrap() = "new".into();
    hitechcloudmail.update(cx, |n, _| {
        n.others.insert(ids[1].clone(), replacement);
    });
    release.send(()).unwrap();
    assert!(crate::store::flush_store(
        &held,
        std::time::Instant::now() + Duration::from_secs(5)
    ));
    cx.run_until_parked();
    assert!(hitechcloudmail.read_with(cx, |n, _| !n.notify_feeds.contains_key(&ids[1])));
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.notify_feeds.get(&ids[1]).cloned()),
        Some("new".into())
    );
}

#[test]
fn replacing_a_connection_during_catch_up_does_not_send_its_changes_again() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &servers);
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| {
        let change = ("h1".to_string(), mail::Change::Archive.into());
        assert!(n.queue_away(&ids[1], vec![change], cx));
    });
    cx.run_until_parked();
    let store = hitechcloudmail.read_with(cx, |n, _| n.other_stores.get(&ids[1]).cloned());
    let store = store.expect("its store");
    // Signed in again (or connected anew) once the server took the change, before the
    // catch-up's answer is in.
    let replacement = server_with("me@home.example", "h1");
    // The watcher's next look is due, and its work is run one task at a time.
    let scheduler = cx
        .executor()
        .dispatcher()
        .as_test()
        .expect("tests")
        .scheduler()
        .clone();
    scheduler.clock().advance(Duration::from_secs(3));
    let mut steps = 0;
    while asked_of(&servers[1], "h1").is_empty() {
        assert!(scheduler.tick(), "the catch-up never ran");
        steps += 1;
        assert!(steps < 10_000);
    }
    assert!(hitechcloudmail.read_with(cx, |n, _| n.catching_up.contains(&ids[1])));
    hitechcloudmail.update(cx, |n, _| {
        n.others.insert(ids[1].clone(), replacement.clone());
    });
    cx.run_until_parked();
    assert!(crate::store::flush_store(
        &store,
        std::time::Instant::now() + Duration::from_secs(5)
    ));
    // Taken out of its queue all the same: not made again with the new connection.
    let left = store.load::<Outbox>("outbox").unwrap_or_default().changes;
    assert!(left.is_empty(), "still queued: {left:?}");
    wait(cx, crate::outbox::RETRY_EVERY);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(asked_of(&servers[1], "h1"), ["Archive"]);
    assert!(asked_of(&replacement, "h1").is_empty());
    assert!(hitechcloudmail.read_with(cx, |n, _| !n.away_waiting.contains(&ids[1])));
}

#[test]
fn a_snooze_woken_as_its_connection_is_replaced_leaves_snoozed() {
    use hitechcloud_mail_core::snooze::{LIST, Snooze};
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let away = Fake::thread("h9", &[], 1_000);
    servers[1].add(away.clone());
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &servers);
    cx.run_until_parked();
    let store = hitechcloudmail.read_with(cx, |n, _| n.other_stores.get(&ids[1]).cloned());
    let store = store.expect("its store");
    let due = chrono::Utc::now().timestamp_millis() - 1_000;
    store
        .save(
            LIST,
            &vec![Snooze::new(
                &hitechcloud_mail_core::listing::Row::from_summary(away),
                due,
                false,
            )],
        )
        .expect("snoozed");
    hitechcloudmail.update(cx, |n, cx| n.reread_snoozed_of(ids[1].clone(), cx));
    cx.run_until_parked();
    let snoozed = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| n.snoozed_away.get(&ids[1]).map(|(_, l)| l.len()))
    };
    assert_eq!(snoozed(&hitechcloudmail, cx), Some(1));
    // Woken on its server, then connected anew before the check's answer is taken in.
    let scheduler = cx
        .executor()
        .dispatcher()
        .as_test()
        .expect("tests")
        .scheduler()
        .clone();
    scheduler.clock().advance(Duration::from_secs(3));
    let mut steps = 0;
    while asked_of(&servers[1], "h9").is_empty() {
        assert!(scheduler.tick(), "the snooze never woke");
        steps += 1;
        assert!(steps < 10_000);
    }
    let replacement = server_with("me@home.example", "h1");
    hitechcloudmail.update(cx, |n, _| {
        n.others.insert(ids[1].clone(), replacement);
    });
    cx.run_until_parked();
    assert_eq!(
        snoozed(&hitechcloudmail, cx),
        Some(0),
        "still listed as snoozed"
    );
}

#[test]
fn another_accounts_send_later_list_is_read_as_its_store_opens() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_after(&mut app, &servers, |ids| {
        let store = crate::store::Store::open(&ids[1]).expect("its store");
        let item = Scheduled {
            draft_id: "d1".into(),
            at_ms: chrono::Utc::now().timestamp_millis() + 86_400_000,
            subject: "Later".into(),
            account: None,
        };
        scheduled::add(&store, item).expect("scheduled");
    });
    cx.run_until_parked();
    // Before the other accounts are first checked.
    let listed = hitechcloudmail.read_with(cx, |n, _| {
        n.scheduled_away
            .get(&ids[1])
            .map(|list| list.iter().map(|s| s.draft_id.clone()).collect::<Vec<_>>())
    });
    assert_eq!(listed, Some(vec!["d1".to_string()]));
}

#[test]
fn another_accounts_due_message_is_sent_without_switching_to_it() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let outgoing = mail::Outgoing {
        to: "mira@example.com".into(),
        subject: "Lunch".into(),
        body: "See you at noon".into(),
        ..Default::default()
    };
    let draft = mail::Provider::save_draft(&*servers[1], None, &outgoing).expect("saved");
    let mut app = gpui::TestAppContext::single();
    // Scheduled with the other account shown, and due while HiTechCloud Mail was closed.
    let (_one, ids, hitechcloudmail, cx) = launched_after(&mut app, &servers, |ids| {
        let store = crate::store::Store::open(&ids[1]).expect("its store");
        let item = Scheduled {
            draft_id: draft.id.clone(),
            at_ms: chrono::Utc::now().timestamp_millis() - 60_000,
            subject: "Lunch".into(),
            account: None,
        };
        scheduled::add(&store, item).expect("scheduled");
    });
    cx.run_until_parked();
    wait(cx, Duration::from_secs(25));
    let shown = hitechcloudmail.read_with(cx, |n, _| n.account_id.clone());
    assert_ne!(shown, ids[1], "the other account stays where it is");
    assert_eq!(
        sent(&servers[1]),
        vec![(
            "mira@example.com".to_string(),
            "Lunch".to_string(),
            "See you at noon".to_string()
        )]
    );
    assert!(sent(&servers[0]).is_empty(), "from its own account");
    let left = hitechcloudmail.read_with(cx, |n, _| {
        scheduled::list(n.other_stores.get(&ids[1]).expect("its store")).len()
    });
    assert_eq!(left, 0, "off the schedule");
}

#[test]
fn another_accounts_offline_changes_show_in_actions_and_cancel_there() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    home.add(Fake::thread("h2", &["INBOX"], 900));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_after(&mut app, &[work, home.clone()], |ids| {
        left_on_all_inboxes(&ids[0])
    });
    cx.run_until_parked();
    home.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    pick(&hitechcloudmail, cx, &["h1", "h2"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.toggle_star(cx));
    cx.run_until_parked();
    let row =
        waiting_row_once(&hitechcloudmail, cx, &ids[1], Some("0 of 2")).expect("listed in Actions");
    assert_eq!(row.count, "0 of 2");
    assert!(
        row.line == queue::Line::Note("me@home.example".into()),
        "says whose: {:?}",
        row.line
    );
    assert!(
        matches!(queue_pill(&hitechcloudmail, cx), Some(queue::Pill::Offline(label)) if label.contains('2')),
        "the Offline pill counts them"
    );
    let press = row.press.expect("it can be cancelled");
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.queue_press(press, cx)
    });
    assert!(waiting_row_once(&hitechcloudmail, cx, &ids[1], None).is_none());
    let starred = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail
            .mails
            .iter()
            .filter(|mail| mail.starred)
            .count()
    });
    assert_eq!(starred, 0, "put back");
    assert!(!matches!(
        queue_pill(&hitechcloudmail, cx),
        Some(queue::Pill::Offline(_))
    ));
    home.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY * 2);
    assert!(asked_of(&home, "h1").is_empty(), "nothing goes out");
    assert!(asked_of(&home, "h2").is_empty());
}

#[test]
fn an_account_left_offline_keeps_its_changes_listed_until_they_go_out() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work.clone(), home]);
    work.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    pick(&hitechcloudmail, cx, &["w1"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.toggle_star(cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.go_to_row(SidebarRow::Account(ids[1].clone()), cx)
    });
    cx.run_until_parked();
    assert_eq!(shown(&hitechcloudmail, cx).0, ids[1]);
    let row = waiting_row_once(&hitechcloudmail, cx, &ids[0], Some("0 of 1"))
        .expect("still listed, from Home");
    assert_eq!(row.count, "0 of 1");
    work.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY * 2);
    assert_eq!(asked_of(&work, "w1"), ["Star"]);
    assert!(
        waiting_row_once(&hitechcloudmail, cx, &ids[0], None).is_none(),
        "gone once it went out"
    );
}

/// The window's next frames: each is drawn, and what it asked for with it.
pub(super) fn frames(cx: &mut gpui::VisualTestContext, n: usize) {
    for _ in 0..n {
        std::thread::sleep(Duration::from_millis(4));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

#[test]
fn a_row_held_at_the_sidebars_edge_scrolls_it() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    // Too short for its rows: the sidebar scrolls.
    cx.simulate_resize(gpui::size(px(1200.), px(420.)));
    cx.run_until_parked();
    let scroll = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.sidebar_scroll.clone()
    });
    let view = scroll.bounds();
    assert!(scroll.max_offset().y > px(0.), "more rows than fit");
    // The first row that can be picked up.
    let none = Modifiers::none();
    let x = view.center().x;
    let mut y = view.top() + px(50.);
    loop {
        assert!(y < view.bottom(), "a row to drag");
        cx.simulate_mouse_down(point(x, y), MouseButton::Left, none);
        cx.simulate_mouse_move(point(x, y + px(6.)), MouseButton::Left, none);
        if cx.update(|_, cx| cx.has_active_drag()) {
            break;
        }
        cx.simulate_mouse_up(point(x, y), MouseButton::Left, none);
        y += px(10.);
    }
    // In the middle it stays where it is.
    cx.simulate_mouse_move(view.center(), MouseButton::Left, none);
    frames(cx, 4);
    assert_eq!(scroll.offset().y, px(0.));
    // Held still at the bottom it goes on scrolling, to the end and no further.
    let bottom = point(x, view.bottom() - px(2.));
    cx.simulate_mouse_move(bottom, MouseButton::Left, none);
    frames(cx, 4);
    let some = scroll.offset().y;
    assert!(some < px(0.), "it scrolls down");
    frames(cx, 4);
    assert!(scroll.offset().y < some, "and on, with the pointer still");
    for _ in 0..200 {
        frames(cx, 1);
    }
    assert_eq!(scroll.offset().y, -scroll.max_offset().y);
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.sidebar_edge.is_none()
    }));
    // And back up, until it is let go.
    cx.simulate_mouse_move(point(x, view.top() + px(2.)), MouseButton::Left, none);
    frames(cx, 4);
    let up = scroll.offset().y;
    assert!(up > -scroll.max_offset().y, "it scrolls up");
    cx.simulate_mouse_up(point(x, view.top() + px(2.)), MouseButton::Left, none);
    frames(cx, 1);
    let let_go = scroll.offset().y;
    frames(cx, 4);
    assert_eq!(scroll.offset().y, let_go, "let go, it stops");
}

#[test]
fn a_folder_can_be_dropped_past_the_sidebars_bottom() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, &[Fake::new("me@example.com")]);
    cx.run_until_parked();
    cx.simulate_resize(gpui::size(px(1200.), px(420.)));
    // Folders as a tree: some are inside others.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.labels = (0..31)
            .map(|n| match n % 5 {
                4 => mail::Label::new(format!("L{n}"), format!("Folder {:02}/Inside", n - 1)),
                _ => mail::Label::new(format!("L{n}"), format!("Folder {n:02}")),
            })
            .collect();
        cx.notify();
    });
    cx.run_until_parked();
    let scroll = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.sidebar_scroll.clone()
    });
    let (view, none) = (scroll.bounds(), Modifiers::none());
    // The folders in view, with many more below.
    scroll.set_offset(point(px(0.), px(-530.)));
    hitechcloudmail.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    let (x, end) = (view.center().x, scroll.max_offset().y);
    assert!(end > px(700.), "folders out of view: {end:?}");
    cx.simulate_mouse_down(view.center(), MouseButton::Left, none);
    cx.simulate_mouse_move(
        view.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    assert!(cx.update(|_, cx| cx.has_active_drag()), "a folder drags");
    // Held at the bottom until the last folder is in view, and let go on its lower edge.
    let last = point(x, view.bottom() - px(12.));
    cx.simulate_mouse_move(last, MouseButton::Left, none);
    for _ in 0..600 {
        if scroll.offset().y == -end {
            break;
        }
        frames(cx, 1);
    }
    assert_eq!(scroll.offset().y, -end);
    cx.simulate_mouse_up(last, MouseButton::Left, none);
    cx.run_until_parked();
    let order = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let order = hitechcloudmail
            .settings
            .sidebar_order
            .values()
            .next()
            .cloned();
        order.expect("the folders in a new order")
    });
    assert_eq!(order.len(), 31);
    assert_eq!(order[29], "L30", "the dragged one is after it: {order:?}");
}

/// The app on an account with the folders `names`, and where each one's row is.
fn with_folders<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: &Arc<Fake>,
    names: &[&str],
) -> (
    OneApp,
    Entity<HiTechCloudMail>,
    Vec<gpui::Point<gpui::Pixels>>,
    &'a mut gpui::VisualTestContext,
) {
    use gpui::{Modifiers, point, px};
    for name in names {
        mail::Client::create_label(&**fake, name).expect("a folder");
    }
    let (one, _, hitechcloudmail, cx) = launched_with(app, std::slice::from_ref(fake));
    cx.simulate_resize(gpui::size(px(1200.), px(1300.)));
    let listed = mail::Client::labels(&**fake).expect("the folders");
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.labels = listed;
        cx.notify();
    });
    cx.run_until_parked();
    // Up from the end of the sidebar: the folders come last.
    let view = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.sidebar_scroll.bounds()
    });
    let mut rows: HashMap<String, Vec<f32>> = HashMap::new();
    // On a row's icon, clear of the arrow that folds it.
    let x = view.left() + px(30.);
    let mut y = view.bottom() - px(2.);
    while rows.len() < names.len() || rows.values().any(|ys| ys.len() < 13) {
        assert!(y > view.top(), "every folder has a row: {rows:?}");
        cx.simulate_click(point(x, y), Modifiers::none());
        hitechcloudmail.update(cx, |hitechcloudmail, _| {
            if let View::Label(index) = hitechcloudmail.mailbox {
                let name = hitechcloudmail.labels[index].name.clone();
                rows.entry(name).or_default().push(y.into());
            }
            hitechcloudmail.mailbox = View::Inbox;
        });
        y -= px(2.);
    }
    let middle = |ys: &Vec<f32>| ys.iter().sum::<f32>() / ys.len() as f32;
    let at = names
        .iter()
        .map(|name| point(x, px(middle(&rows[*name]))))
        .collect();
    (one, hitechcloudmail, at, cx)
}

/// Drags what is at `from` to `to`, and lets it go there.
fn drag(
    cx: &mut gpui::VisualTestContext,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
) {
    use gpui::{Modifiers, MouseButton, point, px};
    let (left, none) = (MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_down(from, left, none);
    cx.simulate_mouse_move(from + point(px(0.), px(6.)), left, none);
    cx.simulate_mouse_move(to, left, none);
    cx.simulate_mouse_move(to, left, none);
    cx.simulate_mouse_up(to, left, none);
    cx.run_until_parked();
}

/// `drag`, held over `to` before it is let go, as long as going inside a row takes. The
/// hold is dated back rather than waited for: waited for in frames, a slow machine drew
/// them further apart than a hold allows (`HOLD_GAP`), and it started over each time.
fn drag_held(
    cx: &mut gpui::VisualTestContext,
    hitechcloudmail: &gpui::Entity<HiTechCloudMail>,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
) {
    use gpui::{Modifiers, MouseButton, point, px};
    let (left, none) = (MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_down(from, left, none);
    cx.simulate_mouse_move(from + point(px(0.), px(6.)), left, none);
    cx.simulate_mouse_move(to, left, none);
    cx.run_until_parked();
    let waited = hitechcloudmail.update(cx, |hitechcloudmail, _| {
        let Some((row, since, _)) = hitechcloudmail.nest_holding.get() else {
            return true;
        };
        // None on a clock started less than a hold ago: that hold is waited for instead.
        // Seen just now, so a frame drawn before the drop keeps the hold.
        let earlier = since.checked_sub(drag_labels::HOLD);
        let now = std::time::Instant::now();
        hitechcloudmail
            .nest_holding
            .set(Some((row, earlier.unwrap_or(since), now)));
        earlier.is_some()
    });
    if !waited {
        std::thread::sleep(drag_labels::HOLD);
    }
    cx.simulate_mouse_up(to, left, none);
    cx.run_until_parked();
}

/// The folders' names on the server, by name.
fn folder_names(fake: &Fake) -> Vec<String> {
    let labels = mail::Client::labels(fake).expect("the folders");
    let mut names: Vec<String> = labels.into_iter().map(|l| l.name).collect();
    names.sort();
    names
}

#[test]
fn a_folder_dropped_on_another_goes_inside_and_undo_takes_it_out() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let (_one, hitechcloudmail, at, cx) =
        with_folders(&mut app, &fake, &["Bank", "Clients", "Tech"]);
    drag_held(cx, &hitechcloudmail, at[0], at[2]);
    assert_eq!(folder_names(&fake), ["Clients", "Tech", "Tech/Bank"]);
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.can_undo()));
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.undo(cx));
    cx.run_until_parked();
    assert_eq!(folder_names(&fake), ["Bank", "Clients", "Tech"]);
    assert!(!hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.can_undo()));
}

#[test]
fn a_folder_let_go_at_once_on_another_is_only_put_beside_it() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let (_one, hitechcloudmail, at, cx) =
        with_folders(&mut app, &fake, &["Bank", "Clients", "Tech"]);
    // On the middle of Tech, but not held there: a near miss renames nothing on the server.
    drag(cx, at[0], at[2]);
    assert_eq!(folder_names(&fake), ["Bank", "Clients", "Tech"]);
    assert!(!hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.can_undo()));
}

#[test]
fn a_folder_dropped_on_anothers_edge_is_put_beside_it() {
    use gpui::{point, px};
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let (_one, hitechcloudmail, at, cx) =
        with_folders(&mut app, &fake, &["Bank", "Clients", "Tech"]);
    let order = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            let views = hitechcloudmail.sidebar_now().section("labels").into_iter();
            let names = views.filter_map(|view| match view {
                View::Label(index) => Some(hitechcloudmail.labels[index].name.clone()),
                _ => None,
            });
            names.collect::<Vec<_>>()
        })
    };
    drag(cx, at[0], at[2] - point(px(0.), px(12.)));
    assert_eq!(order(cx), ["Clients", "Bank", "Tech"]);
    // Where the rows are now: Clients, Bank, Tech.
    drag(cx, at[0], at[2] + point(px(0.), px(12.)));
    assert_eq!(order(cx), ["Bank", "Tech", "Clients"]);
    drag(cx, at[2], at[0] - point(px(0.), px(12.)));
    assert_eq!(order(cx), ["Clients", "Bank", "Tech"]);
    // Only here: nothing is renamed, and there is nothing to undo.
    assert_eq!(folder_names(&fake), ["Bank", "Clients", "Tech"]);
    assert!(!hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.can_undo()));
}

#[test]
fn a_nested_folder_dropped_on_the_title_goes_back_to_the_top() {
    use gpui::{point, px};
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let (_one, _hitechcloud_mail, at, cx) =
        with_folders(&mut app, &fake, &["Clients", "Clients/Acme"]);
    let title = at[0] - point(px(0.), px(30.));
    // One at the top has nowhere to go from there.
    drag(cx, at[0], title);
    assert_eq!(folder_names(&fake), ["Clients", "Clients/Acme"]);
    drag(cx, at[1], title);
    assert_eq!(folder_names(&fake), ["Acme", "Clients"]);
}

#[test]
fn a_folder_the_server_does_not_move_stays_where_it_was() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let (_one, hitechcloudmail, at, cx) =
        with_folders(&mut app, &fake, &["Bank", "Tech", "Tech/Bank"]);
    // Tech has a Bank already.
    drag_held(cx, &hitechcloudmail, at[0], at[1]);
    assert_eq!(folder_names(&fake), ["Bank", "Tech", "Tech/Bank"]);
    // Nor does a folder go inside one of its own.
    drag_held(cx, &hitechcloudmail, at[1], at[2]);
    assert_eq!(folder_names(&fake), ["Bank", "Tech", "Tech/Bank"]);
    // Offline, nothing changes here either.
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    drag_held(cx, &hitechcloudmail, at[2], at[0]);
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(folder_names(&fake), ["Bank", "Tech", "Tech/Bank"]);
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        assert!(hitechcloudmail.labels.iter().any(|l| l.name == "Tech/Bank"));
        assert!(hitechcloudmail.undo_nested.is_none());
    });
}

/// A reply to t1 (one message, m1), opened beside the list and saved as a draft as it is
/// written, then sent: it waits out Undo. Gmail keeps the draft in its conversation, so
/// the fake lists it there too, by the id its save gave (`Composer::saved_messages`).
fn reply_waiting_to_go(
    fake: &Arc<Fake>,
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> (String, String) {
    let account = hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
        account
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Nah all good. Thanks.");
    wait(cx, Duration::from_secs(5));
    let draft = hitechcloudmail.read_with(cx, |n, _| {
        let composer = n.compose.as_ref().expect("the reply");
        composer
            .saved_messages
            .last()
            .cloned()
            .expect("saved as a draft")
    });
    fake.add_message("t1", &draft, &["DRAFT"], 2_000);
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.compose.is_none()),
        "on its way"
    );
    (account, draft)
}

/// The keys of t1's messages, as its conversation shows them (a reply on its way, which
/// has none, by its Message-ID).
fn shown_in_t1(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Vec<String> {
    hitechcloudmail.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        n.mails[row]
            .messages()
            .into_iter()
            .map(|m| {
                if m.header.key.is_empty() {
                    m.header.message_id
                } else {
                    m.header.key
                }
            })
            .collect()
    })
}

/// Whether a reply on its way shows among `shown` (`shown_in_t1`).
fn on_its_way(shown: &[String]) -> bool {
    shown.iter().any(|k| k.starts_with("on-its-way:"))
}

/// Takes `draft`'s message out of t1 on the server, as a provider that files the message
/// sent elsewhere than its draft was.
fn without_draft(fake: &Fake, draft: &str) {
    let in_t1 = format!(":{draft}");
    fake.messages
        .lock()
        .unwrap()
        .retain(|m| !m.id.ends_with(&in_t1));
}

/// t1 (one message, m1) opened beside the list, and a reply to it written and closed to
/// keep (`typed`: saved as typing paused, before it closed; `offline`: the server can't
/// be reached as it closes). What t1 shows right after (`shown_in_t1`).
fn reply_kept(
    fake: &Arc<Fake>,
    hitechcloudmail: &Entity<HiTechCloudMail>,
    typed: bool,
    offline: bool,
    cx: &mut gpui::VisualTestContext,
) -> Vec<String> {
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Nah all good. Thanks.");
    if typed {
        wait(cx, Duration::from_secs(5));
    }
    fake.offline
        .store(offline, std::sync::atomic::Ordering::SeqCst);
    hitechcloudmail.update(cx, |n, cx| n.close_compose(cx));
    // At once, before any answer from the server.
    shown_in_t1(hitechcloudmail, cx)
}

/// The Message-ID of the draft `fake` saved last (`draft-message-N` for `draft-N`).
fn last_draft(fake: &Fake) -> String {
    let drafts = fake.drafts.lock().unwrap();
    let id = drafts
        .keys()
        .max_by_key(|id| id.trim_start_matches("draft-").parse::<u64>().unwrap_or(0))
        .expect("a draft saved");
    id.replace("draft-", "draft-message-")
}

#[test]
fn a_reply_closed_to_keep_shows_as_its_draft_at_once_until_the_server_lists_it() {
    for typed in [false, true] {
        let fake = Fake::new("me@example.com");
        fake.add_message("t1", "m1", &["INBOX"], 1_000);
        let mut app = gpui::TestAppContext::single();
        let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
        let shown = reply_kept(&fake, &hitechcloudmail, typed, false, cx);
        assert!(
            on_its_way(&shown),
            "typed {typed}: shown from Close: {shown:?}"
        );
        let draft_shown = hitechcloudmail.read_with(cx, |n, _| {
            let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
            n.mails[row]
                .messages()
                .last()
                .is_some_and(|m| m.header.draft)
        });
        assert!(draft_shown, "as a draft");
        // Saved; the server does not list it in t1 yet: it stays.
        cx.run_until_parked();
        let shown = shown_in_t1(&hitechcloudmail, cx);
        assert!(on_its_way(&shown), "typed {typed}: saved: {shown:?}");
        // Listed now: the saved draft shows in its place, once.
        let draft = last_draft(&fake);
        fake.add_message("t1", &draft, &["DRAFT"], 2_000);
        hitechcloudmail.update(cx, |n, cx| {
            let account = n.account_id.clone();
            n.load_body("t1".into(), account, cx)
        });
        cx.run_until_parked();
        assert_eq!(
            shown_in_t1(&hitechcloudmail, cx),
            ["m1", draft.as_str()],
            "typed {typed}"
        );
    }
}

#[test]
fn a_reply_whose_draft_cannot_reach_the_server_stays_in_its_conversation_kept_locally() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let shown = reply_kept(&fake, &hitechcloudmail, false, true, cx);
    assert!(on_its_way(&shown), "shown from Close: {shown:?}");
    cx.run_until_parked();
    // Kept on this computer (`local_drafts_tests`): still its draft in the conversation,
    // and not back on screen with an error.
    assert!(
        on_its_way(&shown_in_t1(&hitechcloudmail, cx)),
        "still shown"
    );
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(n.compose.is_none(), "stays closed");
        assert_eq!(n.local_waiting(), 1);
    });
}

#[test]
fn a_reply_s_own_draft_does_not_show_in_its_conversation_while_it_waits_to_go() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let (account, draft) = reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    // Read again while Undo can still take it back (the change feed, a window opened).
    hitechcloudmail.update(cx, |n, cx| n.load_body("t1".into(), account, cx));
    cx.run_until_parked();
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(shown.contains(&"m1".to_string()), "{shown:?}");
    assert!(
        !shown.contains(&draft),
        "the saved draft is left out: {shown:?}"
    );
}

#[test]
fn a_sent_draft_s_row_listed_from_before_does_not_say_draft() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    without_draft(&fake, &draft);
    fake.add_message("t1", &draft, &["SENT"], 2_000);
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    // Its own copy is listed, so it is no longer on its way; a row kept from before it
    // went (another mailbox's, for a return) still lists the draft.
    let row_says = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |n, _| {
            let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
            assert_eq!(n.drafts_on_their_way(&n.mails[row]), 0);
            n.mails[row].row.message_labels = vec![vec!["INBOX".into()], vec!["DRAFT".into()]];
            n.holds_draft(&n.mails[row])
        })
    };
    assert!(!row_says(&hitechcloudmail, cx), "sent: no Draft tag");
    // Long after, every row was listed again: a draft there is a new one.
    wait(cx, super::outgoing::ON_ITS_WAY_FOR);
    assert!(row_says(&hitechcloudmail, cx), "a later draft");
}

#[test]
fn a_reply_on_its_way_does_not_make_its_row_say_draft() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    let row_says = |messages: &[&str], cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |n, _| {
            let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
            // As the server lists it while the saved draft is there.
            n.mails[row].row.message_labels =
                messages.iter().map(|label| vec![(*label).into()]).collect();
            n.holds_draft(&n.mails[row])
        })
    };
    assert!(!row_says(&["INBOX", "DRAFT"], cx), "on its way");
    assert!(row_says(&["INBOX", "DRAFT", "DRAFT"], cx), "another one");
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.undo(cx));
    cx.run_until_parked();
    assert!(
        row_says(&["INBOX", "DRAFT"], cx),
        "taken back: a draft again"
    );
}

#[test]
fn a_reply_on_its_way_shows_its_signatures_picture() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    let logo = image::RgbaImage::from_pixel(120, 60, image::Rgba([120, 80, 230, 255]));
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(logo)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let kept = hitechcloud_mail_core::signature_pictures::add(png.get_ref()).unwrap();
    let src = hitechcloud_mail_core::signature_pictures::src(&kept.id);
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Yes");
    // As the web editor, which tests have none of, leaves it.
    hitechcloudmail.update(cx, |n, _| {
        let composer = n.compose.as_mut().expect("the reply");
        composer.rich = true;
        composer.html = "<div>Yes</div>".into();
        let signature = format!("<div>Ana</div><div><img src=\"{src}\"></div>");
        composer.signature = Some(("s".into(), signature));
    });
    cx.simulate_keystrokes("secondary-enter");
    let html = hitechcloudmail.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        let last = n.mails[row].messages().pop().expect("the reply");
        assert!(last.header.message_id.starts_with("on-its-way:"));
        last.html.expect("its HTML").to_string()
    });
    assert!(html.contains("src=\"data:image/png;base64,"), "{html}");
    assert!(!html.contains("hitechcloud-mail-sig:"), "{html}");
}

#[test]
fn a_draft_in_drafts_shows_its_signatures_picture_as_soon_as_it_is_closed() {
    let fake = Fake::new("me@example.com");
    // Drafts has one already, so its list is on screen.
    fake.add_message("t1", "d1", &["DRAFT"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    let logo = image::RgbaImage::from_pixel(120, 60, image::Rgba([120, 80, 230, 255]));
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(logo)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let kept = hitechcloud_mail_core::signature_pictures::add(png.get_ref()).unwrap();
    let src = hitechcloud_mail_core::signature_pictures::src(&kept.id);
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    cx.run_until_parked();
    cx.simulate_input("Yes");
    // As the web editor, which tests have none of, leaves it.
    hitechcloudmail.update(cx, |n, _| {
        let composer = n.compose.as_mut().expect("a new message");
        composer.rich = true;
        composer.text = "Yes".into();
        composer.edits += 1;
        composer.html = "<div>Yes</div>".into();
        let signature = format!("<div>Ana</div><div><img src=\"{src}\"></div>");
        composer.signature = Some(("s".into(), signature));
    });
    hitechcloudmail.update(cx, |n, cx| n.close_compose(cx));
    // At once, before any answer from the server.
    let html = hitechcloudmail.read_with(cx, |n, _| {
        let row = n.mails.iter().find_map(|m| m.html.as_ref());
        row.expect("its row, with its HTML").to_string()
    });
    assert!(html.contains("src=\"data:image/png;base64,"), "{html}");
    assert!(!html.contains("hitechcloud-mail-sig:"), "{html}");
}

#[test]
fn a_reply_sent_before_it_was_saved_leaves_another_draft_said_on_its_row() {
    let fake = Fake::new("me@example.com");
    let now = super::composer::now_ms();
    fake.add_message("t1", "m1", &["INBOX"], now - 9_000);
    fake.add_message("t1", "d1", &["DRAFT"], now - 8_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Yes");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(n.compose.is_none(), "on its way");
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        assert!(n.holds_draft(&n.mails[row]));
    });
}

#[test]
fn a_reply_shows_in_its_conversation_from_send_and_goes_again_on_undo() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let (account, _) = reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(on_its_way(&shown), "shown from Send: {shown:?}");
    // Read again meanwhile, it stays.
    hitechcloudmail.update(cx, |n, cx| n.load_body("t1".into(), account, cx));
    cx.run_until_parked();
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(on_its_way(&shown), "{shown:?}");
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.undo(cx));
    cx.run_until_parked();
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert_eq!(shown, ["m1"], "taken back");
}

#[test]
fn a_reply_s_conversation_shows_the_message_as_it_went_once_it_is_sent() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    // Gmail sends the draft's message: it is in Sent from then on.
    fake.add_message("t1", &draft, &["SENT"], 2_000);
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(shown.contains(&draft), "the sent message shows: {shown:?}");
    assert_eq!(
        shown.len(),
        2,
        "in place of the one shown from Send: {shown:?}"
    );
    assert!(!on_its_way(&shown), "{shown:?}");
    // Nor is it kept on this Mac: only this run shows it.
    hitechcloudmail.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        assert!(matches!(
            super::outgoing::kept_row(&n.mails[row].row),
            std::borrow::Cow::Borrowed(_)
        ));
    });
}

#[test]
fn a_reply_s_conversation_never_goes_blank_as_it_is_sent() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    // Every step of the app's work from here: what the reader draws of the conversation.
    let watch = |cx: &mut gpui::VisualTestContext, when: &str| {
        for _ in 0..5_000 {
            let m1 = hitechcloudmail.update(cx, |n, _| {
                n.with_held(|n| {
                    let mail = &n.mails[n.selected];
                    mail.loaded && mail.messages().iter().any(|m| m.header.key == "m1")
                })
            });
            assert!(m1, "blank {when}");
            if !cx.executor().tick() {
                return;
            }
        }
    };
    // Listed again with its saved draft while Undo waits.
    hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
    watch(cx, "listed with its draft");
    // Sent, and listed again without it.
    fake.add_message("t1", &draft, &["SENT"], 2_000);
    let undo = undo_time(&hitechcloudmail, cx);
    for _ in 0..(undo.as_millis() / 250 + 8) {
        cx.executor().advance_clock(Duration::from_millis(250));
        watch(cx, "being sent");
    }
    assert_eq!(sent(&fake).len(), 1);
    hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
    watch(cx, "listed as sent");
    assert!(shown_in_t1(&hitechcloudmail, cx).contains(&draft));
}

#[test]
fn a_reply_folds_no_message_open_in_its_conversation_when_sent_or_listed() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m0", &["INBOX"], 500);
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    let open = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| {
            let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
            let earlier = n.mails[row].earlier.iter();
            earlier
                .map(|e| (e.header.key.clone(), e.expanded))
                .collect::<Vec<_>>()
        })
    };
    let said = |m0: bool, m1: bool| [("m1".to_string(), m1), ("m0".to_string(), m0)];
    assert_eq!(open(cx), said(false, true), "the one answered stays open");
    // The first one opened too, then the server's copy takes the reply's place.
    hitechcloudmail.update(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        n.mails[row].earlier[1].expanded = true;
    });
    fake.add_message("t1", &draft, &["SENT"], 2_000);
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(shown.contains(&draft) && !on_its_way(&shown), "{shown:?}");
    assert_eq!(open(cx), said(true, true), "both still open");
}

#[test]
fn a_reply_sent_gives_way_to_its_copy_from_the_address_it_went_from() {
    // Microsoft says nothing of the account's own copies: the one listed in the
    // conversation is known by its From.
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    without_draft(&fake, &draft);
    fake.add_message("t1", "me", &["INBOX"], 2_000);
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    assert_eq!(shown_in_t1(&hitechcloudmail, cx), ["m1", "me"]);
}

#[test]
fn a_reply_whose_copy_is_never_listed_in_its_conversation_goes_after_a_while() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    without_draft(&fake, &draft);
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(
        on_its_way(&shown),
        "sent, until its copy is listed: {shown:?}"
    );
    // Shown, it is never kept on this Mac.
    hitechcloudmail.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        let kept = super::outgoing::kept_row(&n.mails[row].row);
        let kept: Vec<String> = kept.messages().into_iter().map(|m| m.header.key).collect();
        assert_eq!(kept, ["m1"]);
    });
    wait(cx, super::outgoing::ON_ITS_WAY_FOR);
    assert_eq!(shown_in_t1(&hitechcloudmail, cx), ["m1"]);
}

#[test]
fn a_reply_that_is_not_sent_goes_from_its_conversation() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    assert!(on_its_way(&shown_in_t1(&hitechcloudmail, cx)));
    // Its draft deleted elsewhere: the server refuses it, and it comes back to be sent again.
    fake.drafts.lock().unwrap().clear();
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert!(sent(&fake).is_empty());
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.compose.is_some()),
        "back to be sent again"
    );
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(
        shown.contains(&"m1".to_string()) && !on_its_way(&shown),
        "{shown:?}"
    );
}

/// Whether a reply shows among `shown` as waiting to go out (`outgoing::waits_to_go`).
fn waits_to_go(shown: &[String]) -> bool {
    shown.iter().any(|k| k.ends_with(":waiting"))
}

/// The server cannot be reached as the reply to t1 leaves; its draft's id there.
fn reply_left_waiting(
    fake: &Arc<Fake>,
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> String {
    let (_, draft) = reply_waiting_to_go(fake, hitechcloudmail, cx);
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let undo = undo_time(hitechcloudmail, cx);
    wait(cx, undo);
    assert!(sent(fake).is_empty());
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.queue.len()),
        1,
        "it waits"
    );
    draft
}

#[test]
fn a_reply_left_waiting_offline_stays_in_its_conversation_and_shows_once_when_sent() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let draft = reply_left_waiting(&fake, &hitechcloudmail, cx);
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(shown.contains(&"m1".to_string()), "{shown:?}");
    assert!(waits_to_go(&shown) && shown.len() == 2, "{shown:?}");
    // Back online: its own copy takes its place, once.
    fake.add_message("t1", &draft, &["SENT"], 2_000);
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    wait(cx, Duration::from_secs(10));
    assert_eq!(sent(&fake).len(), 1);
    assert_eq!(shown_in_t1(&hitechcloudmail, cx), ["m1".to_string(), draft]);
    // Nothing of it goes, or shows, again.
    wait(cx, super::outgoing::ON_ITS_WAY_FOR);
    assert_eq!(sent(&fake).len(), 1);
    assert_eq!(shown_in_t1(&hitechcloudmail, cx).len(), 2);
}

#[test]
fn a_reply_left_waiting_whose_copy_is_not_listed_yet_shows_as_sent() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let draft = reply_left_waiting(&fake, &hitechcloudmail, cx);
    without_draft(&fake, &draft);
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(sent(&fake).len(), 1);
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(on_its_way(&shown) && !waits_to_go(&shown), "{shown:?}");
    assert_eq!(shown.len(), 2, "{shown:?}");
}

#[test]
fn a_reply_left_waiting_goes_from_its_conversation_when_called_back() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    reply_left_waiting(&fake, &hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.cancel_mail(cx));
    cx.run_until_parked();
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(!on_its_way(&shown), "{shown:?}");
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY * 2);
    assert!(sent(&fake).is_empty(), "never sent");
    assert!(!on_its_way(&shown_in_t1(&hitechcloudmail, cx)));
}

#[test]
fn a_reply_left_waiting_that_may_have_gone_is_not_shown_as_sent() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    reply_left_waiting(&fake, &hitechcloudmail, cx);
    fake.send_answer_lost
        .store(true, std::sync::atomic::Ordering::SeqCst);
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    wait(cx, Duration::from_secs(1));
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(!on_its_way(&shown), "{shown:?}");
    // And its warning is a failure, which stays.
    hitechcloudmail.read_with(cx, |n, _| {
        let said = n.notice.clone().expect("said");
        assert!(n.is_failure(&said), "{said}");
    });
}

#[test]
fn a_drafts_count_still_holding_a_sent_reply_s_draft_is_asked_again_and_cleared() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    fake.add_message("t1", &draft, &["SENT"], 2_000);
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    // Gmail's count, asked for as the reply went, is a few seconds behind: it still has
    // the draft, and nothing else on the account changes to ask again.
    hitechcloudmail.update(cx, |n, _| {
        n.counts.insert("DRAFT".into(), (0, 1));
    });
    wait(cx, Duration::from_secs(7));
    let drafts = hitechcloudmail.read_with(cx, |n, _| n.counts.get("DRAFT").copied());
    assert_eq!(drafts, Some((0, 0)), "asked again once Gmail caught up");
}

/// Drafts listed whole and empty says so, and keeps saying it from the next launch: the
/// count kept for the account (a draft long gone, say) is replaced by the list's, as a
/// server's answer would replace it, not only on screen.
#[test]
fn an_empty_drafts_list_keeps_its_count_for_the_next_launch() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    hitechcloudmail.update(cx, |n, _| {
        n.counts.insert("DRAFT".into(), (0, 1));
    });
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    cx.run_until_parked();
    let (shown, kept) = hitechcloudmail.read_with(cx, |n, _| {
        let kept = n
            .tallies_kept
            .get(&n.account_id)
            .and_then(|kept| kept.counts.get("DRAFT").copied());
        (n.counts.get("DRAFT").copied(), kept)
    });
    assert_eq!(shown, Some((0, 0)));
    assert_eq!(kept, Some((0, 0)), "kept for the next launch too");
}

#[test]
fn with_conversations_off_deleting_a_draft_in_drafts_deletes_it() {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    // A reply being written in t1: its draft is a message of the conversation, listed in
    // Drafts on its own once conversations are off.
    fake.add_message("t1", "m1", &["INBOX"], now - 120_000);
    fake.add_message("t1", "d1", &["DRAFT"], now - 60_000);
    let reply = mail::Outgoing {
        to: "m1@example.com".into(),
        subject: "Re: Subject t1".into(),
        reply: Some(mail::ReplyTo {
            thread_id: "t1".into(),
            message_id: "<m1@example.com>".into(),
            references: Vec::new(),
        }),
        ..Default::default()
    };
    mail::Provider::save_draft(&*fake, None, &reply).expect("saved");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    hitechcloudmail.update(cx, |n, cx| n.set_conversations(false, cx));
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    let row = mail::message_row_id("t1", "d1");
    hitechcloudmail.update(cx, |n, cx| {
        n.selected = n.row_of(&row, &n.account_id.clone()).expect("listed");
        n.remove_selected(mail::Change::Trash, cx);
    });
    cx.run_until_parked();
    // Once Undo is over, the draft is deleted from the server, not left in Drafts.
    wait(cx, Duration::from_secs(10));
    assert!(
        fake.drafts.lock().unwrap().is_empty(),
        "the draft is deleted"
    );
}

#[test]
fn trashing_a_conversation_whose_draft_was_deleted_before_and_undoing_it_leaves_drafts_alone() {
    let fake = Fake::new("me@example.com");
    // t1's reply draft is in Trash already, so Drafts does not count it; t2's is not.
    let thread = |id: &str, messages: &[&[&str]], at| {
        let mut row = Fake::thread(id, &[], at);
        row.message_labels = messages
            .iter()
            .map(|m| m.iter().map(|l| l.to_string()).collect())
            .collect();
        row.labels = row.message_labels.concat();
        row.labels.dedup();
        row.message_count = messages.len();
        fake.add(row);
    };
    let now = chrono::Utc::now().timestamp_millis();
    thread("t1", &[&["INBOX"], &["DRAFT", "TRASH"]], now - 60_000);
    thread("t2", &[&["INBOX"], &["DRAFT"]], now - 120_000);
    thread("t3", &[&["INBOX"], &["DRAFT"]], now - 180_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let drafts = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| n.counts.get("DRAFT").copied())
    };
    let trash = |hitechcloudmail: &Entity<HiTechCloudMail>,
                 cx: &mut gpui::VisualTestContext,
                 thread: &str| {
        hitechcloudmail.update(cx, |n, cx| {
            n.selected = n.row_of(thread, &n.account_id.clone()).expect("listed");
            n.remove_selected(mail::Change::Trash, cx);
        });
        cx.run_until_parked();
    };
    let undo = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |n, cx| n.undo(cx));
        cx.run_until_parked();
    };
    hitechcloudmail.update(cx, |n, _| {
        n.counts.insert("DRAFT".into(), (0, 0));
    });
    // Nothing of Drafts goes with t1, and Undo brings nothing back.
    trash(&hitechcloudmail, cx, "t1");
    assert_eq!(drafts(&hitechcloudmail, cx), Some((0, 0)));
    undo(&hitechcloudmail, cx);
    assert_eq!(
        drafts(&hitechcloudmail, cx),
        Some((0, 0)),
        "no draft made up"
    );
    // t3's row was kept before each message's labels were: only the thread's, so its
    // draft deleted before looks like one in Drafts. Drafts is at zero already: Trash
    // takes nothing off, so Undo puts nothing back.
    hitechcloudmail.update(cx, |n, _| {
        let row = n.row_of("t3", &n.account_id.clone()).expect("listed");
        n.mails[row].row.message_labels.clear();
        n.mails[row].row.labels = ["INBOX", "DRAFT", "TRASH"].map(String::from).to_vec();
    });
    trash(&hitechcloudmail, cx, "t3");
    assert_eq!(drafts(&hitechcloudmail, cx), Some((0, 0)));
    undo(&hitechcloudmail, cx);
    assert_eq!(
        drafts(&hitechcloudmail, cx),
        Some((0, 0)),
        "no draft made up"
    );
    // t2's draft goes with it, and comes back with Undo.
    hitechcloudmail.update(cx, |n, _| {
        n.counts.insert("DRAFT".into(), (0, 1));
    });
    trash(&hitechcloudmail, cx, "t2");
    assert_eq!(drafts(&hitechcloudmail, cx), Some((0, 0)));
    undo(&hitechcloudmail, cx);
    assert_eq!(drafts(&hitechcloudmail, cx), Some((0, 1)));
    // What an earlier Trash or Restore moved, never undone, is not put back by the Undo
    // of another change: archived and back, t2 leaves Drafts as it was.
    hitechcloudmail.update(cx, |n, _| {
        let row = n.row_of("t2", &n.account_id.clone()).expect("listed");
        let key = n.undo_key(row).expect("a key");
        n.drafted.insert(key, 1);
    });
    hitechcloudmail.update(cx, |n, cx| {
        n.selected = n.row_of("t2", &n.account_id.clone()).expect("listed");
        n.remove_selected(mail::Change::Archive, cx);
    });
    cx.run_until_parked();
    undo(&hitechcloudmail, cx);
    assert_eq!(
        drafts(&hitechcloudmail, cx),
        Some((0, 1)),
        "an Archive's Undo"
    );
}

#[test]
fn a_sidebar_drag_that_ends_unheard_lets_its_rows_back_into_their_places() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = gpui::TestAppContext::single();
    let (_one, _hitechcloud_mail, cx) = open(&mut app);
    cx.run_until_parked();
    // A row of the sidebar picked up and dragged down past others, so they slide.
    let none = Modifiers::none();
    let x = px(90.);
    let mut y = px(120.);
    loop {
        assert!(y < px(700.), "a row to drag");
        cx.simulate_mouse_down(point(x, y), MouseButton::Left, none);
        cx.simulate_mouse_move(point(x, y + px(6.)), MouseButton::Left, none);
        if cx.update(|_, cx| cx.has_active_drag()) {
            break;
        }
        cx.simulate_mouse_up(point(x, y), MouseButton::Left, none);
        y += px(10.);
    }
    for step in 1..=6 {
        cx.simulate_mouse_move(point(x, y + px(15. * step as f32)), MouseButton::Left, none);
        frames(cx, 1);
    }
    assert!(
        !crate::glide::live_lists().is_empty(),
        "its rows slide aside"
    );
    // The drag ends where this window never hears the button come up (on Wayland, over a
    // pop-up of the app's under the pointer).
    cx.update(|window, cx| {
        cx.stop_active_drag(window);
    });
    frames(cx, 4);
    assert_eq!(
        crate::glide::live_lists(),
        Vec::<&str>::new(),
        "no list goes on sliding its rows over their new order"
    );
}

#[test]
fn another_conversation_opens_at_its_top_not_where_the_last_was_scrolled() {
    // Two conversations of many messages each, both taller than the reader.
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for (thread, newest) in [("long", now - 10_000), ("next", now - 600_000)] {
        for k in 0..40 {
            let message = format!("{thread}{k}");
            fake.add_message(thread, &message, &["INBOX"], newest - 1_000 * (40 - k));
        }
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_the_top(cx);
    let offset = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            f32::from(hitechcloudmail.reader_scroll.offset().y)
        })
    };
    // A short window, so each is taller than the reader.
    cx.simulate_resize(gpui::size(px(1280.), px(360.)));
    cx.run_until_parked();
    // Scrolled part-way down the first.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail
            .reader_scroll
            .set_offset(gpui::point(px(0.), px(-60.)));
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(
        offset(&hitechcloudmail, cx),
        -60.,
        "the first stays where it was scrolled"
    );

    // The next one, as Done opens it after the last: at its top.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.selected = 1;
        hitechcloudmail.open_selected(cx);
    });
    cx.run_until_parked();
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.mails[1].loaded));
    assert_eq!(offset(&hitechcloudmail, cx), 0., "opens at its top");
}

/// Trash as `pending` shows it before Trash is listed again.
fn trash_from_pending(hitechcloudmail: &mut HiTechCloudMail) -> Vec<Mail> {
    let shown = hitechcloudmail.account_id.clone();
    let mut trash = Vec::new();
    hitechcloudmail.pending.apply(
        View::Trash,
        &shown,
        &mut trash,
        false,
        |_| false,
        |m| m.account.clone().unwrap_or_else(|| shown.clone()),
        |_| true,
    );
    trash
}

/// Trashes `ids`, loaded with some HTML, from the inbox of an account whose store is open.
fn trash_loaded<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: Arc<Fake>,
    ids: &[&str],
) -> (
    OneApp,
    Entity<HiTechCloudMail>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, _ids, hitechcloudmail, cx) = launched_with(app, std::slice::from_ref(&fake));
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        for m in &mut hitechcloudmail.mails {
            m.row.html = Some("<p>a long email</p>".into());
            m.row.loaded = true;
        }
    });
    pick(&hitechcloudmail, cx, ids);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.remove_picked(mail::Change::Trash, cx)
    });
    (one, hitechcloudmail, cx)
}

#[test]
fn a_trashed_thread_the_store_has_shows_in_trash_without_its_text() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    fake.add(Fake::thread("t2", &["INBOX"], now - 120_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = trash_loaded(&mut app, fake, &["t1", "t2"]);
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        assert!(
            hitechcloudmail.db_of(&hitechcloudmail.account_id).is_some(),
            "the store is open"
        );
        // The rows on screen, kept for Undo, still have theirs.
        assert!(hitechcloudmail.mails.iter().all(|m| m.html.is_some()));
        let trash = trash_from_pending(hitechcloudmail);
        let ids: Vec<_> = trash.iter().filter_map(|m| m.id.as_deref()).collect();
        assert_eq!(ids, ["t1", "t2"]);
        assert!(trash.iter().all(|m| m.html.is_none() && !m.loaded));
    });
    // Opened there, it is read again.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::Trash, cx)
    });
    cx.run_until_parked();
    open_the_top(cx);
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let mail = &hitechcloudmail.mails[hitechcloudmail.selected];
        assert_eq!(mail.id.as_deref(), Some("t1"));
        assert!(mail.loaded, "its text is read again");
    });
}

#[gpui::test]
fn a_trashed_thread_the_store_does_not_have_keeps_its_text_for_trash(
    app: &mut gpui::TestAppContext,
) {
    let fake = Fake::new("me@example.com");
    // Older than the window the store keeps: opened offline, nothing could read it again.
    fake.add(Fake::thread("t1", &["INBOX"], 1_000));
    fake.add(Fake::thread("t2", &["INBOX"], 2_000));
    let (_one, hitechcloudmail, cx) = signed_in(app, fake);
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        for m in &mut hitechcloudmail.mails {
            m.row.html = Some("<p>a long email</p>".into());
            m.row.loaded = true;
        }
    });
    pick(&hitechcloudmail, cx, &["t1", "t2"]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.remove_picked(mail::Change::Trash, cx)
    });
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        let trash = trash_from_pending(hitechcloudmail);
        assert_eq!(trash.len(), 2);
        assert!(trash.iter().all(|m| m.html.is_some() && m.loaded));
    });
}

#[test]
fn a_thread_made_up_for_a_new_draft_keeps_its_text_for_trash() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        assert!(
            hitechcloudmail.db_of(&hitechcloudmail.account_id).is_some(),
            "the store is open"
        );
        // Its messages are only in memory.
        let mut draft = hitechcloudmail.mails[0].clone();
        draft.id = Some("hitechcloud-mail-draft-1".into());
        draft.row.html = Some("<p>a draft</p>".into());
        draft.row.loaded = true;
        let account = hitechcloudmail.account_id.clone();
        hitechcloudmail.reflect(&account, &draft, mail::Change::Trash);
        let trash = trash_from_pending(hitechcloudmail);
        assert_eq!(trash.len(), 1);
        assert!(trash[0].html.is_some() && trash[0].loaded);
    });
}

/// Opens the first thread, with the switch `on` and exactly the rows in `unread` unread.
fn space_setup(
    cx: &mut gpui::VisualTestContext,
    hitechcloudmail: &Entity<HiTechCloudMail>,
    on: bool,
    unread: &[usize],
) -> Vec<usize> {
    cx.simulate_keystrokes("j");
    hitechcloudmail.update(cx, |n, cx| {
        n.settings.space_next_unread = on;
        let rows = n.visible();
        let open = n.selected;
        for &row in &rows {
            n.mails[row].unread =
                row != open && unread.contains(&rows.iter().position(|r| *r == row).unwrap());
        }
        cx.notify();
        rows
    })
}

#[test]
fn space_at_the_bottom_opens_the_next_unread() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    // The reader has nothing to scroll in a test, so it is at its bottom.
    let rows = space_setup(cx, &hitechcloudmail, true, &[3]);
    let first = hitechcloudmail.read_with(cx, |n, _| n.selected);
    assert_eq!(first, rows[0]);
    cx.simulate_keystrokes("space");
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.selected),
        rows[3],
        "skips read ones"
    );
}

#[test]
fn space_with_the_switch_off_opens_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let rows = space_setup(cx, &hitechcloudmail, false, &[1]);
    cx.simulate_keystrokes("space");
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.selected), rows[0]);
}

#[test]
fn space_with_no_unread_below_stays_and_does_not_wrap() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    // The only unread one is above the open one.
    let rows = space_setup(cx, &hitechcloudmail, true, &[]);
    hitechcloudmail.update(cx, |n, cx| {
        n.open(rows[2]);
        n.mails[rows[0]].unread = true;
        cx.notify();
    });
    cx.simulate_keystrokes("space");
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.selected), rows[2]);
}

#[test]
fn space_with_several_picked_opens_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let rows = space_setup(cx, &hitechcloudmail, true, &[2]);
    hitechcloudmail.update(cx, |n, cx| {
        n.picked.insert(rows[0]);
        n.picked.insert(rows[1]);
        cx.notify();
    });
    cx.simulate_keystrokes("space");
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.selected), rows[0]);
}

#[test]
fn a_row_names_two_people_the_user_last_and_counts_the_rest() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let person = |name: &str, address: &str| mail::Person {
        name: name.into(),
        address: address.into(),
    };
    let names = hitechcloudmail.update(cx, |hitechcloudmail, _| {
        let me = hitechcloudmail
            .own_addresses(&hitechcloudmail.account_id)
            .remove(0);
        let mut m = crate::data::Mail::default();
        m.cast.senders = vec![
            person("Me", &me),
            person("Ana Lima", "ana@x.test"),
            person("Ben Ode", "ben@x.test"),
            person("Cy", "cy@x.test"),
        ];
        m.cast.recipients = vec![person("Me", &me.to_uppercase())];
        hitechcloudmail.mailbox = View::Inbox;
        let inbox = hitechcloudmail.row_names(&m);
        hitechcloudmail.mailbox = View::Sent;
        let sent = hitechcloudmail.row_names(&m);
        m.cast.recipients.insert(0, person("", "dee@x.test"));
        let shared = hitechcloudmail.row_names(&m);
        [inbox, sent, shared]
    });
    let shown =
        |(names, more): &(gpui::SharedString, Option<String>)| (names.to_string(), more.clone());
    assert_eq!(
        names.each_ref().map(shown),
        [
            ("Ana, Ben".into(), Some("+2".into())),
            ("Me".into(), None),
            ("dee, Me".into(), None),
        ]
    );
}

/// A mailbox just shown, nothing open, with the switch on and only the fourth and fifth
/// rows unread.
fn space_idle(
    cx: &mut gpui::VisualTestContext,
    hitechcloudmail: &Entity<HiTechCloudMail>,
) -> Vec<usize> {
    hitechcloudmail.update(cx, |n, cx| {
        n.settings.space_next_unread = true;
        let rows = n.visible();
        for (at, &row) in rows.iter().enumerate() {
            n.mails[row].unread = at == 3 || at == 4;
        }
        cx.notify();
        rows
    })
}

#[test]
fn space_with_nothing_open_opens_the_lit_first_unread() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let rows = space_idle(cx, &hitechcloudmail);
    hitechcloudmail.read_with(cx, |n, _| {
        assert_eq!(n.space_start(), Some(rows[3]), "lit");
        assert!(n.reader_waits(), "not opened");
        assert!(n.mails[rows[3]].unread, "not marked read");
    });
    cx.simulate_keystrokes("space");
    hitechcloudmail.read_with(cx, |n, _| {
        assert_eq!(n.selected, rows[3]);
        assert!(!n.reader_waits(), "opened");
    });
}

#[test]
fn j_with_nothing_open_starts_at_the_lit_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let rows = space_idle(cx, &hitechcloudmail);
    cx.simulate_keystrokes("j");
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.selected), rows[3]);
}

#[test]
fn space_with_no_split_opens_the_lit_first_unread_in_the_lists_place() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    hitechcloudmail.update(cx, |n, _| {
        n.look.no_split = true;
        n.reset_list();
    });
    let rows = space_idle(cx, &hitechcloudmail);
    cx.simulate_keystrokes("space");
    hitechcloudmail.read_with(cx, |n, _| {
        assert_eq!(n.selected, rows[3]);
        assert!(!n.list_fills(), "the conversation is shown");
    });
}

#[test]
fn back_does_not_go_to_the_row_lit_in_an_idle_pane() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    // Nothing open; a row clicked; the pane idle again.
    let row = hitechcloudmail.update(cx, |n, cx| {
        let row = n.visible()[3];
        n.click_row(row, gpui::Modifiers::none(), 1, cx);
        row
    });
    cx.simulate_keystrokes("escape");
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(!n.can_go_back(), "nowhere to go back to")
    });
    cx.dispatch_action(Back);
    cx.dispatch_action(Forward);
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(n.reader_waits(), "nothing opened");
        assert_eq!(n.selected, row);
    });
}

/// Back from an idle pane opens the conversation before; forward from there has nowhere to
/// go, as the row that was lit was never open.
#[test]
fn forward_does_not_go_to_the_row_lit_in_an_idle_pane() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    cx.simulate_keystrokes("j");
    cx.simulate_keystrokes("j");
    let shown = hitechcloudmail.update(cx, |n, _| {
        assert!(n.can_go_back());
        n.reader_idle = true;
        n.selected
    });
    cx.dispatch_action(Back);
    hitechcloudmail.read_with(cx, |n, _| {
        assert_ne!(n.selected, shown);
        assert!(!n.can_go_forward(), "the lit row was not open");
    });
}

#[test]
fn the_mouses_back_and_forward_buttons_go_back_and_forward() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let press = |cx: &mut gpui::VisualTestContext, back: bool| {
        let direction = if back {
            gpui::NavigationDirection::Back
        } else {
            gpui::NavigationDirection::Forward
        };
        let (at, button) = (
            gpui::point(px(600.), px(300.)),
            MouseButton::Navigate(direction),
        );
        cx.simulate_mouse_down(at, button, gpui::Modifiers::none());
        cx.simulate_mouse_up(at, button, gpui::Modifiers::none());
    };
    // Nothing open and nowhere to go: nothing opens, so nothing is read.
    press(cx, true);
    press(cx, false);
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.reader_waits()),
        "nothing opened"
    );
    // Beside the list: as ⌘[ and ⌘].
    cx.simulate_keystrokes("j");
    let first = hitechcloudmail.read_with(cx, |n, _| n.selected);
    cx.simulate_keystrokes("j");
    let next = hitechcloudmail.read_with(cx, |n, _| n.selected);
    press(cx, true);
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.selected), first);
    press(cx, false);
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.selected), next);
    // No split: from the open conversation to the list, and forward into it again.
    hitechcloudmail.update(cx, |n, cx| {
        n.look.no_split = true;
        n.show_list(false, cx);
    });
    cx.run_until_parked();
    press(cx, true);
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.list_fills()),
        "back to the list"
    );
    press(cx, false);
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(!n.list_fills(), "the conversation again");
        assert_eq!(n.selected, next);
    });
    // On the list, Back goes nowhere, and Forward only into what Back left.
    press(cx, true);
    press(cx, true);
    hitechcloudmail.read_with(cx, |n, _| assert!(n.list_fills() && n.selected == next));
    hitechcloudmail.update(cx, |n, cx| n.show_list(true, cx));
    press(cx, false);
    assert!(hitechcloudmail.read_with(cx, |n, _| n.list_fills()));
}

#[test]
fn space_with_nothing_open_and_nothing_unread_does_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let rows = space_idle(cx, &hitechcloudmail);
    hitechcloudmail.update(cx, |n, _| {
        for &row in &rows {
            n.mails[row].unread = false;
        }
    });
    cx.simulate_keystrokes("space");
    assert!(hitechcloudmail.read_with(cx, |n, _| n.reader_waits()));
}

#[test]
fn space_with_nothing_open_opens_the_top_row_when_it_is_the_unread_one() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    let rows = space_idle(cx, &hitechcloudmail);
    hitechcloudmail.update(cx, |n, _| {
        for (at, &row) in rows.iter().enumerate() {
            n.mails[row].unread = at == 0;
        }
    });
    cx.simulate_keystrokes("space");
    hitechcloudmail.read_with(cx, |n, _| {
        assert_eq!(n.selected, rows[0]);
        assert!(!n.reader_waits(), "opened");
    });
}

#[test]
fn a_docked_reply_shows_the_start_of_the_message_it_answers_not_the_threads_end() {
    // A thread of a few messages whose latest is long, taller than the reader.
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for k in 0..6 {
        fake.add_message(
            "long",
            &format!("long{k}"),
            &["INBOX"],
            now - 1_000 * (6 - k),
        );
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_the_top(cx);
    cx.simulate_resize(gpui::size(px(1280.), px(800.)));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let paragraphs = (0..60)
            .map(|k| format!("Line {k} of a message long enough to scroll."))
            .collect();
        hitechcloudmail.mails[hitechcloudmail.selected].body =
            crate::rich::from_text(paragraphs).into();
        cx.notify();
    });
    cx.run_until_parked();
    let scroll = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            (
                f32::from(hitechcloudmail.reader_scroll.offset().y),
                f32::from(hitechcloudmail.reader_scroll.max_offset().y),
            )
        })
    };
    assert_eq!(scroll(&hitechcloudmail, cx).0, 0., "opens at its top");

    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.compose_docked()),
        "docked"
    );
    let (offset, max) = scroll(&hitechcloudmail, cx);
    assert!(offset < 0., "brought down to the latest message ({offset})");
    assert!(
        offset > -max + 100.,
        "its start in view, not the thread's end ({offset} of {max})"
    );
}

#[test]
fn a_docked_reply_to_a_single_message_leaves_it_where_it_was_read() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add_message("one", "one0", &["INBOX"], now - 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_the_top(cx);
    cx.simulate_resize(gpui::size(px(1280.), px(800.)));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let paragraphs = (0..60)
            .map(|k| format!("Line {k} of a message long enough to scroll."))
            .collect();
        hitechcloudmail.mails[hitechcloudmail.selected].body =
            crate::rich::from_text(paragraphs).into();
        cx.notify();
    });
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.compose_docked()),
        "docked"
    );
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(
            f32::from(n.reader_scroll.max_offset().y) > 0.,
            "taller than the reader"
        );
        assert_eq!(
            f32::from(n.reader_scroll.offset().y),
            0.,
            "still at its start"
        );
        assert!(!n.reader_to_latest.get(), "nothing left to bring later");
    });
}

/// With the sidebar hidden the pointer is followed for the edge only while the window is
/// active: in the background nothing wakes the app for it until the window is active again.
#[test]
fn the_hidden_sidebar_follows_the_pointer_only_while_the_window_is_active() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) =
        launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    cx.update(|window, _| window.activate_window());
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.sidebar_open = false;
        cx.notify();
    });
    cx.run_until_parked();
    let watching =
        |cx: &mut gpui::VisualTestContext| hitechcloudmail.read_with(cx, |n, _| n.watching_edge);
    assert!(watching(cx));

    cx.deactivate_window();
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(!watching(cx));

    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert!(watching(cx));
}

/// What the open composer is writing: (to, subject, text).
fn writing(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Option<(String, String, String)> {
    hitechcloudmail.read_with(cx, |n, cx| {
        let out = n.compose.as_ref()?.outgoing(cx);
        Some((out.to, out.subject, out.body))
    })
}

/// The subjects of the drafts the server keeps.
fn draft_subjects(fake: &Fake) -> Vec<String> {
    let mut subjects: Vec<String> = fake
        .drafts
        .lock()
        .unwrap()
        .values()
        .map(|d| d.subject.clone())
        .collect();
    subjects.sort();
    subjects
}

#[test]
fn a_new_message_takes_the_place_of_the_one_being_written_and_undo_brings_it_back() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // ⌘N while writing it.
    cx.dispatch_action(Compose);
    cx.run_until_parked();
    assert_eq!(
        writing(&hitechcloudmail, cx),
        Some((String::new(), String::new(), String::new())),
        "a new, empty message"
    );
    wait(cx, Duration::from_secs(1));
    assert_eq!(
        draft_subjects(&fake),
        ["Lunch"],
        "the other saved to Drafts"
    );
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.undo_window.is_some()),
        "with Undo"
    );
    hitechcloudmail.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert_eq!(
        writing(&hitechcloudmail, cx),
        Some(mira().remove(0)),
        "back as it was"
    );
    // The new one had nothing in it: it was dropped, not saved.
    wait(cx, Duration::from_secs(5));
    assert_eq!(draft_subjects(&fake), ["Lunch"]);
}

#[test]
fn an_empty_message_gives_way_to_a_new_one_without_a_draft_or_undo() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    cx.simulate_keystrokes("c");
    cx.run_until_parked();
    let first = hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial));
    cx.dispatch_action(Compose);
    cx.run_until_parked();
    let second = hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial));
    assert!(second.is_some() && second != first, "a new one opened");
    wait(cx, Duration::from_secs(5));
    assert!(fake.drafts.lock().unwrap().is_empty());
    assert!(hitechcloudmail.read_with(cx, |n, _| n.undo_window.is_none() && n.replaced.is_none()));
}

#[test]
fn an_answer_to_another_message_takes_the_place_of_the_open_reply() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let open = |thread: &'static str,
                hitechcloudmail: &Entity<HiTechCloudMail>,
                cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |n, cx| {
            let account = n.account_id.clone();
            assert!(n.open_listed(&account, thread, cx), "{thread} is listed");
        });
        wait(cx, Duration::from_secs(1));
    };
    open("t1", &hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("About t1");
    cx.run_until_parked();
    let reply = hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial));

    // R again on the message it answers: the reply stays as it is.
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial)),
        reply
    );
    assert!(writing(&hitechcloudmail, cx).is_some_and(|w| w.2.starts_with("About t1")));

    // R on another conversation's message: the reply to it, the first one in Drafts.
    open("t2", &hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let (to, subject, text) = writing(&hitechcloudmail, cx).expect("a reply");
    assert_eq!(
        (to.as_str(), subject.as_str()),
        ("t2@example.com", "Re: Subject t2")
    );
    assert!(!text.contains("About t1"), "{text}");
    wait(cx, Duration::from_secs(1));
    assert_eq!(draft_subjects(&fake), ["Re: Subject t1"]);

    // F on the message being answered: the same draft, made a forward.
    cx.simulate_input("About t2");
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Forward, cx));
    cx.run_until_parked();
    assert_eq!(
        writing(&hitechcloudmail, cx).map(|w| w.1),
        Some("Fwd: Subject t2".into())
    );
    wait(cx, Duration::from_secs(5));
    assert_eq!(draft_subjects(&fake), ["Fwd: Subject t2", "Re: Subject t1"]);
}

#[test]
fn an_untouched_reply_gives_way_to_another_without_draft_saved_or_undo() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let open = |thread: &'static str,
                hitechcloudmail: &Entity<HiTechCloudMail>,
                cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |n, cx| {
            let account = n.account_id.clone();
            assert!(n.open_listed(&account, thread, cx), "{thread} is listed");
        });
        wait(cx, Duration::from_secs(1));
    };
    open("t1", &hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    // R on another message, nothing typed in the first reply: Close would drop it, so
    // nothing is said to be saved and Undo has nothing to bring back.
    open("t2", &hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let reply = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        writing(hitechcloudmail, cx).map(|(to, subject, _)| (to, subject))
    };
    let t2 = Some(("t2@example.com".to_string(), "Re: Subject t2".to_string()));
    assert_eq!(reply(&hitechcloudmail, cx), t2);
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.undo_window.is_none() && n.replaced.is_none()),
        "no Draft saved"
    );
    hitechcloudmail.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert_eq!(reply(&hitechcloudmail, cx), t2, "the new reply stays");
    wait(cx, Duration::from_secs(5));
    assert!(fake.drafts.lock().unwrap().is_empty(), "nothing saved");
}

#[test]
fn with_compose_in_window_on_new_messages_and_replies_open_in_their_own_window() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    hitechcloudmail.update(cx, |n, _| n.settings.compose_in_window = true);
    let own = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| n.compose_host.filter(|_| n.compose_detached))
    };
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    cx.run_until_parked();
    let first = own(&hitechcloudmail, cx).expect("a new message in a window of its own");
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t2", cx), "t2 is listed");
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let second = own(&hitechcloudmail, cx).expect("a reply in a window of its own");
    assert_ne!(first, second, "a window of its own each time");
    let to = hitechcloudmail.update(cx, |n, cx| {
        n.on_desk(Some(second), cx, |n, cx| {
            n.compose.as_ref().map(|c| c.recipients(Field::To, cx))
        })
    });
    assert_eq!(to.as_deref(), Some("t2@example.com"));
}

#[test]
fn cmd_n_in_a_composers_own_window_writes_the_new_message_in_the_main_window() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    hitechcloudmail.update(cx, |n, cx| n.detach_compose(cx));
    cx.run_until_parked();
    let own = hitechcloudmail
        .read_with(cx, |n, _| n.compose_host.filter(|_| n.compose_detached))
        .expect("in a window of its own");
    // That window has the keyboard: ⌘N or the Dock (`system_events`) acts on its desk.
    cx.cx
        .update_window(own, |_, window, _| window.activate_window())
        .expect("its window is open");
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| {
        assert_eq!(n.desk_at, Some(own), "its desk in use");
        n.open_compose_from(ComposeKind::New, None, cx);
    });
    cx.run_until_parked();
    let mut written = |key: Option<gpui::AnyWindowHandle>| {
        hitechcloudmail.update(cx, |n, cx| {
            n.on_desk(key, cx, |n, cx| {
                n.compose.as_ref().map(|c| c.outgoing(cx).subject)
            })
        })
    };
    assert_eq!(written(Some(own)), Some("Lunch".into()), "left as it is");
    assert_eq!(
        written(None),
        Some(String::new()),
        "the new one in the main window"
    );
}

#[test]
fn r_outside_the_reply_being_written_answers_but_typed_in_it_is_text() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    // Typed in the reply, the keys are its text.
    cx.simulate_keystrokes("a r f");
    cx.run_until_parked();
    assert!(writing(&hitechcloudmail, cx).is_some_and(|w| w.2.starts_with("arf")));
    // The keyboard out of it (an email clicked), on another thread: R answers that one.
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t2", cx), "t2 is listed");
    });
    wait(cx, Duration::from_secs(1));
    let focus = hitechcloudmail.read_with(cx, |n, _| n.focus.clone());
    cx.update(|window, cx| window.focus(&focus, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("r");
    cx.run_until_parked();
    assert_eq!(
        writing(&hitechcloudmail, cx).map(|w| w.1),
        Some("Re: Subject t2".into())
    );
    wait(cx, Duration::from_secs(1));
    assert_eq!(draft_subjects(&fake), ["Re: Subject t1"]);
}

/// t1 open, from its sender to me and Ana, with Bo on Cc: Reply answers the sender, Reply
/// all Ana and Bo too.
fn t1_to_several(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) {
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| {
        let person = |address: &str| mail::Person {
            name: String::new(),
            address: address.to_string(),
        };
        let header = &mut n.mails[n.selected].header;
        header.from = person("t1@example.com");
        header.to = vec![person("me@example.com"), person("ana@example.com")];
        header.cc = vec![person("bo@example.com")];
        cx.notify();
    });
}

/// The open composer's pills: To, Cc, Bcc.
fn pills(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> [Vec<String>; 3] {
    hitechcloudmail.read_with(cx, |n, _| {
        n.compose.as_ref().expect("a composer").chips.clone()
    })
}

#[test]
fn reply_all_in_the_composer_adds_everyone_and_reply_takes_out_only_those() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    t1_to_several(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Sounds good");
    cx.run_until_parked();
    assert_eq!(
        pills(&hitechcloudmail, cx),
        [vec!["t1@example.com".to_string()], vec![], vec![]]
    );

    // Its switch: Reply all.
    hitechcloudmail.update(cx, |n, cx| n.switch_reply(true, cx));
    cx.run_until_parked();
    assert_eq!(
        pills(&hitechcloudmail, cx),
        [
            vec!["t1@example.com".to_string(), "ana@example.com".to_string()],
            vec!["bo@example.com".to_string()],
            vec![]
        ]
    );
    assert!(hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.show_cc)));
    // Someone added by hand meanwhile stays when it goes back to Reply.
    hitechcloudmail.update(cx, |n, cx| {
        if let Some(c) = &mut n.compose {
            c.chips[1].push("cy@example.com".into());
        }
        n.switch_reply(false, cx);
    });
    cx.run_until_parked();
    assert_eq!(
        pills(&hitechcloudmail, cx),
        [
            vec!["t1@example.com".to_string()],
            vec!["cy@example.com".to_string()],
            vec![]
        ]
    );
    assert!(
        writing(&hitechcloudmail, cx).is_some_and(|w| w.2.starts_with("Sounds good")),
        "what was written stays"
    );
}

#[test]
fn the_cc_and_bcc_shortcut_hides_them_again_only_while_they_are_empty() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    let shown = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.show_cc))
    };
    cx.simulate_keystrokes("c");
    cx.run_until_parked();
    cx.simulate_keystrokes("alt-t");
    cx.run_until_parked();
    assert!(shown(cx));
    // From Cc, hiding them takes the keyboard to To.
    cx.simulate_keystrokes("alt-t");
    cx.run_until_parked();
    assert!(!shown(cx));
    cx.simulate_input("ana@example.com");
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert_eq!(pills(&hitechcloudmail, cx)[0], ["ana@example.com"]);
    // From the subject, they come and go, and with someone in Cc they stay.
    cx.simulate_keystrokes("alt-t");
    cx.simulate_input("bo@example.com");
    cx.simulate_keystrokes("tab tab alt-t");
    cx.run_until_parked();
    assert!(shown(cx));
    assert_eq!(pills(&hitechcloudmail, cx)[1], ["bo@example.com"]);
}

fn folded(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) -> bool {
    hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.folded))
}

#[test]
fn a_reply_opens_with_its_address_fields_folded_into_one_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    t1_to_several(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::ReplyAll, cx));
    cx.run_until_parked();
    assert!(folded(&hitechcloudmail, cx));
    let row = cx.debug_bounds("compose-recipients").expect("the row");
    assert!(cx.debug_bounds("recipient-0-0").is_none());
    assert!(cx.debug_bounds("reply-kind").is_some(), "the switch stays");
    let everyone = pills(&hitechcloudmail, cx);
    assert_eq!(everyone[1], ["bo@example.com"]);
    // Pressed, the fields are back, with the keyboard in To.
    cx.simulate_click(row.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    assert!(!folded(&hitechcloudmail, cx));
    assert!(cx.debug_bounds("recipient-1-0").is_some());
    cx.simulate_input("cy@example.com");
    // Folded again, what was typed is a recipient too, and nobody is lost.
    let fold = cx.debug_bounds("compose-fold").expect("the arrow");
    cx.simulate_click(fold.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    assert!(folded(&hitechcloudmail, cx));
    let mut with_cy = everyone;
    with_cy[0].push("cy@example.com".into());
    assert_eq!(pills(&hitechcloudmail, cx), with_cy);
    // Clicking the fold arrow while folded opens the fields again.
    let fold = cx.debug_bounds("compose-fold").expect("the arrow");
    cx.simulate_click(fold.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    assert!(!folded(&hitechcloudmail, cx));
}

#[test]
fn the_keyboard_opens_and_refolds_a_replys_address_fields() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    t1_to_several(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(folded(&hitechcloudmail, cx));
    // The Cc and Bcc shortcut goes to Cc.
    cx.simulate_keystrokes("alt-t");
    cx.run_until_parked();
    assert!(!folded(&hitechcloudmail, cx));
    cx.simulate_input("cy@example.com");
    // Shift-Tab from To lands on the fold arrow; Return folds the fields back up.
    hitechcloudmail.update(cx, |n, cx| n.focus_field(Field::To, None, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-tab enter");
    cx.run_until_parked();
    assert!(folded(&hitechcloudmail, cx));
    assert_eq!(pills(&hitechcloudmail, cx)[1], ["cy@example.com"]);
    // Shift-Tab from Subject lands on the fold arrow; Space opens the fields into To.
    hitechcloudmail.update(cx, |n, cx| n.focus_field(Field::Subject, None, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    assert!(
        folded(&hitechcloudmail, cx),
        "Tab stops on the fold arrow without unfolding"
    );
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(!folded(&hitechcloudmail, cx));
    // Fold again via keyboard, then Up from Subject unfolds into To.
    cx.simulate_keystrokes("shift-tab enter");
    cx.run_until_parked();
    assert!(folded(&hitechcloudmail, cx));
    hitechcloudmail.update(cx, |n, cx| n.focus_field(Field::Subject, None, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("up");
    cx.run_until_parked();
    assert!(!folded(&hitechcloudmail, cx));
    let to = hitechcloudmail.read_with(cx, |n, cx| {
        n.compose
            .as_ref()
            .expect("a composer")
            .to
            .read(cx)
            .focus_handle(cx)
    });
    let to_focused = cx.update(|window, _| to.is_focused(window));
    assert!(to_focused, "Up from Subject lands focus in To");
}

#[test]
fn only_a_reply_folds_its_address_fields() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    t1_to_several(&hitechcloudmail, cx);
    // A new message opens unfolded with no fold toggle.
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    cx.run_until_parked();
    assert!(!folded(&hitechcloudmail, cx));
    assert!(cx.debug_bounds("compose-fold").is_none());

    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(folded(&hitechcloudmail, cx));
    // A forward has nobody yet: its fields show.
    hitechcloudmail.update(cx, |n, cx| n.switch_answer(ComposeKind::Forward, cx));
    cx.run_until_parked();
    assert!(!folded(&hitechcloudmail, cx));
    assert!(cx.debug_bounds("compose-fold").is_none());
}

#[test]
fn a_folded_reply_keeps_from_visible_with_two_accounts() {
    let now = chrono::Utc::now().timestamp_millis();
    let a = Fake::new("one@example.com");
    a.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    let b = Fake::new("two@example.com");
    b.add(Fake::thread("t2", &["INBOX"], now - 120_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, &[a, b]);
    cx.run_until_parked();
    open_the_top(cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(folded(&hitechcloudmail, cx));
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.can_change_from()),
        "two accounts allow changing From"
    );
    assert!(
        cx.debug_bounds("compose-from").is_some(),
        "From stays visible when the user can choose an account (recipients={:?}, fold={:?})",
        cx.debug_bounds("compose-recipients"),
        cx.debug_bounds("compose-fold"),
    );
    assert!(cx.debug_bounds("compose-recipients").is_some());
    assert!(cx.debug_bounds("compose-fold").is_some());
}

#[test]
fn reply_all_always_bcc_and_invalid_text_keep_recipients_visible() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    t1_to_several(&hitechcloudmail, cx);
    // Switching from Reply to Reply All adds recipients and unfolds.
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(folded(&hitechcloudmail, cx));
    hitechcloudmail.update(cx, |n, cx| n.switch_reply(true, cx));
    cx.run_until_parked();
    assert!(
        !folded(&hitechcloudmail, cx),
        "Reply All unfolds to show added recipients"
    );

    // Switching Reply All -> Reply when To becomes empty unfolds instead of showing an empty row.
    hitechcloudmail.update(cx, |n, cx| {
        let composer = n.compose.as_mut().expect("a composer");
        // Remove the original sender and move the Reply-All recipient into To, then fold.
        composer.chips[0] = vec!["bo@example.com".into()];
        composer.chips[1].clear();
        n.fold_recipients(cx);
    });
    cx.run_until_parked();
    assert!(folded(&hitechcloudmail, cx));
    hitechcloudmail.update(cx, |n, cx| n.switch_reply(false, cx));
    cx.run_until_parked();
    assert!(!folded(&hitechcloudmail, cx));

    // Invalid un-chipified text in Cc prevents folding.
    hitechcloudmail.update(cx, |n, cx| {
        let composer = n.compose.as_mut().expect("a composer");
        composer.chips[0] = vec!["t1@example.com".into()];
        composer.show_cc = true;
        composer.cc.update(cx, |input, cx| {
            input.set("not-an-address".into(), usize::MAX, cx)
        });
        n.fold_recipients(cx);
    });
    cx.run_until_parked();
    assert!(
        !folded(&hitechcloudmail, cx),
        "invalid Cc text keeps the fields open"
    );

    // Always Bcc opens a new reply unfolded so Bcc is visible.
    hitechcloudmail.update(cx, |n, cx| n.close_compose(cx));
    cx.run_until_parked();
    always_bcc(&hitechcloudmail, cx, &["audit@example.com"]);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(
        !folded(&hitechcloudmail, cx),
        "Always Bcc keeps the reply unfolded"
    );
    assert_eq!(pills(&hitechcloudmail, cx)[2], ["audit@example.com"]);
}

#[test]
fn a_forward_made_a_reply_keeps_its_address_fields_open() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    t1_to_several(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Forward, cx));
    cx.run_until_parked();
    // The keyboard is in To: folded, what is typed would go nowhere.
    hitechcloudmail.update(cx, |n, cx| n.switch_answer(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(!folded(&hitechcloudmail, cx));
    cx.simulate_input("cy@example.com, ");
    cx.run_until_parked();
    assert_eq!(
        pills(&hitechcloudmail, cx)[0],
        ["t1@example.com", "cy@example.com"]
    );
}

#[test]
fn a_reply_to_nobody_does_not_fold() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    t1_to_several(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| {
        n.focus_field(Field::To, None, cx);
        n.compose.as_mut().expect("a composer").chips[0].clear();
        n.fold_recipients(cx);
    });
    cx.run_until_parked();
    assert!(!folded(&hitechcloudmail, cx));
}

#[test]
fn a_folded_reply_back_from_its_own_window_has_the_keyboard_in_the_message() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    t1_to_several(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| n.toggle_compose_window(cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| {
        assert!(n.compose_detached, "in its own window");
        n.toggle_compose_window(cx);
        let composer = n.compose.as_ref().expect("a composer");
        let to = composer.to.read(cx).focus_handle(cx);
        assert!(composer.folded);
        assert!(n.pending_focus.is_some() && n.pending_focus != Some(to));
    });
}

/// Always Bcc for the account shown (Settings › Composing › Addresses).
fn always_bcc(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
    addresses: &[&str],
) {
    hitechcloudmail.update(cx, |n, _| {
        let id = n.account_id.clone();
        let addresses: Vec<String> = addresses.iter().map(|a| a.to_string()).collect();
        n.settings.set_always_bcc_of(&id, &addresses);
    });
}

#[test]
fn always_bcc_goes_on_new_messages_and_replies_once() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    always_bcc(&hitechcloudmail, cx, &["crm@example.com", "t1@example.com"]);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    cx.run_until_parked();
    assert_eq!(
        pills(&hitechcloudmail, cx)[2],
        ["crm@example.com", "t1@example.com"]
    );
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.show_cc)),
        "Bcc shows what goes out"
    );
    // A reply to t1 is to t1 already: only the other one goes as Bcc.
    open_the_top(cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert_eq!(pills(&hitechcloudmail, cx)[0], ["t1@example.com"]);
    assert_eq!(pills(&hitechcloudmail, cx)[2], ["crm@example.com"]);
    // Made a forward, it goes to no one yet: both again.
    hitechcloudmail.update(cx, |n, cx| n.switch_answer(ComposeKind::Forward, cx));
    cx.run_until_parked();
    assert_eq!(
        pills(&hitechcloudmail, cx)[2],
        ["crm@example.com", "t1@example.com"]
    );
}

/// `write_new`'s message, with the Cc and Bcc row open (Always Bcc opens it): Tab from To
/// goes through Cc and Bcc, so Subject is gone to by itself.
fn write_with_bcc_open(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) {
    cx.simulate_keystrokes("c");
    cx.simulate_input("mira@example.com");
    hitechcloudmail.update(cx, |n, cx| n.focus_field(Field::Subject, None, cx));
    cx.run_until_parked();
    cx.simulate_input("Lunch");
    cx.simulate_keystrokes("tab");
    cx.simulate_input("See you at noon");
    cx.run_until_parked();
}

#[test]
fn always_bcc_taken_out_of_one_message_is_sent_without_it() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    always_bcc(&hitechcloudmail, cx, &["crm@example.com"]);
    write_with_bcc_open(&hitechcloudmail, cx);
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    let bcc = |fake: &Fake| -> Vec<String> {
        fake.sent
            .lock()
            .unwrap()
            .iter()
            .map(|m| m.bcc.clone())
            .collect()
    };
    assert_eq!(sent(&fake), mira());
    assert_eq!(bcc(&fake), ["crm@example.com"]);
    // The next one, with its Bcc pill taken out: to Mira alone.
    write_with_bcc_open(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| {
        if let Some(c) = &mut n.compose {
            c.chips[2].clear();
        }
        n.composer_changed(cx);
    });
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(bcc(&fake), ["crm@example.com", ""]);
}

#[test]
fn always_bcc_follows_the_account_from_changes_to() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    let lists = [
        vec!["crm@work.example".to_string()],
        vec!["me@home.example".to_string()],
    ];
    hitechcloudmail.update(cx, |n, _| {
        n.settings.set_always_bcc_of(&ids[0], &lists[0]);
        n.settings.set_always_bcc_of(&ids[1], &lists[1]);
    });
    hitechcloudmail.update(cx, |n, cx| n.open_compose_from(ComposeKind::New, None, cx));
    cx.run_until_parked();
    let from = hitechcloudmail
        .read_with(cx, |n, _| n.compose_from())
        .expect("a composer");
    let (now, other) = if from == ids[0] { (0, 1) } else { (1, 0) };
    assert_eq!(pills(&hitechcloudmail, cx)[2], lists[now]);
    // One added by hand stays; the first account's go, the other's come.
    hitechcloudmail.update(cx, |n, cx| {
        if let Some(c) = &mut n.compose {
            c.chips[2].push("cy@example.com".into());
        }
        n.set_compose_account(ids[other].clone(), None, cx);
    });
    cx.run_until_parked();
    let mut want = vec!["cy@example.com".to_string()];
    want.extend(lists[other].iter().cloned());
    assert_eq!(pills(&hitechcloudmail, cx)[2], want);
}

#[test]
fn a_and_r_on_the_message_being_answered_switch_its_reply_in_place() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    t1_to_several(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::ReplyAll, cx));
    cx.run_until_parked();
    let serial = hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial));
    assert_eq!(pills(&hitechcloudmail, cx)[1], ["bo@example.com"]);
    // Ana taken out (her pill's ×) and typed into To again: hers now, so Reply leaves her.
    hitechcloudmail.update(cx, |n, cx| {
        if let Some(c) = &mut n.compose {
            c.chips[0].retain(|a| a != "ana@example.com");
        }
        n.composer_changed(cx);
    });
    cx.simulate_input("Ana is in");
    hitechcloudmail.update(cx, |n, cx| {
        if let Some(c) = &mut n.compose {
            c.chips[0].push("ana@example.com".into());
        }
        n.composer_changed(cx);
        // R on the message: the same draft, as a reply.
        n.open_compose(ComposeKind::Reply, cx);
    });
    cx.run_until_parked();
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial)),
        serial,
        "the same draft"
    );
    assert_eq!(
        pills(&hitechcloudmail, cx),
        [
            vec!["t1@example.com".to_string(), "ana@example.com".to_string()],
            vec![],
            vec![]
        ],
        "Reply all's addresses gone, Ana's kept"
    );
    // A on it: everyone again, and no draft was put away.
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::ReplyAll, cx));
    cx.run_until_parked();
    assert_eq!(
        pills(&hitechcloudmail, cx),
        [
            vec!["t1@example.com".to_string(), "ana@example.com".to_string()],
            vec!["bo@example.com".to_string()],
            vec![]
        ]
    );
    assert!(hitechcloudmail.read_with(cx, |n, _| n.replaced.is_none()));
    wait(cx, Duration::from_secs(5));
    assert_eq!(
        draft_subjects(&fake),
        ["Re: Subject t1"],
        "one draft, saved as it was written"
    );
}

#[test]
fn a_reply_with_no_one_else_to_add_switches_to_forward_only() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.answer_kinds()))
            == Some(vec![ComposeKind::Reply, ComposeKind::Forward])
    );
}

#[test]
fn forward_in_the_switch_keeps_what_was_written_and_reply_all_brings_everyone_back() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    t1_to_several(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Have a look");
    cx.run_until_parked();
    let serial = hitechcloudmail.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial));

    // Forward: to no one yet, its subject a forward's, the reply headers gone.
    hitechcloudmail.update(cx, |n, cx| n.switch_answer(ComposeKind::Forward, cx));
    cx.run_until_parked();
    assert_eq!(pills(&hitechcloudmail, cx), <[Vec<String>; 3]>::default());
    let (to, subject, text) = writing(&hitechcloudmail, cx).expect("a forward");
    assert_eq!((to.as_str(), subject.as_str()), ("", "Fwd: Subject t1"));
    assert!(text.starts_with("Have a look"), "{text}");
    assert!(hitechcloudmail.read_with(cx, |n, _| {
        n.compose.as_ref().is_some_and(|c| {
            c.serial == serial.unwrap_or_default()
                && c.reply.is_none()
                && c.answer_kind() == Some(ComposeKind::Forward)
                && c.answer_kinds().len() == 3
        })
    }));

    // Reply all: everyone again, as a reply.
    hitechcloudmail.update(cx, |n, cx| n.switch_answer(ComposeKind::ReplyAll, cx));
    cx.run_until_parked();
    assert_eq!(
        pills(&hitechcloudmail, cx),
        [
            vec!["t1@example.com".to_string(), "ana@example.com".to_string()],
            vec!["bo@example.com".to_string()],
            vec![]
        ]
    );
    let (_, subject, text) = writing(&hitechcloudmail, cx).expect("a reply");
    assert_eq!(subject, "Re: Subject t1");
    assert!(text.starts_with("Have a look"), "{text}");
    assert!(hitechcloudmail.read_with(cx, |n, _| {
        n.compose.as_ref().is_some_and(|c| c.reply.is_some())
    }));
    // Reply from there takes out the others, as from any reply to all.
    hitechcloudmail.update(cx, |n, cx| n.switch_answer(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert_eq!(
        pills(&hitechcloudmail, cx),
        [vec!["t1@example.com".to_string()], vec![], vec![]]
    );
    wait(cx, Duration::from_secs(5));
    assert_eq!(draft_subjects(&fake), ["Re: Subject t1"], "one draft");
}

#[test]
fn a_forward_switched_to_a_reply_is_from_the_alias_its_message_was_sent_to() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    // An alias with a signature of its own, and one for the account's own address.
    let id = hitechcloudmail.update(cx, |n, _| {
        let id = n.account_id.clone();
        let account = n.settings.accounts.iter_mut().find(|a| a.id == id);
        let account = account.expect("the account shown");
        account
            .add_alias("team@example.com", "Team")
            .expect("an alias");
        let signatures = [
            ("me@example.com", "From me"),
            ("team@example.com", "From the team"),
        ];
        for (address, text) in signatures {
            let html = format!("<div>{text}</div>");
            n.settings.import_gmail_signature(&id, address, &html);
        }
        id
    });
    // t1, sent to the alias.
    hitechcloudmail.update(cx, |n, cx| {
        assert!(n.open_listed(&id, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| {
        let person = |address: &str| mail::Person {
            name: String::new(),
            address: address.to_string(),
        };
        let header = &mut n.mails[n.selected].header;
        header.from = person("t1@example.com");
        header.to = vec![person("team@example.com")];
        header.cc = Vec::new();
        cx.notify();
    });
    let from = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| {
            let composer = n.compose.as_ref().expect("a composer");
            let signature = composer.signature.as_ref().map(|(_, html)| html.clone());
            let address = composer.from.as_ref().map(|p| p.address.clone());
            (address, signature.unwrap_or_default())
        })
    };

    // A forward starts from the account's own address; switched to Reply, it is from the
    // alias the message was sent to, with the alias's signature, as R would have made it.
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Forward, cx));
    cx.run_until_parked();
    let (address, signature) = from(cx);
    assert_eq!(address, None);
    assert!(signature.contains("From me"), "{signature}");
    hitechcloudmail.update(cx, |n, cx| n.switch_answer(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let (address, signature) = from(cx);
    assert_eq!(address.as_deref(), Some("team@example.com"));
    assert!(signature.contains("From the team"), "{signature}");

    // From picked by hand stays through Forward and back to Reply.
    hitechcloudmail.update(cx, |n, cx| n.set_compose_account(id.clone(), None, cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| n.switch_answer(ComposeKind::Forward, cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| n.switch_answer(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let (address, signature) = from(cx);
    assert_eq!(address, None);
    assert!(signature.contains("From me"), "{signature}");
}

#[test]
fn a_colour_picked_for_a_senders_avatar_colours_their_initials_until_taken_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    cx.simulate_keystrokes("j");
    let blue = hitechcloud_mail_core::label_colors::PALETTE[6].1;
    let address = hitechcloudmail
        .read_with(cx, |hitechcloudmail, _| {
            hitechcloudmail.avatar_address_at(0)
        })
        .expect("the sample sender shows as initials");
    let tone = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            let mail = &hitechcloudmail.mails[hitechcloudmail.selected];
            hitechcloudmail.sender_face(mail, false).1.stops()
        })
    };
    let automatic = tone(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.set_avatar_color(0, Some(blue), cx)
    });
    assert_eq!(
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.avatar_color_at(0)),
        Some(blue.to_string())
    );
    assert_eq!(
        tone(&hitechcloudmail, cx),
        crate::theme::Tone::Picked(0x4a86e8).stops()
    );
    // Every message from them, by their address in any case.
    assert_eq!(
        crate::data::tone_of(&address.to_uppercase(), "Anyone").stops(),
        crate::theme::Tone::Picked(0x4a86e8).stops()
    );
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.set_avatar_color(0, None, cx)
    });
    assert_eq!(
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.avatar_color_at(0)),
        None
    );
    assert_eq!(tone(&hitechcloudmail, cx), automatic);
}

#[test]
fn a_long_address_in_to_never_runs_under_reply_and_cc_bcc() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    // A narrow window: the To field has little room beside Reply and Cc Bcc.
    cx.simulate_resize(gpui::size(px(900.), px(700.)));
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    // As GitHub's notifications are from: one long address.
    hitechcloudmail.update(cx, |n, cx| {
        n.mails[n.selected].header.from = mail::Person {
            name: String::new(),
            address: "reply+abt6qygzythrogzxgvd3fxtlt5gyexampleexample@reply.github.com"
                .to_string(),
        };
        cx.notify();
    });
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    // Folded in a narrow pane: the recipients row never runs over the fold arrow or Reply switch.
    let row = cx.debug_bounds("compose-recipients").expect("folded row");
    let fold = cx.debug_bounds("compose-fold").expect("fold arrow");
    let folded_switch = cx.debug_bounds("reply-kind").expect("folded Reply switch");
    assert!(
        row.right() <= fold.left(),
        "folded row ({row:?}) stays clear of fold arrow ({fold:?})"
    );
    assert!(
        row.right() <= folded_switch.left() || row.bottom() <= folded_switch.top(),
        "folded row ({row:?}) stays clear of Reply switch ({folded_switch:?})"
    );
    // Its address fields open folded.
    hitechcloudmail.update(cx, |n, cx| n.focus_field(Field::To, None, cx));
    cx.run_until_parked();
    let pill = cx.debug_bounds("recipient-0-0").expect("the To pill");
    let switch = cx.debug_bounds("reply-kind").expect("the Reply switch");
    // Under it, in so narrow a pane.
    assert!(
        pill.right() <= switch.left() || pill.bottom() <= switch.top(),
        "the pill ({pill:?}) is clear of the switch ({switch:?})"
    );
}

#[test]
fn the_users_own_reply_has_their_initials_not_the_other_persons() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, inbox());
    hitechcloudmail.update(cx, |n, _| {
        let at = n.selected;
        n.mails[at].initials = "MC".into();
        n.mails[at].header.from = mail::Person {
            name: String::new(),
            address: "me@example.com".into(),
        };
        let me = crate::data::initials(&t!("reading-me"));
        assert_eq!(n.latest_look(&n.mails[at]).1, me);
    });
}

#[test]
fn an_inbox_saved_unchanged_is_not_written_again() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    fake.add(Fake::thread("t2", &["INBOX"], now - 120_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    cx.run_until_parked();
    let (store, record) = hitechcloudmail.read_with(cx, |n, _| {
        assert_eq!(n.mailbox, View::Inbox);
        (
            n.store.clone().expect("its store"),
            n.record_for(View::Inbox),
        )
    });
    let saved = || {
        store
            .load::<Vec<hitechcloud_mail_core::listing::Row>>(&record)
            .is_some()
    };
    // Checked once, as the thread opened has its files settled by its messages kept.
    hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| n.persist(cx));
    assert!(saved());
    // Gone from the disk behind its back: a save of the same rows does not write them,
    // nor does a check that found nothing new.
    store.remove(&record);
    hitechcloudmail.update(cx, |n, cx| n.persist(cx));
    hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    assert!(!saved(), "nothing changed: not written again");
    // New mail: written.
    downloaded(&hitechcloudmail, cx);
    fake.add(Fake::thread("t3", &["INBOX"], now));
    fake.changes.lock().unwrap().threads = vec!["t3".to_string()];
    hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    assert!(saved(), "a row came: saved");
    // Written elsewhere (`refresh_inboxes_saved`), or cleared: saved again next time.
    store.remove(&record);
    hitechcloudmail.update(cx, |n, cx| {
        n.inbox_rows_saved = None;
        n.persist(cx)
    });
    assert!(saved());
}

#[test]
fn an_inbox_print_tells_its_record_and_what_its_rows_show() {
    use super::mailbox::rows_print;
    use hitechcloud_mail_core::listing::{Earlier, Row, Shared};
    let print = |row: &Row| rows_print("inbox", std::slice::from_ref(row)).hash;
    // Empty both ways, but another record (conversations turned off): saved to it.
    assert_ne!(
        rows_print("inbox", &[]).hash,
        rows_print("messages-inbox", &[]).hash
    );
    let text = |line: &str| Shared::from(crate::rich::from_text(vec![line.to_string()]));
    let row = Row {
        id: Some("t".into()),
        loaded: true,
        body: text("Lunch at noon?"),
        html: Some("<p>Lunch at noon?</p>".into()),
        earlier: Shared::from(vec![Earlier {
            blocks: crate::rich::from_text(vec!["Hello".into()]),
            ..Default::default()
        }]),
        ..Default::default()
    };
    let before = print(&row);
    assert_eq!(print(&row.clone()), before, "a copy is the same");
    // What comes later than the first save: the sender's brand and who the row names.
    let mut vouched = row.clone();
    vouched.brand_domain = Some("example.com".into());
    assert_ne!(print(&vouched), before);
    let mut cast = row.clone();
    cast.cast.senders.push(hitechcloud_mail_core::mail::Person {
        name: "A".into(),
        address: "a@example.com".into(),
    });
    assert_ne!(print(&cast), before);
    // Changed in place, to text of the same size: the header (a message moved to the Bin),
    // the HTML, and a message opened.
    let mut moved = row.clone();
    moved.header.bin = Some(hitechcloud_mail_core::mail::Bin::Trash);
    assert_ne!(print(&moved), before);
    let mut html = row.clone();
    html.html = Some("<p>Lunch at one?!</p>".into());
    assert_ne!(print(&html), before);
    let held = rows_print("inbox", std::slice::from_ref(&row));
    let mut opened = row.clone();
    opened.earlier[0].expanded = true;
    assert_ne!(print(&opened), held.hash);

    // Read again as other text of the same size once the old text is let go: never taken
    // for it, as a print keeps the text it was made from.
    let mut read = row.clone();
    let first = rows_print("inbox", std::slice::from_ref(&read));
    let at = read.body.as_ptr();
    drop(row);
    read.body = text("Lunch at one?!");
    assert_ne!(read.body.as_ptr(), at);
    assert_ne!(print(&read), first.hash);
}

#[test]
fn another_accounts_labels_change_in_its_store_without_reading_it_here() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let travel = mail::Client::create_label(&*home, "Travel").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let kept = travel.clone();
    let (_one, ids, hitechcloudmail, cx) = launched_after(&mut app, &[work, home], |ids| {
        left_on_all_inboxes(&ids[0]);
        let store = crate::store::Store::open(&ids[1]).expect("its store");
        let meta = hitechcloud_mail_core::listing::Meta {
            account: "me@home.example".to_string(),
            labels: vec![kept],
            ..Default::default()
        };
        store.save("meta", &meta).expect("its meta");
    });
    let trips = mail::Label {
        name: "Trips".into(),
        ..travel
    };
    hitechcloudmail.update(cx, |n, cx| {
        n.relisted_elsewhere(&ids[1], vec![trips.clone()], cx)
    });
    cx.run_until_parked();
    let store = crate::store::Store::open(&ids[1]).expect("its store");
    let meta: hitechcloud_mail_core::listing::Meta = store.load("meta").expect("still kept");
    // Changed where it is kept: the rest of the record stays.
    assert_eq!(meta.account, "me@home.example");
    let names: Vec<_> = meta.labels.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Trips"]);

    // A write of the record still queued: the writer waits for it, not the window, and the
    // labels are changed in the record as that write leaves it. Read here first, the record
    // would be read before that write (once the read gave up waiting) and the write lost.
    let (held, release) = crate::store::Store::temp_held();
    held.save_soon(
        "meta",
        hitechcloud_mail_core::listing::Meta {
            account: "queued@home.example".to_string(),
            ..Default::default()
        },
    );
    hitechcloudmail.update(cx, |n, cx| {
        n.other_stores.insert(ids[1].clone(), held.clone());
        n.relisted_elsewhere(&ids[1], vec![trips], cx);
    });
    release.send(()).expect("the writer held");
    assert!(crate::store::flush_store(
        &held,
        std::time::Instant::now() + Duration::from_secs(5)
    ));
    let meta: hitechcloud_mail_core::listing::Meta = held.load("meta").expect("kept");
    assert_eq!(meta.account, "queued@home.example");
    let names: Vec<_> = meta.labels.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Trips"]);
}

#[test]
fn a_fill_is_started_off_the_window_and_tended_once_it_runs() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.fill_ready, "a mailbox was checked from the kept mail");
        assert!(n.fills.contains_key(&account), "started at launch");
        // Let go (as `refill` does), and tended again: started in the background, once.
        n.fills.remove(&account);
        n.tend_fills(cx);
        n.tend_fills(cx);
        assert!(
            !n.fills.contains_key(&account),
            "not on the window's thread"
        );
        assert!(n.fills_starting.contains(&account));
    });
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.fills.contains_key(&account), "taken in once started");
        assert!(n.fills_starting.is_empty());
        assert!(
            !n.fills[&account].progress().paused,
            "let go on once taken in: nothing is loading or cooling"
        );
        // Started held, so it fetches nothing before the window knows whether it may.
        let client = n.client_for(Some(&account)).expect("its connection");
        let db = n.db_of(&account).expect("its store");
        let held = HiTechCloudMail::started_held(
            hitechcloud_mail_core::mailstore::Backfill::start,
            client,
            db,
            hitechcloud_mail_core::mailstore::Pace::default(),
        )
        .expect("started");
        assert!(held.progress().paused, "held until tended");
        drop(held);
        // Started while a page loads: still held once taken in.
        n.loading_more = true;
        n.fills.remove(&account);
        n.pause_fills(vec![account]);
        n.tend_fills(cx);
    });
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.fills[&account].progress().paused, "busy: held");
        n.loading_more = false;
        n.tend_fills(cx);
        assert!(!n.fills[&account].progress().paused, "no longer busy");
    });
}

/// Though another account's server does not answer, and its fill goes on trying.
#[test]
fn what_a_fill_took_is_handed_back_once_it_is_done() {
    use std::sync::atomic::Ordering;
    for offline in [false, true] {
        let (work, home) = (
            server_with("me@work.example", "w1"),
            server_with("me@home.example", "h1"),
        );
        home.offline.store(offline, Ordering::SeqCst);
        // One the list does not show, so that only the fill waits for its messages.
        work.add(Fake::thread(
            "w2",
            &["SENT"],
            chrono::Utc::now().timestamp_millis(),
        ));
        let gate = work.gate_thread("w2");
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
        cx.run_until_parked();
        gate.wait_for(1);
        let tick = |seconds: u64| {
            cx.executor().advance_clock(Duration::from_secs(seconds));
            cx.run_until_parked();
        };
        tick(2);
        assert!(hitechcloudmail.read_with(cx, |n, _| n.downloading().is_some()));
        gate.open();
        // The fills run on threads of their own, by the real clock.
        let started = std::time::Instant::now();
        while !hitechcloudmail.read_with(cx, |n, _| {
            let at = |id: &String| n.fills[id].progress();
            at(&ids[0]).done && (at(&ids[1]).done || offline && at(&ids[1]).stalled.is_some())
        }) {
            assert!(started.elapsed() < Duration::from_secs(30), "they end");
            std::thread::sleep(Duration::from_millis(20));
        }
        // Seen at the next tick, then left until the stores are quiet.
        tick(2);
        let asked = crate::memory::ASKED_HERE.get();
        tick(10);
        assert_eq!(crate::memory::ASKED_HERE.get(), asked, "offline: {offline}");
        tick(6);
        assert_eq!(
            crate::memory::ASKED_HERE.get(),
            asked + 1,
            "offline: {offline}"
        );
        // Once: not again at each try of the one that waits.
        tick(60);
        assert_eq!(
            crate::memory::ASKED_HERE.get(),
            asked + 1,
            "offline: {offline}"
        );
    }
}

#[test]
fn only_the_fill_of_the_account_that_is_busy_waits() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    cx.run_until_parked();
    let paused = |n: &HiTechCloudMail| [0, 1].map(|at: usize| n.fills[&ids[at]].progress().paused);
    let client = Fake::new("me@home.example") as Arc<mail::Client>;
    let mail = QueuedMail {
        draft_id: None,
        outgoing: mail::Outgoing::default(),
    };
    let job = Job::new(ids[1].clone(), 1, client, None, mail).unwrap();
    hitechcloudmail.update(cx, |n, cx| {
        assert_eq!(paused(n), [false, false]);
        // A page of the first account's mail is loading.
        n.loading_more = true;
        n.pause_fills(vec![ids[0].clone()]);
        assert_eq!(paused(n), [true, false]);
        n.tend_fills(cx);
        assert_eq!(paused(n), [true, false]);
        n.loading_more = false;
        // A message of the second's is on its way.
        n.sends.push(job);
        n.tend_fills(cx);
        assert_eq!(paused(n), [false, true]);
        n.sends.clear();
        n.tend_fills(cx);
        assert_eq!(paused(n), [false, false]);
    });
}

#[test]
fn the_fills_start_though_the_first_check_fails() {
    use std::sync::atomic::Ordering;
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    work.offline.store(true, Ordering::SeqCst);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[work, home]);
    cx.run_until_parked();
    hitechcloudmail.read_with(cx, |n, _| {
        assert_eq!(
            n.account_id, ids[0],
            "the one that does not answer is shown"
        );
        assert!(n.fills.contains_key(&ids[1]), "the other's mail comes");
    });
}

/// Signed in to `fake` as an account of its own servers (IMAP), through `Filing`. Its id.
fn filing_imap<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: &Arc<Fake>,
) -> (
    OneApp,
    Arc<Filing>,
    String,
    Entity<HiTechCloudMail>,
    &'a mut gpui::VisualTestContext,
) {
    let filing = Arc::new(Filing(fake.clone(), Filed::default()));
    let (one, hitechcloudmail, cx) = signed_in_to(app, &fake.email, filing.clone());
    let id = hitechcloudmail.update(cx, |hitechcloudmail, _| {
        let id = hitechcloudmail.account_id.clone();
        let entry = hitechcloudmail
            .settings
            .accounts
            .iter_mut()
            .find(|a| a.id == id);
        entry.expect("the account shown").servers = Some(imap_servers(&fake.email));
        id
    });
    (one, filing, id, hitechcloudmail, cx)
}

/// The send-later lists are read again with every check of the mail: what is the same draws
/// nothing, or a window at rest is drawn for no reason.
#[test]
fn the_send_later_list_read_again_draws_only_when_it_changed() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in_to(&mut app, &fake.email, fake.clone());
    let told = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = told.clone();
    let _watch =
        cx.update(|_, cx| cx.observe(&hitechcloudmail, move |_, _| count.set(count.get() + 1)));
    let mut told_by_reading = |cx: &mut gpui::VisualTestContext| {
        told.set(0);
        hitechcloudmail.update(cx, |hitechcloudmail, cx| {
            hitechcloudmail.reread_scheduled(cx)
        });
        cx.run_until_parked();
        told.get()
    };
    assert_eq!(told_by_reading(cx), 0, "none, as before");
    let store = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.store.clone().expect("its store")
    });
    let item = Scheduled {
        draft_id: "draft".into(),
        at_ms: chrono::Utc::now().timestamp_millis() + 3_600_000,
        subject: "Lunch".into(),
        account: None,
    };
    scheduled::add(&store, item).expect("scheduled");
    assert!(told_by_reading(cx) > 0, "a new one");
    assert_eq!(told_by_reading(cx), 0, "the same one");
}

#[test]
fn an_imap_account_files_its_kept_copies_after_a_check_and_when_sent_opens() {
    use std::sync::atomic::Ordering;
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, filing, id, hitechcloudmail, cx) = filing_imap(&mut app, &fake);
    let retried = || filing.1.retried.load(Ordering::SeqCst);
    // A mail check that got through files them, then not again for a while.
    let before = retried();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.feed_checked(&id, None, cx)
    });
    cx.run_until_parked();
    assert_eq!(retried(), before + 1);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.feed_checked(&id, None, cx)
    });
    cx.run_until_parked();
    assert_eq!(retried(), before + 1, "a check soon after leaves them");
    // Opening Sent files them now: there were none.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::Sent, cx)
    });
    cx.run_until_parked();
    assert_eq!(retried(), before + 2);
    let sent = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            let rows = hitechcloudmail.visible().into_iter();
            rows.filter_map(|row| hitechcloudmail.mails[row].id.clone())
                .collect::<Vec<_>>()
        })
    };
    assert!(sent(cx).is_empty());
    // One is filed now (the server's change feed tells of it): Sent, on screen, is listed
    // again and shows it.
    downloaded(&hitechcloudmail, cx);
    fake.add(Fake::thread("t1", &["SENT"], 1_000));
    fake.changes.lock().unwrap().threads = vec!["t1".to_string()];
    *filing.1.filed.lock().unwrap() = Some(mail::SentCopy::Confirmed);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.file_kept_copies(&id, false, cx)
    });
    cx.run_until_parked();
    assert_eq!(retried(), before + 3);
    assert_eq!(sent(cx), ["t1"]);
}

#[test]
fn a_scheduled_message_whose_answer_never_came_stays_in_drafts_and_is_not_sent_again() {
    use std::sync::atomic::Ordering;
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, filing, _id, hitechcloudmail, cx) = filing_imap(&mut app, &fake);
    let outgoing = mail::Outgoing {
        to: "mira@example.com".into(),
        subject: "Lunch".into(),
        body: "See you at noon".into(),
        ..Default::default()
    };
    let draft = mail::Provider::save_draft(&*fake, None, &outgoing).expect("saved");
    filing.1.unanswered.store(true, Ordering::SeqCst);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let store = hitechcloudmail.store.clone().expect("its store");
        let item = Scheduled {
            draft_id: draft.id.clone(),
            at_ms: chrono::Utc::now().timestamp_millis() - 1_000,
            subject: "Lunch".into(),
            account: None,
        };
        scheduled::add(&store, item).expect("scheduled");
        hitechcloudmail.read_scheduled(true, cx);
    });
    cx.run_until_parked();
    let told = super::outgoing::maybe_sent_notice("Lunch");
    let (notice, must_show, left) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let left = scheduled::list(hitechcloudmail.store.as_ref().expect("its store"));
        (
            hitechcloudmail.notice.clone(),
            hitechcloudmail.must_show.clone(),
            left.len(),
        )
    });
    assert_eq!(notice, Some(told.clone()));
    assert_eq!(must_show, Some(told), "said until it is seen");
    assert_eq!(left, 0, "off the schedule");
    assert!(
        fake.drafts.lock().unwrap().contains_key(&draft.id),
        "in Drafts"
    );
    // The server answers again: it is never sent by itself.
    filing.1.unanswered.store(false, Ordering::SeqCst);
    wait(cx, Duration::from_secs(45));
    assert_eq!(filing.1.sends.load(Ordering::SeqCst), 1);
    assert!(sent(&fake).is_empty());
}

#[test]
fn a_sent_message_whose_copy_is_kept_on_this_device_says_so() {
    let fake = Fake::new("me@example.com");
    fake.sent_copy_missing
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake), mira());
    let notice = hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.notice.clone());
    let said =
        super::outgoing::with_copy_note(t!("sending-sent"), Some(mail::SentCopy::SavedLocally));
    assert_eq!(notice, Some(said));
    assert!(notice.is_some_and(|n| n.contains(t!("sending-copy-later").as_ref())));
    // Not "Sent" beside it too.
    assert!(hitechcloudmail.read_with(cx, |n, _| n.undo_window.is_none()));
}

#[test]
fn an_imap_account_with_no_sent_folder_says_so_and_offers_to_choose_one() {
    let fake = Fake::new("me@example.com");
    fake.sent_copy_missing
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let mut app = gpui::TestAppContext::single();
    let (_one, filing, id, hitechcloudmail, cx) = filing_imap(&mut app, &fake);
    let folder = |role, name: &str| (role, mail::Label::new(name, name));
    // Its folders are listed, and none does Sent.
    *filing.1.roles.lock().unwrap() = vec![folder(mail::Role::Trash, "Trash")];
    let send = |cx: &mut gpui::VisualTestContext| {
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        cx.simulate_keystrokes("secondary-enter");
        let undo = undo_time(&hitechcloudmail, cx);
        wait(cx, undo);
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            let notice = hitechcloudmail.notice.clone();
            let action = hitechcloudmail
                .notice_action
                .clone()
                .filter(|(text, _)| Some(text) == notice.as_ref())
                .map(|(_, action)| action);
            (notice, action)
        })
    };
    let said: SharedString =
        format!("{} {}", t!("sending-sent"), t!("sending-copy-no-sent")).into();
    assert_eq!(
        send(cx),
        (Some(said), Some(NoticeAction::ChooseSent(id.clone())))
    );
    // With a Sent folder, the copy is filed when the server allows it, and nothing is asked.
    *filing.1.roles.lock().unwrap() = vec![folder(mail::Role::Sent, "Sent")];
    let said =
        super::outgoing::with_copy_note(t!("sending-sent"), Some(mail::SentCopy::SavedLocally));
    assert_eq!(send(cx), (Some(said), None));
}

#[test]
fn choosing_a_sent_folder_files_the_kept_copies_at_once() {
    use hitechcloud_mail_core::mail::Role;
    use std::sync::atomic::Ordering;
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, filing, id, hitechcloudmail, cx) = filing_imap(&mut app, &fake);
    // Its saved sign-in reads the connection built again for the choice.
    sign_in_anew(&id, filing.clone());
    let retried = || filing.1.retried.load(Ordering::SeqCst);
    // Just tried after a check: the next check leaves them for a while.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.feed_checked(&id, None, cx)
    });
    cx.run_until_parked();
    let before = retried();
    // Another folder for Archive leaves them.
    hitechcloudmail.update(cx, |n, cx| {
        n.set_mailbox(&id, Role::Archive, Some("Old mail".into()), cx)
    });
    cx.run_until_parked();
    assert_eq!(retried(), before);
    // A folder chosen for Sent files them now, on the connection that reads it.
    hitechcloudmail.update(cx, |n, cx| {
        n.set_mailbox(&id, Role::Sent, Some("Sent mail".into()), cx)
    });
    cx.run_until_parked();
    assert_eq!(retried(), before + 1);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.feed_checked(&id, None, cx)
    });
    cx.run_until_parked();
    assert_eq!(retried(), before + 1, "once");
}

#[test]
fn a_first_launch_with_no_account_shows_the_welcome() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    // As `HiTechCloud Mail::new` leaves a release build (Google's sign-in set up) with no account.
    hitechcloudmail.update(cx, |n, cx| {
        n.config = gmail::Config::new("test.apps.googleusercontent.com", None);
        assert!(n.config.is_some());
        n.settings.accounts.clear();
        n.mails.clear();
        n.status = Status::Loading;
        n.connect(false, cx);
    });
    frames(cx, 3);
    assert!(hitechcloudmail.read_with(cx, |n, _| n.status == Status::SignedOut));
    assert!(cx.debug_bounds("status-welcome").is_some(), "the welcome");
}

#[test]
fn the_welcome_and_add_account_fit_a_narrow_tile() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = open(&mut app);
    // The first run: signed out, no account, Add account's cards on the screen.
    hitechcloudmail.update(cx, |n, cx| {
        n.status = Status::SignedOut;
        n.mails.clear();
        n.settings.accounts.clear();
        n.keep_welcome_choices(cx);
        cx.notify();
    });
    // As a tiling window manager leaves it, down to the narrowest.
    for width in [1300., 640., 480., 360., 300.] {
        cx.simulate_resize(gpui::size(crate::ui::to_screen(width), px(800.)));
        frames(cx, 3);
        let pane = cx.debug_bounds("status-welcome").expect("the welcome");
        // Google and Another address (Microsoft only with its client id).
        let mut cards = 0;
        for n in 0..3 {
            let what: &'static str = Box::leak(format!("account-choice-{n}").into_boxed_str());
            let Some(card) = cx.debug_bounds(what) else {
                continue;
            };
            cards += 1;
            assert!(
                card.left() >= pane.left() - px(0.5) && card.right() <= pane.right() + px(0.5),
                "{width}: {card:?} in {pane:?}"
            );
        }
        assert!(cards >= 2, "{width}: the cards are shown");
    }
    // Another address's form, as a sheet over the narrowest window: inside it.
    hitechcloudmail.update(cx, |n, cx| n.open_account_sheet_for_address(cx));
    frames(cx, 3);
    let window = cx.update(|window, _| window.viewport_size());
    let sheet = cx.debug_bounds("account-sheet").expect("the sheet");
    assert!(
        sheet.left() >= px(-0.5) && sheet.right() <= window.width + px(0.5),
        "{sheet:?} in {window:?}"
    );
    // Gmail's, with its app password button in the callout: inside the sheet, even where
    // its words don't fit (they end in "…").
    cx.simulate_resize(gpui::size(crate::ui::to_screen(240.), px(800.)));
    hitechcloudmail.update(cx, |n, cx| n.open_account_sheet_for_gmail(cx));
    frames(cx, 3);
    let sheet = cx.debug_bounds("account-sheet").expect("the sheet");
    let button = cx
        .debug_bounds("account-app-password")
        .expect("Make an app password");
    assert!(
        button.left() >= sheet.left() && button.right() <= sheet.right(),
        "{button:?} in {sheet:?}"
    );
}

/// Turns Combine duplicate emails on and opens All inboxes.
pub(super) fn combine_in_all_inboxes(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) {
    hitechcloudmail.update(cx, |n, cx| {
        n.set_deduplicate_mail(true, cx);
        n.select_mailbox(View::ALL_INBOXES, cx);
    });
    cx.run_until_parked();
}

/// Wraps `Fake` so `thread()` returns each message's real `Summary::message_ids` entry
/// instead of `Fake::message_of`'s synthetic `<{thread_id}@example.com>`, avoiding races
/// when background fill downloads a thread before cross-account listing runs.
struct DedupFake(Arc<Fake>);

impl mail::Provider for DedupFake {
    fn profile(&self) -> anyhow::Result<(String, String)> {
        self.0.profile()
    }
    fn writes(&self) -> u64 {
        self.0.writes()
    }
    fn forget_rows(&self) {
        self.0.forget_rows()
    }
    fn keep_rows_in(&self, store: &Arc<crate::store::Store>) {
        self.0.keep_rows_in(store)
    }
    fn history(&self, start: &str) -> anyhow::Result<mail::Changes> {
        self.0.history(start)
    }
    fn wait_for_change(&self, timeout: Duration) -> bool {
        self.0.wait_for_change(timeout)
    }
    fn attachment_flags(
        &self,
        view: View,
        label_id: Option<&str>,
        ids: &[String],
        newest_ms: i64,
    ) -> anyhow::Result<Vec<mail::Attached>> {
        self.0.attachment_flags(view, label_id, ids, newest_ms)
    }
    fn search_count(&self, query: &str) -> anyhow::Result<Option<mail::SearchCount>> {
        self.0.search_count(query)
    }
    fn threads_page(
        &self,
        view: View,
        label_id: Option<&str>,
        limit: usize,
        page: Option<&str>,
    ) -> anyhow::Result<(Vec<mail::Summary>, Option<String>)> {
        self.0.threads_page(view, label_id, limit, page)
    }
    fn lists_messages(&self) -> bool {
        self.0.lists_messages()
    }
    fn lists_messages_cheaply(&self) -> bool {
        self.0.lists_messages_cheaply()
    }
    fn fill_page(&self) -> usize {
        self.0.fill_page()
    }
    fn messages_page(
        &self,
        view: View,
        label_id: Option<&str>,
        limit: usize,
        page: Option<&str>,
    ) -> anyhow::Result<(Vec<mail::Summary>, Option<String>)> {
        self.0.messages_page(view, label_id, limit, page)
    }
    fn message_rows(
        &self,
        threads: &[String],
        recipient: bool,
    ) -> anyhow::Result<Vec<Option<Vec<mail::Summary>>>> {
        self.0.message_rows(threads, recipient)
    }
    fn message(&self, id: &str) -> anyhow::Result<mail::Message> {
        self.0.message(id)
    }
    fn page_after(
        &self,
        view: View,
        label_id: Option<&str>,
        count: usize,
    ) -> anyhow::Result<Option<String>> {
        self.0.page_after(view, label_id, count)
    }
    fn summary(&self, id: &str, recipient: bool) -> anyhow::Result<mail::Summary> {
        self.0.summary(id, recipient)
    }
    fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
        let summary = self.0.summary(id, false)?;
        let mut messages = self.0.thread(id)?;
        if let Some(msg_id) = summary.message_ids.last()
            && let Some(last) = messages.last_mut()
        {
            last.message_id = msg_id.clone();
            last.unread = summary.unread;
        }
        Ok(messages)
    }
    fn download(&self, message_id: &str, attachment_id: &str) -> anyhow::Result<Vec<u8>> {
        self.0.download(message_id, attachment_id)
    }
    fn import_message(
        &self,
        raw: &[u8],
        label: &str,
        state: &mail::Carried,
    ) -> anyhow::Result<String> {
        self.0.import_message(raw, label, state)
    }
    fn change(&self, id: &str, change: mail::Change) -> anyhow::Result<()> {
        self.0.change(id, change)
    }
    fn draft_for_thread(&self, thread_id: &str) -> anyhow::Result<mail::Draft> {
        self.0.draft_for_thread(thread_id)
    }
    fn draft(&self, id: &str) -> anyhow::Result<mail::Draft> {
        self.0.draft(id)
    }
    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.save_draft(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.keep_as_draft(id, outgoing)
    }
    fn send_saved_draft(&self, id: &str) -> anyhow::Result<()> {
        self.0.send_saved_draft(id)
    }
    fn delete_draft(&self, id: &str) -> anyhow::Result<()> {
        self.0.delete_draft(id)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_message(outgoing)
    }
    fn delete_thread(&self, id: &str) -> anyhow::Result<()> {
        self.0.delete_thread(id)
    }
    fn labels(&self) -> anyhow::Result<Vec<mail::Label>> {
        self.0.labels()
    }
    fn create_label(&self, name: &str) -> anyhow::Result<mail::Label> {
        self.0.create_label(name)
    }
    fn rename_label(&self, id: &str, name: &str) -> anyhow::Result<()> {
        self.0.rename_label(id, name)
    }
    fn delete_label(&self, id: &str) -> anyhow::Result<()> {
        self.0.delete_label(id)
    }
    fn add_label(&self, id: &str, label_id: &str) -> anyhow::Result<()> {
        self.0.add_label(id, label_id)
    }
    fn remove_label(&self, id: &str, label_id: &str) -> anyhow::Result<()> {
        self.0.remove_label(id, label_id)
    }
    fn relabel(&self, id: &str, add: &[&str], remove: &[&str]) -> anyhow::Result<()> {
        self.0.relabel(id, add, remove)
    }
    fn counts(&self, label_ids: &[String]) -> HashMap<String, (u32, u32)> {
        self.0.counts(label_ids)
    }
    fn count_clock(&self) -> Option<&hitechcloud_mail_core::listing::CountClock> {
        self.0.count_clock()
    }
    fn unread_elsewhere(&self) -> anyhow::Result<u32> {
        self.0.unread_elsewhere()
    }
}

pub(super) fn launched_dedup<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
) -> (
    OneApp,
    Vec<String>,
    Entity<HiTechCloudMail>,
    &'a mut gpui::VisualTestContext,
) {
    let mut one = one_app();
    one.closes(app);
    let mut settings = crate::settings::Settings::default();
    let mut ids = Vec::new();
    for fake in servers {
        let id = mail::new_account_id().expect("an account id");
        settings
            .accounts
            .push(account(&id, &fake.email, Some(imap_servers(&fake.email))));
        sign_ins().push((id.clone(), Arc::new(DedupFake(fake.clone()))));
        ids.push(id);
    }
    settings.active = ids.first().cloned().unwrap_or_default();
    crate::settings::save(&settings).expect("the tests' settings");
    crate::settings::flush();
    let (hitechcloudmail, cx) = window(app);
    (one, ids, hitechcloudmail, cx)
}

pub(super) fn dedup_summary(
    id: &str,
    labels: &[&str],
    at: i64,
    snippet: &str,
    msg_id: &str,
) -> mail::Summary {
    let mut s = Fake::thread(id, labels, at);
    s.snippet = snippet.into();
    s.message_ids = vec![msg_id.into()];
    s.sender_address = "ana@example.com".into();
    s
}

#[gpui::test]
fn deduplication_merges_copies_and_keeps_distinct_alerts(app: &mut gpui::TestAppContext) {
    let now = chrono::Utc::now().timestamp_millis();
    let fake_a = Fake::new("primary@work.example");
    let fake_b = Fake::new("forward@gmail.example");

    // Primary has blank snippet and is read; secondary has snippet and is unread.
    fake_a.add(dedup_summary(
        "a-dup",
        &["INBOX"],
        now - 10_000,
        "",
        "<shared@WORK.EXAMPLE>",
    ));
    fake_b.add(dedup_summary(
        "b-dup",
        &["INBOX", "UNREAD"],
        now - 9_000,
        "Hello from sender",
        "<shared@work.example>",
    ));
    // Two distinct alerts sent in the same second must NOT collapse.
    fake_a.add(dedup_summary(
        "a-alert",
        &["INBOX", "UNREAD"],
        now - 5_000,
        "Alert",
        "<alert-1@example.com>",
    ));
    fake_b.add(dedup_summary(
        "b-alert",
        &["INBOX", "UNREAD"],
        now - 5_000,
        "Alert",
        "<alert-2@example.com>",
    ));

    let (_one, ids, hitechcloudmail, cx) = launched_dedup(app, &[fake_a.clone(), fake_b.clone()]);
    combine_in_all_inboxes(&hitechcloudmail, cx);

    hitechcloudmail.update(cx, |n, _| {
        assert_eq!(n.mails.len(), 3, "only the shared Message-ID collapses");
        let shared = n
            .mails
            .iter()
            .find(|m| !m.duplicates.is_empty())
            .expect("grouped row present");
        let mut copy_ids: Vec<&str> = std::iter::once(shared)
            .chain(shared.duplicates.iter())
            .filter_map(|m| m.id.as_deref())
            .collect();
        copy_ids.sort();
        assert_eq!(copy_ids, vec!["a-dup", "b-dup"]);
        // Unread while any copy is; only one is, so none is extra.
        assert!(shared.unread);
        assert_eq!(n.duplicate_unread_overlap, 0);

        // Verify blank snippet loses to populated snippet when message_id counts match.
        let mut blank = Mail::from_summary(dedup_summary(
            "x-blank",
            &["INBOX"],
            now - 10_000,
            "",
            "<eq@WORK.EXAMPLE>",
        ));
        blank.account = Some(ids[0].clone());
        let mut filled = Mail::from_summary(dedup_summary(
            "y-filled",
            &["INBOX", "UNREAD"],
            now - 9_000,
            "Hello from sender",
            "<eq@work.example>",
        ));
        filled.account = Some(ids[1].clone());
        let (grouped, overlap) = n.deduplicate_rows(View::ALL_INBOXES, vec![blank, filled]);
        assert_eq!(grouped.len(), 1);
        assert_eq!(grouped[0].id.as_deref(), Some("y-filled"));
        assert_eq!(grouped[0].duplicates[0].id.as_deref(), Some("x-blank"));
        assert_eq!(overlap, 0);
    });

    // Turn deduplication OFF: all 4 rows reappear with exact unmerged flags.
    hitechcloudmail.update(cx, |n, cx| n.set_deduplicate_mail(false, cx));
    hitechcloudmail.update(cx, |n, _| {
        assert_eq!(n.mails.len(), 4);
        assert_eq!(n.duplicate_unread_overlap, 0);
        let a_dup = n
            .mails
            .iter()
            .find(|m| m.id.as_deref() == Some("a-dup"))
            .unwrap();
        let b_dup = n
            .mails
            .iter()
            .find(|m| m.id.as_deref() == Some("b-dup"))
            .unwrap();
        assert!(!a_dup.unread);
        assert!(b_dup.unread);
    });
}

#[gpui::test]
fn cross_account_actions_and_single_undo_restore_both_servers(app: &mut gpui::TestAppContext) {
    let now = chrono::Utc::now().timestamp_millis();
    let fake_a = Fake::new("a@example.com");
    let fake_b = Fake::new("b@example.com");
    fake_a.add(dedup_summary(
        "a1",
        &["INBOX", "UNREAD"],
        now - 10_000,
        "Body",
        "<msg1@example.com>",
    ));
    fake_b.add(dedup_summary(
        "b1",
        &["INBOX", "UNREAD"],
        now - 9_000,
        "Body",
        "<msg1@example.com>",
    ));

    let (_one, _ids, hitechcloudmail, cx) = launched_dedup(app, &[fake_a.clone(), fake_b.clone()]);
    combine_in_all_inboxes(&hitechcloudmail, cx);

    hitechcloudmail.update(cx, |n, _| {
        assert_eq!(n.mails.len(), 1);
        assert_eq!(n.duplicate_unread_overlap, 1);
    });

    // Mark read applies to both servers and clears overlap.
    hitechcloudmail.update(cx, |n, cx| n.set_unread(0, false, cx));
    cx.run_until_parked();
    assert!(!fake_a.labels_of("a1").iter().any(|l| l == "UNREAD"));
    assert!(!fake_b.labels_of("b1").iter().any(|l| l == "UNREAD"));
    hitechcloudmail.update(cx, |n, _| assert_eq!(n.duplicate_unread_overlap, 0));

    // Star applies to both servers.
    hitechcloudmail.update(cx, |n, cx| n.toggle_star(cx));
    cx.run_until_parked();
    assert!(fake_a.labels_of("a1").iter().any(|l| l == "STARRED"));
    assert!(fake_b.labels_of("b1").iter().any(|l| l == "STARRED"));

    // Archive removes from both servers; single Undo restores both servers.
    hitechcloudmail.update(cx, |n, cx| n.remove_selected(mail::Change::Archive, cx));
    cx.run_until_parked();
    assert!(!fake_a.labels_of("a1").iter().any(|l| l == "INBOX"));
    assert!(!fake_b.labels_of("b1").iter().any(|l| l == "INBOX"));

    hitechcloudmail.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert!(fake_a.labels_of("a1").iter().any(|l| l == "INBOX"));
    assert!(fake_b.labels_of("b1").iter().any(|l| l == "INBOX"));
}

#[gpui::test]
fn non_destructive_snooze_leaves_secondary_inbox_untouched_and_hides_copy(
    app: &mut gpui::TestAppContext,
) {
    let now = chrono::Utc::now().timestamp_millis();
    let fake_a = Fake::new("a@example.com");
    let fake_b = Fake::new("b@example.com");
    fake_a.add(dedup_summary(
        "a1",
        &["INBOX", "UNREAD"],
        now - 10_000,
        "Body",
        "<snooze-me@example.com>",
    ));
    fake_b.add(dedup_summary(
        "b1",
        &["INBOX", "UNREAD"],
        now - 9_000,
        "Body",
        "<snooze-me@example.com>",
    ));

    let (_one, _ids, hitechcloudmail, cx) = launched_dedup(app, &[fake_a.clone(), fake_b.clone()]);
    combine_in_all_inboxes(&hitechcloudmail, cx);

    let choice = super::threads::SnoozeChoice {
        icon: "clock",
        label: "Later".into(),
        hint: "tomorrow".into(),
        until_ms: now + 3_600_000,
        no_reply: false,
    };
    hitechcloudmail.update(cx, |n, cx| n.snooze(choice, cx));
    cx.run_until_parked();

    // Primary archived on server A; secondary copy stays in server B's INBOX!
    assert!(!fake_a.labels_of("a1").iter().any(|l| l == "INBOX"));
    assert!(fake_b.labels_of("b1").iter().any(|l| l == "INBOX"));

    // Re-fetching All inboxes keeps secondary copy hidden while snoozed.
    hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, _| {
        assert!(
            n.visible().is_empty(),
            "snoozed copy must stay hidden in All inboxes"
        );
    });
}

#[gpui::test]
fn late_rows_and_pagination_preserve_dedup_and_save_inboxes_keeps_both_caches(
    app: &mut gpui::TestAppContext,
) {
    let now = chrono::Utc::now().timestamp_millis();
    let fake_a = Fake::new("a@example.com");
    let fake_b = Fake::new("b@example.com");
    fake_a.add(dedup_summary(
        "a1",
        &["INBOX", "UNREAD"],
        now - 10_000,
        "Shared",
        "<dup-cache@example.com>",
    ));
    fake_b.add(dedup_summary(
        "b1",
        &["INBOX", "UNREAD"],
        now - 9_000,
        "Shared",
        "<dup-cache@example.com>",
    ));

    let (_one, ids, hitechcloudmail, cx) = launched_dedup(app, &[fake_a.clone(), fake_b.clone()]);
    combine_in_all_inboxes(&hitechcloudmail, cx);

    // save_inboxes_from_all must keep both accounts' rows, not drop hidden duplicate.
    hitechcloudmail.update(cx, |n, cx| {
        n.all_inboxes_whole = true;
        n.inboxes_saved_empty.insert(ids[0].clone(), true);
        n.inboxes_saved_empty.insert(ids[1].clone(), true);
        n.save_if_zero_changed(cx);
    });
    crate::store::flush(std::time::Instant::now() + Duration::from_secs(3));
    hitechcloudmail.update(cx, |n, _| {
        assert_eq!(n.inboxes_saved_empty.get(&ids[0]), Some(&false));
        assert_eq!(n.inboxes_saved_empty.get(&ids[1]), Some(&false));
    });

    // insert_late_rows replacing account B merges its updated row back cleanly.
    let mut late_b = Mail::from_summary(dedup_summary(
        "b1",
        &["INBOX", "UNREAD"],
        now - 8_000,
        "Shared updated",
        "<dup-cache@example.com>",
    ));
    late_b.account = Some(ids[1].clone());
    hitechcloudmail.update(cx, |n, cx| {
        let mut replaced = HashSet::new();
        replaced.insert(ids[1].clone());
        n.insert_late_rows(vec![late_b], &replaced, cx);
    });
    hitechcloudmail.update(cx, |n, _| {
        assert_eq!(n.mails.len(), 1);
        assert_eq!(n.mails[0].duplicates.len(), 1);
        let b_copy = std::iter::once(&n.mails[0])
            .chain(n.mails[0].duplicates.iter())
            .find(|m| n.account_of(m) == ids[1])
            .expect("account B copy present");
        assert_eq!(b_copy.snippet, "Shared updated");
    });

    // preferred_reply_account prefers the account matching To:.
    hitechcloudmail.update(cx, |n, _| {
        let header = crate::data::Header {
            to: vec![mail::Person {
                name: String::new(),
                address: "b@example.com".into(),
            }],
            ..Default::default()
        };
        let chosen = n.preferred_reply_account(&n.mails[0], &header);
        assert_eq!(chosen.as_deref(), Some(ids[1].as_str()));
    });
}

/// Two accounts with the same unread email in both inboxes ("a1", "b1").
fn same_email_twice(now: i64) -> [Arc<Fake>; 2] {
    let servers = [Fake::new("a@example.com"), Fake::new("b@example.com")];
    for (fake, id) in servers.iter().zip(["a1", "b1"]) {
        fake.add(dedup_summary(
            id,
            &["INBOX", "UNREAD"],
            now - 10_000,
            "Body",
            "<same@example.com>",
        ));
    }
    servers
}

fn has_label(fake: &Fake, id: &str, label: &str) -> bool {
    fake.labels_of(id).iter().any(|l| l == label)
}

#[gpui::test]
fn duplicates_stay_apart_until_turned_on_and_outside_the_inboxes(app: &mut gpui::TestAppContext) {
    let now = chrono::Utc::now().timestamp_millis();
    let servers = same_email_twice(now);
    let (_one, _ids, hitechcloudmail, cx) = launched_dedup(app, &servers);
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, _| {
        assert_eq!(n.mails.len(), 2, "off unless turned on");
        assert!(!n.should_dedup(View::ALL_INBOXES));
        assert!(!n.combines_alerts(), "each account alerts, as before");
    });
    combine_in_all_inboxes(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, _| {
        assert_eq!(n.mails.len(), 1);
        assert!(n.combines_alerts());
        for view in [View::Sent, View::Trash, View::Search, View::Spam] {
            assert!(!n.should_dedup(View::every(view)), "{view:?}");
        }
        assert!(!n.should_dedup(View::Inbox), "one account's own list");
    });
}

#[gpui::test]
fn every_way_to_star_a_combined_row_reaches_both_servers(app: &mut gpui::TestAppContext) {
    let now = chrono::Utc::now().timestamp_millis();
    let servers = same_email_twice(now);
    let (_one, _ids, hitechcloudmail, cx) = launched_dedup(app, &servers);
    combine_in_all_inboxes(&hitechcloudmail, cx);
    let both = |starred: bool| {
        assert_eq!(has_label(&servers[0], "a1", "STARRED"), starred);
        assert_eq!(has_label(&servers[1], "b1", "STARRED"), starred);
    };
    hitechcloudmail.update(cx, |n, cx| n.star_row(0, cx));
    cx.run_until_parked();
    both(true);
    hitechcloudmail.update(cx, |n, cx| n.star_row(0, cx));
    cx.run_until_parked();
    both(false);
}

/// The same email in the second and the third account, one row in All inboxes, open: the
/// second's copy, the shown account's mail under it.
fn combined_under_another_account(
    app: &mut gpui::TestAppContext,
) -> (
    OneApp,
    Vec<String>,
    [Arc<Fake>; 3],
    Entity<HiTechCloudMail>,
    &mut gpui::VisualTestContext,
) {
    let now = chrono::Utc::now().timestamp_millis();
    let servers = ["me@work.example", "me@home.example", "me@club.example"].map(Fake::new);
    let same = |id| dedup_summary(id, &["INBOX"], now, "Body", "<same@example.com>");
    servers[0].add(Fake::thread("w1", &["INBOX"], now - 60_000));
    servers[1].add(same("h1"));
    servers[2].add(same("c1"));
    let (one, ids, hitechcloudmail, cx) = launched_dedup(app, &servers);
    combine_in_all_inboxes(&hitechcloudmail, cx);
    open_the_top(cx);
    hitechcloudmail.read_with(cx, |n, _| {
        let open = &n.mails[n.selected];
        assert_eq!(open.id.as_deref(), Some("h1"));
        assert_eq!(open.duplicates.len(), 1);
    });
    (one, ids, servers, hitechcloudmail, cx)
}

#[test]
fn undo_brings_back_the_copy_left_of_a_combined_row() {
    // Signed out, then turned off.
    for off in [false, true] {
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, servers, hitechcloudmail, cx) = combined_under_another_account(&mut app);
        let in_inboxes =
            || [("h1", 1), ("c1", 2)].map(|(id, server)| has_label(&servers[server], id, "INBOX"));
        cx.simulate_keystrokes("e");
        cx.run_until_parked();
        assert_eq!(in_inboxes(), [false, false]);
        hitechcloudmail.update(cx, |n, cx| {
            if off {
                n.turn_account_off(ids[1].clone(), cx);
            } else {
                n.remove_account(ids[1].clone(), cx);
            }
        });
        cx.run_until_parked();
        assert_eq!(sorted_rows(&hitechcloudmail, cx), ["w1"], "off: {off}");
        hitechcloudmail.update(cx, |n, cx| n.undo(cx));
        cx.run_until_parked();
        assert_eq!(in_inboxes(), [false, true], "off: {off}");
        assert_eq!(
            sorted_rows(&hitechcloudmail, cx),
            ["c1", "w1"],
            "off: {off}"
        );
    }
}

#[test]
fn the_shown_account_goes_and_all_inboxes_stays_with_its_undo() {
    // Signed out, then turned off.
    for off in [false, true] {
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, servers, hitechcloudmail, cx) = combined_under_another_account(&mut app);
        let in_inboxes =
            || [("h1", 1), ("c1", 2)].map(|(id, server)| has_label(&servers[server], id, "INBOX"));
        cx.simulate_keystrokes("e");
        cx.run_until_parked();
        assert_eq!(in_inboxes(), [false, false]);
        hitechcloudmail.update(cx, |n, cx| {
            assert_eq!(n.account_id, ids[0]);
            if off {
                n.turn_account_off(ids[0].clone(), cx);
            } else {
                n.remove_account(ids[0].clone(), cx);
            }
        });
        cx.run_until_parked();
        hitechcloudmail.read_with(cx, |n, _| assert_eq!(n.mailbox, View::ALL_INBOXES));
        assert!(rows(&hitechcloudmail, cx).is_empty(), "off: {off}");
        hitechcloudmail.update(cx, |n, cx| n.undo(cx));
        cx.run_until_parked();
        assert_eq!(in_inboxes(), [true, true], "off: {off}");
        assert_eq!(
            rows(&hitechcloudmail, cx).len(),
            1,
            "one row again, off: {off}"
        );
    }
}

#[test]
fn an_open_combined_row_stays_open_as_the_copy_left() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, _servers, hitechcloudmail, cx) = combined_under_another_account(&mut app);
    hitechcloudmail.update(cx, |n, cx| n.remove_account(ids[1].clone(), cx));
    cx.run_until_parked();
    hitechcloudmail.read_with(cx, |n, _| {
        assert_eq!(n.mails[n.selected].id.as_deref(), Some("c1"));
        assert!(n.mails[n.selected].duplicates.is_empty());
        assert!(!n.reader_waits());
    });
}

/// A star that did not go out for one account comes off that copy alone, and the row shows
/// what its copies add up to.
#[test]
fn a_change_taken_back_for_one_copy_leaves_the_other() {
    let copy = |id: &str, account: &str| {
        let summary = dedup_summary(id, &["INBOX"], 1, "Body", "<same@example.com>");
        let mut mail = Mail::from_summary(summary);
        mail.account = Some(account.into());
        mail.starred = true;
        mail
    };
    let mut groups = crate::dedup::deduplicate(vec![copy("a1", "a"), copy("b1", "b")], |_| 0);
    let mut row = Mail::from_grouped(groups.remove(0));
    row.take_back("a", "b", "b1", mail::Change::Star);
    assert!(row.starred && row.raw_starred());
    assert!(!row.duplicates[0].starred);
    row.take_back("a", "a", "a1", mail::Change::Star);
    assert!(!row.starred && !row.raw_starred());
}

/// Done in a notification is for the email it told about: never for a conversation of
/// another account that only shares an older message with it.
#[gpui::test]
fn a_notification_action_reaches_true_copies_only(app: &mut gpui::TestAppContext) {
    let now = chrono::Utc::now().timestamp_millis();
    let servers = same_email_twice(now);
    let mut longer = dedup_summary(
        "b2",
        &["INBOX", "UNREAD"],
        now - 5_000,
        "A reply",
        "<reply@example.com>",
    );
    longer.message_ids = vec!["<other@example.com>".into(), "<reply@example.com>".into()];
    servers[1].add(longer);
    servers[0].add(dedup_summary(
        "a2",
        &["INBOX", "UNREAD"],
        now - 6_000,
        "First",
        "<other@example.com>",
    ));
    let (_one, ids, hitechcloudmail, cx) = launched_dedup(app, &servers);
    combine_in_all_inboxes(&hitechcloudmail, cx);
    // From another mailbox, so the lists kept for a return are what is known.
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Sent, cx));
    cx.run_until_parked();
    for thread in ["a1", "a2"] {
        let account = Some(ids[0].clone());
        hitechcloudmail.update(cx, |n, cx| {
            n.answer_notification(
                account,
                thread.into(),
                crate::integration::NoteAction::Archive,
                cx,
            );
        });
        cx.run_until_parked();
    }
    assert!(!has_label(&servers[0], "a1", "INBOX"));
    assert!(!has_label(&servers[1], "b1", "INBOX"), "the same email");
    assert!(!has_label(&servers[0], "a2", "INBOX"));
    assert!(
        has_label(&servers[1], "b2", "INBOX"),
        "another conversation"
    );
}

#[gpui::test]
fn a_new_reply_shows_though_an_older_copy_is_snoozed(app: &mut gpui::TestAppContext) {
    let now = chrono::Utc::now().timestamp_millis();
    let servers = same_email_twice(now);
    let (_one, ids, hitechcloudmail, cx) = launched_dedup(app, &servers);
    combine_in_all_inboxes(&hitechcloudmail, cx);
    let choice = super::threads::SnoozeChoice {
        icon: "clock",
        label: "Later".into(),
        hint: "tomorrow".into(),
        until_ms: now + 3_600_000,
        no_reply: false,
    };
    hitechcloudmail.update(cx, |n, cx| n.snooze(choice, cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, _| {
        let listed = |known: &[&str]| {
            let mut summary = dedup_summary("b1", &["INBOX", "UNREAD"], now, "Body", "");
            summary.message_ids = known.iter().map(|id| id.to_string()).collect();
            let mut mail = Mail::from_summary(summary);
            mail.account = Some(ids[1].clone());
            n.deduplicate_rows(View::ALL_INBOXES, vec![mail]).0.len()
        };
        assert_eq!(
            listed(&["<same@example.com>"]),
            0,
            "the snoozed email's copy"
        );
        assert_eq!(
            listed(&["<same@example.com>", "<reply@example.com>"]),
            1,
            "a reply came"
        );
    });
}

/// The app on an account whose thread "t1" is open with its content, that row listed again
/// with another preview, as an IMAP check lists it once the server's longer one came.
fn open_and_listed_anew<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: &Arc<Fake>,
) -> (
    OneApp,
    Entity<HiTechCloudMail>,
    Vec<crate::data::Mail>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, _ids, hitechcloudmail, cx) = launched_with(app, std::slice::from_ref(fake));
    cx.run_until_parked();
    let fresh = hitechcloudmail.update(cx, |n, cx| {
        n.selected = 0;
        n.open_selected(cx);
        n.mails.clone()
    });
    cx.run_until_parked();
    let mut fresh = fresh;
    hitechcloudmail.read_with(cx, |n, _| {
        assert_eq!(n.mails[0].id.as_deref(), Some("t1"));
        assert!(n.mails[0].loaded && !n.mails[0].body.is_empty());
    });
    for mail in &mut fresh {
        mail.loaded = false;
        mail.body = Default::default();
        mail.html = None;
    }
    fresh[0].snippet = "A longer preview of the same message".into();
    (one, hitechcloudmail, fresh, cx)
}

/// Whether the reader draws the open conversation's content, and what its row has.
fn drawn_and_row(hitechcloudmail: &mut HiTechCloudMail) -> (bool, bool) {
    let row = hitechcloudmail.mails[0].loaded;
    let drawn = hitechcloudmail.with_held(|n| n.mails[0].loaded && !n.mails[0].body.is_empty());
    assert_eq!(hitechcloudmail.mails[0].loaded, row, "only while it draws");
    (drawn, row)
}

#[test]
fn an_open_conversation_stays_while_it_is_read_again() {
    use std::sync::atomic::Ordering::SeqCst;
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    fake.add(Fake::thread("t2", &["INBOX"], now - 120_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, fresh, cx) = open_and_listed_anew(&mut app, &fake);
    let before = fake.downloaded.load(SeqCst);
    hitechcloudmail.update(cx, |n, cx| {
        n.install(fresh.clone(), cx);
        assert_eq!(n.mails[0].snippet, fresh[0].snippet);
        assert_eq!(
            drawn_and_row(n),
            (true, false),
            "shown, and still to be read"
        );
    });
    cx.run_until_parked();
    assert!(fake.downloaded.load(SeqCst) > before, "read again");
    hitechcloudmail.update(cx, |n, _| {
        assert_eq!(drawn_and_row(n), (true, true));
        assert!(n.held.is_none(), "the old content is let go");
    });
}

#[test]
fn an_open_conversation_that_could_not_be_read_again_stays_and_is_asked_for_later() {
    use std::sync::atomic::Ordering::SeqCst;
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    fake.add(Fake::thread("t2", &["INBOX"], now - 120_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, fresh, cx) = open_and_listed_anew(&mut app, &fake);
    fake.offline.store(true, SeqCst);
    hitechcloudmail.update(cx, |n, cx| n.install(fresh, cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, _| assert_eq!(drawn_and_row(n), (true, false)));
    // Back online, with nothing new at the next check.
    fake.offline.store(false, SeqCst);
    hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, _| assert_eq!(drawn_and_row(n), (true, true)));
}

#[test]
fn an_open_draft_saved_elsewhere_does_not_keep_its_old_text() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, mut fresh, cx) = open_and_listed_anew(&mut app, &fake);
    fresh[0].labels.push("DRAFT".into());
    hitechcloudmail.update(cx, |n, cx| {
        n.install(fresh, cx);
        assert_eq!(drawn_and_row(n), (false, false));
    });
}

#[test]
fn what_is_clicked_in_a_conversation_read_again_is_about_what_it_shows() {
    use std::sync::atomic::Ordering::SeqCst;
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for (k, message) in ["a", "b", "c"].into_iter().enumerate() {
        fake.add_message("t1", message, &["INBOX"], now - 60_000 + k as i64 * 1_000);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, fresh, cx) = open_and_listed_anew(&mut app, &fake);
    let asked = |fake: &Fake| {
        let trash = |(_, change): &(String, String)| change.contains("rash");
        fake.asked().iter().filter(|a| trash(a)).count()
    };
    fake.offline.store(true, SeqCst);
    hitechcloudmail.update(cx, |n, cx| {
        let had: Vec<_> = (0..4)
            .map(|at| n.message_header_at(at).map(|h| h.key))
            .collect();
        n.install(fresh, cx);
        assert!(!n.mails[0].loaded);
        // Its messages are found as before.
        let has: Vec<_> = (0..4)
            .map(|at| n.message_header_at(at).map(|h| h.key))
            .collect();
        assert_eq!(has, had);
        assert!(has[2].is_some() && has[3].is_none());
        // Deleting one never takes the conversation with it.
        n.delete_message(0, cx);
        assert!(n.notice.is_some());
        assert!(!n.done[0] && n.mails.len() == 1);
    });
    cx.run_until_parked();
    assert_eq!(asked(&fake), 0);
    // A reply answers the message shown.
    hitechcloudmail.update(cx, |n, cx| {
        let key = n.message_header_at(0).expect("the latest").key;
        let mail = n.open_mail().expect("open").into_owned();
        assert!(mail.loaded && mail.header.key == key);
        n.open_compose(ComposeKind::Reply, cx);
        let answers = n.compose.as_ref().and_then(|c| c.answered.as_ref());
        assert_eq!(answers.map(|m| m.header.key.clone()), Some(key));
    });
}

#[test]
fn a_message_menu_left_open_acts_on_its_message_once_a_newer_one_comes() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for (k, message) in ["a", "b"].into_iter().enumerate() {
        fake.add_message("t1", message, &["INBOX"], now - 60_000 + k as i64 * 1_000);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, mut fresh, cx) = open_and_listed_anew(&mut app, &fake);
    let key = |n: &HiTechCloudMail, at: usize| n.message_header_at(at).map(|h| h.key);
    // The menu of the latest, opened while the conversation is read again.
    fake.add_message("t1", "c", &["INBOX"], now);
    fresh[0].thread = Some("3".into());
    let meant = cx.update(|window, cx| {
        hitechcloudmail.update(cx, |n, cx| {
            n.install(fresh, cx);
            n.toggle_menu(Menu::Message(0), window, cx);
            key(n, 0).expect("the latest shown")
        })
    });
    cx.run_until_parked();
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(n.mails[0].loaded);
        assert_ne!(key(n, 0).as_ref(), Some(&meant), "a newer one came");
        let at = n.menu_message_at(0).expect("still there");
        assert_eq!(key(n, at), Some(meant.clone()));
    });
    // One no longer there: nothing else in its place.
    hitechcloudmail.update(cx, |n, _| {
        n.menu_message = Some("gone".into());
        assert_eq!(n.menu_message_at(0), None);
    });
}

/// Opens a conversation with `labels` in `view`, with Load remote images on, and says
/// whether its images load as it opens, and whether they do as it is printed.
fn images_load_in(view: View, labels: &[&str]) -> (bool, bool) {
    images_load(view, labels, Default::default())
}

/// The same, for mail that came protected as `security` says.
fn images_load(view: View, labels: &[&str], security: crate::smime::Security) -> (bool, bool) {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", labels, 1));
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    hitechcloudmail.update(cx, |n, cx| {
        n.settings.load_images = true;
        n.select_mailbox(view, cx);
    });
    cx.run_until_parked();
    open_the_top(cx);
    hitechcloudmail.update(cx, |n, cx| {
        n.original = true;
        let mail = &mut n.mails[n.selected];
        assert_eq!(mail.id.as_deref(), Some("t1"));
        mail.loaded = true;
        mail.html = Some("<img src=\"https://track.example/seen.gif\">".into());
        mail.header.security = security;
        cx.notify();
    });
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, _| {
        let mail = &n.mails[n.selected];
        let printed = [n.print_message(mail, 0, true)];
        (n.original_images, n.prints_images(mail, &printed, true))
    })
}

#[test]
fn remote_images_wait_in_spam_with_load_remote_images_on() {
    assert_eq!(images_load_in(View::Inbox, &["INBOX"]), (true, true));
    assert_eq!(images_load_in(View::Spam, &["SPAM"]), (false, false));
}

/// Most servers forget that a deleted email was in Spam: it is only in Trash then.
#[test]
fn remote_images_wait_in_trash_where_deleted_spam_goes() {
    assert_eq!(images_load_in(View::Trash, &["TRASH"]), (false, false));
}

/// S/MIME encryption can be changed on the way without a trace, so that an image's address
/// carries the text to someone else (EFAIL). OpenPGP's is refused when it was changed.
#[test]
fn remote_images_wait_in_mail_decrypted_with_smime() {
    use crate::smime::{Encryption, Scheme, Security};
    let decrypted = |scheme| Security {
        encryption: Encryption::Decrypted,
        scheme,
        ..Default::default()
    };
    let load = |scheme| images_load(View::Inbox, &["INBOX"], decrypted(scheme));
    assert_eq!(load(Scheme::Smime), (false, false));
    assert_eq!(load(Scheme::OpenPgp), (true, true));
}

#[test]
fn a_reply_sent_from_its_draft_shows_in_its_conversation_in_place_of_the_draft() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    // A reply saved earlier, listed in its conversation.
    let saved = mail::Provider::save_draft(
        &*fake,
        None,
        &mail::Outgoing {
            to: "m1@example.com".into(),
            subject: "Re: Subject t1".into(),
            body: "Nah all good. Thanks.".into(),
            reply: Some(mail::ReplyTo {
                thread_id: "t1".into(),
                message_id: "<m1@example.com>".into(),
                references: Vec::new(),
            }),
            ..Default::default()
        },
    )
    .expect("a draft");
    fake.add_message("t1", &saved.message_id, &["DRAFT"], 2_000);
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.load_body("t1".into(), account, cx)
    });
    cx.run_until_parked();
    assert_eq!(
        shown_in_t1(&hitechcloudmail, cx),
        ["m1", saved.message_id.as_str()]
    );
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| n.open_draft(0, false, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(on_its_way(&shown), "shown from Send: {shown:?}");
    assert_eq!(shown.len(), 2, "in place of its draft: {shown:?}");
    // Gmail sends the draft's message as it is: the reply still shows, once.
    fake.add_message("t1", &saved.message_id, &["SENT"], 2_000);
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    // Opened again: listed anew since, it is read again.
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.load_body("t1".into(), account, cx)
    });
    cx.run_until_parked();
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert_eq!(shown.len(), 2, "sent: {shown:?}");
    assert!(
        on_its_way(&shown) || shown.contains(&saved.message_id),
        "{shown:?}"
    );
}

#[test]
fn a_reply_sent_stays_while_its_draft_is_still_listed_and_its_copy_is_not() {
    // IMAP: the draft is deleted after the send, and the server files its Sent copy
    // later. A reload meanwhile lists the draft still: it is not the sent copy.
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    let (account, draft) = reply_waiting_to_go(&fake, &hitechcloudmail, cx);
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(on_its_way(&shown), "sent, draft still listed: {shown:?}");
    assert!(!shown.contains(&draft), "{shown:?}");
    // Then the draft is gone, and the copy is not filed yet.
    without_draft(&fake, &draft);
    hitechcloudmail.update(cx, |n, cx| n.load_body("t1".into(), account, cx));
    cx.run_until_parked();
    let shown = shown_in_t1(&hitechcloudmail, cx);
    assert!(on_its_way(&shown), "until its copy is listed: {shown:?}");
}

#[test]
fn a_reply_sent_from_drafts_leaves_its_conversation_in_the_inbox() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    // Its draft, sent from Drafts, stays out of Drafts while the server still lists it
    // (`show_draft_row`). The draft is in its conversation, by the same id.
    hitechcloudmail.update(cx, |n, cx| {
        let key = ("t1".to_string(), n.account_id.clone());
        n.hidden_drafts.insert(key, true);
        n.refresh(cx);
    });
    cx.run_until_parked();
    hitechcloudmail.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        assert!(n.visible().contains(&row), "t1 shows in the inbox");
    });
}

#[test]
fn a_draft_sent_while_the_inbox_shows_leaves_its_conversation_there() {
    // Sent from Drafts, the inbox opened before the server took it: the draft leaves
    // Drafts (`show_draft_row`), not its conversation the inbox lists by the same id.
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    hitechcloudmail.update(cx, |n, cx| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        n.selected = row;
        n.show_draft_row(None, "t1", false, cx);
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        assert!(n.visible().contains(&row), "t1 still shows in the inbox");
        assert_eq!(n.selected, row, "and stays open");
    });
}

#[test]
fn a_conversation_with_a_draft_read_again_folds_no_message_open() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m0", &["INBOX"], 500);
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    fake.add_message("t1", "d1", &["DRAFT"], 1_500);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    // The first check may list the inbox from a store with nothing in it yet; the next one
    // has it.
    downloaded(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    let m0_open = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| {
            let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
            let m0 = n.mails[row]
                .earlier
                .iter()
                .find(|e| e.header.key.ends_with("m0"));
            m0.is_some_and(|e| e.expanded)
        })
    };
    hitechcloudmail.update(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        let m0 = n.mails[row]
            .earlier
            .iter_mut()
            .find(|e| e.header.key.ends_with("m0"));
        m0.expect("m0 shows").expanded = true;
    });
    assert!(m0_open(cx));
    // A new message in it: listed again and read again, drawn at every step meanwhile.
    fake.add_message("t1", "m2", &["INBOX"], 2_000);
    hitechcloudmail.update(cx, |n, cx| n.refresh(cx));
    for _ in 0..5_000 {
        hitechcloudmail.update(cx, |n, _| n.with_held(|_| ()));
        if !cx.executor().tick() {
            break;
        }
    }
    cx.run_until_parked();
    assert!(m0_open(cx), "the message opened stays open");
}

#[test]
fn a_reply_written_in_its_conversation_leaves_the_drafts_count_once_sent() {
    // Saved as a draft while written, and counted in Drafts: once the server takes it,
    // Drafts counts it no more, not only once Drafts is listed again.
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    hitechcloudmail.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Nah all good. Thanks.");
    wait(cx, Duration::from_secs(5));
    hitechcloudmail.update(cx, |n, cx| {
        let composer = n.compose.take().expect("the reply");
        assert!(composer.listed_as.is_none(), "never shown in Drafts here");
        n.counts.insert("DRAFT".into(), (0, 1));
        n.sent_from_draft(&composer, cx);
        assert_eq!(n.counts.get("DRAFT").map(|c| c.1), Some(0));
    });
}

/// Typing on in the search panel gives up the search of the kept mail for what was typed
/// before, and the one for what is typed now goes on.
#[test]
fn typing_on_in_the_search_panel_stops_the_search_before() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], 1));
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) =
        launched_after(&mut app, std::slice::from_ref(&fake), |_| {});
    let typed = |text: &str, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |n, cx| {
            n.finder
                .update(cx, |field, cx| field.set(text.into(), usize::MAX, cx));
            n.finder_changed(cx);
            n.finder_stop.clone()
        })
    };
    let stopped = |stop: &AtomicBool| stop.load(std::sync::atomic::Ordering::SeqCst);
    let first = typed("sub", cx);
    assert!(!stopped(&first));
    let second = typed("subject", cx);
    assert!(stopped(&first));
    cx.run_until_parked();
    assert!(!stopped(&second));
    hitechcloudmail.read_with(cx, |n, _| assert_eq!(n.finder_hits.len(), 1));
    hitechcloudmail.update(cx, |n, cx| n.close_finder(cx));
    assert!(stopped(&second));
}

/// A search the kept mail answers whole (every message kept): newer matches in Trash take
/// nothing from the page, and a long answer goes on from the kept mail as the list pages
/// down, all of it, the servers never asked for the list.
#[test]
fn a_kept_search_lists_every_match_past_newer_trash_a_page_at_a_time() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for n in 0..40 {
        fake.add(Fake::thread(&format!("t{n}"), &["TRASH"], now - n * 60_000));
    }
    for n in 40..110 {
        fake.add(Fake::thread(&format!("i{n}"), &["INBOX"], now - n * 60_000));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) =
        launched_after(&mut app, std::slice::from_ref(&fake), |_| {
            let mut settings = crate::settings::load();
            settings.keep_mail = hitechcloud_mail_core::mailstore::Window::Everything;
            crate::settings::save(&settings).expect("the tests' settings");
            crate::settings::flush();
        });
    // Trash kept too, as when it was opened.
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::Trash, cx));
    let done = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| n.fills[&n.account_id].progress().done)
    };
    for _ in 0..600 {
        if done(cx) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
        wait(cx, Duration::from_secs(1));
    }
    assert!(done(cx), "everything kept");
    hitechcloudmail.update(cx, |n, cx| n.search_for("subject", None, cx));
    cx.run_until_parked();
    let listed = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| {
            assert!(
                n.mails
                    .iter()
                    .all(|m| m.id.as_deref().is_some_and(|id| id.starts_with('i')))
            );
            n.mails.len()
        })
    };
    assert_eq!(listed(cx), hitechcloud_mail_core::listing::PAGE);
    // Counted in the kept mail: exact before the rest is listed.
    hitechcloudmail.read_with(cx, |n, _| assert_eq!(n.search_total(), Some((70, true))));
    for _ in 0..5 {
        hitechcloudmail.update(cx, |n, cx| n.load_more(cx));
        cx.run_until_parked();
    }
    assert_eq!(listed(cx), 70, "every match in the inbox");
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(n.more().is_none());
        assert_eq!(n.search_total(), Some((70, true)));
        assert!(
            n.server_search.is_none(),
            "the list never asked the servers"
        );
    });
}

/// The same under All inboxes: every account's matches, newest first, a page at a time
/// from the kept mail, none twice, once every account keeps all its mail.
#[test]
fn a_kept_search_of_every_account_pages_from_the_kept_mail() {
    let now = chrono::Utc::now().timestamp_millis();
    let (work, home) = (Fake::new("me@work.example"), Fake::new("me@home.example"));
    for n in 0..50 {
        work.add(Fake::thread(
            &format!("w{n:02}"),
            &["INBOX"],
            now - (2 * n) * 60_000,
        ));
        home.add(Fake::thread(
            &format!("h{n:02}"),
            &["INBOX"],
            now - (2 * n + 1) * 60_000,
        ));
    }
    let mut app = gpui::TestAppContext::single();
    let servers = [work, home];
    let (_one, ids, hitechcloudmail, cx) = launched_after(&mut app, &servers, |ids| {
        let mut settings = crate::settings::load();
        settings.keep_mail = hitechcloud_mail_core::mailstore::Window::Everything;
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
        left_on_all_inboxes(&ids[0]);
    });
    let done = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| {
            ids.iter()
                .all(|id| n.fills.get(id).is_some_and(|f| f.progress().done))
        })
    };
    for _ in 0..600 {
        if done(cx) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
        wait(cx, Duration::from_secs(1));
    }
    assert!(done(cx), "everything kept");
    hitechcloudmail.update(cx, |n, cx| n.search_for("subject", None, cx));
    cx.run_until_parked();
    let listed = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| {
            assert!(n.mailbox.is_every(), "every account searched");
            n.mails
                .iter()
                .filter_map(|m| m.id.clone())
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(listed(cx).len(), hitechcloud_mail_core::listing::PAGE);
    for _ in 0..6 {
        hitechcloudmail.update(cx, |n, cx| n.load_more(cx));
        cx.run_until_parked();
    }
    let every: Vec<String> = (0..50)
        .flat_map(|n| [format!("w{n:02}"), format!("h{n:02}")])
        .collect();
    assert_eq!(listed(cx), every, "all of them, newest first, none twice");
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(n.more().is_none());
        assert!(
            n.server_search.is_none(),
            "the list never asked the servers"
        );
    });
}

/// `from:me` is the account's own address on every page of a search of the kept mail, not
/// the word: Megan's mail, newer and older, is never listed.
#[test]
fn from_me_stays_the_accounts_own_address_on_later_pages() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for n in 0..100 {
        let mine = n % 2 == 0;
        let id = format!("{}{n}", if mine { "own" } else { "other" });
        let mut row = Fake::thread(&id, &["INBOX"], now - n * 60_000);
        (row.sender, row.sender_address) = if mine {
            ("Ana".into(), "me@example.com".into())
        } else {
            ("Me Megan".into(), "megan@example.net".into())
        };
        row.senders = vec![row.sender_address.clone()];
        fake.add(row);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) =
        launched_after(&mut app, std::slice::from_ref(&fake), |_| {
            let mut settings = crate::settings::load();
            settings.keep_mail = hitechcloud_mail_core::mailstore::Window::Everything;
            crate::settings::save(&settings).expect("the tests' settings");
            crate::settings::flush();
        });
    let done = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| n.fills[&n.account_id].progress().done)
    };
    for _ in 0..600 {
        if done(cx) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
        wait(cx, Duration::from_secs(1));
    }
    assert!(done(cx), "everything kept");
    hitechcloudmail.update(cx, |n, cx| n.search_for("from:me", None, cx));
    cx.run_until_parked();
    let listed = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| {
            let ids: Vec<String> = n.mails.iter().filter_map(|m| m.id.clone()).collect();
            assert!(ids.iter().all(|id| id.starts_with("own")), "{ids:?}");
            ids.len()
        })
    };
    assert_eq!(listed(cx), hitechcloud_mail_core::listing::PAGE);
    for _ in 0..4 {
        hitechcloudmail.update(cx, |n, cx| n.load_more(cx));
        cx.run_until_parked();
    }
    assert_eq!(listed(cx), 50);
}

#[test]
fn a_row_in_a_label_shows_its_other_labels_and_how_many_more() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        hitechcloudmail.labels = ["Work", "Travel", "Receipts", "Family"]
            .iter()
            .enumerate()
            .map(|(n, name)| mail::Label::new(format!("L{n}"), name.to_string()))
            .collect();
        let row = &mut hitechcloudmail.mails[0].row;
        row.labels = ["INBOX", "L0", "L1", "L2", "L3"].map(String::from).to_vec();
        // In Work: Travel first, then Receipts and Family, never Work.
        hitechcloudmail.mailbox = View::Label(0);
        let mail = &hitechcloudmail.mails[0];
        let first = hitechcloudmail
            .first_label(mail)
            .map(|(_, l)| l.name.clone());
        let more: Vec<&str> = hitechcloudmail
            .more_labels(mail)
            .iter()
            .map(|(_, l)| l.name.as_str())
            .collect();
        assert_eq!(first.as_deref(), Some("Travel"));
        assert_eq!(more, ["Receipts", "Family"], "not the open Work");
        // In the inbox: Work first, then the other three.
        hitechcloudmail.mailbox = View::Inbox;
        let mail = &hitechcloudmail.mails[0];
        assert_eq!(hitechcloudmail.more_labels(mail).len(), 3);
    });
}

#[test]
fn a_very_narrow_rows_pills_keep_one_gap() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.look.no_split = true;
        let row = &mut hitechcloudmail.mails[0].row;
        row.sender = "Bartholomew Featherstonehaugh of Northwind".into();
        row.cast = Default::default();
        row.thread = Some("3".into());
        row.has_attachments = Some(true);
        cx.notify();
    });
    // The names fill the line, so nothing is left between the count and the paperclip.
    cx.simulate_resize(gpui::size(crate::ui::to_screen(340.), px(700.)));
    cx.run_until_parked();
    let count = cx.debug_bounds("row-count").expect("the message count");
    let clip = cx.debug_bounds("row-clip").expect("the paperclip");
    let gap = f32::from(clip.left() - count.right());
    let one = f32::from(crate::ui::to_screen(8.));
    assert!((gap - one).abs() < 1., "one gap ({one}), not {gap}");
}

#[test]
fn a_pills_x_has_the_same_room_on_its_right_as_over_and_under_it() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    hitechcloudmail.update(cx, |n, cx| {
        n.labels = vec![mail::Label::new("L0", "Work")];
        n.mails[0].row.labels.push("L0".into());
        let account = n.account_id.clone();
        let id = n.mails[0].id.clone().expect("an id");
        assert!(n.open_listed(&account, &id, cx), "it is listed");
    });
    cx.run_until_parked();
    let even = |cx: &mut gpui::VisualTestContext, pill: &'static str, x: &'static str| {
        let pill = cx.debug_bounds(pill).expect(pill);
        let x = cx.debug_bounds(x).expect(x);
        let right = f32::from(pill.right() - x.right());
        for gap in [x.top() - pill.top(), pill.bottom() - x.bottom()] {
            let gap = f32::from(gap);
            assert!(
                (right - gap).abs() < 0.6,
                "{right} on the right, {gap} beside"
            );
        }
    };
    even(cx, "thread-label-0", "thread-label-x-0");
    hitechcloudmail.update(cx, |n, cx| {
        n.mails[n.selected].header.from = mail::Person {
            name: String::new(),
            address: "ana@example.com".into(),
        };
        n.open_compose(ComposeKind::Reply, cx)
    });
    cx.run_until_parked();
    // Its address fields open folded.
    hitechcloudmail.update(cx, |n, cx| n.focus_field(Field::To, None, cx));
    cx.run_until_parked();
    even(cx, "recipient-0-0", "recipient-x-0-0");
}

#[test]
fn gmail_with_all_mail_hidden_says_what_to_turn_on() {
    let error = anyhow::Error::new(mail::AllMailHidden);
    assert_eq!(error_text(&error), t!("errors-all-mail-hidden").to_string());
    // What a server said on top of it stays as it is.
    let said = error.context("Gmail said no");
    assert_eq!(error_text(&said), "Gmail said no");
}

#[test]
fn all_inboxes_lists_each_category_of_the_accounts_that_have_it() {
    use hitechcloud_mail_core::settings::CategoryStyle;
    let server = |email: &str, id: &str| {
        let fake = Fake::new(email);
        for (kind, label) in [
            ("people", "CATEGORY_PERSONAL"),
            ("news", "CATEGORY_PROMOTIONS"),
        ] {
            let id = format!("{id}-{kind}");
            fake.add(Fake::thread(&id, &["INBOX", "UNREAD", label], 1_000));
        }
        fake
    };
    let servers = [
        server("me@work.example", "work"),
        server("me@home.example", "home"),
        server("me@club.example", "club"),
        server("me@plain.example", "plain"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) =
        launched_after(&mut app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    let split = |n: &HiTechCloudMail| n.sidebar_now().section("split");
    // Off everywhere: nothing under All inboxes.
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(split(n).is_empty() && !n.sidebar_now().titled("split"));
    });
    // Two accounts have People and Newsletters, one Important and Other, the last none.
    hitechcloudmail.update(cx, |n, _| {
        for (id, style) in [
            (&ids[0], CategoryStyle::Categories),
            (&ids[1], CategoryStyle::Categories),
            (&ids[2], CategoryStyle::ImportantOther),
        ] {
            n.settings.inbox_categories.insert(id.clone(), style);
        }
    });
    let people = View::every(View::Primary);
    hitechcloudmail.read_with(cx, |n, _| {
        let all = [
            View::Priority,
            View::Primary,
            View::Updates,
            View::Promotions,
            View::Other,
        ];
        assert_eq!(split(n), all.map(View::every));
        assert!(n.sidebar_now().titled("split"));
    });
    hitechcloudmail.update(cx, |n, cx| n.go_to_row(SidebarRow::Mailbox(people), cx));
    cx.run_until_parked();
    let mut listed = rows(&hitechcloudmail, cx);
    listed.sort();
    // Both unread (`rows`).
    assert_eq!(listed, ["home-people*", "work-people*"]);
    hitechcloudmail.read_with(cx, |n, _| {
        assert_eq!(n.mailbox, people);
        assert!(n.every_mode(), "still every account's sidebar");
        assert_eq!(n.every_count(people).as_deref(), Some("2"));
    });
}

/// Something read off the main thread posts an event (`smart_mailboxes::load`), in this
/// test or another: no app of the tests may be woken by it, on a thread not its own.
#[gpui::test]
fn an_event_posted_from_another_thread_wakes_no_app_of_the_tests(app: &mut gpui::TestAppContext) {
    let server = Fake::new("me@example.com");
    let (_one, _ids, _hitechcloud_mail, cx) = launched_with(app, &[server]);
    cx.run_until_parked();
    std::thread::spawn(|| crate::integration::post(crate::integration::Event::SmartMailboxes))
        .join()
        .expect("posted");
    cx.run_until_parked();
}

#[test]
fn a_docked_reply_opens_as_tall_as_the_last_one_was_left() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add_message("one", "one0", &["INBOX"], now - 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_the_top(cx);
    cx.simulate_resize(gpui::size(px(1280.), px(1000.)));
    cx.run_until_parked();
    let reply = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
        cx.run_until_parked();
    };
    // How tall it is drawn, and the size its card would float at.
    let tall = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |n, _| {
            assert!(n.compose_docked());
            let window = n.compose_window_height();
            let card = n.compose.as_ref().expect("a reply").size;
            (n.link_peek_bottom() - 8., card, window)
        })
    };
    reply(cx);
    let (height, card, window) = tall(cx);
    assert!((height - window * 0.6).abs() < 1., "{height} of {window}");
    // Its top edge dragged down by 100.
    let edge = px(window - height);
    let (from, to) = (
        gpui::point(px(900.), edge),
        gpui::point(px(900.), edge + px(100.)),
    );
    cx.simulate_mouse_down(from, gpui::MouseButton::Left, Default::default());
    cx.simulate_mouse_move(to, gpui::MouseButton::Left, Default::default());
    cx.simulate_mouse_up(to, gpui::MouseButton::Left, Default::default());
    let (dragged, after, _) = tall(cx);
    assert!(
        (height - dragged - 100.).abs() < 1.,
        "{height} to {dragged}"
    );
    assert_eq!(after, card, "the floating card keeps its size");
    // Saved, for the next launch to read.
    assert_eq!(crate::composer_place::load().docked, Some(dragged));
    // A window too short for it shows less of it, and what was left is kept.
    cx.simulate_resize(gpui::size(px(1280.), px(560.)));
    cx.run_until_parked();
    let (short, _, window) = tall(cx);
    assert!(short < dragged, "{short} of {window}");
    assert!((window - short - 120.).abs() < 1., "{short} of {window}");
    hitechcloudmail.read_with(cx, |n, _| {
        assert_eq!(n.composer_place.docked, Some(dragged));
    });
    cx.simulate_resize(gpui::size(px(1280.), px(1000.)));
    cx.run_until_parked();
    assert_eq!(tall(cx).0, dragged);
    // The next one opens so.
    hitechcloudmail.update(cx, |n, cx| {
        n.compose = None;
        n.composer_gone(cx);
    });
    cx.run_until_parked();
    reply(cx);
    assert_eq!(tall(cx).0, dragged);
}
