use crate::dto::TokenResponse;
use crate::extractors::AuthUser;
use crate::http::AppError;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Small leeway for LAN clock skew; short test TTLs still expire after a few seconds.
const JWT_LEEWAY_SECS: u64 = 5;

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
    /// Unique per issuance so refresh rotation is visible even within the same second.
    #[serde(default)]
    pub jti: String,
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

fn validation() -> Validation {
    let mut validation = Validation::default();
    validation.leeway = JWT_LEEWAY_SECS;
    validation
}

fn decode_token(secret: &str, token: &str) -> Result<Claims, AppError> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation(),
    )
    .map_err(|_| AppError::Unauthorized("Невалідний токен".into()))?;
    Ok(data.claims)
}

pub fn issue_pair(
    secret: &str,
    user_id: &str,
    device_id: Option<String>,
    access_secs: u64,
    refresh_secs: u64,
) -> Result<TokenResponse, AppError> {
    issue_pair_at(
        secret,
        user_id,
        device_id,
        access_secs,
        refresh_secs,
        now_ts(),
    )
}

pub fn issue_pair_at(
    secret: &str,
    user_id: &str,
    device_id: Option<String>,
    access_secs: u64,
    refresh_secs: u64,
    iat: u64,
) -> Result<TokenResponse, AppError> {
    let iat = iat as usize;
    let access = Claims {
        sub: user_id.into(),
        typ: "access".into(),
        exp: iat.saturating_add(access_secs as usize),
        iat,
        role: String::new(),
        device_id: device_id.clone(),
        jti: uuid::Uuid::new_v4().to_string(),
    };
    let refresh = Claims {
        sub: user_id.into(),
        typ: "refresh".into(),
        exp: iat.saturating_add(refresh_secs as usize),
        iat,
        role: String::new(),
        device_id,
        jti: uuid::Uuid::new_v4().to_string(),
    };
    Ok(TokenResponse {
        access_token: encode_token(secret, &access)?,
        refresh_token: encode_token(secret, &refresh)?,
        token_type: "bearer".into(),
        expires_in: access_secs,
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

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "test-secret-key-32-bytes-minimum!";

    #[test]
    fn expired_access_is_rejected_while_refresh_still_works() {
        let iat = now_ts().saturating_sub(120);
        let pair = issue_pair_at(SECRET, "user-1", None, 1, 3_600, iat).unwrap();
        assert!(decode_access(SECRET, &pair.access_token).is_err());
        let claims = decode_refresh(SECRET, &pair.refresh_token).unwrap();
        assert_eq!(claims.sub, "user-1");
        let next = issue_pair(SECRET, &claims.sub, claims.device_id, 3_600, 3_600).unwrap();
        assert!(decode_access(SECRET, &next.access_token).is_ok());
        assert_ne!(next.access_token, pair.access_token);
        assert_ne!(next.refresh_token, pair.refresh_token);
    }

    #[test]
    fn refresh_token_cannot_be_used_as_access() {
        let pair = issue_pair(SECRET, "user-1", None, 3_600, 3_600).unwrap();
        assert!(decode_access(SECRET, &pair.refresh_token).is_err());
        assert!(decode_refresh(SECRET, &pair.access_token).is_err());
    }

    #[test]
    fn secret_key_is_required_to_decode() {
        let pair = issue_pair(SECRET, "user-1", None, 3_600, 3_600).unwrap();
        assert!(decode_access("other-secret-key-32-bytes-minimum!!", &pair.access_token).is_err());
    }
}
