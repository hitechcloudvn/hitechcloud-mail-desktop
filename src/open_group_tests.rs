//! An open group's older mail, looked for on the server (`group_older.rs`), in GPUI's test
//! app with a server in memory, as `sender_groups_tests`.

use super::a11y_tests::{A11yTree, screen_reader_on};
use super::app_tests::{launched_after, launched_with, left_on_all_inboxes};
use super::list::Slot;
use super::sender_groups_tests::{
    all_kept, changed, check, from, group, in_reader, open, settle, shown,
};
use super::*;
use hitechcloud_mail_core::grouping::{OfSender, sender_query};
use hitechcloud_mail_core::testing::Fake;

const MINUTE: i64 = 60_000;
const ANA: &str = "ana@example.com";

/// A mailbox deeper than a page, with two from ana at the top.
fn long(email: &str, id: &str) -> Arc<Fake> {
    let fake = Fake::new(email);
    for n in 0..160 {
        let address = if n < 2 {
            ANA.to_string()
        } else {
            format!("p{n}@example.org")
        };
        let row = from(&format!("{id}{n}"), &address, &["INBOX"], (n + 1) * MINUTE);
        fake.add(row);
    }
    fake
}

/// What the search for ana's mail in the inbox asks. A thread with it in its subject is one
/// the server in memory finds.
fn asked(unread_only: bool) -> String {
    sender_query(&OfSender {
        view: View::Inbox,
        label_id: None,
        label_name: None,
        address: ANA,
        own: &[],
        unread_only,
        messages: false,
    })
    .expect("a search")
}

/// `count` older conversations of `address` that only the server knows of, from `ago`
/// minutes back.
fn add_older(fake: &Fake, id: &str, address: &str, count: i64, ago: i64) {
    for n in 0..count {
        let mut row = from(&format!("{id}{n}"), address, &["INBOX"], (ago + n) * MINUTE);
        row.subject = asked(false);
        fake.add(row);
    }
}

/// How many requests the server has had.
fn requests(fake: &Fake) -> u64 {
    fake.requests.load(std::sync::atomic::Ordering::SeqCst)
}

fn set_offline(fake: &Fake, offline: bool) {
    fake.offline
        .store(offline, std::sync::atomic::Ordering::SeqCst);
}

fn slots(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) -> Vec<Slot> {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.list_slots(&hitechcloudmail.shown_rows())
    })
}

/// The number by the open group's name.
fn heading(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) -> String {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail
            .open_group_count(hitechcloudmail.shown_rows().len())
            .to_string()
    })
}

/// Two fingers up over the list: further down it.
fn scroll(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) {
    let list = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.list_scroll.bounds()
    });
    cx.simulate_event(gpui::ScrollEvent {
        position: list.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-40.))),
        ..Default::default()
    });
    settle(cx);
}

fn grouped(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) {
    all_kept(hitechcloudmail, cx, &[View::Inbox]);
    group(hitechcloudmail, cx, true);
    settle(cx);
}

#[test]
fn older_mail_of_the_sender_joins_the_open_group() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 20, 300);
    // One whose address only has hers in it.
    add_older(&fake, "other", "diana@example.com", 1, 290);
    let row = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            let group = hitechcloudmail.group_at(0).expect("her group");
            (group.rows.len(), group.more)
        })
    };
    assert_eq!(row(cx), (2, true));
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.open_group(ANA, false, cx)
    });
    assert_eq!(heading(&hitechcloudmail, cx), "2 or more");
    settle(cx);
    let listed = shown(&hitechcloudmail, cx);
    assert_eq!(listed.len(), 22, "{listed:?}");
    assert_eq!(listed[21], "old19");
    assert_eq!(heading(&hitechcloudmail, cx), "22 conversations");
    assert!(
        !slots(&hitechcloudmail, cx)
            .iter()
            .any(|s| matches!(s, Slot::Waiting(_)))
    );
    // Its row says the same until the inbox is checked again.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.close_group(cx));
    cx.run_until_parked();
    assert_eq!(row(cx), (22, false));
    changed(&fake, "m5");
    check(&hitechcloudmail, cx);
    settle(cx);
    assert!(row(cx).1);
}

