//! Switching between accounts that are already connected: the account comes back as it
//! was left (its list, mailbox, selection and counts), at once, on the connection and store
//! already open for it, and what was on its way for the account left never lands in the
//! one shown (in GPUI's test app, with servers in memory, as `app_tests`).

use super::app_tests::{launched_with, rows, sent, undo_time, wait};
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

/// Two accounts launched, the first shown, and the second connected in the background with
/// its store open, as they are a few seconds after launch.
fn two_connected(
    app: &mut gpui::TestAppContext,
) -> (
    super::app_tests::OneApp,
    Vec<String>,
    Entity<HiTechCloudMail>,
    &mut gpui::VisualTestContext,
) {
    let (work, home) = (
        inbox_of("me@work.example", "w", 60),
        inbox_of("me@home.example", "h", 60),
    );
    connected(app, &[work, home])
}

/// The same with these servers.
fn connected<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
) -> (
    super::app_tests::OneApp,
    Vec<String>,
    Entity<HiTechCloudMail>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, ids, hitechcloudmail, cx) = launched_with(app, servers);
    for _ in 0..50 {
        let ready = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            hitechcloudmail.others.contains_key(&ids[1])
                && hitechcloudmail.other_stores.contains_key(&ids[1])
        });
        if ready {
            return (one, ids, hitechcloudmail, cx);
        }
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    panic!("the second account never connected in the background");
}

fn shown(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) -> String {
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| hitechcloudmail.account_id.clone())
}

/// Switches to `id`, and how long until its list was there to draw, running the app's work
/// a task at a time (wall clock: the store's and the keychain's work is real here). Whether
/// it was there as the switch returned, before any task ran.
fn timed_switch(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
    id: &str,
) -> (Duration, bool) {
    let listed = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            hitechcloudmail.status == Status::Ready && !hitechcloudmail.visible().is_empty()
        })
    };
    let began = std::time::Instant::now();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.switch_account(id.to_string(), cx)
    });
    let at_once = listed(hitechcloudmail, cx);
    for _ in 0..10_000 {
        if listed(hitechcloudmail, cx) {
            break;
        }
        if !cx.executor().tick() {
            cx.executor().advance_clock(Duration::from_millis(10));
        }
    }
    (began.elapsed(), at_once)
}

#[test]
fn switching_to_a_connected_account_shows_its_list_at_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = two_connected(&mut app);
    let mut times = Vec::new();
    // To the other account and back, a few times: each switch is to one shown before.
    for round in 0..6 {
        let to = &ids[(round + 1) % 2];
        let (took, at_once) = timed_switch(&hitechcloudmail, cx, to);
        assert_eq!(&shown(&hitechcloudmail, cx), to);
        cx.run_until_parked();
        times.push((took, at_once));
    }
    for (took, at_once) in &times {
        eprintln!(
            "account switch: list there in {:.2} ms{}",
            took.as_secs_f64() * 1000.0,
            if *at_once {
                " (as the switch returned)"
            } else {
                ""
            }
        );
    }
    // Every switch after the first to each account is to one already shown.
    assert!(
        times.iter().skip(2).all(|(_, at_once)| *at_once),
        "{times:?}"
    );
}

#[test]
fn back_to_an_account_its_view_and_counts_are_as_they_were_left() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = two_connected(&mut app);
    // Work's list, a thread a few rows down picked, scrolled down a little.
    let scrolled = gpui::point(px(0.), px(-120.));
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.selected = 4;
        hitechcloudmail.list_scroll.set_offset(scrolled);
        cx.notify();
    });
    cx.run_until_parked();
    let left = |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext| {
        hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
            (
                hitechcloudmail.mailbox,
                hitechcloudmail.selected,
                hitechcloudmail.counts.get("INBOX").copied(),
                hitechcloudmail.account.clone(),
            )
        })
    };
    let work_view = left(&hitechcloudmail, cx);
    let work_rows = rows(&hitechcloudmail, cx);
    assert!(work_rows.len() > 4);
    // To home: its own list, nothing of work's.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.switch_account(ids[1].clone(), cx)
    });
    cx.run_until_parked();
    let home_rows = rows(&hitechcloudmail, cx);
    assert!(
        home_rows.iter().all(|id| id.starts_with('h')),
        "{home_rows:?}"
    );
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.selected = 2;
        cx.notify();
    });
    // Back to work: as it was left, as the switch returns.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.switch_account(ids[0].clone(), cx)
    });
    assert_eq!(rows(&hitechcloudmail, cx), work_rows);
    assert_eq!(left(&hitechcloudmail, cx), work_view);
    cx.run_until_parked();
    assert_eq!(rows(&hitechcloudmail, cx), work_rows);
    assert_eq!(
        left(&hitechcloudmail, cx).1,
        4,
        "the thread picked stays picked"
    );
    let offset = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.list_scroll.offset()
    });
    assert_eq!(offset, scrolled, "scrolled as far as it was");
    // And home as it was left too.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.switch_account(ids[1].clone(), cx)
    });
    assert_eq!(rows(&hitechcloudmail, cx), home_rows);
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.selected), 2);
}

