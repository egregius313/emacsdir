//! Locate an existing Doom Emacs configuration directory.
//!
//! The main entry point is [`find_doomdir`], which searches common Doom Emacs
//! configuration paths for the current platform and returns the single existing
//! match.
//!
//! # Example
//!
//! ```no_run
//! use emacsdir::doom::find_doomdir;
//!
//! let doom_dir = find_doomdir()?;
//! println!("{}", doom_dir.display());
//! # Ok::<(), emacsdir::doom::DoomdirError>(())
//! ```

use std::env::{VarError, home_dir, var as env_var};
use std::path::PathBuf;

use thiserror::Error;

/// Errors returned while locating a Doom Emacs configuration directory.
#[derive(Debug, Error)]
#[error("Error finding Doom Emacs directory: {}")]
pub enum DoomdirError {
    /// No known Doom Emacs configuration directory exists.
    #[error("No candidates found")]
    NoCandidatesFound,
    /// More than one known Doom Emacs configuration directory exists.
    #[error("Too many possible paths: {:?}", _0)]
    TooManyCandidates(Vec<PathBuf>),
}

#[inline]
fn env_var_as_path(varname: &str) -> Result<PathBuf, VarError> {
    env_var(varname).map(PathBuf::from)
}

fn try_find_doomdir() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = vec![];

    if let Some(home) = home_dir() {
        candidates.push(home.join(".doom.d"));

        #[cfg(target_family = "unix")]
        {
            if home.join(".config").exists() {
                candidates.push(home.join(".config").join("doom"));
            }
        }
    }

    #[cfg(target_family = "unix")]
    {
        if let Ok(xdg_config_home) = env_var_as_path("XDG_CONFIG_HOME") {
            candidates.push(xdg_config_home.join("doom"));
        }
    }

    candidates.retain(|path| path.exists());
    candidates.sort();
    candidates.dedup();
    candidates
}

/// Finds the current user's Doom Emacs configuration directory.
///
/// Returns the only existing candidate path found for the current platform. If
/// no candidates exist, or if multiple candidates exist, an error is returned so
/// callers can handle the missing or ambiguous configuration explicitly.
pub fn find_doomdir() -> Result<PathBuf, DoomdirError> {
    let mut candidates = try_find_doomdir();

    match candidates.len() {
        0 => Err(DoomdirError::NoCandidatesFound),
        1 => Ok(candidates.pop().unwrap()),
        _ => Err(DoomdirError::TooManyCandidates(candidates)),
    }
}
