//! # Module
//!
//! A `module` holds the final compiled state for a single csv++ source file
//!
// TODO:
// * we need more unit tests around the various eval phases
//      - fills
//      - row vs cell variable definitions
// * make sure there is only one infinite fill in the docs (ones can follow it, but they have to
//      be finite and subtract from it
use crate::ast::Variables;
use crate::parser::code_section_parser::CodeSectionParser;
use crate::{ArcSourceCode, Error, ModulePath, Result, Scope, SourceCode, Spreadsheet};
use log::{debug, error, info, warn};
use rayon::prelude::*;
use std::{fs, path};

mod display;

const OBJECT_CODE_HEADER: &[u8] = b"csvpo-postcard-v4\0";

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct Module {
    pub compiler_version: String,
    pub module_path: ModulePath,
    pub scope: Scope,
    pub spreadsheet: Spreadsheet,
    pub required_modules: Vec<ModulePath>,
    pub(crate) source_code: ArcSourceCode,
    pub(crate) delimiter: char,
    pub(crate) is_dirty: bool,
}

impl Module {
    pub(crate) fn eval_fills(self) -> Result<Self> {
        Ok(Self {
            spreadsheet: self
                .spreadsheet
                .eval_fills()
                .map_err(|e| self.source_code.eval_error(e, None))?,
            ..self
        })
    }

