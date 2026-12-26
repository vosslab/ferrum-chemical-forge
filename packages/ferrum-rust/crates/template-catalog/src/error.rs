use std::io;
use thiserror::Error;
/// Reason a directory or candidate failed catalog admission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TemplateCatalogRefusalCategoryV1 {
    /// The configured directory path was flagged as a symbolic link.
    DirectorySymlink,
    /// The configured path did not identify a directory.
    DirectoryNotDirectory,
    /// The candidate basename could not be decoded as UTF-8.
    FilenameNonUtf8,
    /// The candidate path referred to a symbolic link.
    CandidateSymlink,
    /// The opened candidate was not a regular file.
    CandidateNotRegular,
    /// The candidate could not be opened relative to the directory.
    CandidateOpenFailed,
    /// Reading from the opened candidate failed.
    CandidateReadFailed,
    /// The candidate exceeded the per-file byte limit.
    FileTooLarge,
    /// A count, byte, or allocation limit refused a candidate or aggregated refusals.
    CatalogLimitExceeded,
    /// The candidate's content could not be decoded as UTF-8.
    Utf8Invalid,
    /// The document template profile refused the decoded input.
    DocumentAdmission,
    /// An admitted entry already had the same content digest.
    DuplicateContent,
}
/// Suggested action for a recorded catalog refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TemplateCatalogRecoveryV1 {
    /// Take a fresh snapshot of the configured sources.
    Refresh,
    /// Correct the configured template directory before refreshing.
    FixDirectory,
    /// Correct or remove the affected candidate before refreshing.
    FixFile,
}
/// An admission refusal with bounded source and recovery facts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemplateCatalogRefusalV1 {
    category: TemplateCatalogRefusalCategoryV1,
    basename: Option<String>,
    recovery: TemplateCatalogRecoveryV1,
    occurrences: u64,
}
impl TemplateCatalogRefusalV1 {
    pub(crate) fn new(
        category: TemplateCatalogRefusalCategoryV1,
        basename: Option<String>,
    ) -> Self {
        let recovery = match category {
            TemplateCatalogRefusalCategoryV1::DuplicateContent => {
                TemplateCatalogRecoveryV1::Refresh
            }
            TemplateCatalogRefusalCategoryV1::DirectorySymlink
            | TemplateCatalogRefusalCategoryV1::DirectoryNotDirectory => {
                TemplateCatalogRecoveryV1::FixDirectory
            }
            _ => TemplateCatalogRecoveryV1::FixFile,
        };
        Self {
            category,
            basename,
            recovery,
            occurrences: 1,
        }
    }
    pub(crate) fn aggregate_limit_exceeded(occurrences: u64) -> Self {
        Self {
            category: TemplateCatalogRefusalCategoryV1::CatalogLimitExceeded,
            basename: None,
            recovery: TemplateCatalogRecoveryV1::FixFile,
            occurrences,
        }
    }
    /// Return the directory, file, or admission reason for this refusal.
    #[must_use]
    pub const fn category(&self) -> TemplateCatalogRefusalCategoryV1 {
        self.category
    }
    /// Return the candidate basename when it could be retained as UTF-8.
    #[must_use]
    pub fn basename(&self) -> Option<&str> {
        self.basename.as_deref()
    }
    /// Return the action appropriate to this refusal category.
    #[must_use]
    pub const fn recovery(&self) -> TemplateCatalogRecoveryV1 {
        self.recovery
    }
    /// Return the number of refusal events represented by this record.
    #[must_use]
    pub const fn occurrences(&self) -> u64 {
        self.occurrences
    }
}
/// Failure that prevents construction of a catalog snapshot.
#[derive(Debug, Error)]
pub enum TemplateCatalogErrorV1 {
    /// The configured directory could not be opened for scanning.
    #[error("template catalog directory could not be opened")]
    DirectoryOpen(#[source] io::Error),
    /// The scan could not reserve storage within its resource contract.
    #[error("template catalog allocation failed")]
    Allocation,
}
