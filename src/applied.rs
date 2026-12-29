use crate::{
    Handling, Return,
    syntax::{is_forbidden, is_token, write_word},
};
use std::{fmt, time::Duration};

/// Builds a `Preference-Applied` header: the preferences the server honoured.
///
/// Setting the same preference twice keeps the last value.
///
/// ```
/// use prefer_header::{Applied, Handling};
/// use std::time::Duration;
///
/// let applied = Applied::new()
///     .handling(Handling::Strict)
///     .wait(Duration::from_secs(10));
/// assert_eq!(applied.to_string(), "handling=strict, wait=10");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[must_use = "builders do nothing until they are turned into a header"]
pub struct Applied(Vec<(String, Option<String>)>);

impl Applied {
    /// Starts with no applied preferences.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether nothing was applied. The header should then be left out.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Records that the request is being processed in the background.
    pub fn respond_async(self) -> Self {
        self.set("respond-async", None)
    }

    /// Records the `return` preference that shaped the response.
    pub fn return_preference(self, value: Return) -> Self {
        self.set("return", Some(value.as_str()))
    }

    /// Records the `handling` preference that was followed.
    pub fn handling(self, value: Handling) -> Self {
        self.set("handling", Some(value.as_str()))
    }

    /// Records the waiting time that was honoured, in whole seconds.
    pub fn wait(self, value: Duration) -> Self {
        self.set("wait", Some(&value.as_secs().to_string()))
    }

    /// Records any other preference.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidPreference`] if `name` is not an HTTP token or `value`
    /// contains control characters, since neither can be sent in a header.
    ///
    /// ```
    /// use prefer_header::Applied;
    ///
    /// let applied = Applied::new().custom("priority", Some("5"))?;
    /// assert_eq!(applied.to_string(), "priority=5");
    /// assert!(Applied::new().custom("not a token", None).is_err());
    /// # Ok::<(), prefer_header::InvalidPreference>(())
    /// ```
    pub fn custom(self, name: &str, value: Option<&str>) -> Result<Self, InvalidPreference> {
        if !is_token(name) || value.is_some_and(|v| v.contains(is_forbidden)) {
            return Err(InvalidPreference(()));
        }
        Ok(self.set(name, value))
    }

    fn set(mut self, name: &str, value: Option<&str>) -> Self {
        let name = name.to_ascii_lowercase();
        let value = value.filter(|v| !v.is_empty()).map(str::to_owned);
        match self.0.iter_mut().find(|(n, _)| *n == name) {
            Some(existing) => existing.1 = value,
            None => self.0.push((name, value)),
        }
        self
    }
}

impl fmt::Display for Applied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, (name, value)) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            f.write_str(name)?;
            if let Some(value) = value {
                f.write_str("=")?;
                write_word(f, value)?;
            }
        }
        Ok(())
    }
}

/// The name or value given to [`Applied::custom`] cannot be sent in a header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidPreference(());

impl fmt::Display for InvalidPreference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("preference name or value is not valid in an HTTP header")
    }
}

impl std::error::Error for InvalidPreference {}
