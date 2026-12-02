use serde::de::{self, Unexpected};
use serde::{Deserialize, Deserializer};

use crate::build_error::BuildError;
use crate::raw::Raw;

pub const SCHEMA_VERSION: &str = "br-llm-clients-core/3";

pub(crate) const PREVIOUS_SCHEMA_VERSION: &str = "br-llm-clients-core/2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Schema {
    Current,
    Previous,
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub(crate) enum LoadError {
    #[error("stored schema {found:?} is not {SCHEMA_VERSION} or {PREVIOUS_SCHEMA_VERSION}")]
    Schema { found: String },
    #[error("unknown field `{key}`: it is not a key of {PREVIOUS_SCHEMA_VERSION}")]
    KeyNotInPrevious { key: &'static str },
    #[error("stored result with status {status:?} {problem}")]
    Result {
        status: &'static str,
        problem: &'static str,
    },
    #[error(transparent)]
    Rule(#[from] BuildError),
}

pub(crate) fn check(found: &str) -> Result<Schema, LoadError> {
    match found {
        SCHEMA_VERSION => Ok(Schema::Current),
        PREVIOUS_SCHEMA_VERSION => Ok(Schema::Previous),
        _ => Err(LoadError::Schema {
            found: found.to_owned(),
        }),
    }
}

pub(crate) fn refuse_in_previous(
    schema: Schema,
    key: &'static str,
    present: bool,
) -> Result<(), LoadError> {
    match schema {
        Schema::Previous if present => Err(LoadError::KeyNotInPrevious { key }),
        Schema::Previous | Schema::Current => Ok(()),
    }
}

pub(crate) fn checked_first<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Raw, D::Error> {
    let raw = Raw::deserialize(deserializer)?;
    let Raw::Object(pairs) = &raw else {
        return Err(de::Error::invalid_type(
            Unexpected::Other(raw.kind()),
            &"an object",
        ));
    };
    let mut schemas = pairs.iter().filter(|(key, _)| key == "schema");
    match (schemas.next(), schemas.next()) {
        (None, _) => Err(de::Error::missing_field("schema")),
        (Some(_), Some(_)) => Err(de::Error::duplicate_field("schema")),
        (Some((_, Raw::Text(found))), None) => {
            check(found).map_err(de::Error::custom)?;
            Ok(raw)
        }
        (Some((_, other)), None) => Err(de::Error::invalid_type(
            Unexpected::Other(other.kind()),
            &"the schema as a string",
        )),
    }
}

pub(crate) fn present<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    T::deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_the_current_schema_when_checked_then_accepted() {
        assert_eq!(check(SCHEMA_VERSION), Ok(Schema::Current));
    }

    #[test]
    fn given_the_schema_of_0_5_when_checked_then_accepted_as_the_previous_one() {
        assert_eq!(check("br-llm-clients-core/2"), Ok(Schema::Previous));
    }

    #[test]
    fn given_the_schema_of_0_4_when_checked_then_refused_naming_it() {
        assert_eq!(
            check("br-llm-clients-core/1"),
            Err(LoadError::Schema {
                found: "br-llm-clients-core/1".to_owned()
            })
        );
    }
}
