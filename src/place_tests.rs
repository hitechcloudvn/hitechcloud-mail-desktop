//! The list keeps its place: a check for new mail, whenever it comes, neither shortens the
//! list as far as it was scrolled nor moves what is on screen (in GPUI's test app, with
//! servers in memory, as `app_tests`).

use super::app_tests::{downloaded, launched_after, launched_with, left_on_all_inboxes, rows};
use super::*;
use hitechcloud_mail_core::testing::Fake;

/// A server with `count` conversations in the inbox, a minute apart: `{name}0` the newest.
fn inbox_of(email: &str, name: &str, count: usize) -> Arc<Fake> {
    let fake = Fake::new(email);
    let now = chrono::Utc::now().timestamp_millis();
    for i in 0..count {
        let at = now - (i as i64 + 1) * 60_000;
        fake.add(Fake::thread(&format!("{name}{i}"), &["INBOX"], at));
    }
    fake
}

/// `{name}0` to `{name}{count - 1}`.
fn named(name: &str, count: usize) -> Vec<String> {
    (0..count).map(|i| format!("{name}{i}")).collect()
}

/// New mail, which the change feed tells of.
fn arrives(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
    fake: &Fake,
    id: &str,
) {
    downloaded(hitechcloudmail, cx);
    let now = chrono::Utc::now().timestamp_millis();
    fake.add(Fake::thread(id, &["INBOX"], now));
    fake.changes.lock().unwrap().threads = vec![id.to_string()];
}

/// Loads pages until at least `count` conversations are listed.
fn list_down_to(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
    count: usize,
) {
    for _ in 0..200 {
        if rows(hitechcloudmail, cx).len() >= count {
            return;
        }
        hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.load_more(cx));
        cx.run_until_parked();
    }
    panic!("only {} listed", rows(hitechcloudmail, cx).len());
}

fn check(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) {
    hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.refresh(cx));
    cx.run_until_parked();
}

#[test]
fn a_check_keeps_a_long_list_as_far_as_it_was_scrolled() {
    let fake = inbox_of("me@example.com", "t", 900);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&hitechcloudmail, cx, 600);
    let listed = rows(&hitechcloudmail, cx);
    check(&hitechcloudmail, cx);
    assert_eq!(rows(&hitechcloudmail, cx).len(), listed.len());
    assert_eq!(rows(&hitechcloudmail, cx), listed);
    // The next pages go on from there, with no gap and nothing twice.
    list_down_to(&hitechcloudmail, cx, 900);
    assert_eq!(rows(&hitechcloudmail, cx), named("t", 900));
}

#[test]
fn a_check_takes_out_what_is_gone_however_far_down() {
    let fake = inbox_of("me@example.com", "t", 900);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&hitechcloudmail, cx, 600);
    let listed = rows(&hitechcloudmail, cx);
    downloaded(&hitechcloudmail, cx);
    fake.threads.lock().unwrap().retain(|t| t.id != "t550");
    fake.changes.lock().unwrap().threads = vec!["t550".to_string()];
    check(&hitechcloudmail, cx);
    let now = rows(&hitechcloudmail, cx);
    assert!(!now.contains(&"t550".to_string()));
    assert!(now.len() >= listed.len() - 1, "{}", now.len());
}

#[test]
fn a_page_that_comes_while_a_check_is_on_its_way_stays() {
    let fake = inbox_of("me@example.com", "t", 400);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&hitechcloudmail, cx, 100);
    let before = rows(&hitechcloudmail, cx).len();
    // The check has read the list as deep as it was; the page is in before its answer.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.refresh(cx);
        assert!(hitechcloudmail.fetching());
        hitechcloudmail.load_more(cx);
        assert!(hitechcloudmail.loading_more);
    });
    cx.run_until_parked();
    let listed = rows(&hitechcloudmail, cx);
    assert!(listed.len() > before, "{} of {before}", listed.len());
    assert_eq!(listed, named("t", listed.len()));
    list_down_to(&hitechcloudmail, cx, 400);
    assert_eq!(rows(&hitechcloudmail, cx), named("t", 400));
}