#[test]
fn every_account_of_the_group_is_asked() {
    let (mine, work, home) = (
        long("me@example.com", "a"),
        long("work@example.com", "b"),
        long("home@example.com", "c"),
    );
    let mut app = gpui::TestAppContext::single();
    let accounts = [mine.clone(), work.clone(), home.clone()];
    let (_one, _, hitechcloudmail, cx) =
        launched_after(&mut app, &accounts, |ids| left_on_all_inboxes(&ids[0]));
    grouped(&hitechcloudmail, cx);
    add_older(&mine, "olda", ANA, 3, 300);
    add_older(&work, "oldb", ANA, 3, 400);
    add_older(&home, "oldc", ANA, 3, 500);
    // One that cannot be reached hides nothing of the others.
    set_offline(&work, true);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    let listed = shown(&hitechcloudmail, cx);
    let of = |id: &str| listed.iter().filter(|row| row.starts_with(id)).count();
    assert_eq!((of("olda"), of("oldb"), of("oldc")), (3, 0, 3));
    assert_eq!(heading(&hitechcloudmail, cx), "12 or more");
    set_offline(&work, false);
    scroll(&hitechcloudmail, cx);
    let listed = shown(&hitechcloudmail, cx);
    assert_eq!(listed.len(), 15);
    // By date, whichever account they are in.
    assert!(listed[9].starts_with("oldb"), "{listed:?}");
    assert_eq!(heading(&hitechcloudmail, cx), "15 conversations");
}

#[test]
fn a_late_answer_after_closing_changes_nothing() {
    let (fake, other) = (long("me@example.com", "m"), long("work@example.com", "w"));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &[fake.clone(), other]);
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 20, 300);
    let all = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            let old = |m: &&Mail| m.id.as_deref().is_some_and(|id| id.starts_with("old"));
            hitechcloudmail.mails.iter().filter(old).count()
        })
    };
    // Closed while it is asked for.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.open_group(ANA, false, cx);
        hitechcloudmail.load_more(cx);
        assert!(hitechcloudmail.loading_page());
        hitechcloudmail.close_group(cx);
    });
    settle(cx);
    assert_eq!(all(cx), 0);
    // Closed and opened again: the first answer is not the second one's.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.open_group(ANA, false, cx);
        hitechcloudmail.load_more(cx);
        hitechcloudmail.close_group(cx);
        hitechcloudmail.open_group(ANA, false, cx);
        assert!(!hitechcloudmail.loading_page());
    });
    settle(cx);
    assert_eq!(shown(&hitechcloudmail, cx).len(), 22);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.close_group(cx));
    // Another account shown meanwhile, where ana has a group too.
    changed(&fake, "m5");
    check(&hitechcloudmail, cx);
    settle(cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.open_group(ANA, false, cx);
        hitechcloudmail.load_more(cx);
        hitechcloudmail.go_to_row(SidebarRow::Account(ids[1].clone()), cx);
    });
    settle(cx);
    assert_eq!(all(cx), 0);
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.open_entry().is_none()
    }));
}

#[test]
fn offline_says_so_and_scrolling_tries_again() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 20, 300);
    set_offline(&fake, true);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    assert_eq!(shown(&hitechcloudmail, cx).len(), 2);
    assert_eq!(slots(&hitechcloudmail, cx).last(), Some(&Slot::Offline));
    assert!(cx.debug_bounds("list-offline").is_some());
    assert_eq!(heading(&hitechcloudmail, cx), "2 or more");
    screen_reader_on(cx);
    A11yTree::of(cx).expect("Status", &t!("app-kept-paused-offline"));
    // Still offline: it says so again.
    scroll(&hitechcloudmail, cx);
    assert_eq!(slots(&hitechcloudmail, cx).last(), Some(&Slot::Offline));
    set_offline(&fake, false);
    scroll(&hitechcloudmail, cx);
    assert_eq!(shown(&hitechcloudmail, cx).len(), 22);
    assert!(!slots(&hitechcloudmail, cx).contains(&Slot::Offline));
}

