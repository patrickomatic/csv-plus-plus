//! # Output
//!
use crate::target::{Csv, Excel, OpenDocument};
use crate::{CompilationTarget, Compiler, Error, Result};
use std::path;

mod display;
mod try_from;

type GoogleSheetID = String;

#[derive(Clone, Debug, PartialEq)]
pub enum Output {
    Csv(path::PathBuf),
    Excel(path::PathBuf),
    OpenDocument(path::PathBuf),
    GoogleSheets(GoogleSheetID),
}

impl Output {
    pub(crate) fn compilation_target<'a>(
        &'a self,
        compiler: &'a Compiler,
    ) -> Result<Box<dyn CompilationTarget + 'a>> {
        Ok(match self {
            Self::Csv(path) => Box::new(Csv::new(compiler, path)),
            Self::Excel(path) => Box::new(Excel::new(compiler, path)),
            #[cfg(feature = "google-sheets")]
            Self::GoogleSheets(sheet_id) => {
                Box::new(crate::target::GoogleSheets::new(compiler, sheet_id)?)
            }
            #[cfg(not(feature = "google-sheets"))]
            Self::GoogleSheets(_) => {
                return Err(Error::InitError(
                    "Google Sheets support is disabled in this build".into(),
                ))
            }
            Self::OpenDocument(path) => Box::new(OpenDocument::new(compiler, path)),
        })
    }

    pub(crate) fn into_error<M: Into<String>>(self, message: M) -> Error {
        Error::TargetWriteError {
            message: message.into(),
            output: self,
        }
    }

    fn from_filename<P>(path: &P) -> Result<Self>
    where
        P: AsRef<path::Path> + Into<path::PathBuf>,
    {
        let path = path.as_ref();
        let ext = path.extension().ok_or(Error::InitError(
            "Output filename must end with .csv, .xlsx or .ods".to_string(),
        ))?;

        let path = path.into();
        if Csv::supports_extension(ext) {
            Ok(Self::Csv(path))
        } else if Excel::supports_extension(ext) {
            Ok(Self::Excel(path))
        } else if OpenDocument::supports_extension(ext) {
            Ok(Self::OpenDocument(path))
        } else {
            Err(Error::InitError(format!(
                "{} is an unsupported extension: only .csv, .xlsx or .ods are supported.",
                ext.to_str().unwrap_or("<non-UTF8 extension>")
            )))
        }
    }

    fn from_google_sheet_id(sheet_id: String) -> Result<Self> {
        if sheet_id.chars().all(char::is_alphanumeric) {
            Ok(Self::GoogleSheets(sheet_id))
        } else {
            Err(Error::InitError(
                "The GOOGLE_SHEET_ID must be all letters and digits.".to_string(),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn from_filename_no_extension() {
        assert!(Output::from_filename(&PathBuf::from("foo")).is_err());
    }

    #[test]
    fn from_filename_unsupported_extension() {
        assert!(Output::from_filename(&PathBuf::from("foo.txt")).is_err());
    }

    #[test]
    fn from_google_sheet_id_invalid_chars() {
        assert!(Output::from_google_sheet_id("abc-123".to_string()).is_err());
        assert!(Output::from_google_sheet_id("abc 123".to_string()).is_err());
        assert!(Output::from_google_sheet_id("abc_123".to_string()).is_err());
    }
}
