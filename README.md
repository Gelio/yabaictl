# yabaictl

[![CI](https://github.com/Gelio/yabaictl/actions/workflows/ci.yml/badge.svg)](https://github.com/Gelio/yabaictl/actions/workflows/ci.yml)

A CLI tool to control [yabai](https://github.com/koekeishiya/yabai) in a very
opinionated way, including advanced support for multiple displays.

- Spaces keep a **stable index** when they are moved, reordered or when other
  spaces are destroyed, so "space 3" is always the same space, like in i3.
- Focusing and moving windows works across displays, including to displays with
  empty spaces.
- Spaces can be created on demand, and destroyed when they are empty.

## Requirements

- macOS with a running [yabai](https://github.com/koekeishiya/yabai), and `yabai`
  in `PATH`.
- yabai's scripting addition, to create, destroy, move and focus spaces. See
  [yabai's
  wiki](https://github.com/koekeishiya/yabai/wiki/Disabling-System-Integrity-Protection).
- A recent stable [Rust toolchain](https://rustup.rs) to build it.

After each successful command, `yabaictl` refreshes the
[simple-bar](https://github.com/Jean-Tinland/simple-bar) widget in Übersicht using
`osascript`. If that fails, `yabaictl` prints an error and exits with a non-zero
status, but the command itself has already been carried out.

## Install

```sh
cargo install --git https://github.com/Gelio/yabaictl
```

Add `--locked` to use the exact dependency versions that were tested in CI.

Alternatively, clone the repository and run `./install.sh`.

## Stable indexes

macOS numbers spaces by their position, so the numbers change whenever a space is
created, destroyed or moved. `yabaictl` stores a stable index, from 1 to 10, in the
label of the yabai space:

| Label     | Stable index | Description |
| --------- | ------------ | ----------- |
| `3:`      | 3            |             |
| `3: mail` | 3            | mail        |

Run `yabaictl label-spaces` when yabai starts (e.g. at the end of `yabairc`) to give
every unlabeled space an unused stable index.

Commands that change spaces also sort the spaces on each display by their stable
index. This requires that all labels start with a stable index and a colon. Spaces
without a label are left alone.

## Usage

| Command                                                  | What it does                                                            |
| -------------------------------------------------------- | ----------------------------------------------------------------------- |
| `yabaictl focus-window <direction>`                      | Focus the closest window, or a space on another display                 |
| `yabaictl focus-space next`                              | Focus the `next` or `previous` space on the display, wrapping           |
| `yabaictl focus-space --stable-index 3`                  | Focus a space by its stable index                                       |
| `yabaictl focus-space --label-prefix "3: ma"`            | Focus the only space whose label starts with the prefix                 |
| `yabaictl move-window in-direction <direction>`          | Move the focused window, also to other displays                         |
| `yabaictl move-window to-space 3`                        | Move the focused window to a space by its stable index                  |
| `yabaictl move-space <direction>`                        | Move the focused space to another display                               |
| `yabaictl label-spaces`                                  | Assign stable indexes to unlabeled spaces                               |
| `yabaictl set-label --stable-index 3 --description mail` | Label the focused space. Without `--stable-index`, keep the current one |
| `yabaictl reorder-by-stable-indexes`                     | Sort the spaces on each display                                         |

`<direction>` is `north`, `east`, `south` or `west`.

Useful flags:

- `--create-if-not-found` (`focus-space`, `move-window to-space`): create the space
  if there is none with that stable index. If the focused window is the only one in
  its space, `move-window to-space` relabels that space instead.
- `--destroy-empty-background-spaces` (`focus-space`): afterwards, destroy spaces
  that have no windows and are not visible.
- `--create-extra-space-if-last-on-display` (`move-space`): yabai cannot move the last
  space away from a display, so create another one there first.

Run `yabaictl <command> --help` for details.

### Example `skhdrc`

```
lalt - h : yabaictl focus-window west
lalt + shift - h : yabaictl move-window in-direction west
lalt + ctrl - h : yabaictl move-space west --create-extra-space-if-last-on-display

lalt - n : yabaictl focus-space next --destroy-empty-background-spaces
lalt - 1 : yabaictl focus-space --stable-index 1 --create-if-not-found --destroy-empty-background-spaces
lalt + shift - 1 : yabaictl move-window to-space 1 --create-if-not-found
```

See [my full
`skhdrc`](https://github.com/Gelio/dotfiles/blob/main/macos/yabai/stowed/.config/skhd/skhdrc)
for how I use `yabaictl`.

## Troubleshooting

`yabaictl` logs what it does to stderr. Set `RUST_LOG=debug` to also see every yabai
invocation, or `RUST_LOG=trace` to include yabai's responses:

```sh
RUST_LOG=debug yabaictl focus-window west
```

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The tests do not need yabai or macOS. `tests/cli` runs the real binary with fake
`yabai` and `osascript` executables from `tests/fake-bin` and checks the exact
sequence of yabai calls. CI runs the tests on macOS and Linux.

## License

[MIT](LICENSE)
