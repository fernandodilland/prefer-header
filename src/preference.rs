use crate::syntax::{parse_pair, split_unquoted, write_word};
use std::{fmt, str::FromStr, time::Duration};

/// How much of the resource the client wants back: the `return` preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Return {
    /// `return=minimal`: a status and headers are enough.
    Minimal,
    /// `return=representation`: send the current state of the resource.
    Representation,
}

impl Return {
    /// The value as it appears in the header.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Minimal => "minimal",
            Self::Representation => "representation",
        }
    }
}

/// How strictly the client wants its request validated: the `handling`
/// preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Handling {
    /// `handling=strict`: report every problem as an error.
    Strict,
    /// `handling=lenient`: carry on past problems that can be recovered from.
    Lenient,
}

impl Handling {
    /// The value as it appears in the header.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Strict => "strict",
            Self::Lenient => "lenient",
        }
    }
}

/// One member of a `Prefer` header, such as `return=minimal; foo="bar"`.
///
/// Names are stored in lower case because they are case-insensitive. Values
/// keep the case the client sent.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Preference {
    name: String,
    value: Option<String>,
    parameters: Vec<(String, Option<String>)>,
}

impl Preference {
    /// The name, in lower case.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The value, or `None` if it is missing or empty. The RFC treats both the
    /// same way.
    #[must_use]
    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }

    /// The parameters that follow the preference, in order.
    pub fn parameters(&self) -> impl Iterator<Item = (&str, Option<&str>)> {
        self.parameters
            .iter()
            .map(|(n, v)| (n.as_str(), v.as_deref()))
    }

    fn parse(member: &str) -> Option<Self> {
        let mut parts = split_unquoted(member, b';');
        let (name, value) = parse_pair(parts.next()?)?;
        let parameters = parts
            .filter(|p| !crate::syntax::trim(p).is_empty())
            .map(parse_pair)
            .collect::<Option<_>>()?;
        Some(Self {
            name,
            value,
            parameters,
        })
    }
}

impl fmt::Display for Preference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let pair = |f: &mut fmt::Formatter<'_>, name: &str, value: Option<&str>| {
            f.write_str(name)?;
            value.map_or(Ok(()), |v| {
                f.write_str("=")?;
                write_word(f, v)
            })
        };
        pair(f, &self.name, self.value())?;
        self.parameters().try_for_each(|(name, value)| {
            f.write_str("; ")?;
            pair(f, name, value)
        })
    }
}

/// The preferences a client sent, in order and without duplicates.
///
/// ```
/// use prefer_header::Preferences;
///
/// let prefer = Preferences::parse(r#"handling=lenient, priority=5; reason="nightly job""#);
/// let priority = prefer.get("Priority").expect("names are case-insensitive");
///
/// assert_eq!(priority.value(), Some("5"));
/// assert_eq!(priority.parameters().next(), Some(("reason", Some("nightly job"))));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Preferences(Vec<Preference>);

impl Preferences {
    /// Parses the value of one `Prefer` header.
    ///
    /// Malformed members are ignored. See the [crate documentation](crate) for
    /// the reasons.
    #[must_use]
    pub fn parse(value: &str) -> Self {
        Self::parse_all([value])
    }

    /// Parses several `Prefer` headers from the same request as if they were one.
    ///
    /// ```
    /// use prefer_header::Preferences;
    ///
    /// let prefer = Preferences::parse_all(["respond-async", "wait=5"]);
    /// assert_eq!(prefer, Preferences::parse("respond-async, wait=5"));
    /// ```
    #[must_use]
    pub fn parse_all<'a>(values: impl IntoIterator<Item = &'a str>) -> Self {
        let mut found: Vec<Preference> = Vec::new();
        for value in values {
            for preference in split_unquoted(value, b',').filter_map(Preference::parse) {
                if found.iter().all(|p| p.name != preference.name) {
                    found.push(preference);
                }
            }
        }
        Self(found)
    }

    /// Looks up a preference by name, ignoring case.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Preference> {
        self.0.iter().find(|p| p.name.eq_ignore_ascii_case(name))
    }

    /// Iterates over the preferences in the order they were sent.
    pub fn iter(&self) -> std::slice::Iter<'_, Preference> {
        self.0.iter()
    }

    /// Whether the client sent no usable preference.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// How many distinct preferences the client sent.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the client prefers `202 Accepted` over waiting for the result.
    #[must_use]
    pub fn respond_async(&self) -> bool {
        self.get("respond-async").is_some()
    }

    /// How long the client is willing to wait, from the `wait` preference.
    ///
    /// Anything other than a whole number of seconds yields `None`.
    #[must_use]
    pub fn wait(&self) -> Option<Duration> {
        let seconds = self.get("wait")?.value()?;
        let digits = seconds.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| seconds.parse().ok().map(Duration::from_secs))?
    }

    /// The `return` preference, if it has one of the two registered values.
    #[must_use]
    pub fn return_preference(&self) -> Option<Return> {
        match self.get("return")?.value()? {
            "minimal" => Some(Return::Minimal),
            "representation" => Some(Return::Representation),
            _ => None,
        }
    }

    /// The `handling` preference, if it has one of the two registered values.
    #[must_use]
    pub fn handling(&self) -> Option<Handling> {
        match self.get("handling")?.value()? {
            "strict" => Some(Handling::Strict),
            "lenient" => Some(Handling::Lenient),
            _ => None,
        }
    }
}

impl FromStr for Preferences {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::parse(s))
    }
}

impl<'a> IntoIterator for &'a Preferences {
    type Item = &'a Preference;
    type IntoIter = std::slice::Iter<'a, Preference>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl IntoIterator for Preferences {
    type Item = Preference;
    type IntoIter = std::vec::IntoIter<Preference>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl fmt::Display for Preferences {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, preference) in self.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            preference.fmt(f)?;
        }
        Ok(())
    }
}
