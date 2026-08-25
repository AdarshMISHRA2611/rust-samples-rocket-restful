//! Rocket-parity shims for the HTTP layer.
//!
//! Two of the responses this API sends are produced by the framework rather
//! than by a handler: the rejection of a path segment that does not parse, and
//! the answer to a request whose path matches but whose method does not. Rocket
//! and Axum use different status codes for both, so each is restored here.
//! Neither shim contains business logic.

use axum::extract::FromRequestParts;
use axum::http::{StatusCode, request::Parts};
use serde::de::DeserializeOwned;

/// Path extractor that rejects an unparseable segment the way Rocket did.
///
/// A path segment that does not parse into the declared type is rejected before
/// the handler body runs. Rocket answers that with `422 Unprocessable Entity`;
/// Axum's [`axum::extract::Path`] answers `400 Bad Request`. Handlers use this
/// wrapper instead, so `GET /players/squadnumber/abc` keeps its original status.
pub struct Path<T>(pub T);

impl<S, T> FromRequestParts<S> for Path<T>
where
    T: DeserializeOwned + Send,
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        axum::extract::Path::<T>::from_request_parts(parts, state)
            .await
            .map(|axum::extract::Path(value)| Self(value))
            .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)
    }
}

/// Answers a request whose path matched but whose method did not, the way
/// Rocket did: `404 Not Found`, and no `Allow` header.
///
/// Rocket has no automatic method-not-allowed response — such a request simply
/// matches no route and falls through to the 404 catcher. Axum answers `405`
/// and advertises the methods the path accepts. Registering this as a route's
/// `any` fallback, before its real methods are chained on, restores both: the
/// status because this handler returns it, and the missing header because
/// `any` is the only builder that suppresses `Allow`. Rewriting the response
/// afterwards cannot do the second part — the header is attached above any
/// layer the router carries.
pub async fn method_not_matched() -> StatusCode {
    StatusCode::NOT_FOUND
}
