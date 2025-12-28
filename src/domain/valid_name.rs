use nutype::nutype;

#[nutype(
    sanitize(trim, lowercase),
    validate(not_empty, len_char_max = 256),
    derive(Debug, AsRef, Serialize, Deserialize)
)]
pub struct ValidName(String);
