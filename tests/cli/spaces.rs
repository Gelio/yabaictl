//! `focus-space`, `move-space`, `label-spaces`, `set-label` and
//! `reorder-by-stable-indexes`

use crate::scenario::*;
use serde_json::{json, Value};

const SIMPLE_BAR_REFRESH: &str = "-e\n\
    tell application id \"tracesOf.Uebersicht\" to refresh widget id \"simple-bar-index-jsx\"\n";

/// Three spaces on one display. The one at `focused` (0-based) has focus.
fn three_spaces(focused: usize) -> [Value; 3] {
    let mut spaces = [space(1, 1, "1:"), space(2, 1, "2: web"), space(3, 1, "10:")];
    spaces[focused] = spaces[focused].clone().focused();
    spaces
}

#[test]
fn focus_next_or_previous_space_wraps() {
    for (command, focused, target) in [
        ("next", 0, 2),
        ("next", 2, 1),
        ("previous", 2, 2),
        ("previous", 0, 3),
    ] {
        Scenario::new(&format!("focus-space {command}"))
            .query(QUERY_CURRENT_DISPLAY_SPACES, &three_spaces(focused))
            .yabai(&format!("-m space --focus {target}"))
            .succeeds();
    }
}

#[test]
fn focus_next_space_with_only_one_space_does_nothing() {
    Scenario::new("focus-space next")
        .query(QUERY_CURRENT_DISPLAY_SPACES, &[space(1, 1, "1:").focused()])
        .succeeds();
}

#[test]
fn focus_next_space_and_destroy_empty_background_spaces() {
    let spaces_after_focus = [
        space(1, 1, "1:"),
        // Visible, so not destroyed even though it is empty
        space(2, 1, "2:").focused(),
        space(3, 1, "3:").with("windows", json!([7])),
        space(4, 2, "4:").with("is-visible", true),
        space(5, 2, "5:"),
    ];

    Scenario::new("focus-space next --destroy-empty-background-spaces")
        .query(QUERY_CURRENT_DISPLAY_SPACES, &three_spaces(0))
        .yabai("-m space --focus 2")
        .query(QUERY_SPACES, &spaces_after_focus)
        // From the last one, so the indexes of the remaining ones do not change
        .yabai("-m space --destroy 5")
        .yabai("-m space --destroy 1")
        .succeeds();
}

#[test]
fn failing_to_destroy_a_space_still_destroys_the_others() {
    Scenario::new("focus-space next --destroy-empty-background-spaces")
        .query(QUERY_CURRENT_DISPLAY_SPACES, &three_spaces(0))
        .yabai("-m space --focus 2")
        .query(QUERY_SPACES, &three_spaces(1))
        .yabai_fails("-m space --destroy 3", "destroy failed")
        .yabai("-m space --destroy 1")
        .fails_with("destroy failed");
}

#[test]
fn focus_space_by_stable_index() {
    // Stable index 1 must not match the label "10:"
    for (stable_index, focused, target) in [(1, 1, 1), (2, 0, 2), (10, 0, 3)] {
        Scenario::new(&format!("focus-space --stable-index {stable_index}"))
            .query(QUERY_SPACES, &three_spaces(focused))
            .yabai(&format!("-m space --focus {target}"))
            .reorder_noop(&three_spaces(target - 1))
            .succeeds();
    }
}

#[test]
fn focus_already_focused_space_still_reorders_and_destroys_spaces() {
    let spaces = three_spaces(1);

    Scenario::new("focus-space --stable-index 2 --destroy-empty-background-spaces")
        .query(QUERY_SPACES, &spaces)
        .reorder_noop(&spaces)
        .query(QUERY_SPACES, &spaces)
        .yabai("-m space --destroy 3")
        .yabai("-m space --destroy 1")
        .succeeds();
}

#[test]
fn focus_missing_space_without_creating_it_fails() {
    let outcome = Scenario::new("focus-space --stable-index 5")
        .query(QUERY_SPACES, &three_spaces(0))
        .fails_with("No spaces found with label prefix \"5:\"");

    assert_eq!(None, outcome.osascript_calls);
}

