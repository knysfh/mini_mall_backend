use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use jsonwebtoken::{
    decode, encode, Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation,
};
use sqlx::{postgres::PgQueryResult, PgConnection};
use uuid::Uuid;

use crate::features::{
    auth::structs::{
        errors::AuthError,
        models::{Claims, TokenType, UserToken},
    },
    core::platform::Platform,
};

pub async fn generate_tokens(
    secret_key: &str,
    iss: &str,
    user_id: Uuid,
    platform: Platform,
    transaction: &mut PgConnection,
) -> Result<(String, String)> {
    let session_jti = Uuid::new_v4();

    let (access_token, _) =
        generate_access_token(&secret_key, &iss, user_id, session_jti, platform.clone());
    let (refresh_token, refresh_token_expires_at) =
        generate_refresh_token(&secret_key, &iss, user_id, session_jti, platform.clone());

    save_token(
        user_id,
        session_jti,
        refresh_token_expires_at,
        platform,
        transaction,
    )
    .await
    .context(format!(
        "{}:{}: {}",
        file!(),
        line!(),
        "Token generate failed"
    ))?;

    Ok((access_token, refresh_token))
}

pub fn generate_access_token(
    secret_key: &str,
    iss: &str,
    user_id: Uuid,
    jti: Uuid,
    platform: Platform,
) -> (String, DateTime<Utc>) {
    let access_token_issued_at = Utc::now();
    let access_token_expires_at = Utc::now()
        .checked_add_signed(chrono::Duration::minutes(15))
        .expect("Invalid timestamp");
    let access_claims = Claims {
        iss: iss.to_owned(),
        sub: user_id,
        jti,
        exp: access_token_expires_at.timestamp(),
        iat: access_token_issued_at.timestamp(),
        token_type: TokenType::Access,
        platform,
    };

    let access_token = encode(
        &Header::default(),
        &access_claims,
        &EncodingKey::from_secret(secret_key.as_bytes()),
    )
    .expect("Token creation failed");

    (access_token, access_token_expires_at)
}

pub fn generate_refresh_token(
    secret_key: &str,
    iss: &str,
    user_id: Uuid,
    jti: Uuid,
    platform: Platform,
) -> (String, DateTime<Utc>) {
    let refresh_token_issued_at = Utc::now();
    let refresh_token_expires_at = Utc::now()
        .checked_add_signed(chrono::Duration::days(30))
        .expect("Invalid timestamp");
    let refresh_claims = Claims {
        iss: iss.to_owned(),
        exp: refresh_token_expires_at.timestamp(),
        jti: jti,
        sub: user_id,
        iat: refresh_token_issued_at.timestamp(),
        token_type: TokenType::Refresh,
        platform,
    };

    let refresh_token = encode(
        &Header::default(),
        &refresh_claims,
        &EncodingKey::from_secret(secret_key.as_bytes()),
    )
    .expect("Token creation failed");

    (refresh_token, refresh_token_expires_at)
}

pub async fn save_token(
    user_id: Uuid,
    jti: Uuid,
    refresh_claim_expires_at: DateTime<Utc>,
    platform: Platform,
    transaction: &mut PgConnection,
) -> Result<PgQueryResult> {
    let user_token = UserToken {
        id: Uuid::new_v4(),
        user_id,
        platform,
        session_jti: jti,
        expires_at: refresh_claim_expires_at,
        is_active: true,
    };

    Ok(sqlx::query!(
        r#"
    INSERT INTO user_token (id, user_id, platform, session_jti, expires_at, is_active)
    VALUES ($1, $2, $3, $4, $5, $6)
    ON CONFLICT (user_id, platform)
        DO UPDATE SET
            session_jti = EXCLUDED.session_jti,
            expires_at = EXCLUDED.expires_at,
            is_active = EXCLUDED.is_active
    "#,
        user_token.id,
        user_token.user_id,
        user_token.platform.to_string(),
        user_token.session_jti,
        user_token.expires_at,
        user_token.is_active
    )
    .execute(transaction)
    .await
    .map_err(|err| anyhow::anyhow!(format!("{}:{}: {}", file!(), line!(), err)))?)
}

pub fn decode_token(
    token: &str,
    secret_key: &str,
    expected_issuer: &str,
) -> Result<TokenData<Claims>, AuthError> {
    let mut validation = Validation::new(Algorithm::HS256);

    validation.set_issuer(&[expected_issuer]);

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret_key.as_ref()),
        &validation,
    )?;
    Ok(token_data)
}

pub fn verify_access_token(
    token: &str,
    secret_key: &str,
    expected_issuer: &str,
) -> Result<Claims, AuthError> {
    let token_data = decode_token(token, secret_key, expected_issuer)?;

    if token_data.claims.token_type != TokenType::Access {
        return Err(AuthError::InvalidSignature);
    }

    Ok(token_data.claims)
}

pub fn verify_refresh_token(
    token: &str,
    secret_key: &str,
    expected_issuer: &str,
) -> Result<Claims, AuthError> {
    let token_data = decode_token(token, secret_key, expected_issuer)?;

    if token_data.claims.token_type != TokenType::Refresh {
        return Err(AuthError::InvalidSignature);
    }

    Ok(token_data.claims)
}
