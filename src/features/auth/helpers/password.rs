use anyhow::{Context, Result};
use argon2::{password_hash::SaltString, Argon2, Params, PasswordHasher};

use crate::features::core::errors::AppError;

fn password_length_valid(input: &str) -> bool {
    input.len() >= 8
}

fn password_constraint_match(input: &str) -> bool {
    let has_letter = input.chars().any(|c| c.is_ascii_alphabetic());
    let has_digit = input.chars().any(|c| c.is_ascii_digit());
    let has_special = input.chars().any(|c| "@\"';[]<>{}$!%*?&+-_".contains(c));
    let valid_characters = input
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "@\"';[]<>{}$!%*?&+-_".contains(c));

    has_letter && has_digit && has_special && valid_characters
}

#[tracing::instrument()]
pub fn is_password_valid(input: &str) -> Option<AppError> {
    if !password_length_valid(input) {
        return Some(AppError::PasswordTooShort);
    }
    if !password_constraint_match(input) {
        return Some(AppError::PasswordTooWeak);
    }
    None
}

pub fn compute_password_hash(password: String) -> Result<String> {
    let salt = SaltString::generate(&mut rand::thread_rng());

    let argon2_params = Params::new(15000, 2, 1, None).context(
        "Failed to configure Argon2 parameters. This is an internal configuration error.",
    )?;

    let argon2 = Argon2::new(
        argon2::Algorithm::Argon2d,
        argon2::Version::V0x13,
        argon2_params,
    );

    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .context("Failed to hash password with Argon2")?
        .to_string();

    Ok(password_hash)
}