/// Where conversation `id`'s row is on screen, from the top of the list's view.
fn on_screen(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
    id: &str,
) -> f32 {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let slots = hitechcloudmail.list_slots(&hitechcloudmail.visible());
        let k = slots
            .iter()
            .position(|s| {
                matches!(*s, super::list::Slot::Row(i) if hitechcloudmail.mails[i].id.as_deref() == Some(id))
            })
            .expect("listed");
        super::list::slot_top(&slots, k, hitechcloudmail.row_text().height())
            + from_screen(hitechcloudmail.list_scroll.offset().y)
    })
}

#[test]
fn new_mail_above_moves_nothing_on_screen_unless_at_the_top() {
    let fake = inbox_of("me@example.com", "t", 300);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&hitechcloudmail, cx, 200);
    let scroll = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            from_screen(hitechcloudmail.list_scroll.offset().y)
        })
    };
    // At the top, it shows there.
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.list_laid_out()));
    arrives(&hitechcloudmail, cx, &fake, "n1");
    check(&hitechcloudmail, cx);
    assert_eq!(rows(&hitechcloudmail, cx)[0], "n1");
    assert_eq!(scroll(&hitechcloudmail, cx), 0.);
    // Further down, the rows on screen stay where they are.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let row_h = hitechcloudmail.row_text().height();
        let to = gpui::point(px(0.), to_screen(-60. * row_h));
        hitechcloudmail.list_scroll.set_offset(to);
        cx.notify();
    });
    cx.run_until_parked();
    let before = on_screen(&hitechcloudmail, cx, "t62");
    arrives(&hitechcloudmail, cx, &fake, "n2");
    check(&hitechcloudmail, cx);
    assert_eq!(rows(&hitechcloudmail, cx)[0], "n2");
    let after = on_screen(&hitechcloudmail, cx, "t62");
    assert!((after - before).abs() < 1., "from {before} to {after}");
    // Nor without the kept mail, where the change feed is put into the list itself.
    hitechcloudmail.update(cx, |hitechcloudmail, _| {
        hitechcloudmail.dbs.clear();
        let record = hitechcloudmail.record_for(hitechcloudmail.mailbox);
        hitechcloudmail.synced_to.insert(record, "1".into());
        hitechcloudmail.paged.insert(hitechcloudmail.mailbox);
    });
    arrives(&hitechcloudmail, cx, &fake, "n3");
    check(&hitechcloudmail, cx);
    assert_eq!(rows(&hitechcloudmail, cx)[0], "n3");
    let after = on_screen(&hitechcloudmail, cx, "t62");
    assert!((after - before).abs() < 1., "from {before} to {after}");
}

#[test]
fn a_check_keeps_all_inboxes_as_far_as_they_were_scrolled() {
    let work = inbox_of("me@work.example", "w", 800);
    let home = inbox_of("me@home.example", "h", 800);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) =
        launched_after(&mut app, &[work, home], |ids| left_on_all_inboxes(&ids[0]));
    assert_eq!(
        hitechcloudmail.read_with(cx, |n, _| n.mailbox),
        View::ALL_INBOXES
    );
    list_down_to(&hitechcloudmail, cx, 1200);
    let of = |listed: &[String], name: &str| {
        listed
            .iter()
            .filter(|id| id.starts_with(name))
            .cloned()
            .collect::<Vec<_>>()
    };
    let listed = rows(&hitechcloudmail, cx);
    check(&hitechcloudmail, cx);
    let now = rows(&hitechcloudmail, cx);
    assert!(
        now.len() >= listed.len(),
        "{} of {}",
        now.len(),
        listed.len()
    );
    list_down_to(&hitechcloudmail, cx, 1600);
    let all = rows(&hitechcloudmail, cx);
    assert_eq!(of(&all, "w"), named("w", 800));
    assert_eq!(of(&all, "h"), named("h", 800));
}

