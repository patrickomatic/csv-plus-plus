//! # `GoogleSheets`
//!
mod batch_update_builder;
mod compilation_target;
mod credentials;
mod google_sheets_cell;
mod protection;

use crate::{Compiler, Error, Module, Result};
use batch_update_builder::BatchUpdateBuilder;
use credentials::Credentials;
use google_sheets4::{hyper_rustls, hyper_util};
use log::error;

type HyperConnector =
    hyper_rustls::HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>;
type SheetsHub = google_sheets4::Sheets<HyperConnector>;
type DriveHub = google_drive3::DriveHub<HyperConnector>;

pub(crate) struct GoogleSheets<'a> {
    async_runtime: tokio::runtime::Runtime,
    credentials: Credentials,
    compiler: &'a Compiler,
    pub(crate) sheet_id: String,
}

fn select_sheet(
    sheets: Vec<google_sheets4::api::Sheet>,
    name: &str,
) -> Result<google_sheets4::api::Sheet> {
    sheets
        .into_iter()
        .find(|sheet| {
            name.is_empty()
                || sheet.properties.as_ref().and_then(|p| p.title.as_deref()) == Some(name)
        })
        .ok_or_else(|| Error::GoogleSetupError(format!("Worksheet not found: {name}")))
}

impl<'a> GoogleSheets<'a> {
    pub(crate) fn new<S: Into<String>>(compiler: &'a Compiler, sheet_id: S) -> Result<Self> {
        let credentials = compiler.try_into()?;

        let async_runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| {
                Error::InitError(format!(
                    "Error starting async runtime to write Google Sheets: {e}"
                ))
            })?;

        Ok(Self {
            async_runtime,
            credentials,
            sheet_id: sheet_id.into(),
            compiler,
        })
    }

    async fn read_sheet(&self, hub: &SheetsHub) -> Result<google_sheets4::api::Sheet> {
        let (_, spreadsheet) = hub
            .spreadsheets()
            .get(&self.sheet_id)
            .include_grid_data(!self.compiler.config.overwrite_values)
            .doit()
            .await
            .map_err(|e| Error::GoogleSetupError(format!("Error reading existing sheet: {e}")))?;
        select_sheet(
            spreadsheet.sheets.unwrap_or_default(),
            &self.compiler.config.sheet_name,
        )
    }

    async fn drive_hub(&self) -> Result<DriveHub> {
        // TODO remove duplication
        let client =
            hyper_util::client::legacy::Client::builder(hyper_util::rt::TokioExecutor::new())
                .build(
                    hyper_rustls::HttpsConnectorBuilder::new()
                        .with_provider_and_native_roots(
                            rustls::crypto::aws_lc_rs::default_provider(),
                        )
                        .map_err(|e| {
                            Error::GoogleSetupError(format!("Failed to load TLS roots: {e}"))
                        })?
                        .https_or_http()
                        .enable_http1()
                        .build(),
                );
        Ok(google_drive3::DriveHub::new(
            client,
            self.credentials.auth().await?,
        ))
    }

    async fn sheets_hub(&self) -> Result<SheetsHub> {
        let client =
            hyper_util::client::legacy::Client::builder(hyper_util::rt::TokioExecutor::new())
                .build(
                    hyper_rustls::HttpsConnectorBuilder::new()
                        .with_provider_and_native_roots(
                            rustls::crypto::aws_lc_rs::default_provider(),
                        )
                        .map_err(|e| {
                            Error::GoogleSetupError(format!("Failed to load TLS roots: {e}"))
                        })?
                        .https_or_http()
                        .enable_http1()
                        .build(),
                );
        Ok(google_sheets4::Sheets::new(
            client,
            self.credentials.auth().await?,
        ))
    }

    async fn write_sheet(&self, module: &Module) -> Result<()> {
        let hub = self.sheets_hub().await?;
        let sheet = self.read_sheet(&hub).await?;
        let batch_update_request =
            BatchUpdateBuilder::new(self.compiler, module, &sheet).build()?;
        if batch_update_request
            .requests
            .as_ref()
            .is_none_or(Vec::is_empty)
        {
            return Ok(());
        }

        hub.spreadsheets()
            .batch_update(batch_update_request, &self.sheet_id)
            .doit()
            .await
            .map(|_i| ())
            .map_err(|e| {
                error!("Error writing to Google Sheets API: {e:?}");
                self.compiler
                    .output_error(format!("Error writing to Google Sheets: {e}"))
            })
    }

    async fn backup_sheet(&self) -> Result<()> {
        let hub = self.drive_hub().await?;

        hub.files()
            .copy(google_drive3::api::File::default(), &self.sheet_id)
            .doit()
            .await
            .map_err(|e| {
                error!("Error backing up via Google Drive API: {e:?}");
                self.compiler
                    .output_error(format!("Error backing up via Google Drive API: {e}"))
            })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use google_sheets4::api::{Sheet, SheetProperties};

    #[test]
    fn select_named_sheet_or_default_to_first() {
        let sheets = || {
            ["One", "Two"]
                .map(|name| Sheet {
                    properties: Some(SheetProperties {
                        title: Some(name.to_owned()),
                        ..Default::default()
                    }),
                    ..Default::default()
                })
                .to_vec()
        };
        for (name, expected) in [("", "One"), ("Two", "Two")] {
            let sheet = select_sheet(sheets(), name).unwrap();
            assert_eq!(sheet.properties.unwrap().title.as_deref(), Some(expected));
        }
        assert!(select_sheet(sheets(), "Missing").is_err());
    }
}
