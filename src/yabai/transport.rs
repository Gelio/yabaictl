use std::ops::Deref;

use serde::{Deserialize, Deserializer};

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct Frame {
    pub x: f32,
    pub y: f32,
    #[serde(rename = "w")]
    pub width: f32,
    #[serde(rename = "h")]
    pub height: f32,
}

impl Frame {
    pub fn is_north_of(&self, other: &Frame) -> bool {
        self.y + self.height <= other.y
    }

    pub fn is_south_of(&self, other: &Frame) -> bool {
        other.is_north_of(self)
    }

    pub fn is_east_of(&self, other: &Frame) -> bool {
        self.x >= other.x + other.width
    }

    pub fn is_west_of(&self, other: &Frame) -> bool {
        other.is_east_of(self)
    }

    pub fn overlaps_vertically(&self, other: &Frame) -> bool {
        let other_starts_north = other.y <= self.y;
        if other_starts_north {
            let other_y_end = other.y + other.height;
            other_y_end > self.y
        } else {
            let y_end = self.y + self.height;
            other.y < y_end
        }
    }

    pub fn overlaps_horizontally(&self, other: &Frame) -> bool {
        let other_starts_east = other.x <= self.x;
        if other_starts_east {
            let other_x_end = other.x + other.width;
            other_x_end > self.x
        } else {
            let x_end = self.x + self.width;
            other.x < x_end
        }
    }
}

impl AsRef<Frame> for Frame {
    fn as_ref(&self) -> &Frame {
        self
    }
}

#[derive(Debug, Deserialize, Clone, Copy)]
pub struct SpaceId(pub u32);

/// Index used by MacOS Mission Control.
/// Changes when the space is moved between displays
#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SpaceIndex(pub u32);

impl Deref for SpaceIndex {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Deserialize, Clone, Copy)]
pub struct DisplayId(pub u32);

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
pub struct DisplayIndex(pub u32);

impl Deref for DisplayIndex {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Deserialize, Clone, Copy)]
pub struct WindowId(pub u32);

impl std::fmt::Display for WindowId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Deref for WindowId {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Deserialize)]
pub struct Display {
    pub id: DisplayId,
    pub uuid: String,
    pub index: DisplayIndex,
    pub frame: Frame,
    pub spaces: Vec<SpaceIndex>,
}

impl AsRef<Frame> for Display {
    fn as_ref(&self) -> &Frame {
        &self.frame
    }
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SpaceType {
    BSP,
    Stack,
    Float,
}

fn deserialize_window_id_maybe_zero<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<WindowId>, D::Error> {
    let window_id = WindowId::deserialize(deserializer)?;

    Ok(match window_id.0 {
        0 => None,
        _ => Some(window_id),
    })
}

fn deserialize_space_label<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<String>, D::Error> {
    let label = String::deserialize(deserializer)?;

    Ok(if label.is_empty() { None } else { Some(label) })
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "kebab-case")]
pub struct Space {
    pub id: SpaceId,
    pub uuid: String,

    pub index: SpaceIndex,

    #[serde(deserialize_with = "deserialize_space_label")]
    pub label: Option<String>,

    pub r#type: SpaceType,
    #[serde(rename = "display")]
    pub display_index: DisplayIndex,
    pub windows: Vec<WindowId>,

    #[serde(deserialize_with = "deserialize_window_id_maybe_zero")]
    pub first_window: Option<WindowId>,
    #[serde(deserialize_with = "deserialize_window_id_maybe_zero")]
    pub last_window: Option<WindowId>,

    pub has_focus: bool,
    pub is_visible: bool,
    pub is_native_fullscreen: bool,
}

/// Only relevant window properties were included.
/// See `man yabai` for all properties.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Window {
    pub id: WindowId,
    pub pid: u32,
    pub app: String,
    pub title: String,
    pub frame: Frame,

    #[serde(rename = "display")]
    pub display_index: DisplayIndex,
    #[serde(rename = "space")]
    pub space_index: SpaceIndex,

    pub has_focus: bool,
    pub is_visible: bool,
    pub is_hidden: bool,
    pub is_floating: bool,
    pub is_sticky: bool,
}

