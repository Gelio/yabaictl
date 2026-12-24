//! `focus-window` and `move-window`

use crate::scenario::*;
use serde_json::{json, Value};

const LEFT: [i32; 4] = [0, 0, 500, 1000];
const RIGHT: [i32; 4] = [500, 0, 500, 1000];
const SECOND_DISPLAY: [i32; 4] = [1000, 0, 1000, 1000];

/// Two displays with one visible space each. The first space has focus.
fn two_spaces() -> [Value; 2] {
    [
        space(1, 1, "1:").focused(),
        space(2, 2, "2: web").with("is-visible", true),
    ]
}

fn two_displays() -> [Value; 2] {
    [display(1, &[1]), display(2, &[2])]
}

#[test]
fn focus_window_in_every_direction() {
    let windows = [
        window(5, 1, 1, [400, 400, 200, 200]).focused(),
        window(1, 1, 1, [400, 0, 200, 400]),
        window(2, 1, 1, [0, 400, 400, 200]),
        window(3, 1, 1, [400, 600, 200, 400]),
        window(4, 1, 1, [600, 400, 400, 200]),
    ];

    for (direction, id) in [("north", 1), ("west", 2), ("south", 3), ("east", 4)] {
        Scenario::new(&format!("focus-window {direction}"))
            .query(QUERY_WINDOWS, &windows)
            .yabai(&format!("-m window --focus {id}"))
            .succeeds();
    }
}

#[test]
fn focus_window_on_another_display_ignoring_invisible_windows() {
    Scenario::new("focus-window east")
        .query(
            QUERY_WINDOWS,
            &[
                window(1, 1, 1, LEFT).focused(),
                window(2, 1, 3, RIGHT).with("is-visible", false),
                window(3, 2, 2, SECOND_DISPLAY),
            ],
        )
        .yabai("-m window --focus 3")
        .succeeds();
}

#[test]
fn focus_window_falls_back_to_an_empty_space_on_another_display() {
    Scenario::new("focus-window east")
        .query(QUERY_WINDOWS, &[window(1, 1, 1, RIGHT).focused()])
        .query(QUERY_SPACES, &two_spaces())
        .query(QUERY_DISPLAYS, &two_displays())
        .yabai("-m space --focus 2")
        .succeeds();
}

#[test]
fn focus_window_from_an_empty_space() {
    let spaces = [
        space(1, 1, "1:").with("is-visible", true),
        space(2, 2, "2:").focused(),
    ];

    Scenario::new("focus-window west")
        .query(QUERY_WINDOWS, &[window(1, 1, 1, LEFT)])
        .query(QUERY_SPACES, &spaces)
        .query(QUERY_DISPLAYS, &two_displays())
        .yabai("-m window --focus 1")
        .succeeds();
}

#[test]
fn focus_window_with_nothing_in_that_direction_is_not_an_error() {
    Scenario::new("focus-window west")
        .query(QUERY_WINDOWS, &[window(1, 1, 1, LEFT).focused()])
        .query(QUERY_SPACES, &two_spaces())
        .query(QUERY_DISPLAYS, &two_displays())
        .succeeds();
}

#[test]
fn focus_window_logs_yabai_errors() {
    let outcome = Scenario::new("focus-window east")
        .query(
            QUERY_WINDOWS,
            &[window(1, 1, 1, LEFT).focused(), window(2, 1, 1, RIGHT)],
        )
        .yabai_fails("-m window --focus 2", "cannot focus window")
        .succeeds();
    assert!(outcome.stderr.contains("cannot focus window"));

    let outcome = Scenario::new("focus-window east")
        .query(QUERY_WINDOWS, &[window(1, 1, 1, RIGHT).focused()])
        .query(QUERY_SPACES, &two_spaces())
        .query(QUERY_DISPLAYS, &two_displays())
        .yabai_fails("-m space --focus 2", "cannot focus space")
        .succeeds();
    assert!(outcome.stderr.contains("cannot focus space"));
}

#[test]
fn move_window_in_direction_within_a_space() {
    Scenario::new("move-window in-direction east")
        .query(
            QUERY_WINDOWS,
            &[window(1, 1, 1, LEFT).focused(), window(2, 1, 1, RIGHT)],
        )
        .yabai("-m window --warp east")
        .succeeds();
}

#[test]
fn move_window_in_direction_between_bsp_spaces() {
    let [first_space, second_space] = two_spaces();

    Scenario::new("move-window in-direction east")
        .query(
            QUERY_WINDOWS,
            &[
                window(1, 1, 1, RIGHT).focused(),
                window(2, 2, 2, SECOND_DISPLAY),
            ],
        )
        .query_space(1, &first_space)
        .query_space(2, &second_space)
        .yabai("-m window --warp 2")
        .yabai("-m window --focus 1")
        .yabai("-m window --warp west")
        .succeeds();
}