#[test]
fn back_online_an_open_group_goes_on_by_itself() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 20, 300);
    set_offline(&fake, true);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    assert_eq!(slots(&hitechcloudmail, cx).last(), Some(&Slot::Offline));
    // Still offline: a check that fails asks for nothing more.
    check(&hitechcloudmail, cx);
    settle(cx);
    assert_eq!(slots(&hitechcloudmail, cx).last(), Some(&Slot::Offline));
    set_offline(&fake, false);
    cx.executor().advance_clock(crate::outbox::RETRY_EVERY * 2);
    settle(cx);
    assert!(!hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.offline));
    assert_eq!(shown(&hitechcloudmail, cx).len(), 22);
    assert!(!slots(&hitechcloudmail, cx).contains(&Slot::Offline));
}

#[test]
fn an_account_back_online_adds_its_mail_to_an_open_group() {
    let (mine, work) = (long("me@example.com", "a"), long("work@example.com", "b"));
    let mut app = gpui::TestAppContext::single();
    let accounts = [mine.clone(), work.clone()];
    let (_one, _, hitechcloudmail, cx) =
        launched_after(&mut app, &accounts, |ids| left_on_all_inboxes(&ids[0]));
    grouped(&hitechcloudmail, cx);
    add_older(&mine, "olda", ANA, 3, 300);
    add_older(&work, "oldb", ANA, 3, 400);
    set_offline(&work, true);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    assert_eq!(shown(&hitechcloudmail, cx).len(), 7);
    // Not reached yet: it says so again.
    check(&hitechcloudmail, cx);
    settle(cx);
    assert_eq!(slots(&hitechcloudmail, cx).last(), Some(&Slot::Offline));
    set_offline(&work, false);
    cx.executor().advance_clock(crate::outbox::RETRY_EVERY * 2);
    settle(cx);
    assert_eq!(shown(&hitechcloudmail, cx).len(), 10);
    assert!(!slots(&hitechcloudmail, cx).contains(&Slot::Offline));
}

#[test]
fn five_empty_pages_wait_for_a_scroll() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    // The search finds these too, and none is hers.
    add_older(&fake, "no", "diana@example.com", 150, 300);
    add_older(&fake, "old", ANA, 4, 600);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    assert_eq!(shown(&hitechcloudmail, cx).len(), 2);
    assert_eq!(heading(&hitechcloudmail, cx), "2 or more");
    let before = requests(&fake);
    hitechcloudmail.update(cx, |_, cx| cx.notify());
    settle(cx);
    assert_eq!(requests(&fake), before);
    scroll(&hitechcloudmail, cx);
    assert_eq!(shown(&hitechcloudmail, cx).len(), 6);
    assert_eq!(heading(&hitechcloudmail, cx), "6 conversations");
}

#[test]
fn select_all_in_a_group_loads_up_to_2000() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 100, 300);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    let first = shown(&hitechcloudmail, cx).len();
    assert!(first < 102, "{first} without asking");
    let picked = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            (
                hitechcloudmail.picked.len(),
                hitechcloudmail.selecting_all.is_some(),
            )
        })
    };
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.select_all(cx));
    settle(cx);
    assert_eq!(picked(cx), (102, false));
    // No more than Select all takes anywhere.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.close_group(cx));
    add_older(&fake, "far", ANA, 2_000, 1_000);
    changed(&fake, "m5");
    check(&hitechcloudmail, cx);
    settle(cx);
    open(&hitechcloudmail, cx, ANA);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.select_all(cx));
    for _ in 0..10 {
        settle(cx);
    }
    assert_eq!(picked(cx), (2_000, false));
}

