//! Templates (`templates.rs`): saved from the composer, put into another message, asked for
//! a name with Return and Escape, in GPUI's test app with a server in memory, as
//! `app_tests`.

use super::app_tests::{sent, signed_in, undo_time, wait, write_new};
use super::templates::TemplateChoice;
use super::*;
use hitechcloud_mail_core::testing::Fake;

fn asking(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) -> bool {
    hitechcloudmail.read_with(cx, |n, _| {
        n.compose.as_ref().is_some_and(|c| c.template_ask.is_some())
    })
}

/// (name, subject, text) of each template kept.
fn kept(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Vec<(String, String, String)> {
    hitechcloudmail.read_with(cx, |n, _| {
        n.settings
            .templates
            .iter()
            .map(|t| {
                let text = hitechcloud_mail_core::signature::to_text(&t.html);
                (t.name.clone(), t.subject.clone(), text.trim().to_string())
            })
            .collect()
    })
}

fn body(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) -> String {
    hitechcloudmail.read_with(cx, |n, cx| {
        let c = n.compose.as_ref().expect("a composer");
        c.lines
            .iter()
            .map(|l| l.read(cx).text())
            .collect::<Vec<_>>()
            .join("\n")
    })
}

fn subject(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) -> String {
    hitechcloudmail.read_with(cx, |n, cx| {
        n.compose
            .as_ref()
            .expect("a composer")
            .subject
            .read(cx)
            .text()
    })
}

fn ask_name(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) {
    hitechcloudmail.update(cx, |n, cx| n.ask_template_name(cx));
    cx.run_until_parked();
}

fn save_lunch(hitechcloudmail: &Entity<HiTechCloudMail>, cx: &mut gpui::VisualTestContext) {
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    ask_name(hitechcloudmail, cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
}

/// The menu's choices, as it lists them.
fn choices(
    hitechcloudmail: &Entity<HiTechCloudMail>,
    cx: &mut gpui::VisualTestContext,
) -> Vec<TemplateChoice> {
    hitechcloudmail.update(cx, |n, cx| {
        let t = n.theme();
        n.template_items(&t, cx);
        n.template_choices.clone()
    })
}

#[test]
fn a_message_is_saved_under_its_subject_with_return() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    save_lunch(&hitechcloudmail, cx);
    assert!(!asking(&hitechcloudmail, cx));
    assert_eq!(
        kept(&hitechcloudmail, cx),
        vec![("Lunch".into(), "Lunch".into(), "See you at noon".into())]
    );
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.compose.is_some()),
        "still writing"
    );
    let notice = hitechcloudmail
        .read_with(cx, |n, _| n.notice.clone())
        .unwrap_or_default();
    assert!(notice.contains("Lunch"), "{notice}");
}

#[test]
fn escape_lets_the_question_go_and_keeps_writing() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    ask_name(&hitechcloudmail, cx);
    assert!(asking(&hitechcloudmail, cx));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!asking(&hitechcloudmail, cx));
    assert!(
        hitechcloudmail.read_with(cx, |n, _| n.compose.is_some()),
        "not closed"
    );
    assert!(kept(&hitechcloudmail, cx).is_empty());
}

#[test]
fn the_send_key_does_not_send_from_the_question() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    ask_name(&hitechcloudmail, cx);
    cx.simulate_keystrokes("ctrl-enter cmd-enter");
    hitechcloudmail.update(cx, |n, cx| n.send_mail(cx));
    cx.run_until_parked();
    assert!(asking(&hitechcloudmail, cx));
    hitechcloudmail.read_with(cx, |n, _| {
        assert!(!n.compose.as_ref().unwrap().sending, "nothing is sent");
    });
}

#[test]
fn with_no_name_it_says_untitled_is_replaced() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    hitechcloudmail.update(cx, |n, _| {
        n.settings
            .save_template("", "Untitled", "", "<p>First</p>")
            .unwrap();
    });
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    ask_name(&hitechcloudmail, cx);
    cx.simulate_keystrokes("backspace");
    cx.run_until_parked();
    crate::app::a11y_tests::screen_reader_on(cx);
    let tree = crate::app::a11y_tests::A11yTree::of(cx);
    tree.expect("Status", &t!("compose-templates-replaces"));
    tree.expect("Button", &t!("compose-templates-replace"));
}

