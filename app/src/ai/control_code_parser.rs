use regex::Regex;

lazy_static::lazy_static! {
    /// Matches control code values specified in hex format delimited by angle brackets, e.g. <0x1B>.
    static ref CONTROL_CODE_REGEX: Regex = Regex::new(r"<0x([0-9a-fA-F]{2})>").expect("Regex is valid.");

    /// Matches an incomplete control code at the end of the response stream.
    static ref INCOMPLETE_CONTROL_CODE_REGEX: Regex = Regex::new(r"<(0|0x|0x[0-9a-fA-F]|0x[0-9a-fA-F]{2})$").expect("Regex is valid.");
}
