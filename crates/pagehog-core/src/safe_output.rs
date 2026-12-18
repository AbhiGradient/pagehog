use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use tempfile::{Builder, NamedTempFile};

use crate::engine::{EngineRegistry, InspectOptions};
use crate::error::{AppError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverwritePolicy {
    Refuse,
    ReplaceExisting,
}

pub struct SafeOutput {
    temp: NamedTempFile,
    destination: PathBuf,
    policy: OverwritePolicy,
}

impl SafeOutput {
    pub fn begin(sources: &[&Path], destination: &Path, policy: OverwritePolicy) -> Result<Self> {
        let parent = destination
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        if !parent.is_dir() {
            return Err(AppError::InvalidInput(
                "the destination folder does not exist".into(),
            ));
        }
        if destination.file_name().is_none() {
            return Err(AppError::InvalidInput(
                "the destination has no file name".into(),
            ));
        }
        if destination.is_dir() {
            return Err(AppError::InvalidInput(
                "the destination is a folder, not a file".into(),
            ));
        }
        if destination.exists() {
            for source in sources {
                if same_file::is_same_file(source, destination).unwrap_or(false) {
                    return Err(AppError::SourceOverwriteRefused(destination.to_path_buf()));
                }
            }
            if policy == OverwritePolicy::Refuse {
                return Err(AppError::OutputExists(destination.to_path_buf()));
            }
        }
        let temp = Builder::new()
            .prefix(".pagehog-")
            .suffix(".tmp")
            .tempfile_in(&parent)?;
        Ok(Self {
            temp,
            destination: destination.to_path_buf(),
            policy,
        })
    }

    pub fn file_mut(&mut self) -> &mut File {
        self.temp.as_file_mut()
    }

    pub fn temp_path(&self) -> &Path {
        self.temp.path()
    }

    pub fn commit(mut self, verify: impl FnOnce(&Path) -> Result<()>) -> Result<PathBuf> {
        let file = self.temp.as_file_mut();
        file.flush()?;
        file.sync_all()?;
        verify(self.temp.path())?;
        match self.policy {
            OverwritePolicy::Refuse => {
                self.temp
                    .persist_noclobber(&self.destination)
                    .map_err(|error| {
                        if error.error.kind() == std::io::ErrorKind::AlreadyExists {
                            AppError::OutputExists(self.destination.clone())
                        } else {
                            AppError::Io(error.error)
                        }
                    })?
            }
            OverwritePolicy::ReplaceExisting => self
                .temp
                .persist(&self.destination)
                .map_err(|error| AppError::Io(error.error))?,
        };
        Ok(self.destination)
    }
}

pub fn pdf_verifier<'a>(
    registry: &'a EngineRegistry,
    expected_pages: Option<usize>,
) -> impl FnOnce(&Path) -> Result<()> + 'a {
    move |path| {
        let results = registry.inspect_everywhere(path, &InspectOptions::default());
        if results.is_empty() {
            return Err(AppError::VerificationFailed(
                "no engine is available to verify the output".into(),
            ));
        }
        let mut counts = Vec::new();
        for (id, result) in results {
            let info =
                result.map_err(|error| AppError::VerificationFailed(format!("{id}: {error}")))?;
            if info.page_count == 0 {
                return Err(AppError::VerificationFailed(format!(
                    "{id}: the output has no pages"
                )));
            }
            counts.push((id, info.page_count));
        }
        if let Some((first_id, first_count)) = counts.first().copied() {
            if let Some((other_id, other_count)) = counts
                .iter()
                .copied()
                .find(|(_, count)| *count != first_count)
            {
                return Err(AppError::VerificationFailed(format!(
                    "{first_id} counts {first_count} pages but {other_id} counts {other_count}"
                )));
            }
            if let Some(expected) = expected_pages
                && first_count != expected
            {
                return Err(AppError::VerificationFailed(format!(
                    "expected {expected} pages, found {first_count}"
                )));
            }
        }
        Ok(())
    }
}

pub fn write_verified_pdf(
    registry: &EngineRegistry,
    sources: &[&Path],
    destination: &Path,
    policy: OverwritePolicy,
    expected_pages: Option<usize>,
    write: impl FnOnce(&mut File) -> Result<()>,
) -> Result<PathBuf> {
    let mut output = SafeOutput::begin(sources, destination, policy)?;
    write(output.file_mut())?;
    output.commit(pdf_verifier(registry, expected_pages))
}
