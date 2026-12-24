use std::{io, process::Command, string::FromUtf8Error};

use log::{debug, trace};
use thiserror::Error;

use super::command::YabaiCommand;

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