#[test]
fn move_window_in_direction_succeeds_without_a_window_in_the_opposite_direction() {
    let [first_space, second_space] = two_spaces();

    let outcome = Scenario::new("move-window in-direction east")
        .query(
            QUERY_WINDOWS,
            &[
                window(1, 1, 1, RIGHT).focused(),
                window(2, 2, 2, SECOND_DISPLAY),
            ],
        )
        .query_space(1, &first_space)
        .query_space(2, &second_space)
        .yabai("-m window --warp 2")
        .yabai("-m window --focus 1")
        .yabai_fails(
            "-m window --warp west",
            "could not locate a westward managed window.",
        )
        .succeeds();

    assert!(outcome
        .stderr
        .contains("could not locate a westward managed window."));
}

#[test]
fn move_window_in_direction_between_spaces_that_are_not_both_bsp() {
    for (source_type, target_type) in [("bsp", "stack"), ("stack", "bsp"), ("float", "bsp")] {
        let [first_space, second_space] = two_spaces();

        Scenario::new("move-window in-direction east")
            .query(
                QUERY_WINDOWS,
                &[
                    window(1, 1, 1, RIGHT).focused(),
                    window(2, 2, 2, SECOND_DISPLAY),
                ],
            )
            .query_space(1, &first_space.with("type", source_type))
            .query_space(2, &second_space.with("type", target_type))
            .yabai("-m window --space 2")
            .yabai("-m window --focus 1")
            .succeeds();
    }
}

#[test]
fn move_window_in_direction_to_the_visible_empty_space_of_another_display() {
    let spaces = [
        space(1, 1, "1:").focused(),
        space(2, 2, "2:"),
        space(3, 2, "3:").with("is-visible", true),
    ];

    Scenario::new("move-window in-direction east")
        .query(QUERY_WINDOWS, &[window(1, 1, 1, RIGHT).focused()])
        .query(QUERY_SPACES, &spaces)
        .query(QUERY_DISPLAYS, &[display(1, &[1]), display(2, &[2, 3])])
        .yabai("-m window --space 3")
        .yabai("-m window --focus 1")
        .succeeds();
}

#[test]
fn move_window_in_direction_without_a_display_there_fails() {
    Scenario::new("move-window in-direction west")
        .query(QUERY_WINDOWS, &[window(1, 1, 1, LEFT).focused()])
        .query(QUERY_SPACES, &two_spaces())
        .query(QUERY_DISPLAYS, &two_displays())
        .fails_with("Could not find a display in direction West");
}

#[test]
fn move_window_in_direction_without_a_focused_window_fails() {
    Scenario::new("move-window in-direction west")
        .query(QUERY_WINDOWS, &[window(1, 1, 1, LEFT)])
        .fails_with("No windows have focus");
}

#[test]
fn move_window_to_existing_space_uses_its_full_label() {
    Scenario::new("move-window to-space 2 --create-if-not-found")
        .query(QUERY_SPACES, &two_spaces())
        .yabai_window_to_space("2: web")
        .reorder_noop(&two_spaces())
        .succeeds();
}

#[test]
fn move_window_to_missing_space_without_creating_it_fails() {
    Scenario::new("move-window to-space 5")
        .query(QUERY_SPACES, &two_spaces())
        .fails_with("Cannot find space with stable index");
}

#[test]
fn move_only_window_to_missing_space_relabels_the_current_space() {
    let focused_space = space(1, 1, "1: mail")
        .focused()
        .with("windows", json!([7]))
        .with("first-window", 7)
        .with("last-window", 7);
    let other_space = space(2, 2, "2:");

    Scenario::new("move-window to-space 10 --create-if-not-found")
        .query(QUERY_SPACES, &[focused_space.clone(), other_space.clone()])
        .yabai_label(1, "10:")
        .reorder_noop(&[focused_space.with("label", "10:"), other_space])
        .succeeds();
}

#[test]
fn move_one_of_many_windows_to_missing_space_creates_it() {
    let focused_space = space(1, 1, "1:").focused().with("windows", json!([7, 8]));
    let second_space = space(2, 1, "3:");
    let created_space = space(3, 1, "");

    Scenario::new("move-window to-space 2 --create-if-not-found")
        .query(QUERY_SPACES, &[focused_space.clone(), second_space.clone()])
        .yabai("-m space --create")
        .query(
            QUERY_CURRENT_DISPLAY_SPACES,
            &[
                focused_space.clone(),
                second_space.clone(),
                created_space.clone(),
            ],
        )
        .yabai_label(3, "2:")
        .yabai_window_to_space("2:")
        .query(
            QUERY_SPACES,
            &[
                focused_space,
                second_space,
                created_space.with("label", "2:"),
            ],
        )
        .yabai_move_space("2:", "3:")
        .succeeds();
}
