use crate::{Bindings, Document};
use std::fmt;
use std::path::{Path, PathBuf};

/// Errors preserve I/O details; invalid candidates never replace the active document.
#[derive(Debug)]
pub enum ReloadError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Invalid {
        path: PathBuf,
        message: String,
    },
}

impl fmt::Display for ReloadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(formatter, "cannot read {}: {source}", path.display())
            }
            Self::Invalid { path, message } => {
                write!(formatter, "invalid UI {}: {message}", path.display())
            }
        }
    }
}

impl std::error::Error for ReloadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Invalid { .. } => None,
        }
    }
}

/// Result of a successful poll. Content changes, including whitespace, trigger Reloaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReloadStatus {
    Unchanged,
    Reloaded,
}

/// Transactional, host-polled UI file. No threads, timers or filesystem watcher are started.
///
/// Each poll reads UTF-8 content rather than relying on modification timestamps.
/// Changed content is parsed, action-checked and binding-checked before replacement.
/// Unchanged content still checks current host capabilities and bindings. Errors are
/// returned on every failing poll; correcting the file or host state allows recovery.
/// The host owns bindings and decides the polling interval. Reads are synchronous;
/// use an appropriate host task for large files rather than blocking a UI frame.
///
/// ```no_run
/// use luma_native::{Bindings, ReloadFile, ReloadStatus};
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let bindings = Bindings::default(); // supply any bindings referenced by your UI
/// let mut ui = ReloadFile::open("ui.json", ["save"], &bindings)?;
/// // Call from the host's timer/task, with its current state and allowed actions.
/// match ui.poll(["save"], &bindings)? {
///     ReloadStatus::Reloaded => println!("{}", ui.document().inspect()),
///     ReloadStatus::Unchanged => {}
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct ReloadFile {
    path: PathBuf,
    source: String,
    document: Document,
}

impl ReloadFile {
    /// Load the first valid document. A failed initial load returns no active file.
    /// Relative paths are resolved at open time so later process cwd changes cannot retarget it.
    pub fn open<'a>(
        path: impl AsRef<Path>,
        actions: impl IntoIterator<Item = &'a str>,
        bindings: &Bindings,
    ) -> Result<Self, ReloadError> {
        let path = path.as_ref();
        let path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .map_err(|source| ReloadError::Io {
                    path: path.to_path_buf(),
                    source,
                })?
                .join(path)
        };
        let source = Self::read(&path)?;
        let document = Document::parse(&source).map_err(|message| ReloadError::Invalid {
            path: path.clone(),
            message,
        })?;
        Self::validate(&path, &document, actions, bindings)?;
        Ok(Self {
            path,
            source,
            document,
        })
    }

    pub fn document(&self) -> &Document {
        &self.document
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Preview a validated edit in memory without writing the file.
    /// Unchanged polls preserve the edit; changed valid disk content replaces it.
    /// This is a developer operation, not an input/render hot path.
    pub fn replace_node<'a>(
        &mut self,
        id: &str,
        replacement: crate::Node,
        actions: impl IntoIterator<Item = &'a str>,
        bindings: &Bindings,
    ) -> Result<(), ReloadError> {
        self.document
            .replace_node(id, replacement, actions, bindings)
            .map_err(|message| ReloadError::Invalid {
                path: self.path.clone(),
                message,
            })
    }

    /// Explicitly discard preview edits and validate the latest disk document.
    /// Failure preserves the current preview, just like poll.
    pub fn reset_preview<'a>(
        &mut self,
        actions: impl IntoIterator<Item = &'a str>,
        bindings: &Bindings,
    ) -> Result<(), ReloadError> {
        let source = Self::read(&self.path)?;
        let document = Document::parse(&source).map_err(|message| ReloadError::Invalid {
            path: self.path.clone(),
            message,
        })?;
        Self::validate(&self.path, &document, actions, bindings)?;
        self.document = document;
        self.source = source;
        Ok(())
    }

    /// Validate and atomically replace the document only after every check succeeds.
    /// A rejected candidate is not remembered as accepted, so retries can recover
    /// even when only host actions/bindings change and the file does not.
    pub fn poll<'a>(
        &mut self,
        actions: impl IntoIterator<Item = &'a str>,
        bindings: &Bindings,
    ) -> Result<ReloadStatus, ReloadError> {
        let source = Self::read(&self.path)?;
        if source == self.source {
            Self::validate(&self.path, &self.document, actions, bindings)?;
            return Ok(ReloadStatus::Unchanged);
        }
        let document = Document::parse(&source).map_err(|message| ReloadError::Invalid {
            path: self.path.clone(),
            message,
        })?;
        Self::validate(&self.path, &document, actions, bindings)?;
        self.document = document;
        self.source = source;
        Ok(ReloadStatus::Reloaded)
    }

    fn read(path: &Path) -> Result<String, ReloadError> {
        std::fs::read_to_string(path).map_err(|source| ReloadError::Io {
            path: path.to_path_buf(),
            source,
        })
    }

    fn validate<'a>(
        path: &Path,
        document: &Document,
        actions: impl IntoIterator<Item = &'a str>,
        bindings: &Bindings,
    ) -> Result<(), ReloadError> {
        document
            .validate_actions(actions)
            .and_then(|()| document.validate_bindings(bindings))
            .map_err(|message| ReloadError::Invalid {
                path: path.to_path_buf(),
                message,
            })
    }
}