#[test]
fn deleting_all_that_is_picked_leaves_none_behind() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 100, 300);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    // Only what is loaded: the rest moves up where the next page would have started.
    let ids: Vec<String> = shown(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.picked = hitechcloudmail.shown_rows().into_iter().collect();
        hitechcloudmail.remove_picked(mail::Change::Archive, cx);
    });
    for _ in 0..5 {
        settle(cx);
    }
    let left = shown(&hitechcloudmail, cx);
    assert!(!left.iter().any(|id| ids.contains(id)), "{left:?}");
    let next = format!("old{}", ids.len() - 2);
    assert_eq!(
        left.first().map(|id| id.trim_matches(['[', ']'])),
        Some(&*next)
    );
}

#[test]
fn a_new_message_does_not_move_the_reading_place() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 60, 300);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let down = gpui::point(px(0.), to_screen(-700.));
        hitechcloudmail.list_scroll.set_offset(down);
        cx.notify();
    });
    settle(cx);
    // The first row in view, and where.
    let place = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            let (key, top) = hitechcloudmail.list_anchor().expect("scrolled down");
            (
                key,
                (top + from_screen(hitechcloudmail.list_scroll.offset().y)).round(),
            )
        })
    };
    let (before, listed) = (place(cx), shown(&hitechcloudmail, cx).len());
    fake.add(from("new", ANA, &["INBOX", "UNREAD"], 0));
    changed(&fake, "new");
    check(&hitechcloudmail, cx);
    settle(cx);
    assert!(shown(&hitechcloudmail, cx).len() > listed);
    assert_eq!(shown(&hitechcloudmail, cx)[0], "new");
    assert_eq!(place(cx), before);
}

#[test]
fn a_found_row_is_not_listed_twice() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    // The search finds the two that are known too.
    for row in fake.threads.lock().unwrap().iter_mut() {
        if row.sender_address == ANA {
            row.subject = asked(false);
        }
    }
    add_older(&fake, "old", ANA, 20, 300);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    let mut listed = shown(&hitechcloudmail, cx);
    assert_eq!(listed.len(), 22);
    listed.sort();
    listed.dedup();
    assert_eq!(listed.len(), 22);
    // Nor once the inbox comes to them itself.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.close_group(cx));
    for _ in 0..12 {
        hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.load_more(cx));
        settle(cx);
    }
    let rows = shown(&hitechcloudmail, cx);
    assert_eq!(rows[0], format!("{ANA} ×22"));
}

#[test]
fn done_on_a_found_one_takes_it_away_and_undo_brings_it_back() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 20, 300);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    let at = hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.shown_rows()[5]);
    let id = shown(&hitechcloudmail, cx)[5].clone();
    assert!(hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.done_thread(at, cx)
    }));
    settle(cx);
    check(&hitechcloudmail, cx);
    settle(cx);
    let left = shown(&hitechcloudmail, cx);
    assert_eq!(left.len(), 21);
    assert!(!left.contains(&id));
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.undo(cx));
    settle(cx);
    let back = shown(&hitechcloudmail, cx);
    assert_eq!(back.len(), 22);
    assert_eq!(back[5].trim_matches(['[', ']']), id);
}

