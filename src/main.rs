use clap::{Args, Parser, Subcommand};
use yabaictl::{
    cli::{
        destroy_spaces,
        focus_space::{focus_next_or_previous_space, focus_space_by_label, NextOrPrevious},
        focus_window_in_direction::focus_window_in_direction,
        label_spaces::label_spaces,
        move_space_in_direction::move_space_in_direction,
        move_window_in_direction::move_window_in_direction,
        move_window_to_space::move_window_to_space,
        reorder::reorder_spaces_by_stable_indexes,
        set_space_label::{set_space_label, SetSpaceLabelArgs},
    },
    label::space::StableSpaceIndex,
    position::Direction,
    simple_bar,
    yabai::transport::Space,
};

// TODO: add a config file with:
// * options with defaults for `create_if_not_found` and `destroy_empty_background_spaces`
// * default space descriptions to use when using stable-indexed spaces

#[derive(Parser)]
#[command(author, about, version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Args, Clone)]
#[group(required = true, multiple = false)]
struct FocusSpaceSpecifier {
    /// Next or previous space based on the active one.
    /// Wraps within the display.
    next_or_previous: Option<NextOrPrevious>,

    /// Prefix for the label. It could be the full label itself.
    #[arg(long)]
    label_prefix: Option<String>,

    /// Stable index of the space (1-10).
    #[arg(long)]
    stable_index: Option<StableSpaceIndex>,
}

#[derive(Args)]
struct TargetSpaceUsingStableIndexOptions {
    /// If the target space does not exist, it will be created.
    /// The space will belong to the currently active display.
    #[arg(long, default_value_t = false)]
    create_if_not_found: bool,
}

#[derive(Subcommand)]
enum MoveWindowSpaceSpecifier {
    /// Move the window to a desired space, specified by a stable index.
    ToSpace {
        /// Stable index of the space (1-10).
        stable_space_index: StableSpaceIndex,

        #[command(flatten)]
        target_space_options: TargetSpaceUsingStableIndexOptions,
    },
    /// Move the window in a given direction.
    /// Supports moving the window across displays.
    InDirection { direction: Direction },
}