#[test]
fn focus_missing_space_creates_labels_focuses_and_reorders_it() {
    let current_display = [
        space(1, 1, "1:").focused().with("windows", json!([7])),
        space(2, 1, "3:").with("windows", json!([8])),
        space(3, 1, ""),
    ];
    let second_display = space(4, 2, "4:").with("is-visible", true);
    let after_focus = [
        space(1, 1, "1:").with("windows", json!([7])),
        space(2, 1, "3:").with("windows", json!([8])),
        space(3, 1, "2:").focused(),
        second_display.clone(),
    ];

    Scenario::new(
        "focus-space --stable-index 2 --create-if-not-found --destroy-empty-background-spaces",
    )
    .query(
        QUERY_SPACES,
        &[
            current_display[0].clone(),
            current_display[1].clone(),
            second_display,
        ],
    )
    .yabai("-m space --create")
    .query(QUERY_CURRENT_DISPLAY_SPACES, &current_display)
    .yabai_label(3, "2:")
    .yabai("-m space --focus 3")
    .query(QUERY_SPACES, &after_focus)
    .yabai_move_space("2:", "3:")
    .query(QUERY_SPACES, &after_focus)
    .succeeds();
}

#[test]
fn focus_space_by_label_prefix() {
    Scenario::new("focus-space --label-prefix")
        .arg("2: w")
        .query(QUERY_SPACES, &three_spaces(0))
        .yabai("-m space --focus 2")
        .reorder_noop(&three_spaces(1))
        .succeeds();
}

#[test]
fn focus_space_by_ambiguous_label_prefix_fails() {
    Scenario::new("focus-space --label-prefix 1 --create-if-not-found")
        .query(QUERY_SPACES, &three_spaces(1))
        .fails_with("More than one space found with prefix \"1\"");
}

#[test]
fn move_space_to_another_display() {
    let spaces = [
        space(1, 1, "1:"),
        space(2, 1, "3:").focused(),
        space(3, 2, "2:").with("is-visible", true),
    ];
    let displays = [display(1, &[1, 2]), display(2, &[3])];

    Scenario::new("move-space east --create-extra-space-if-last-on-display")
        .query(QUERY_SPACES, &spaces)
        .query(QUERY_DISPLAYS, &displays)
        .yabai("-m space 2 --display 2")
        .reorder_noop(&[
            space(1, 1, "1:").with("is-visible", true),
            space(2, 2, "2:"),
            space(3, 2, "3:").focused(),
        ])
        .succeeds();
}

#[test]
fn move_last_space_from_a_display() {
    let spaces = [
        space(1, 1, "1:").with("is-visible", true),
        space(2, 2, "2:").focused(),
    ];
    let displays = [display(1, &[1]), display(2, &[2])];
    let scenario = |command| {
        Scenario::new(command)
            .query(QUERY_SPACES, &spaces)
            .query(QUERY_DISPLAYS, &displays)
    };

    let outcome = scenario("move-space west --create-extra-space-if-last-on-display")
        .yabai("-m space --create")
        .yabai("-m space 2 --display 1")
        .reorder_noop(&spaces)
        .succeeds();
    assert!(outcome
        .stderr
        .contains("the only one in the display DisplayIndex(2)"));

    scenario("move-space west")
        .yabai_fails("-m space 2 --display 1", "acting space is the last one")
        .fails_with("acting space is the last one");
}

#[test]
fn move_space_without_a_display_in_that_direction_fails() {
    Scenario::new("move-space north")
        .query(QUERY_SPACES, &[space(1, 1, "1:").focused()])
        .query(QUERY_DISPLAYS, &[display(1, &[1])])
        .fails_with("No display found in direction North");
}

#[test]
fn label_spaces_gives_unused_indexes_to_unlabeled_spaces() {
    let spaces = [
        space(1, 1, ""),
        space(2, 1, "1: mail").focused(),
        space(3, 1, ""),
        space(4, 2, "3:"),
        space(5, 2, ""),
    ];

    Scenario::new("label-spaces")
        .query(QUERY_SPACES, &spaces)
        .yabai_label(1, "2:")
        .yabai_label(3, "4:")
        .yabai_label(5, "5:")
        .query(
            QUERY_SPACES,
            &[
                space(1, 1, "2:"),
                space(2, 1, "1: mail").focused(),
                space(3, 1, "4:"),
                space(4, 2, "3:"),
                space(5, 2, "5:"),
            ],
        )
        .yabai_move_space("1: mail", "2:")
        .succeeds();
}

