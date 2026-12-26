//! Stage beside the output so moves and restores stay on the same filesystem.

use super::{create_parent_directories, path_exists};
use crate::{CliError, CliResult};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use tempfile::{Builder, TempDir};

pub(super) struct Transaction<'a> {
    output: &'a Path,
    directory: TempDir,
    staging: PathBuf,
    backup: PathBuf,
    backed_up: Vec<PathBuf>,
    installed: Vec<PathBuf>,
}

impl<'a> Transaction<'a> {
    pub(super) fn new(output: &'a Path) -> CliResult<Self> {
        let parent = output.parent().expect("validated output has a parent");
        let directory = Builder::new()
            .prefix(".linguini-transaction-")
            .tempdir_in(parent)
            .map_err(|source| CliError::Io {
                path: parent.to_owned(),
                source,
            })?;
        let staging = directory.path().join("new");
        let backup = directory.path().join("backup");
        for path in [&staging, &backup] {
            fs::create_dir(path).map_err(|source| CliError::Io {
                path: path.clone(),
                source,
            })?;
        }
        Ok(Self {
            output,
            directory,
            staging,
            backup,
            backed_up: Vec::new(),
            installed: Vec::new(),
        })
    }

    pub(super) fn staging(&self) -> &Path {
        &self.staging
    }

    pub(super) fn commit(
        mut self,
        affected: impl IntoIterator<Item = PathBuf>,
        install: impl IntoIterator<Item = PathBuf>,
    ) -> CliResult<()> {
        if let Err(primary) = self.replace(affected, install) {
            return Err(self.rollback(primary));
        }

        // Output is committed. A cleanup warning must not turn a successful build
        // into a failure or contaminate JSON/SARIF on stdout.
        let path = self.directory.path().to_owned();
        if let Err(error) = self.directory.close() {
            let _ = writeln!(
                io::stderr(),
                "warning: generated files committed but could not remove `{}`: {error}",
                path.display()
            );
        }
        Ok(())
    }

    fn replace(
        &mut self,
        affected: impl IntoIterator<Item = PathBuf>,
        install: impl IntoIterator<Item = PathBuf>,
    ) -> CliResult<()> {
        for relative in affected {
            let current = self.output.join(&relative);
            if path_exists(&current)? {
                move_file(&current, &self.backup.join(&relative))?;
                self.backed_up.push(relative);
            }
        }
        for relative in install {
            move_file(&self.staging.join(&relative), &self.output.join(&relative))?;
            self.installed.push(relative);
        }
        Ok(())
    }

    fn rollback(self, primary: CliError) -> CliError {
        let mut failures = Vec::new();
        for relative in self.installed.iter().rev() {
            let path = self.output.join(relative);
            if let Err(error) = fs::remove_file(&path) {
                if error.kind() != io::ErrorKind::NotFound {
                    failures.push(format!("remove {}: {error}", path.display()));
                }
            }
        }
        for relative in self.backed_up.iter().rev() {
            if let Err(error) = move_file(&self.backup.join(relative), &self.output.join(relative))
            {
                failures.push(error.to_string());
            }
        }
        if failures.is_empty() {
            return primary;
        }
        // Never drop the last recoverable copy of an original file.
        let retained = self.directory.into_path();
        CliError::Diagnostics(format!(
            "{primary}\nrollback also failed:\n{}\nrecovery files retained in `{}`\n",
            failures.join("\n"),
            retained.display()
        ))
    }
}

fn move_file(from: &Path, to: &Path) -> CliResult<()> {
    create_parent_directories(to)?;
    fs::rename(from, to).map_err(|source| CliError::Io {
        path: to.to_owned(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::output::MANIFEST_NAME;

    #[test]
    fn backup_and_install_failures_restore_every_original() {
        let root = TempDir::new().unwrap();
        let output = root.path().join("out");
        fs::create_dir_all(output.join("nested")).unwrap();
        fs::write(output.join("a"), "original").unwrap();
        fs::write(output.join("nested/b"), "second").unwrap();
        fs::write(output.join(MANIFEST_NAME), "old manifest").unwrap();
        for fail_backup in [true, false] {
            let transaction = Transaction::new(&output).unwrap();
            let temporary = transaction.directory.path().to_owned();
            if fail_backup {
                // Parent creation for the second backup fails after moving the first.
                fs::write(transaction.backup.join("nested"), "block").unwrap();
            }
            fs::write(transaction.staging().join("a"), "new").unwrap();
            fs::write(transaction.staging().join("added"), "added").unwrap();
            // The final manifest is missing from staging.
            let error = transaction
                .commit(
                    ["a", "nested/b", MANIFEST_NAME].map(PathBuf::from),
                    ["a", "added", MANIFEST_NAME].map(PathBuf::from),
                )
                .unwrap_err();
            assert!(error
                .to_string()
                .contains(if fail_backup { "nested" } else { MANIFEST_NAME }));
            assert_eq!(fs::read(output.join("a")).unwrap(), b"original");
            assert_eq!(fs::read(output.join("nested/b")).unwrap(), b"second");
            assert_eq!(
                fs::read(output.join(MANIFEST_NAME)).unwrap(),
                b"old manifest"
            );
            assert!(!output.join("added").exists());
            assert!(!temporary.exists());
        }
    }

    #[test]
    fn failed_restore_retains_backup_and_reports_recovery_location() {
        let root = TempDir::new().unwrap();
        let output = root.path().join("out");
        fs::create_dir(&output).unwrap();
        fs::write(output.join("a"), "original").unwrap();
        fs::write(output.join("b"), "second").unwrap();
        let mut transaction = Transaction::new(&output).unwrap();
        let recovery = transaction.directory.path().to_owned();
        transaction
            .replace(["a", "b"].map(PathBuf::from), [])
            .unwrap();
        fs::create_dir(output.join("b")).unwrap();
        let error = transaction
            .rollback(CliError::Diagnostics("install failed".into()))
            .to_string();
        assert!(error.contains("install failed") && error.contains("rollback also failed"));
        assert!(error.contains(&recovery.display().to_string()));
        assert_eq!(fs::read(recovery.join("backup/b")).unwrap(), b"second");
        assert!(output.join("b").is_dir());
        assert_eq!(fs::read(output.join("a")).unwrap(), b"original");
    }
}