#[test]
fn offline_an_account_that_opens_late_brings_its_kept_mail_to_all_inboxes() {
    let servers = [
        inbox_of("me@work.example", "w", 60),
        inbox_of("me@home.example", "h", 60),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) =
        launched_after(&mut app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    assert!(rows(&hitechcloudmail, cx).contains(&"h0".to_string()));
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::Inbox, cx)
    });
    cx.run_until_parked();
    // The second's connection and store let go, as at launch before its sign-in is found.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.others.remove(&ids[1]);
        hitechcloudmail.other_stores.remove(&ids[1]);
        hitechcloudmail.forget_db(&ids[1]);
        hitechcloudmail.forget_every();
        hitechcloudmail.select_mailbox(View::ALL_INBOXES, cx);
    });
    cx.run_until_parked();
    let listed = rows(&hitechcloudmail, cx);
    assert!(listed.contains(&"w0".to_string()));
    assert!(!listed.contains(&"h0".to_string()));
    for fake in &servers {
        fake.offline
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
    // A click asked for a conversation that no kept mail has.
    let wanted = mailbox::Wanted {
        account: ids[1].clone(),
        id: "new".into(),
        listings: 1,
    };
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.open_when_listed = Some(wanted.clone());
        hitechcloudmail.connect_others(cx);
    });
    cx.run_until_parked();
    let listed = rows(&hitechcloudmail, cx);
    assert!(listed.contains(&"w0".to_string()));
    assert!(listed.contains(&"h0".to_string()));
    // No server has listed anything: it is still asked for.
    let still = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.open_when_listed.clone()
    });
    assert_eq!(still, Some(wanted));
}

#[test]
fn a_click_that_opens_hitechcloud_mail_opens_mail_that_came_while_it_was_closed() {
    let servers = [
        inbox_of("me@work.example", "w", 3),
        inbox_of("me@home.example", "h", 3),
        inbox_of("me@club.example", "c", 3),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, closed, cx) = launched_with(&mut app, &servers);
    // No kept mail has it, only the checks of its account.
    arrives(&closed, cx, &servers[2], "new");
    let (hitechcloudmail, cx) = app.add_window_view(|_, cx| {
        let mut hitechcloudmail = HiTechCloudMail::new(cx);
        hitechcloudmail.open_thread(format!("acct:{}:new", ids[2]), cx);
        hitechcloudmail
    });
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        assert!(hitechcloudmail.opened.is_some());
        assert_eq!(
            hitechcloudmail.mails[hitechcloudmail.selected]
                .id
                .as_deref(),
            Some("new")
        );
    });
}

#[test]
fn a_check_started_before_an_account_connected_leaves_its_mail() {
    let servers = [
        inbox_of("me@work.example", "w", 60),
        inbox_of("me@home.example", "h", 60),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) =
        launched_after(&mut app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    assert!(rows(&hitechcloudmail, cx).contains(&"h0".to_string()));
    // The check asks the first account alone: the second connects right after it starts.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let second = hitechcloudmail.others.remove(&ids[1]).expect("connected");
        hitechcloudmail.refresh(cx);
        assert!(hitechcloudmail.fetching());
        hitechcloudmail.others.insert(ids[1].clone(), second);
    });
    // At every step: gone for a moment would be a flicker.
    while cx.executor().tick() {
        assert!(rows(&hitechcloudmail, cx).contains(&"h0".to_string()));
    }
    assert!(!hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.fetching()));
}