#[test]
fn label_spaces_labels_at_most_ten_spaces() {
    let spaces: Vec<_> = (1..=11).map(|index| space(index, 1, "")).collect();
    let labeled: Vec<_> = (1..=11)
        .map(|index| match index {
            11 => space(index, 1, ""),
            _ => space(index, 1, &format!("{index}:")),
        })
        .collect();

    (1..=10)
        .fold(
            Scenario::new("label-spaces").query(QUERY_SPACES, &spaces),
            |scenario, index| scenario.yabai_label(index, &format!("{index}:")),
        )
        .reorder_noop(&labeled)
        .succeeds();
}

#[test]
fn set_label_with_stable_index_and_description() {
    Scenario::new("set-label --stable-index 4 --description")
        .arg("My project")
        .query(QUERY_SPACES, &three_spaces(1))
        .yabai_label(2, "4: My project")
        .reorder_noop(&three_spaces(1))
        .succeeds();
}

#[test]
fn set_label_reuses_the_current_stable_index() {
    Scenario::new("set-label --description chat")
        .query(QUERY_SPACES, &three_spaces(1))
        .yabai_label(2, "2: chat")
        .reorder_noop(&three_spaces(1))
        .succeeds();
}

#[test]
fn set_label_to_a_taken_stable_index_fails() {
    Scenario::new("set-label --stable-index 10")
        .query(QUERY_SPACES, &three_spaces(1))
        .fails_with("There is a space with the stable index");
}

#[test]
fn reorder_sorts_each_display_separately_and_ignores_unlabeled_spaces() {
    Scenario::new("reorder-by-stable-indexes")
        .query(
            QUERY_SPACES,
            &[
                space(1, 1, "5:").focused(),
                space(2, 1, ""),
                space(3, 1, "2: web"),
                space(4, 1, "1:"),
                space(5, 2, "4:"),
                space(6, 2, "3:"),
            ],
        )
        .yabai_move_space("2: web", "5:")
        .yabai_move_space("1:", "2: web")
        .yabai_move_space("3:", "4:")
        .succeeds();
}

#[test]
fn reorder_ignores_spaces_with_custom_labels() {
    let outcome = Scenario::new("reorder-by-stable-indexes")
        .query(
            QUERY_SPACES,
            &[
                space(1, 1, "2:").focused(),
                space(2, 1, "music"),
                space(3, 1, "1:"),
            ],
        )
        .yabai_move_space("1:", "2:")
        .succeeds();

    assert!(outcome.stderr.contains("Not reordering spaces"));
}

#[test]
fn focusing_a_space_created_with_a_custom_label_destroys_empty_spaces() {
    let created = space(2, 1, "");
    let after_focus = [space(1, 1, "1:"), space(2, 1, "music").focused()];

    Scenario::new(
        "focus-space --label-prefix music --create-if-not-found --destroy-empty-background-spaces",
    )
    .query(QUERY_SPACES, &[space(1, 1, "1:").focused()])
    .yabai("-m space --create")
    .query(
        QUERY_CURRENT_DISPLAY_SPACES,
        &[space(1, 1, "1:").focused(), created],
    )
    .yabai_label(2, "music")
    .yabai("-m space --focus 2")
    .reorder_noop(&after_focus)
    .query(QUERY_SPACES, &after_focus)
    .yabai("-m space --destroy 1")
    .succeeds();
}

#[test]
fn refreshes_simple_bar() {
    let outcome = Scenario::new("reorder-by-stable-indexes")
        .query(QUERY_SPACES, &three_spaces(0))
        .succeeds();

    assert_eq!(Some(SIMPLE_BAR_REFRESH), outcome.osascript_calls.as_deref());
}

#[test]
fn failing_to_refresh_simple_bar_fails_the_command() {
    Scenario::new("reorder-by-stable-indexes")
        .query(QUERY_SPACES, &three_spaces(0))
        .osascript_fails("execution error: Can’t get application")
        .fails_with("execution error: Can’t get application");
}

#[test]
fn yabai_errors_are_reported() {
    let outcome = Scenario::new("focus-space next")
        .yabai_fails(QUERY_CURRENT_DISPLAY_SPACES, "failed to connect to socket")
        .fails_with("failed to connect to socket");

    assert_eq!(None, outcome.osascript_calls);
}

#[test]
fn yabai_errors_that_are_not_utf8_are_reported() {
    Scenario::new("focus-space next")
        .yabai_fails(QUERY_CURRENT_DISPLAY_SPACES, b"bad window \xff")
        .fails_with("bad window \u{fffd}");
}
