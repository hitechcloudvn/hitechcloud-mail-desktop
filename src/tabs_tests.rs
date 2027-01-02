//! Conversations kept open in tabs (`tabs.rs`).

use super::a11y_tests::{A11yTree, redraw, screen_reader_on};
use super::app_tests::{OneApp, launched_with, signed_in};
use super::*;
use gpui::{Pixels, Point};
use hitechcloud_mail_core::testing::Fake;

/// One account whose inbox has `t1` (the newest), `t2` and `t3`, and whose Sent has `s1`.
fn inbox(
    app: &mut gpui::TestAppContext,
) -> (
    OneApp,
    Entity<HiTechCloudMail>,
    &mut gpui::VisualTestContext,
) {
    let fake = Fake::new("me@example.com");
    for (id, labels, at) in [
        ("t1", &["INBOX"][..], 3_000),
        ("t2", &["INBOX"][..], 2_000),
        ("t3", &["INBOX", "UNREAD"][..], 1_000),
        ("s1", &["SENT"][..], 500),
    ] {
        fake.add(Fake::thread(id, labels, at));
    }
    let (one, hitechcloudmail, cx) = signed_in(app, fake);
    screen_reader_on(cx);
    (one, hitechcloudmail, cx)
}

fn row(n: &HiTechCloudMail, id: &str) -> usize {
    n.mails
        .iter()
        .position(|m| m.id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("{id} is not listed"))
}

fn click(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext, id: &str) {
    let plain = gpui::Modifiers::default();
    hitechcloudmail.update(cx, |n, cx| n.click_row(row(n, id), plain, 1, cx));
    redraw(cx);
}

fn tab(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext, id: &str) {
    hitechcloudmail.update(cx, |n, cx| n.open_in_tab(row(n, id), cx));
    redraw(cx);
}

fn act(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
    act: impl FnOnce(&mut HiTechCloudMail, &mut Context<HiTechCloudMail>),
) {
    hitechcloudmail.update(cx, |n, cx| act(n, cx));
    redraw(cx);
    redraw(cx);
}

/// What the reader shows, if anything.
fn read(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Option<String> {
    hitechcloudmail.read_with(cx, |n, _| {
        let shown = !n.reader_waits() && !n.list_fills();
        shown.then(|| n.open_mail()?.id.clone()).flatten()
    })
}

/// The rows of the list, as shown.
fn listed(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Vec<String> {
    hitechcloudmail.read_with(cx, |n, _| {
        let rows = n.shown_rows().into_iter();
        rows.filter_map(|row| n.mails[row].id.clone()).collect()
    })
}

#[test]
fn a_tab_opens_behind_and_only_when_asked_for() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = inbox(&mut app);
    click(&hitechcloudmail, cx, "t1");
    click(&hitechcloudmail, cx, "t2");
    assert!(cx.debug_bounds("tabs").is_none(), "reading opens no tab");

    let alt = gpui::Modifiers::alt();
    act(&hitechcloudmail, cx, |n, cx| {
        n.click_row(row(n, "t3"), alt, 1, cx)
    });
    assert!(cx.debug_bounds("tabs").is_some());
    assert_eq!(
        read(&hitechcloudmail, cx).as_deref(),
        Some("t2"),
        "still read"
    );
    // Asked again: it has its tab already.
    tab(&hitechcloudmail, cx, "t3");
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.tabs_here().len()), 1);
    let unread = |n: &HiTechCloudMail| n.mails[row(n, "t3")].unread;
    assert!(
        hitechcloudmail.read_with(cx, |n, _| unread(n)),
        "not read yet"
    );

    act(&hitechcloudmail, cx, |n, cx| n.show_tab(0, cx));
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("t3"));
    // And back to what the list had open.
    act(&hitechcloudmail, cx, |n, cx| n.step_tab(-1, cx));
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("t2"));
    // Reading on in the list leaves the tab where it is.
    click(&hitechcloudmail, cx, "t1");
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.tabs_here().len()), 1);
    act(&hitechcloudmail, cx, |n, cx| n.step_tab(1, cx));
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("t3"));
    act(&hitechcloudmail, cx, |n, cx| n.step_tab(1, cx));
    assert_eq!(
        read(&hitechcloudmail, cx).as_deref(),
        Some("t1"),
        "round to the first"
    );
}

