use crate::Preferences;
use axum_core::extract::FromRequestParts;
use http::request::Parts;
use std::convert::Infallible;

/// Extracts the preferences of the request. It never rejects a request.
#[cfg_attr(docsrs, doc(cfg(feature = "axum-08")))]
impl<S: Sync> FromRequestParts<S> for Preferences {
    type Rejection = Infallible;

    fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> {
        std::future::ready(Ok(Self::from_headers(&parts.headers)))
    }
}
