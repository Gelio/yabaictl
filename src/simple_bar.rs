use std::process::Command;

#[derive(Debug, thiserror::Error)]
pub enum SimpleBarUpdateError {
    #[error("Could not execute osascript to update simple-bar: {0}")]
    IOError(#[from] std::io::Error),

    #[error("osascript returned a non-zero status code\nStderr: {stderr}")]
    NonZeroStatusCode { stderr: String },
}

pub fn update() -> Result<(), SimpleBarUpdateError> {
    let output = Command::new("osascript").args([
        "-e",
        "tell application id \"tracesOf.Uebersicht\" to refresh widget id \"simple-bar-index-jsx\"",
    ]).output()?;

    if !output.status.success() {
        return Err(SimpleBarUpdateError::NonZeroStatusCode {
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }

    Ok(())
}
