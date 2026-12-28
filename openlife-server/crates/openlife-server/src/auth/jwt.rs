use crate::dto::TokenResponse;
use crate::extractors::AuthUser;
use crate::http::AppError;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

const ACCESS_SECS: u64 = 60 * 60;
const REFRESH_SECS: u64 = 60 * 60 * 24 * 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub typ: String,
    pub exp: usize,
    pub iat: usize,
    /// Present on older tokens; ignored for authorization.
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub device_id: Option<String>,
}

fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn encode_token(secret: &str, claims: &Claims) -> Result<String, AppError> {
    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AppError::Internal("Не вдалося видати токен".into()))
}

fn decode_token(secret: &str, token: &str) -> Result<Claims, AppError> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| AppError::Unauthorized("Невалідний токен".into()))?;
    Ok(data.claims)
}

pub fn issue_pair(
    secret: &str,
    user_id: &str,
    device_id: Option<String>,
) -> Result<TokenResponse, AppError> {
    let iat = now_ts() as usize;
    let access = Claims {
        sub: user_id.into(),
        typ: "access".into(),
        exp: iat + ACCESS_SECS as usize,
        iat,
        role: String::new(),
        device_id: device_id.clone(),
    };
    let refresh = Claims {
        sub: user_id.into(),
        typ: "refresh".into(),
        exp: iat + REFRESH_SECS as usize,
        iat,
        role: String::new(),
        device_id,
    };
    Ok(TokenResponse {
        access_token: encode_token(secret, &access)?,
        refresh_token: encode_token(secret, &refresh)?,
        token_type: "bearer".into(),
    })
}

pub fn decode_access(secret: &str, token: &str) -> Result<AuthUser, AppError> {
    let claims = decode_token(secret, token)?;
    if claims.typ != "access" {
        return Err(AppError::Unauthorized("Невалідний токен".into()));
    }
    Ok(AuthUser {
        id: claims.sub,
        device_id: claims.device_id,
        role: claims.role,
    })
}

pub fn decode_refresh(secret: &str, token: &str) -> Result<Claims, AppError> {
    let claims = decode_token(secret, token)?;
    if claims.typ != "refresh" {
        return Err(AppError::Unauthorized("Невалідний токен".into()));
    }
    Ok(claims)
}
