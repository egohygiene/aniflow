//! Visible creator text candidates, distinct from authorship or publication proof.
pub mod text;

use crate::{Error, ErrorCategory};
pub(crate) fn invalid(message: &str) -> Error {
    Error::new(ErrorCategory::Input, message)
}
