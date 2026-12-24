//! Runs the real `yabaictl` binary against fake `yabai` and `osascript`
//! executables (see `tests/fake-bin`).
//!
//! A [`Scenario`] lists the yabai calls that are expected, in order, together with
//! their responses. Running it fails if the calls differ in any way.

use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU32, Ordering},
};

use serde_json::{json, Value};

pub const QUERY_SPACES: &str = "-m query --spaces";
pub const QUERY_CURRENT_DISPLAY_SPACES: &str = "-m query --spaces --display";
pub const QUERY_DISPLAYS: &str = "-m query --displays";
pub const QUERY_WINDOWS: &str = "-m query --windows";

struct Step {
    args: Vec<String>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    code: i32,
}

pub struct Scenario {
    command: Vec<String>,
    steps: Vec<Step>,
    osascript_error: Option<&'static str>,
}

/// The result of running a scenario whose yabai calls were as expected.
pub struct Outcome {
    pub success: bool,
    pub stderr: String,
    /// Arguments of all `osascript` calls, one per line.
    pub osascript_calls: Option<String>,
}

impl Scenario {
    /// `command` is the `yabaictl` command line, split on spaces.
    pub fn new(command: &str) -> Self {
        Self {
            command: split(command),
            steps: Vec::new(),
            osascript_error: None,
        }
    }

    /// Adds a single `yabaictl` argument that may contain spaces.
    pub fn arg(mut self, arg: &str) -> Self {
        self.command.push(arg.to_owned());
        self
    }

    fn step(mut self, args: Vec<String>, stdout: String, stderr: &[u8], code: i32) -> Self {
        self.steps.push(Step {
            args,
            stdout: stdout.into_bytes(),
            stderr: stderr.to_vec(),
            code,
        });
        self
    }

    /// Expects a query, answered with the JSON `response`.
    pub fn query(self, args: &str, response: &[Value]) -> Self {
        let response = serde_json::to_string(response).unwrap();
        self.step(split(args), response, b"", 0)
    }

    pub fn query_space(self, index: u32, response: &Value) -> Self {
        let args = split(&format!("-m query --spaces --space {index}"));
        self.step(args, response.to_string(), b"", 0)
    }

    /// Expects a command that succeeds.
    pub fn yabai(self, args: &str) -> Self {
        self.step(split(args), String::new(), b"", 0)
    }

    /// Expects `yabai -m space <index> --label <label>`.
    pub fn yabai_label(self, index: u32, label: &str) -> Self {
        let mut args = split(&format!("-m space {index} --label"));
        args.push(label.to_owned());
        self.step(args, String::new(), b"", 0)
    }

    /// Expects `yabai -m window --space <label>`.
    pub fn yabai_window_to_space(self, label: &str) -> Self {
        let mut args = split("-m window --space");
        args.push(label.to_owned());
        self.step(args, String::new(), b"", 0)
    }

    /// Expects `yabai -m space <source> --move <target>`.
    pub fn yabai_move_space(self, source: &str, target: &str) -> Self {
        let args = ["-m", "space", source, "--move", target];
        let args = args.map(str::to_owned).to_vec();
        self.step(args, String::new(), b"", 0)
    }

    /// Expects a command that fails with `stderr`.
    pub fn yabai_fails(self, args: &str, stderr: impl AsRef<[u8]>) -> Self {
        self.step(split(args), String::new(), stderr.as_ref(), 1)
    }

    /// Expects the query that starts a reorder. `spaces` are already in order.
    pub fn reorder_noop(self, spaces: &[Value]) -> Self {
        self.query(QUERY_SPACES, spaces)
    }

    pub fn osascript_fails(mut self, stderr: &'static str) -> Self {
        self.osascript_error = Some(stderr);
        self
    }

