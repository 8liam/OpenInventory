use qrcodegen::QrCodeEcc;

/// What the npm `qrcode` package uses unless told otherwise.
pub(super) const ERROR_CORRECTION: QrCodeEcc = QrCodeEcc::Medium;
/// Light modules around the code, as the sign-in dialog has always drawn it.
pub(super) const MARGIN: i32 = 1;
pub(super) const LIGHT: &str = "#ffffff";
pub(super) const DARK: &str = "#000000";
