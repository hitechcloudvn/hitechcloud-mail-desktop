//! A mail service that asks HiTechCloud Mail to slow down: the account is left alone for a while,
//! longer each time, and the first load waits it out (in GPUI's test app, with servers in
//! memory, as `app_tests`).

use super::app_tests::launched_with;
use super::*;
use hitechcloud_mail_core::testing::Fake;

fn limit() -> anyhow::Error {
    anyhow::Error::new(mail::RateLimited)
}

#[test]
fn a_limit_holds_the_account_back_longer_each_time_until_it_answers() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[fake]);
    let id = ids[0].clone();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        // Never a real notification from a test.
        hitechcloudmail.settings.notifications = false;
        hitechcloudmail.feed_checked(&id, Some(&limit()), cx);
        assert_eq!(hitechcloudmail.cooldowns[&id].0, 1);
        let left = hitechcloudmail.cooling_left(&id).expect("held back");
        assert!(left <= first_sync::cool_wait(1) && left > first_sync::cool_wait(1) / 2);
        let Some(menus::Pill::Cooldown { account, left, .. }) = hitechcloudmail.cooldown_pill()
        else {
            panic!("no cooldown card");
        };
        assert_eq!((account.as_str(), left.is_some()), ("me@example.com", true));

        // Another request's limit while it waits is the same one.
        hitechcloudmail.feed_checked(&id, Some(&limit()), cx);
        assert_eq!(hitechcloudmail.cooldowns[&id].0, 1);

        // One after the wait is the next in a row: twice as long.
        hitechcloudmail.cooldowns.get_mut(&id).expect("held back").1 = std::time::Instant::now();
        hitechcloudmail.feed_checked(&id, Some(&limit()), cx);
        assert_eq!(hitechcloudmail.cooldowns[&id].0, 2);
        assert!(hitechcloudmail.cooling_left(&id).expect("held back") > first_sync::cool_wait(1));

        // An answer ends it, and its card.
        hitechcloudmail.feed_checked(&id, None, cx);
        assert!(
            hitechcloudmail.cooling_left(&id).is_none()
                && hitechcloudmail.cooldown_pill().is_none()
        );
    });
}

#[test]
fn offline_ends_a_cooldown_and_another_error_starts_none() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[fake]);
    let id = ids[0].clone();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.settings.notifications = false;
        hitechcloudmail.feed_checked(&id, Some(&anyhow::anyhow!("connection reset")), cx);
        assert!(hitechcloudmail.cooldowns.is_empty());
        hitechcloudmail.feed_checked(&id, Some(&limit()), cx);
        hitechcloudmail.feed_checked(&id, Some(&anyhow::Error::new(mail::Offline)), cx);
        assert!(hitechcloudmail.cooldowns.is_empty());
    });
}

#[test]
fn the_first_load_waits_out_a_limit_and_says_why_after_a_while() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[fake]);
    let id = ids[0].clone();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.settings.notifications = false;
        // Nothing has loaded yet.
        hitechcloudmail.mails.clear();
        hitechcloudmail.status = Status::Loading;

        // Another error is no wait: "Something went wrong".
        assert!(!hitechcloudmail.wait_out_busy(&anyhow::anyhow!("bad password"), cx));

        assert!(hitechcloudmail.wait_out_busy(&limit(), cx));
        assert!(hitechcloudmail.wait_out_busy(&limit(), cx));
        assert!(hitechcloudmail.busy_tries == 2 && hitechcloudmail.status == Status::Loading);
        // The account is held back, as for any other request of it.
        assert!(hitechcloudmail.cooling_left(&id).is_some());
        // Not said at once: a short wait needs no words.
        assert_eq!(hitechcloudmail.busy_note(), None);
        let now = std::time::Instant::now();
        // None on a clock started less than 16 s ago (a machine just booted): the note
        // cannot be waited for then, and is not checked.
        let then = now.checked_sub(Duration::from_secs(16));
        if let Some(then) = then {
            hitechcloudmail.busy_since = Some((then, now));
            assert_eq!(
                hitechcloudmail.busy_note(),
                Some(t!("app-loading-rate-limited"))
            );
        }

        // A server too slow to answer is said as that.
        assert!(hitechcloudmail.wait_out_busy(&anyhow::Error::new(crate::checking::TooSlow), cx));
        if then.is_some() {
            assert_eq!(hitechcloudmail.busy_note(), Some(t!("app-loading-slow")));
        }

        // Once loaded, there is nothing to wait out.
        hitechcloudmail.loaded();
        assert_eq!(
            (hitechcloudmail.busy_note(), hitechcloudmail.busy_tries),
            (None, 0)
        );
        assert!(!hitechcloudmail.wait_out_busy(&limit(), cx));
    });
}
