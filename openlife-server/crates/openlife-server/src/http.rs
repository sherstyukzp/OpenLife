use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use openlife_core::{ErrorBody, ErrorCode, ErrorPayload};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{message}")]
    Conflict {
        message: String,
        details: Option<Value>,
    },
    #[error("{0}")]
    Validation(String),
    #[error("Ще не реалізовано")]
    NotImplemented,
    #[error("{0}")]
    Internal(String),
}

impl AppError {
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Unauthorized(_) => ErrorCode::Unauthorized,
            Self::Forbidden(_) => ErrorCode::Forbidden,
            Self::NotFound(_) => ErrorCode::NotFound,
            Self::Conflict { .. } => ErrorCode::Conflict,
            Self::Validation(_) => ErrorCode::Validation,
            Self::NotImplemented => ErrorCode::NotImplemented,
            Self::Internal(_) => ErrorCode::Internal,
        }
    }

    pub fn details(&self) -> Option<Value> {
        match self {
            Self::Conflict { details, .. } => details.clone(),
            _ => None,
        }
    }

    pub fn body(&self) -> ErrorBody {
        ErrorBody {
            error: ErrorPayload {
                code: self.code(),
                message: self.to_string(),
                details: self.details(),
            },
        }
    }

    pub fn conflict_version(server_version: i64) -> Self {
        Self::Conflict {
            message: "Версія застаріла".into(),
            details: Some(serde_json::json!({ "server_version": server_version })),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status =
            StatusCode::from_u16(self.code().status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (status, Json(self.body())).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => AppError::NotFound("Не знайдено".into()),
            sqlx::Error::Database(e) if e.is_unique_violation() => AppError::Conflict {
                message: "Такий запис уже є".into(),
                details: None,
            },
            other => {
                tracing::error!(error = %other, "sqlx");
                AppError::Internal("Помилка бази даних".into())
            }
        }
    }
}

impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(_: jsonwebtoken::errors::Error) -> Self {
        AppError::Unauthorized("Невалідний токен".into())
    }
}

impl From<argon2::password_hash::Error> for AppError {
    fn from(_: argon2::password_hash::Error) -> Self {
        AppError::Internal("Помилка хешування пароля".into())
    }
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    pub skip: i64,
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub archived: bool,
}

pub(crate) fn default_limit() -> i64 {
    100
}

impl ListQuery {
    pub fn skip(&self) -> i64 {
        self.skip.max(0)
    }

    pub fn limit(&self) -> i64 {
        self.limit.clamp(1, 1000)
    }

    pub fn include_archived(&self) -> i64 {
        i64::from(self.archived)
    }
}

pub fn not_found() -> AppError {
    AppError::NotFound("Не знайдено".into())
}