#[test]
fn an_account_left_under_all_inboxes_opens_on_its_inbox_from_its_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = two_connected(&mut app);
    let row =
        |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext, id: &str| {
            let row = SidebarRow::Account(id.to_string());
            hitechcloudmail.update(cx, |hitechcloudmail, cx| hitechcloudmail.go_to_row(row, cx));
        };
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    row(&hitechcloudmail, cx, &ids[1]);
    cx.run_until_parked();
    // One click, and its own Inbox is there: not every account's.
    row(&hitechcloudmail, cx, &ids[0]);
    assert_eq!(shown(&hitechcloudmail, cx), ids[0]);
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.mailbox), View::Inbox);
    cx.run_until_parked();
    let listed = rows(&hitechcloudmail, cx);
    assert!(!listed.is_empty());
    assert!(listed.iter().all(|id| id.starts_with('w')), "{listed:?}");
    // Left on a mailbox of its own, it still comes back there.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::Sent, cx)
    });
    cx.run_until_parked();
    row(&hitechcloudmail, cx, &ids[1]);
    cx.run_until_parked();
    row(&hitechcloudmail, cx, &ids[0]);
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.mailbox), View::Sent);
}

#[test]
fn a_conversation_done_before_a_switch_never_comes_back_in_the_other_accounts_inbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = two_connected(&mut app);
    let show = |hitechcloudmail: &Entity<HiTechCloudMail>,
                cx: &mut gpui::VisualTestContext,
                view: View| {
        hitechcloudmail.update(cx, |hitechcloudmail, cx| {
            hitechcloudmail.select_mailbox(view, cx)
        });
        cx.run_until_parked();
    };
    // Marks work's conversation `id` done, or not done any more, where it is listed.
    let done =
        |hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext, id: &str| {
            hitechcloudmail.update(cx, |hitechcloudmail, cx| {
                let listed = |mail: &Mail| mail.id.as_deref() == Some(id);
                hitechcloudmail.selected = hitechcloudmail
                    .mails
                    .iter()
                    .position(listed)
                    .expect("listed");
                hitechcloudmail.mark_done(cx);
            });
            cx.run_until_parked();
        };
    show(&hitechcloudmail, cx, View::Inbox);
    let id = rows(&hitechcloudmail, cx)[0].clone();
    show(&hitechcloudmail, cx, View::ALL_INBOXES);
    done(&hitechcloudmail, cx, &id);
    // Back in the inbox while the other account is shown, its own Inbox kept.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.switch_account(ids[1].clone(), cx)
    });
    cx.run_until_parked();
    let home = rows(&hitechcloudmail, cx);
    show(&hitechcloudmail, cx, View::every(View::Done));
    done(&hitechcloudmail, cx, &id);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::Inbox, cx)
    });
    assert_eq!(rows(&hitechcloudmail, cx), home);
    // Every account's Inbox has it again at once.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.select_mailbox(View::ALL_INBOXES, cx)
    });
    assert!(rows(&hitechcloudmail, cx).contains(&id));
}

#[test]
fn what_was_on_its_way_for_the_account_left_does_not_land_in_the_one_shown() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = two_connected(&mut app);
    // A check of work's inbox on its way as the switch happens.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.refresh(cx);
        hitechcloudmail.switch_account(ids[1].clone(), cx);
    });
    cx.run_until_parked();
    let listed = rows(&hitechcloudmail, cx);
    assert!(!listed.is_empty());
    assert!(listed.iter().all(|id| id.starts_with('h')), "{listed:?}");
    // And one of work's, started before switching away and back, does not either: home's
    // check is the one that lands.
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.refresh(cx);
        hitechcloudmail.switch_account(ids[0].clone(), cx);
        hitechcloudmail.switch_account(ids[1].clone(), cx);
    });
    cx.run_until_parked();
    let listed = rows(&hitechcloudmail, cx);
    assert!(listed.iter().all(|id| id.starts_with('h')), "{listed:?}");
    assert_eq!(shown(&hitechcloudmail, cx), ids[1]);
}

