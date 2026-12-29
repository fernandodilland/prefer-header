use crate::{Applied, Preferences};
use http::{HeaderMap, HeaderName, HeaderValue, header::VARY};

/// The name of the request header.
const PREFER: HeaderName = HeaderName::from_static("prefer");
/// The name of the response header.
const PREFERENCE_APPLIED: HeaderName = HeaderName::from_static("preference-applied");

#[cfg_attr(docsrs, doc(cfg(feature = "http")))]
impl Preferences {
    /// Reads every `Prefer` header in `headers`.
    ///
    /// ```
    /// use http::{HeaderMap, HeaderValue};
    /// use prefer_header::Preferences;
    ///
    /// let mut headers = HeaderMap::new();
    /// headers.append("prefer", HeaderValue::from_static("respond-async"));
    /// headers.append("prefer", HeaderValue::from_static("wait=5"));
    ///
    /// assert_eq!(Preferences::from_headers(&headers).len(), 2);
    /// ```
    #[must_use]
    pub fn from_headers(headers: &HeaderMap) -> Self {
        Self::parse_all(
            headers
                .get_all(PREFER)
                .iter()
                .filter_map(|v| v.to_str().ok()),
        )
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "http")))]
impl Applied {
    /// Writes `Preference-Applied` into `headers` and adds `Prefer` to `Vary`,
    /// so that caches keep the different answers apart.
    ///
    /// Does nothing if no preference was applied.
    ///
    /// ```
    /// use http::HeaderMap;
    /// use prefer_header::{Applied, Return};
    ///
    /// let mut headers = HeaderMap::new();
    /// Applied::new().return_preference(Return::Minimal).write_to(&mut headers);
    ///
    /// assert_eq!(headers["preference-applied"], "return=minimal");
    /// assert_eq!(headers["vary"], "prefer");
    /// ```
    pub fn write_to(&self, headers: &mut HeaderMap) {
        if self.is_empty() {
            return;
        }
        if let Ok(value) = HeaderValue::from_bytes(self.to_string().as_bytes()) {
            headers.insert(PREFERENCE_APPLIED, value);
        }
        let covered = headers
            .get_all(VARY)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(','))
            .any(|v| v.trim() == "*" || v.trim().eq_ignore_ascii_case("prefer"));
        if !covered {
            headers.append(VARY, HeaderValue::from_static("prefer"));
        }
    }
}
