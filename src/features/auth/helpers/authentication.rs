use anyhow::{Context, Result};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use secrecy::{ExposeSecret, SecretBox};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{features::core::errors::AppError, telemetry::spawn_blocking_with_tracing};

pub struct Credentials {
    pub username: String,
    pub password: SecretBox<str>,
}

pub async fn validate_credentials(
    credentials: Credentials,
    transaction: &mut PgConnection,
) -> Result<Uuid> {
    let mut user_id: Option<Uuid> = None;
    let mut expected_password_hash: SecretBox<str> = SecretBox::new(
        "$argon2id$v=19$m=15000,t=2,p=1$\
    gZiV/M1gPc22ElAH/Jh1Hw$\
    CWOrkoo7oJBQ/iyh7uJ0LO2aLEfrHwTWllSAxT0zRno"
            .into(),
    );

    if let Some((stored_user_id, stored_password_hash)) =
        get_stored_credentials(&credentials.username, transaction)
            .await
            .context("Failed to retrieve stored credentials")?
    {
        user_id = Some(stored_user_id);
        expected_password_hash = stored_password_hash;
    }

    let password_verification_result = spawn_blocking_with_tracing(move || {
        verify_password_hash(expected_password_hash, credentials.password)
    })
    .await;

    match password_verification_result {
        Ok(Ok(_)) => return Ok(user_id.unwrap()),
        Ok(Err(_)) => {
            return Err(AppError::InvalidUsernameOrPassword).context(format!(
                "{}:{}: {}",
                file!(),
                line!(),
                format!(
                    "Invalid username or password, username: {}",
                    credentials.username
                )
            ))
        }
        Err(err) => {
            return Err(AppError::TaskJoin).context(format!(
                "{}:{}: {}",
                file!(),
                line!(),
                format!(
                    "Failed to spawn blocking task for password verification: {}",
                    err.to_string()
                )
            ))
        }
    }
}

pub async fn get_stored_credentials(
    username: &str,
    transaction: &mut PgConnection,
) -> Result<Option<(Uuid, SecretBox<str>)>> {
    let row = sqlx::query!(
        r#"
            SELECT id, password
            FROM user_basic_info
            WHERE username = $1
            "#,
        username
    )
    .fetch_optional(transaction)
    .await
    .context("Failed to fetch credentials from the database")?
    .map(|row| (row.id, SecretBox::<str>::new(row.password.into())));
    Ok(row)
}

#[tracing::instrument(
    name = "Verifying password hash",
    skip(expected_password_hash, password_candidate)
)]
fn verify_password_hash(
    expected_password_hash: SecretBox<str>,
    password_candidate: SecretBox<str>,
) -> Result<()> {
    let expected_password_hash = PasswordHash::new(expected_password_hash.expose_secret())
        .context("Failed to parse password hash string")?;

    Argon2::default()
        .verify_password(
            password_candidate.expose_secret().as_bytes(),
            &expected_password_hash,
        )
        .context("Password verification failed. The provided password does not match the hash.")?;

    Ok(())
}
