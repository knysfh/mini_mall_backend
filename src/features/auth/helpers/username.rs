use regex::Regex;

use crate::features::core::errors::AppError;

fn username_length_valid(input: &str) -> bool {
    input.len() >= 3 && input.len() <= 20
}

fn username_constraint_match(input: &str) -> bool {
    // This regex means:
    // •	Starts with an alphanumeric character.
    // •	Allows alphanumeric characters, optionally separated by a single period, underscore, or hyphen.
    // •	Does not allow consecutive special characters.
    // •	Ends with an alphanumeric character.
    let pattern = Regex::new(r"^[a-zA-Z0-9]([._-]?[a-zA-Z0-9]+)*$").unwrap();
    pattern.is_match(input)
}

pub fn is_username_valid(input: &str) -> Option<AppError> {
    if !username_length_valid(input) {
        return Some(AppError::UsernameWrongSize(input.to_string()));
    };
    if !username_constraint_match(input) {
        return Some(AppError::UsernameNotRespectingRules(input.to_string()));
    }
    None
}
