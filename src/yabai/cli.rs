use std::{io, process::Command, string::FromUtf8Error};

use anyhow::Context;
use log::{debug, trace};
use thiserror::Error;

use super::{
    command::{QueryDisplays, QuerySpaces, QueryWindows, YabaiCommand},
    transport::{Display, Space, Window},
};

#[derive(Error, Debug)]
pub enum YabaiCommandExecError {
    #[error("could not invoke command")]
    Exec(#[from] io::Error),

    #[error("process terminated by a signal")]
    ProcessTerminatedBySignal,

    #[error(
        "process exited with a non-zero status code: {code}\nstdout: {stdout}\nstderr: {stderr}"
    )]
    ExitCode {
        code: i32,
        stdout: String,
        stderr: String,
    },

    #[error("command output is not valid UTF-8")]
    FromUTF8(#[from] FromUtf8Error),
}

pub fn execute_yabai_cmd<C: YabaiCommand>(
    yabai_cmd: &C,
) -> Result<C::Output, YabaiCommandExecError> {
    let args = yabai_cmd.to_args();
    debug!("Invoking yabai with args: {args:?}");
    let output = Command::new("yabai").args(args).output()?;

    if !output.status.success() {
        return Err(match output.status.code() {
            Some(code) => YabaiCommandExecError::ExitCode {
                code,
                stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            },
            None => YabaiCommandExecError::ProcessTerminatedBySignal,
        });
    }

    let stdout = String::from_utf8(output.stdout)?;
    trace!("yabai command stdout: {stdout}");

    Ok(yabai_cmd.parse_output(&stdout))
}

pub fn query_all_spaces() -> anyhow::Result<Vec<Space>> {
    execute_yabai_cmd(&QuerySpaces {
        only_current_display: false,
    })
    .context("Cannot query spaces")?
    .context("Cannot parse spaces")
}

pub fn query_spaces_on_current_display() -> anyhow::Result<Vec<Space>> {
    execute_yabai_cmd(&QuerySpaces {
        only_current_display: true,
    })
    .context("Cannot query spaces on the current display")?
    .context("Cannot parse spaces on the current display")
}

pub fn query_displays() -> anyhow::Result<Vec<Display>> {
    execute_yabai_cmd(&QueryDisplays)
        .context("Cannot query displays")?
        .context("Cannot parse displays")
}

pub fn query_windows() -> anyhow::Result<Vec<Window>> {
    execute_yabai_cmd(&QueryWindows)
        .context("Cannot query windows")?
        .context("Cannot parse windows")
}