#[derive(Subcommand)]
enum Command {
    /// Focuses a space.
    FocusSpace {
        #[command(flatten)]
        space_specifier: FocusSpaceSpecifier,

        #[command(flatten)]
        target_space_options: TargetSpaceUsingStableIndexOptions,

        /// Spaces with 0 windows that are in the background (not visible) are going
        /// to be removed.
        ///
        /// This helps manage the spaces, since unused spaces won't take up slots on displays.
        ///
        /// Useful with the `--create-if-not-found` option.
        #[arg(long, default_value_t = false)]
        destroy_empty_background_spaces: bool,
    },
    /// Focuses a window in a given direction based on the active window.
    /// Works across displays.
    FocusWindow { direction: Direction },
    /// Move the active space in a given direction across displays.
    MoveSpace {
        direction: Direction,

        /// Yabai does not allow moving the last space from a display.
        ///
        /// This flag will make it so that in this situation, an extra space will be created for
        /// that display in the background, so moving the active space is possible.
        #[arg(long, default_value_t = false)]
        create_extra_space_if_last_on_display: bool,
    },
    /// Assigns stable indexes to spaces using labels.
    LabelSpaces,
    /// Reorders spaces using their stable indexes, parsed from their labels.
    ReorderByStableIndexes,
    /// Assigns a label to the focused space.
    SetLabel(SetSpaceLabelArgs),
    /// Move the currently active window to another space or in a given direction.
    MoveWindow {
        #[command(subcommand)]
        space_specifier: MoveWindowSpaceSpecifier,
    },
}

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let cli = Cli::parse();

    match cli.command {
        Command::FocusSpace {
            space_specifier,
            target_space_options,
            destroy_empty_background_spaces,
        } => {
            if let Some(next_or_previous) = space_specifier.next_or_previous {
                focus_next_or_previous_space(next_or_previous)?;
            } else if let Some(label_prefix) = space_specifier.label_prefix {
                focus_space_by_label(&label_prefix, target_space_options.create_if_not_found)
                    .and_then(|_| reorder_spaces_by_stable_indexes())?;
            } else if let Some(stable_index) = space_specifier.stable_index {
                let label_prefix = Space::label(stable_index, None);
                focus_space_by_label(&label_prefix, target_space_options.create_if_not_found)
                    .and_then(|_| reorder_spaces_by_stable_indexes())?;
            } else {
                unreachable!("Some space specifier is required");
            }

            if destroy_empty_background_spaces {
                destroy_spaces::destroy_empty_background_spaces()?;
            }

            Ok(())
        }
        Command::FocusWindow { direction } => focus_window_in_direction(direction),
        Command::MoveSpace {
            direction,
            create_extra_space_if_last_on_display,
        } => move_space_in_direction(direction, create_extra_space_if_last_on_display)
            .and_then(|_| reorder_spaces_by_stable_indexes()),
        Command::LabelSpaces => label_spaces().and_then(|_| reorder_spaces_by_stable_indexes()),
        Command::ReorderByStableIndexes => reorder_spaces_by_stable_indexes(),
        Command::SetLabel(args) => {
            set_space_label(args).and_then(|_| reorder_spaces_by_stable_indexes())
        }
        Command::MoveWindow { space_specifier } => match space_specifier {
            MoveWindowSpaceSpecifier::ToSpace {
                stable_space_index,
                target_space_options,
            } => move_window_to_space(stable_space_index, target_space_options.create_if_not_found)
                .and_then(|_| reorder_spaces_by_stable_indexes()),
            MoveWindowSpaceSpecifier::InDirection { direction } => {
                move_window_in_direction(direction)
            }
        },
    }?;

    // The command itself is done, and simple-bar is optional
    if let Err(error) = simple_bar::update() {
        log::warn!("Cannot update simple-bar: {error}");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn verify_cli() {
        Cli::command().debug_assert()
    }

    fn parses(command: &str) -> bool {
        Cli::try_parse_from(command.split(' ')).is_ok()
    }

    /// These come from <https://github.com/Gelio/dotfiles> (`macos/yabai`).
    /// Changing any of them breaks existing key bindings and scripts.
    #[test]
    fn accepts_commands_used_in_key_bindings() {
        let mut commands = vec![
            "yabaictl label-spaces".to_owned(),
            "yabaictl set-label".to_owned(),
            "yabaictl set-label --stable-index 3".to_owned(),
            "yabaictl set-label --description chat".to_owned(),
            "yabaictl set-label --stable-index 3 --description chat".to_owned(),
            "yabaictl focus-space next --destroy-empty-background-spaces".to_owned(),
            "yabaictl focus-space previous --destroy-empty-background-spaces".to_owned(),
        ];
        for direction in ["west", "south", "north", "east"] {
            commands.extend([
                format!("yabaictl focus-window {direction}"),
                format!("yabaictl move-window in-direction {direction}"),
                format!("yabaictl move-space {direction} --create-extra-space-if-last-on-display"),
            ]);
        }
        for index in 1..=10 {
            commands.extend([
                format!("yabaictl focus-space --stable-index {index} --create-if-not-found --destroy-empty-background-spaces"),
                format!("yabaictl move-window to-space {index} --create-if-not-found"),
            ]);
        }

        for command in commands {
            assert!(parses(&command), "{command}");
        }
    }

    #[test]
    fn rejects_invalid_commands() {
        for command in [
            "yabaictl focus-space",
            "yabaictl focus-space next --stable-index 1",
            "yabaictl focus-space --stable-index 0",
            "yabaictl move-window to-space 11",
            "yabaictl focus-window up",
        ] {
            assert!(!parses(command), "{command}");
        }
    }
}
