# emacsdir

`emacsdir` is a small Rust library for locating an existing Emacs configuration
directory on the current system.

## Usage

Add the crate to your project, then call `find_dotemacs`:

```rust,no_run
use emacsdir::find_dotemacs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let emacs_dir = find_dotemacs()?;
    println!("{}", emacs_dir.display());
    Ok(())
}
```

`find_dotemacs` returns the single matching Emacs configuration directory. If no
candidate exists, or if more than one candidate exists, it returns an error so
callers can decide how to handle the ambiguity.

## Search locations

On Unix-like systems, the library checks:

- `~/.emacs.d`
- `~/.config/emacs`, when `~/.config` exists
- `$XDG_CONFIG_HOME/emacs`, when `XDG_CONFIG_HOME` is set

On Windows, the library checks:

- `%APPDATA%/Roaming/.emacs.d`, when `APPDATA` is set

Only paths that already exist are considered matches.

## Errors

`find_dotemacs` returns `DotemacsError`:

- `NoCandidatesFound` when no known Emacs configuration directory exists
- `TooManyCandidates` when multiple matching directories exist