#[test]
fn a_name_typed_replaces_the_one_offered() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    write_new(cx, "mira@example.com", "", "Hi, thanks for writing");
    ask_name(&hitechcloudmail, cx);
    // No subject: the first line is offered, all of it picked.
    let offered = hitechcloudmail.read_with(cx, |n, cx| {
        n.compose
            .as_ref()
            .unwrap()
            .template_ask
            .as_ref()
            .unwrap()
            .name
            .read(cx)
            .text()
    });
    assert_eq!(offered, "Hi, thanks for writing");
    cx.simulate_input("Thanks");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(kept(&hitechcloudmail, cx)[0].0, "Thanks");
}

#[test]
fn nothing_written_is_not_asked_for_a_name() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    // A subject alone is no template.
    write_new(cx, "mira@example.com", "Lunch", "");
    ask_name(&hitechcloudmail, cx);
    assert!(!asking(&hitechcloudmail, cx));
    assert!(kept(&hitechcloudmail, cx).is_empty());
    assert!(hitechcloudmail.read_with(cx, |n, _| n.notice.is_some()));
}

#[test]
fn saved_again_under_its_name_it_is_changed_not_doubled() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    save_lunch(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.replace_plain_lines("See you at one", cx));
    ask_name(&hitechcloudmail, cx);
    cx.simulate_input("lunch");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(
        kept(&hitechcloudmail, cx),
        vec![("lunch".into(), "Lunch".into(), "See you at one".into())],
        "the one named so, under the name typed"
    );
}

#[test]
fn put_into_a_new_message_it_fills_the_subject_and_is_sent() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake.clone());
    save_lunch(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("c");
    cx.simulate_input("sam@example.com");
    cx.run_until_parked();
    assert_eq!(
        choices(&hitechcloudmail, cx),
        vec![
            TemplateChoice::Insert(
                hitechcloudmail.read_with(cx, |n, _| n.settings.templates[0].id.clone())
            ),
            TemplateChoice::Save,
            TemplateChoice::Manage,
        ]
    );
    hitechcloudmail.update(cx, |n, cx| n.template_chosen(0, cx));
    cx.run_until_parked();
    assert_eq!(subject(&hitechcloudmail, cx), "Lunch");
    assert_eq!(body(&hitechcloudmail, cx), "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&hitechcloudmail, cx);
    wait(cx, undo + Duration::from_secs(2));
    assert_eq!(
        sent(&fake),
        vec![(
            "sam@example.com".into(),
            "Lunch".into(),
            "See you at noon".into()
        )]
    );
}

#[test]
fn put_after_what_is_written_it_keeps_the_subject_and_the_text() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    save_lunch(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    write_new(cx, "sam@example.com", "Re: Friday", "Hi Sam,");
    choices(&hitechcloudmail, cx);
    hitechcloudmail.update(cx, |n, cx| n.template_chosen(0, cx));
    cx.run_until_parked();
    assert_eq!(subject(&hitechcloudmail, cx), "Re: Friday");
    assert_eq!(body(&hitechcloudmail, cx), "Hi Sam,\n\nSee you at noon");
}

#[test]
fn with_none_saved_the_menu_says_so_and_the_pick_does_nothing() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, hitechcloudmail, cx) = signed_in(&mut app, fake);
    cx.simulate_keystrokes("c");
    cx.run_until_parked();
    assert_eq!(
        choices(&hitechcloudmail, cx),
        vec![
            TemplateChoice::None,
            TemplateChoice::Save,
            TemplateChoice::Manage
        ]
    );
    hitechcloudmail.update(cx, |n, cx| n.template_chosen(0, cx));
    cx.run_until_parked();
    assert_eq!(body(&hitechcloudmail, cx), "");
    assert!(!asking(&hitechcloudmail, cx));
}
