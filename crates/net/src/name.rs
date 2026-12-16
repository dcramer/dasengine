/// The number for the name of a server: up to 8 small letters and digits.
pub fn name_of(name: &str) -> Result<u64, String> {
    let fits = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    if name.is_empty() || name.len() > 8 || !name.bytes().all(fits) {
        return Err(format!("the server name \"{name}\" is not 1 to 8 small letters and digits"));
    }
    Ok(name.bytes().rev().fold(0, |sum, letter| sum << 8 | u64::from(letter)))
}

/// The name for a number.
pub fn name_from(number: u64) -> String {
    number.to_le_bytes().iter().take_while(|byte| **byte != 0).map(|byte| char::from(*byte)).collect()
}

#[test]
fn names_come_back_from_their_numbers() {
    for name in ["sol", "a", "vega1234"] {
        assert_eq!(name_from(name_of(name).unwrap()), name);
    }
    for bad in ["", "Sol", "alpha-centauri", "ab c"] {
        assert!(name_of(bad).unwrap_err().contains("small letters"), "{bad}");
    }
}