#[test]
fn a_middle_click_opens_a_tab_and_closes_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = inbox(&mut app);
    click(&hitechcloudmail, cx, "t1");
    let middle = |cx: &mut gpui::VisualTestContext, at: Point<Pixels>| {
        cx.simulate_mouse_down(at, MouseButton::Middle, gpui::Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Middle, gpui::Modifiers::default());
        redraw(cx);
    };
    let on_row = A11yTree::of(cx)
        .with_role("ListBoxOption")
        .into_iter()
        .find(|row| {
            row.label()
                .is_some_and(|label| label.contains("Subject t2"))
        })
        .and_then(|row| row.bounds())
        .expect("its row");
    let scale = f64::from(cx.update(|window, _| window.scale_factor()));
    let [left, top, right, bottom] = on_row.map(|at| at / scale);
    let on_row = gpui::point(
        px(((left + right) / 2.) as f32),
        px(((top + bottom) / 2.) as f32),
    );
    middle(cx, on_row);
    assert_eq!(hitechcloudmail.read_with(cx, |n, _| n.tabs_here().len()), 1);
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("t1"));
    let on_tab = cx.debug_bounds("tab-0").expect("a tab");
    middle(cx, on_tab.center());
    assert!(cx.debug_bounds("tabs").is_none());
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("t1"));
}

#[test]
fn a_tab_goes_back_to_the_mailbox_it_was_opened_from() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = inbox(&mut app);
    tab(&hitechcloudmail, cx, "t2");
    act(&hitechcloudmail, cx, |n, cx| {
        n.select_mailbox(View::Sent, cx)
    });
    click(&hitechcloudmail, cx, "s1");
    act(&hitechcloudmail, cx, |n, cx| n.show_tab(0, cx));
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("t2"));
    hitechcloudmail.read_with(cx, |n, _| assert_eq!(n.mailbox, View::Inbox));
    act(&hitechcloudmail, cx, |n, cx| n.step_tab(-1, cx));
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("s1"));
    hitechcloudmail.read_with(cx, |n, _| assert_eq!(n.mailbox, View::Sent));
}

#[test]
fn a_tab_no_longer_listed_shows_without_joining_the_list() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = inbox(&mut app);
    tab(&hitechcloudmail, cx, "t3");
    act(&hitechcloudmail, cx, |n, cx| {
        let gone = row(n, "t3");
        n.mails.remove(gone);
        n.done.remove(gone);
        cx.notify();
    });
    act(&hitechcloudmail, cx, |n, cx| n.show_tab(0, cx));
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("t3"));
    assert_eq!(listed(&hitechcloudmail, cx), ["t1", "t2"]);
    act(&hitechcloudmail, cx, |n, cx| n.close_tab(0, cx));
    assert_eq!(read(&hitechcloudmail, cx), None);
    assert_eq!(listed(&hitechcloudmail, cx), ["t1", "t2"]);
}

#[test]
fn done_closes_the_tab_and_reads_no_other_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = inbox(&mut app);
    click(&hitechcloudmail, cx, "t1");
    tab(&hitechcloudmail, cx, "t2");
    act(&hitechcloudmail, cx, |n, cx| n.show_tab(0, cx));
    act(&hitechcloudmail, cx, |n, cx| n.mark_done(cx));
    assert!(cx.debug_bounds("tabs").is_none());
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("t1"));
    // Done from the list, its tab behind goes too.
    tab(&hitechcloudmail, cx, "t1");
    act(&hitechcloudmail, cx, |n, cx| n.mark_done(cx));
    hitechcloudmail.read_with(cx, |n, _| assert!(n.tabs_here().is_empty()));
}