    #[track_caller]
    pub fn run(self) -> Outcome {
        let dir = new_dir();
        for (n, step) in self.steps.iter().enumerate() {
            fs::write(dir.join(format!("step.{n}.out")), &step.stdout).unwrap();
            fs::write(dir.join(format!("step.{n}.err")), &step.stderr).unwrap();
            fs::write(dir.join(format!("step.{n}.code")), step.code.to_string()).unwrap();
        }
        if let Some(stderr) = self.osascript_error {
            fs::write(dir.join("osascript.err"), stderr).unwrap();
        }

        let fake_bin = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-bin");
        let output = Command::new(env!("CARGO_BIN_EXE_yabaictl"))
            .args(&self.command)
            .env("PATH", format!("{fake_bin}:/usr/bin:/bin"))
            .env("FAKE_DIR", &dir)
            .env_remove("RUST_LOG")
            .env_remove("RUST_BACKTRACE")
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();

        let actual_calls: Vec<Vec<String>> = (0..)
            .map_while(|n| fs::read_to_string(dir.join(format!("call.{n}"))).ok())
            .map(|call| call.lines().map(str::to_owned).collect())
            .collect();
        let expected_calls: Vec<_> = self.steps.into_iter().map(|step| step.args).collect();
        assert_eq!(expected_calls, actual_calls, "yabaictl stderr:\n{stderr}");

        let osascript_calls = fs::read_to_string(dir.join("osascript")).ok();
        fs::remove_dir_all(&dir).unwrap();

        Outcome {
            success: output.status.success(),
            stderr,
            osascript_calls,
        }
    }

    /// Runs the scenario and expects `yabaictl` to succeed and refresh simple-bar.
    #[track_caller]
    pub fn succeeds(self) -> Outcome {
        let outcome = self.run();
        assert!(outcome.success, "yabaictl failed:\n{}", outcome.stderr);
        assert!(outcome.osascript_calls.is_some());
        outcome
    }

    /// Runs the scenario and expects `yabaictl` to fail, mentioning `message`.
    #[track_caller]
    pub fn fails_with(self, message: &str) -> Outcome {
        let outcome = self.run();
        assert!(!outcome.success, "yabaictl unexpectedly succeeded");
        assert!(
            outcome.stderr.contains(message),
            "{message:?} not found in stderr:\n{}",
            outcome.stderr
        );
        outcome
    }
}

fn split(args: &str) -> Vec<String> {
    args.split(' ').map(str::to_owned).collect()
}

fn new_dir() -> PathBuf {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = format!("scenario-{}-{id}", std::process::id());
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    // A previous run that failed with the same PID could have left it behind.
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A BSP space without windows, in the background.
pub fn space(index: u32, display: u32, label: &str) -> Value {
    json!({
        "id": index + 100,
        "uuid": format!("space-{index}"),
        "index": index,
        "label": label,
        "type": "bsp",
        "display": display,
        "windows": [],
        "first-window": 0,
        "last-window": 0,
        "has-focus": false,
        "is-visible": false,
        "is-native-fullscreen": false,
    })
}

/// A window with the given `[x, y, width, height]` frame, visible but not focused.
pub fn window(id: u32, display: u32, space: u32, [x, y, w, h]: [i32; 4]) -> Value {
    json!({
        "id": id,
        "pid": 1,
        "app": "App",
        "title": format!("Window {id}"),
        "frame": { "x": x, "y": y, "w": w, "h": h },
        "display": display,
        "space": space,
        "has-focus": false,
        "is-visible": true,
        "is-hidden": false,
        "is-floating": false,
        "is-sticky": false,
    })
}

/// A 1000x1000 display. Displays are arranged from west to east by their index.
pub fn display(index: u32, spaces: &[u32]) -> Value {
    json!({
        "id": index,
        "uuid": format!("display-{index}"),
        "index": index,
        "frame": { "x": (index - 1) * 1000, "y": 0, "w": 1000, "h": 1000 },
        "spaces": spaces,
    })
}

pub trait ValueExt {
    fn with(self, key: &str, value: impl Into<Value>) -> Value;
    fn focused(self) -> Value;
}

impl ValueExt for Value {
    fn with(mut self, key: &str, value: impl Into<Value>) -> Value {
        self[key] = value.into();
        self
    }

    fn focused(self) -> Value {
        self.with("has-focus", true).with("is-visible", true)
    }
}