#[test]
fn the_account_left_goes_back_to_the_background_checks_and_the_one_shown_leaves_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = two_connected(&mut app);
    let (work_store, home_store, home_db) = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        (
            hitechcloudmail.store.clone().expect("work's store is open"),
            hitechcloudmail
                .other_stores
                .get(&ids[1])
                .cloned()
                .expect("home's store is open"),
            hitechcloudmail.db_of(&ids[1]).expect("home's mail is kept"),
        )
    });
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.switch_account(ids[1].clone(), cx)
    });
    // Connected as the switch returns: nothing is read from the keychain.
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        assert!(hitechcloudmail.connection.is_some());
        assert!(!hitechcloudmail.keychain.any());
    });
    cx.run_until_parked();
    hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        // The same stores, handed over, not opened again.
        let shown = hitechcloudmail
            .store
            .clone()
            .expect("home's store is shown");
        assert!(Arc::ptr_eq(&shown, &home_store), "home's store is reused");
        let db = hitechcloudmail.db_of(&ids[1]).expect("home's mail is kept");
        assert!(Arc::ptr_eq(&db, &home_db), "home's mail database is reused");
        let away = hitechcloudmail
            .other_stores
            .get(&ids[0])
            .expect("work's store stays open");
        assert!(Arc::ptr_eq(away, &work_store));
        // Work is checked in the background now, and home no longer is.
        assert!(hitechcloudmail.others.contains_key(&ids[0]));
        assert!(!hitechcloudmail.others.contains_key(&ids[1]));
        assert!(!hitechcloudmail.other_stores.contains_key(&ids[1]));
    });
}

#[test]
fn back_to_an_account_whose_picked_thread_was_cleared_the_next_one_is_picked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = two_connected(&mut app);
    // Work's third and fifth rows cleared (archived, on their way out), the fifth picked.
    let next = hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.done[2] = true;
        hitechcloudmail.done[4] = true;
        hitechcloudmail.selected = 4;
        cx.notify();
        hitechcloudmail.mails[5].id.clone().expect("a thread")
    });
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.switch_account(ids[1].clone(), cx)
    });
    cx.run_until_parked();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.switch_account(ids[0].clone(), cx)
    });
    // Back on work, the thread under it is picked, as after clearing it.
    let picked = hitechcloudmail.read_with(cx, |hitechcloudmail, _| {
        hitechcloudmail.mails[hitechcloudmail.selected].id.clone()
    });
    assert_eq!(picked, Some(next));
}

/// The window a message being written has to itself.
fn own_window(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> gpui::AnyWindowHandle {
    hitechcloudmail
        .read_with(cx, |hitechcloudmail, _| {
            hitechcloudmail
                .compose_host
                .filter(|_| hitechcloudmail.compose_detached)
        })
        .expect("a message in a window of its own")
}

/// Sends what is written in `own`, past its undo time.
fn send_from(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
    own: gpui::AnyWindowHandle,
) {
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.on_desk(Some(own), cx, |hitechcloudmail, cx| {
            hitechcloudmail.send_mail(cx)
        });
    });
    let undo = undo_time(hitechcloudmail, cx);
    wait(cx, undo + Duration::from_secs(2));
}