#[test]
fn close_window_closes_the_tab_shown_first() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = inbox(&mut app);
    click(&hitechcloudmail, cx, "t1");
    for id in ["t2", "t3"] {
        tab(&hitechcloudmail, cx, id);
    }
    act(&hitechcloudmail, cx, |n, cx| n.show_tab(0, cx));
    cx.simulate_keystrokes("secondary-w");
    redraw(cx);
    assert_eq!(
        read(&hitechcloudmail, cx).as_deref(),
        Some("t3"),
        "the next one"
    );
    cx.simulate_keystrokes("secondary-w");
    redraw(cx);
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("t1"));
    hitechcloudmail.update(cx, |n, cx| assert!(!n.close_shown_tab(cx), "none left"));
}

#[test]
fn with_no_split_the_first_tab_is_the_list() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = inbox(&mut app);
    act(&hitechcloudmail, cx, |n, cx| {
        let mut look = n.look;
        look.no_split = true;
        n.set_look(look, cx);
        n.show_list(true, cx);
    });
    tab(&hitechcloudmail, cx, "t2");
    assert!(cx.debug_bounds("tabs").is_some(), "over the list");
    hitechcloudmail.read_with(cx, |n, _| assert!(n.list_fills()));
    act(&hitechcloudmail, cx, |n, cx| n.step_tab(1, cx));
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("t2"));
    act(&hitechcloudmail, cx, |n, cx| n.step_tab(1, cx));
    hitechcloudmail.read_with(cx, |n, _| assert!(n.list_fills()));
}

#[test]
fn a_tab_of_another_account_shows_that_account() {
    let servers = [("me@work.example", "w1"), ("me@home.example", "h1")].map(|(email, id)| {
        let fake = Fake::new(email);
        fake.add(Fake::thread(id, &["INBOX"], 1_000));
        fake.add(Fake::thread(&format!("{id}-other"), &["INBOX"], 2_000));
        fake
    });
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, hitechcloudmail, cx) = launched_with(&mut app, &servers);
    tab(&hitechcloudmail, cx, "w1");
    // Left open there: not what the tab goes back to.
    click(&hitechcloudmail, cx, "w1-other");
    act(&hitechcloudmail, cx, |n, cx| {
        n.switch_account(ids[1].clone(), cx)
    });
    click(&hitechcloudmail, cx, "h1");
    act(&hitechcloudmail, cx, |n, cx| n.show_tab(0, cx));
    assert_eq!(read(&hitechcloudmail, cx).as_deref(), Some("w1"));
    hitechcloudmail.read_with(cx, |n, _| assert_eq!(n.account_id, ids[0]));
}

#[test]
fn a_tab_from_a_search_runs_it_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = inbox(&mut app);
    act(&hitechcloudmail, cx, |n, cx| {
        n.search_unkept("t2", None, cx)
    });
    act(&hitechcloudmail, cx, |n, cx| {
        let first = n.visible()[0];
        n.open_in_tab(first, cx)
    });
    let id = hitechcloudmail.read_with(cx, |n, _| n.tabs.open[0].thread.0.clone());
    act(&hitechcloudmail, cx, |n, cx| {
        n.select_mailbox(View::Sent, cx)
    });
    act(&hitechcloudmail, cx, |n, cx| n.show_tab(0, cx));
    assert_eq!(read(&hitechcloudmail, cx), Some(id));
    hitechcloudmail.read_with(cx, |n, _| assert_eq!(n.mailbox.base(), View::Search));
}

#[test]
fn a_tab_goes_back_to_where_it_was_scrolled() {
    let thread = |id: &str| (id.to_string(), "a".to_string());
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = inbox(&mut app);
    tab(&hitechcloudmail, cx, "t2");
    hitechcloudmail.update(cx, |n, _| {
        let of = n.tabs.open[0].thread.clone();
        let tabs = &mut n.tabs;
        tabs.turn(Some(&of), px(-300.), Some(&thread("t1")));
        assert_eq!(tabs.rest_at(px(0.)), None);
        tabs.turn(Some(&thread("t1")), px(0.), Some(&of));
        // Asked for again until the conversation is tall enough to hold it.
        assert_eq!(tabs.rest_at(px(0.)), Some(px(-300.)));
        assert_eq!(tabs.rest_at(px(-120.)), Some(px(-300.)));
        assert_eq!(tabs.rest_at(px(-300.)), None);
        assert_eq!(tabs.rest_at(px(-40.)), None, "scrolled by hand since");
    });
}