impl AsRef<Frame> for Window {
    fn as_ref(&self) -> &Frame {
        &self.frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_space() {
        // Properties as printed by `yabai -m query --spaces`
        let space: Space = serde_json::from_str(
            r#"{
                "id":7,
                "uuid":"5F2E1C0A-0000-0000-0000-000000000000",
                "index":2,
                "label":"2: web",
                "type":"stack",
                "display":1,
                "windows":[120, 98],
                "first-window":120,
                "last-window":98,
                "has-focus":true,
                "is-visible":true,
                "is-native-fullscreen":false
            }"#,
        )
        .unwrap();

        assert_eq!(SpaceIndex(2), space.index);
        assert_eq!(Some("2: web"), space.label.as_deref());
        assert_eq!(SpaceType::Stack, space.r#type);
        assert_eq!(DisplayIndex(1), space.display_index);
        assert_eq!(2, space.windows.len());
        assert_eq!(Some(120), space.first_window.map(|id| id.0));
        assert!(space.has_focus && space.is_visible);
    }

    #[test]
    fn parses_empty_label_and_window_id_0_as_missing() {
        let space: Space = serde_json::from_str(
            r#"{"id":7,"uuid":"","index":2,"label":"","type":"float","display":1,"windows":[],
                "first-window":0,"last-window":0,"has-focus":false,"is-visible":false,
                "is-native-fullscreen":false}"#,
        )
        .unwrap();

        assert_eq!(None, space.label);
        assert_eq!(SpaceType::Float, space.r#type);
        assert!(space.first_window.is_none() && space.last_window.is_none());
    }

    #[test]
    fn parses_window_ignoring_irrelevant_properties() {
        let window: Window = serde_json::from_str(
            r#"{
                "id":120,"pid":501,"app":"kitty","title":"~ \"quoted\"",
                "frame":{"x":-1910.0000,"y":10.5000,"w":950.0000,"h":1060.0000},
                "role":"AXWindow","subrole":"AXStandardWindow","display":2,"space":4,
                "level":0,"opacity":0.9300,"split-type":"vertical","stack-index":0,
                "can-move":true,"has-focus":true,"has-shadow":true,"is-visible":true,
                "is-minimized":false,"is-hidden":false,"is-floating":false,"is-sticky":false
            }"#,
        )
        .unwrap();

        assert_eq!(120, window.id.0);
        assert_eq!("~ \"quoted\"", window.title);
        assert_eq!(SpaceIndex(4), window.space_index);
        assert_eq!((-1910.0, 10.5), (window.frame.x, window.frame.y));
        assert_eq!((950.0, 1060.0), (window.frame.width, window.frame.height));
    }

    #[test]
    fn frames_that_only_touch_do_not_overlap() {
        let frame = |x, y| Frame {
            x,
            y,
            width: 10.0,
            height: 10.0,
        };

        for (offset, overlaps) in [
            (-10.0, false),
            (-9.0, true),
            (0.0, true),
            (9.0, true),
            (10.0, false),
        ] {
            assert_eq!(
                overlaps,
                frame(0.0, offset).overlaps_vertically(&frame(0.0, 0.0))
            );
            assert_eq!(
                overlaps,
                frame(offset, 0.0).overlaps_horizontally(&frame(0.0, 0.0))
            );
        }
    }

    #[test]
    fn frame_west_east() {
        assert!(Frame {
            x: -100.0,
            y: 0.0,
            width: 100.0,
            height: 100.0
        }
        .is_west_of(&Frame {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0
        }));

        assert!(Frame {
            x: 100.0,
            y: 0.0,
            width: 100.0,
            height: 100.0
        }
        .is_east_of(&Frame {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0
        }));
    }

    #[test]
    fn frame_north_south() {
        assert!(Frame {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0
        }
        .is_north_of(&Frame {
            x: 0.0,
            y: 150.0,
            width: 10.0,
            height: 10.0
        }));

        assert!(Frame {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0
        }
        .is_south_of(&Frame {
            x: 0.0,
            y: -10.0,
            width: 10.0,
            height: 10.0
        }));
    }
}
