use serde::{Deserialize, Deserializer};

use crate::features::core::platform::Platform;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserRegisterRequest {
    pub username: String,
    pub password: String,
    #[serde(deserialize_with = "string_to_platform")]
    pub platform: Platform,
    pub device_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserLoginRequest {
    pub username: String,
    pub password: String,
    #[serde(deserialize_with = "string_to_platform")]
    pub platform: Platform,
    pub device_name: String,
}

fn string_to_platform<'de, D>(deserializer: D) -> Result<Platform, D::Error>
where
    D: Deserializer<'de>,
{
    let platform_str = String::deserialize(deserializer)?;
    platform_str
        .parse::<Platform>()
        .map_err(serde::de::Error::custom)
}
