//! Locate an existing Emacs configuration directory.
//!
//! The main entry point is [`find_dotemacs`], which searches common Emacs
//! configuration paths for the current platform and returns the single existing
//! match.
//!
//! # Example
//!
//! ```no_run
//! use emacsdir::find_dotemacs;
//!
//! let emacs_dir = find_dotemacs()?;
//! println!("{}", emacs_dir.display());
//! # Ok::<(), emacsdir::DotemacsError>(())
//! ```

#[cfg(feature = "doom")]
pub mod doom;

use std::env::{home_dir, var as env_var, VarError};
use std::path::PathBuf;

use thiserror::Error;

/// Errors returned while locating an Emacs configuration directory.
#[derive(Debug, Error)]
#[error("Error finding .emacs: {}")]
pub enum DotemacsError {
    /// No known Emacs configuration directory exists.
    #[error("No candidates found")]
    NoCandidatesFound,
    /// More than one known Emacs configuration directory exists.
    #[error("Too many possible paths: {:?}", _0)]
    TooManyCandidates(Vec<PathBuf>),
}

#[inline]
fn env_var_as_path(varname: &str) -> Result<PathBuf, VarError> {
    env_var(varname).map(PathBuf::from)
}

fn try_find_dotemacs() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = vec![];

    #[cfg(target_family = "unix")]
    {
        if let Some(home) = home_dir() {
            candidates.push(home.join(".emacs.d"));

            if home.join(".config").exists() {
                candidates.push(home.join(".config").join("emacs"));
            }
        }
        if let Ok(xdg_config_home) = env_var_as_path("XDG_CONFIG_HOME") {
            // let xdg_config_home = PathBuf::from(xdg_config_home);
            candidates.push(xdg_config_home.join("emacs"));
        }
    }

    #[cfg(target_family = "windows")]
    {
        if let Ok(appdata) = env_var_as_path("APPDATA") {
            let roaming = appdata.join("Roaming");
            candidates.push(roaming.join(".emacs.d"))
        }
    }

    candidates
        .into_iter()
        .filter(|path| path.exists())
        .collect()
}

/// Finds the current user's Emacs configuration directory.
///
/// Returns the only existing candidate path found for the current platform. If
/// no candidates exist, or if multiple candidates exist, an error is returned so
/// callers can handle the missing or ambiguous configuration explicitly.
pub fn find_dotemacs() -> Result<PathBuf, DotemacsError> {
    let mut candidates = try_find_dotemacs();

    match candidates.len() {
        0 => Err(DotemacsError::NoCandidatesFound),
        1 => Ok(candidates.pop().unwrap()),
        _ => Err(DotemacsError::TooManyCandidates(candidates)),
    }
}