#[test]
fn the_row_lit_for_space_comes_into_view_once_as_it_lights() {
    let fake = inbox_of("me@example.com", "t", 300);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&hitechcloudmail, cx, 200);
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.list_laid_out()));
    let view_h = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.list_scroll.bounds().size.height
    });
    let view_h = from_screen(view_h);
    let unread_only =
        |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext, id: &str| {
            hitechcloudmail.update(cx, |hitechcloudmail, cx| {
                for m in &mut hitechcloudmail.mails {
                    m.unread = m.id.as_deref() == Some(id);
                }
                cx.notify();
            });
            cx.run_until_parked();
        };
    // Far below the window, nothing open, the switch off: the list stays at the top.
    unread_only(&hitechcloudmail, cx, "t150");
    assert!(on_screen(&hitechcloudmail, cx, "t150") > view_h);
    // On, the row lights, and the list goes down to it.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.settings.space_next_unread = true;
        cx.notify();
    });
    cx.run_until_parked();
    let lit = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let i = hitechcloudmail.space_start().expect("lit");
        hitechcloudmail.mails[i].id.clone()
    });
    assert_eq!(lit.as_deref(), Some("t150"));
    let top = on_screen(&hitechcloudmail, cx, "t150");
    assert!((0.0..=view_h).contains(&top), "{top} of {view_h}");
    // Only as it lights: scrolled back up, and the lit row moving on, the list stays put.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail
            .list_scroll
            .set_offset(gpui::point(px(0.), px(0.)));
        cx.notify();
    });
    cx.run_until_parked();
    unread_only(&hitechcloudmail, cx, "t180");
    assert!(on_screen(&hitechcloudmail, cx, "t180") > view_h);
}

/// Unread picked while the count says there are some and none is listed yet.
fn seeking(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) -> bool {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.seeking_unread())
}

#[test]
fn unread_mail_further_down_is_loaded_when_unread_is_picked() {
    let fake = inbox_of("me@example.com", "t", 400);
    for thread in fake.threads.lock().unwrap().iter_mut() {
        if thread.id == "t300" {
            // Unread in its message's labels too, which its listed row goes by.
            *thread = Fake::thread("t300", &["INBOX", "UNREAD"], thread.timestamp_ms);
        }
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        assert!(
            hitechcloudmail.mails.len() < 300,
            "{} listed",
            hitechcloudmail.mails.len()
        );
        assert_eq!(hitechcloudmail.unread_shown(), 1);
        hitechcloudmail.set_unread_only(true, cx);
        // The list stays, with its filters and rows on their way.
        assert!(hitechcloudmail.seeking_unread());
        assert!(
            !hitechcloudmail
                .list_slots(&hitechcloudmail.visible())
                .is_empty()
        );
    });
    cx.run_until_parked();
    for _ in 0..40 {
        if !seeking(&hitechcloudmail, cx) {
            break;
        }
        hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.load_more(cx));
        cx.run_until_parked();
    }
    assert!(hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.unread_only));
    let listed = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        let ids = hitechcloudmail.visible().into_iter();
        ids.map(|i| hitechcloudmail.mails[i].id.clone().unwrap_or_default())
            .collect::<Vec<_>>()
    });
    assert_eq!(listed, ["t300"]);
}

#[test]
fn looking_for_unread_mail_ends_back_in_all() {
    let fake = inbox_of("me@example.com", "t", 200);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, hitechcloudmail, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let pick = |cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.update(cx, |hitechcloudmail, cx| {
            // A count that is behind: nothing is unread.
            hitechcloudmail.counts.insert("INBOX".into(), (3, 200));
            hitechcloudmail.set_unread_only(true, cx);
            assert!(hitechcloudmail.seeking_unread());
        });
    };
    let in_all = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        assert!(!hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.unread_only));
    };
    // A page that does not load: not asked for again and again behind a loading screen.
    pick(cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.more_failed.insert(hitechcloudmail.mailbox);
        assert!(!hitechcloudmail.seeking_unread() && !hitechcloudmail.holding_unlisted());
        cx.notify();
    });
    in_all(cx);
    // No more pages.
    hitechcloudmail.update(cx, |hitechcloudmail, _| hitechcloudmail.more_failed.clear());
    pick(cx);
    for _ in 0..40 {
        if !seeking(&hitechcloudmail, cx) {
            break;
        }
        hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.load_more(cx));
        cx.run_until_parked();
    }
    in_all(cx);
}