/// The rows put on screen again, with older mail or a page more, are not a listing of the
/// server's: what one settles stays as it is.
#[test]
fn older_mail_settles_nothing_a_listing_would() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 20, 300);
    let place = |hitechcloudmail: &HiTechCloudMail, id: &str| {
        let mut mails = hitechcloudmail.mails.iter();
        mails.position(|m| m.id.as_deref() == Some(id)).expect(id)
    };
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        for id in ["m5", "m6"] {
            hitechcloudmail.open(place(hitechcloudmail, id));
            hitechcloudmail.open_selected(cx);
        }
        assert!(hitechcloudmail.done_thread(place(hitechcloudmail, "m9"), cx));
    });
    settle(cx);
    let said = SharedString::from("Said before");
    // Whether an inbox the server lists as it was still leaves m9 out.
    let left_out = |hitechcloudmail: &mut HiTechCloudMail| {
        let mut mails = vec![hitechcloudmail.mails[place(hitechcloudmail, "m9")].clone()];
        let shown = hitechcloudmail.account_id.clone();
        let of = |_: &Mail| shown.clone();
        let (view, all) = (View::Inbox, |_: &str| true);
        hitechcloudmail
            .pending
            .apply(view, &shown, &mut mails, false, |_| false, of, all);
        mails.is_empty()
    };
    let before = hitechcloudmail.update(cx, |hitechcloudmail, _| {
        hitechcloudmail.notice = Some(said.clone());
        assert!(left_out(hitechcloudmail));
        let before: Vec<_> = hitechcloudmail
            .back
            .iter()
            .map(|&i| hitechcloudmail.mails[i].id.clone())
            .collect();
        assert!(!before.is_empty());
        before
    });
    let same = |hitechcloudmail: &mut HiTechCloudMail| {
        assert!(left_out(hitechcloudmail), "m9 would be back");
        assert_eq!(hitechcloudmail.notice.as_ref(), Some(&said));
        let back: Vec<_> = hitechcloudmail
            .back
            .iter()
            .map(|&i| hitechcloudmail.mails[i].id.clone())
            .collect();
        assert_eq!(back, before);
    };
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    assert_eq!(shown(&hitechcloudmail, cx).len(), 22);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        same(hitechcloudmail);
        hitechcloudmail.close_group(cx);
        hitechcloudmail.append_page(Vec::new(), cx);
        same(hitechcloudmail);
    });
}

#[test]
fn under_unread_only_unread_older_mail_is_looked_for() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 10, 300);
    for n in 0..2 {
        let mut row = from(
            &format!("news{n}"),
            ANA,
            &["INBOX", "UNREAD"],
            (400 + n) * MINUTE,
        );
        row.subject = asked(true);
        fake.add(row);
    }
    open(&hitechcloudmail, cx, ANA);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.set_unread_only(true, cx)
    });
    settle(cx);
    assert_eq!(shown(&hitechcloudmail, cx), ["news0", "news1"]);
    // All of it again: the read ones are looked for too.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.set_unread_only(false, cx)
    });
    settle(cx);
    assert_eq!(shown(&hitechcloudmail, cx).len(), 14);
}

#[test]
fn a_group_all_of_which_is_known_asks_for_nothing() {
    let fake = Fake::new("me@example.com");
    for n in 0..3 {
        fake.add(from(&format!("m{n}"), ANA, &["INBOX"], (n + 1) * MINUTE));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    let before = requests(&fake);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    assert_eq!(heading(&hitechcloudmail, cx), "3 conversations");
    assert_eq!(requests(&fake), before);
    assert_eq!(in_reader(&hitechcloudmail, cx), None);
}

/// A question asked from the row of a closed group counts the older ones found in it: a mail
/// check that passes before the answer leaves none of them out.
#[test]
fn a_mail_check_while_a_group_s_question_is_open_leaves_none_of_it_out() {
    let fake = long("me@example.com", "m");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    grouped(&hitechcloudmail, cx);
    add_older(&fake, "old", ANA, 20, 300);
    open(&hitechcloudmail, cx, ANA);
    settle(cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.close_group(cx);
        let rows = hitechcloudmail.group_at(0).expect("hers").rows;
        let meant = hitechcloudmail.meant_for(&rows);
        hitechcloudmail.group_action(RowAction::Trash, &meant, cx);
    });
    let asked =
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| match &hitechcloudmail.confirm {
            Some(Ask::TrashGroup(ask)) => ask.threads.len(),
            _ => 0,
        });
    assert_eq!(asked, 22);
    changed(&fake, "m5");
    check(&hitechcloudmail, cx);
    settle(cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.confirm_yes(cx));
    settle(cx);
    let hers = (0..20)
        .map(|n| format!("old{n}"))
        .chain(["m0".into(), "m1".into()]);
    let trashed = hers.filter(|id| !super::app_tests::asked_of(&fake, id).is_empty());
    assert_eq!(trashed.count(), asked);
}