    pub(crate) fn eval_spreadsheet(
        self,
        external_vars: Variables,
        offset: (usize, usize),
    ) -> Result<Self> {
        let spreadsheet = self.spreadsheet;
        let scope = self
            .scope
            .merge_variables(spreadsheet.variables(offset))
            .merge_variables(external_vars);

        let rows = spreadsheet
            .rows
            .into_par_iter()
            .enumerate()
            .map(|(row_index, row)| {
                row.eval(&self.source_code, &scope, (row_index + offset.1).into())
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(Self {
            scope,
            spreadsheet: Spreadsheet {
                rows,
                ..spreadsheet
            },
            ..self
        })
    }

    fn load_from_object_code_from_filename(
        source_filename: path::PathBuf,
        delimiter: char,
    ) -> Option<Self> {
        let filename = source_filename.with_extension("csvpo");

        if !filename.exists() {
            return None;
        }

        let obj_file = match fs::read(&filename) {
            Ok(bytes) => bytes,
            Err(e) => {
                warn!("Cannot read cache {}: {e}", filename.display());
                return None;
            }
        };

        let Some(encoded) = obj_file.strip_prefix(OBJECT_CODE_HEADER) else {
            warn!(
                "Object code from {} was written with an old format.",
                filename.display()
            );
            return None;
        };

        let Ok(mut loaded_module) = postcard::from_bytes::<Self>(encoded) else {
            // if we fail to load the old object file just warn about it and move on.  for whatever
            // reason (written by an old version) it's not compatible with our current version
            warn!(
                "Error loading object code from {}.  Was it written with an old version of csv++?",
                filename.display()
            );
            return None;
        };

        if loaded_module.delimiter != delimiter {
            return None;
        }

        // The cached path may be relative to another working directory.
        // Use the current lookup path for freshness checks and subsequent writes.
        loaded_module.source_code.get_mut()?.filename = source_filename;
        Some(loaded_module)
    }

    pub(crate) fn load_from_source_from_filename(
        module_path: ModulePath,
        filename: path::PathBuf,
        delimiter: char,
    ) -> Result<Self> {
        info!("Loading {module_path} from source: {}", filename.display());

        Self::parse(module_path, SourceCode::try_from(filename)?, delimiter)
    }

    pub(crate) fn parse(
        module_path: ModulePath,
        source: SourceCode,
        delimiter: char,
    ) -> Result<Self> {
        let source_code = ArcSourceCode::new(source);

        let mut errors = crate::parser::Diagnostics::default();
        let (scope, required_modules, styles) =
            if let Some(scope_source) = &source_code.code_section {
                CodeSectionParser::parse(scope_source, source_code.clone(), &mut errors)?
            } else {
                (
                    Scope::default(),
                    Vec::default(),
                    crate::parser::style::Styles::new(),
                )
            };

        let result = Spreadsheet::parse(&source_code, delimiter, &styles, &mut errors);
        let spreadsheet = errors.finish(result)?;

        Ok(Module {
            compiler_version: env!("CARGO_PKG_VERSION").to_string(),
            is_dirty: false,
            module_path,
            required_modules,
            scope,
            source_code,
            delimiter,
            spreadsheet,
        })
    }

    pub(crate) fn load_from_cache_from_filename(
        module_path: ModulePath,
        filename: path::PathBuf,
        delimiter: char,
    ) -> Result<Self> {
        if let Some(mut loaded_module) =
            Self::load_from_object_code_from_filename(filename.clone(), delimiter)
        {
            loaded_module.check_if_is_dirty()?;

            // if we have a clean cache read we can just return that, otherwise we'll need to
            // reload below
            if !loaded_module.is_dirty {
                loaded_module.module_path = module_path;
                return Ok(loaded_module);
            }
        }

        // Cache only parsed source. Import scopes and command-line values belong
        // to this invocation and must never be baked into another module's cache.
        let module = Self::load_from_source_from_filename(module_path, filename, delimiter)?;
        module.write_object_file()?;
        Ok(module)
    }

    pub(crate) fn write_object_file(&self) -> Result<()> {
        let object_code_filename = self.source_code.object_code_filename();

        debug!("Serializing {}", self.module_path);
        let mut encoded = OBJECT_CODE_HEADER.to_vec();
        encoded.extend(
            postcard::to_allocvec(&self).map_err(|e| Error::SourceCodeError {
                filename: object_code_filename.clone(),
                message: format!("Error serializing object code: {e}"),
            })?,
        );

        info!("Writing object file to {}", object_code_filename.display());

        fs::write(&object_code_filename, encoded).map_err(|e| {
            error!("IO error: {e:?}");
            Error::SourceCodeError {
                filename: object_code_filename,
                message: format!("Error opening object code for writing: {e}"),
            }
        })?;

        Ok(())
    }

    /// In the case that `self` was deserialized from an object file (`.csvpo`), we need to see if
    /// the original source code could possibly have any updates that we don't have.  In other
    /// words does the source code have changes since this was compiled?
    ///
    /// # Errors
    ///
    /// * `Error::SourceCodeError` - if unable to stat the source code file
    /// * `Error::SourceCodeError` - if unable to stat the cached object code file
    pub fn check_if_is_dirty(&mut self) -> Result<()> {
        let object_code_filename = self.source_code.object_code_filename();

        let obj_file_modified = fs::metadata(&object_code_filename)
            .and_then(|s| s.modified())
            .map_err(|e| Error::SourceCodeError {
                filename: object_code_filename,
                message: format!("Unable to stat object code: {e}"),
            })?;

        let source_file_modified = fs::metadata(&self.source_code.filename)
            .and_then(|s| s.modified())
            .map_err(|e| Error::SourceCodeError {
                filename: self.source_code.filename.clone(),
                message: format!("Unable to stat source code: {e}"),
            })?;

        // Coarse timestamps can hide a same-length source edit. When the
        // timestamps tie, compare with the source already stored in the cache.
        self.is_dirty = source_file_modified > obj_file_modified
            || (source_file_modified == obj_file_modified
                && fs::read(&self.source_code.filename).map_err(|e| Error::SourceCodeError {
                    filename: self.source_code.filename.clone(),
                    message: format!("Unable to verify source: {e}"),
                })? != self.source_code.original.as_bytes());
        if !self.is_dirty {
            let current = semver::Version::parse(env!("CARGO_PKG_VERSION"))
                .map_err(|e| Error::InitError(format!("Invalid compiler version: {e}")))?;
            self.is_dirty = semver::Version::parse(&self.compiler_version)
                .map_or(true, |cached| cached != current);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;
    use crate::{ArcSourceCode, SourceCode};
    use std::fs::{self, File, FileTimes};
    use std::time::{Duration, SystemTime};

    fn set_mtime(p: &path::Path, t: SystemTime) {
        File::options()
            .write(true)
            .open(p)
            .unwrap()
            .set_times(FileTimes::new().set_modified(t))
            .unwrap();
    }

    fn module_for_tsc(tsc: &TestSourceCode) -> Module {
        Module {
            compiler_version: env!("CARGO_PKG_VERSION").to_string(),
            source_code: ArcSourceCode::new(SourceCode::from(tsc)),
            ..build_module()
        }
    }

    #[test]
    fn check_if_is_dirty_missing_object_code() {
        let tsc = TestSourceCode::new("csv", "");
        let mut m = module_for_tsc(&tsc);
        assert!(m.check_if_is_dirty().is_err());
    }

    #[test]
    fn check_if_is_dirty_source_newer_than_object_code() {
        let tsc = TestSourceCode::new("csv", "");
        let obj = tsc.input_file.with_extension("csvpo");
        fs::write(&obj, b"").unwrap();

        let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let new = SystemTime::UNIX_EPOCH + Duration::from_secs(2_000_000);
        set_mtime(&obj, old);
        set_mtime(&tsc.input_file, new);

        let mut m = module_for_tsc(&tsc);
        m.check_if_is_dirty().unwrap();

        assert!(m.is_dirty);
    }

    #[test]
    fn check_if_is_dirty_object_newer_same_compiler_version() {
        let tsc = TestSourceCode::new("csv", "");
        let obj = tsc.input_file.with_extension("csvpo");
        fs::write(&obj, b"").unwrap();

        let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let new = SystemTime::UNIX_EPOCH + Duration::from_secs(2_000_000);
        set_mtime(&tsc.input_file, old);
        set_mtime(&obj, new);

        let mut m = module_for_tsc(&tsc);
        m.check_if_is_dirty().unwrap();

        assert!(!m.is_dirty);
    }

    #[test]
    fn check_if_is_dirty_object_newer_future_compiler_version() {
        let tsc = TestSourceCode::new("csv", "");
        let obj = tsc.input_file.with_extension("csvpo");
        fs::write(&obj, b"").unwrap();

        let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let new = SystemTime::UNIX_EPOCH + Duration::from_secs(2_000_000);
        set_mtime(&tsc.input_file, old);
        set_mtime(&obj, new);

        let mut m = Module {
            compiler_version: "999.0.0".to_string(),
            source_code: ArcSourceCode::new(SourceCode::from(&tsc)),
            ..build_module()
        };
        m.check_if_is_dirty().unwrap();

        assert!(m.is_dirty);
    }
}