#[test]
fn a_reply_in_its_own_window_stays_with_its_account() {
    let mut app = gpui::TestAppContext::single();
    let (work, home) = (
        inbox_of("me@work.example", "w", 3),
        inbox_of("me@home.example", "h", 3),
    );
    let (_one, ids, hitechcloudmail, cx) = connected(&mut app, &[work.clone(), home.clone()]);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.settings.compose_in_window = true;
        assert!(hitechcloudmail.open_listed(&ids[0], "w0", cx));
    });
    wait(cx, Duration::from_secs(1));
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.open_compose(ComposeKind::Reply, cx)
    });
    cx.run_until_parked();
    let own = own_window(&hitechcloudmail, cx);
    cx.cx.simulate_input(own, "The figures you asked for");
    wait(cx, Duration::from_secs(4));

    // The other account is picked in the main window, and the reply finished in its own.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.go_to_row(SidebarRow::Account(ids[1].clone()), cx)
    });
    cx.run_until_parked();
    assert_eq!(shown(&hitechcloudmail, cx), ids[1]);
    cx.cx
        .update_window(own, |_, window, _| window.activate_window())
        .expect("its window is open");
    cx.cx.simulate_input(own, " follow on Monday");
    wait(cx, Duration::from_secs(6));
    assert!(
        home.drafts.lock().unwrap().is_empty(),
        "a copy in home's Drafts"
    );
    send_from(&hitechcloudmail, cx, own);
    assert_eq!(sent(&home), []);
    assert_eq!(sent(&work).len(), 1);
}

#[test]
fn a_new_message_in_its_own_window_stays_with_its_account_when_the_space_changes() {
    let mut app = gpui::TestAppContext::single();
    let (work, home) = (
        inbox_of("me@work.example", "w", 3),
        inbox_of("me@home.example", "h", 3),
    );
    let (_one, ids, hitechcloudmail, cx) = connected(&mut app, &[work.clone(), home.clone()]);
    let other = hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        let other = hitechcloudmail
            .settings
            .add_space("Work", "Home", None, None);
        hitechcloudmail.settings.set_account_space(&ids[1], &other);
        hitechcloudmail.settings.compose_in_window = true;
        hitechcloudmail.open_compose(ComposeKind::New, cx);
        other
    });
    cx.run_until_parked();
    let own = own_window(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.on_desk(Some(own), cx, |hitechcloudmail, cx| {
            let composer = hitechcloudmail.compose.as_mut().expect("its composer");
            composer.chips[0].push("client@example.com".into());
            composer
                .subject
                .clone()
                .update(cx, |input, cx| input.set("Contract".into(), usize::MAX, cx));
        })
    });
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    hitechcloudmail.update(cx, |hitechcloudmail, cx| {
        hitechcloudmail.switch_space(&other, cx)
    });
    cx.run_until_parked();
    assert_eq!(shown(&hitechcloudmail, cx), ids[1]);
    send_from(&hitechcloudmail, cx, own);
    assert_eq!(sent(&home), []);
    assert_eq!(sent(&work).len(), 1);
}

/// All inboxes with home not answering, reached by `go`: whether home's kept mail is in it.
#[cfg(test)]
fn home_kept_in_all_inboxes(
    go: impl FnOnce(&Entity<HiTechCloudMail>, &mut gpui::VisualTestContext, &[String]),
) -> (bool, Vec<String>) {
    let mut app = gpui::TestAppContext::single();
    let (work, home) = (
        inbox_of("me@work.example", "w", 7),
        inbox_of("me@home.example", "h", 18),
    );
    let (_one, ids, hitechcloudmail, cx) = connected(&mut app, &[work, home.clone()]);
    hitechcloudmail.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    wait(cx, Duration::from_secs(5));
    home.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    go(&hitechcloudmail, cx, &ids);
    cx.run_until_parked();
    let rows = rows(&hitechcloudmail, cx);
    (rows.iter().any(|id| id.starts_with('h')), rows)
}

#[test]
fn an_account_that_cannot_be_checked_keeps_its_mail_in_all_inboxes() {
    let kept = [
        home_kept_in_all_inboxes(|n, cx, _| {
            n.update(cx, |n, cx| n.refresh(cx));
        }),
        home_kept_in_all_inboxes(|n, cx, ids| {
            n.update(cx, |n, cx| n.switch_account(ids[1].clone(), cx));
            cx.run_until_parked();
            n.update(cx, |n, cx| n.switch_account(ids[0].clone(), cx));
            cx.run_until_parked();
            n.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
        }),
        // Its rows not on screen as the check answers (a list let go of).
        home_kept_in_all_inboxes(|n, cx, _| {
            n.update(cx, |n, cx| {
                n.mails
                    .retain(|m| m.id.as_deref().is_some_and(|id| id.starts_with('w')));
                n.done = vec![false; n.mails.len()];
                n.refresh(cx);
            });
        }),
    ];
    assert!(kept.iter().all(|(home, _)| *home), "{kept:?}");
}
