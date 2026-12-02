use std::collections::BTreeMap;

use serde::de::{self, Unexpected};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Number, Value};

use crate::raw::Raw;

pub(crate) type CacheOptions = BTreeMap<String, Value>;

pub(crate) fn present_cache_options<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<CacheOptions>, D::Error> {
    let raw = Raw::deserialize(deserializer)?;
    let Raw::Object(pairs) = raw else {
        return Err(de::Error::invalid_type(
            Unexpected::Other(raw.kind()),
            &"an object with one key for each provider name",
        ));
    };
    let mut options = CacheOptions::new();
    for (provider, section) in pairs {
        let section = value_of(section)?;
        if options.contains_key(&provider) {
            return Err(de::Error::custom(format!(
                "duplicate field `{provider}` in the cache options"
            )));
        }
        options.insert(provider, section);
    }
    Ok(Some(options))
}

fn value_of<E: de::Error>(raw: Raw) -> Result<Value, E> {
    Ok(match raw {
        Raw::Null => Value::Null,
        Raw::Bool(value) => Value::Bool(value),
        Raw::Unsigned(value) => Value::Number(Number::from(value)),
        Raw::Signed(value) => Value::Number(Number::from(value)),
        Raw::Float(value) => Value::Number(Number::from_f64(value).ok_or_else(|| {
            de::Error::invalid_value(Unexpected::Float(value), &"a finite number")
        })?),
        Raw::Text(value) => Value::String(value),
        Raw::List(items) => Value::Array(
            items
                .into_iter()
                .map(value_of)
                .collect::<Result<Vec<_>, E>>()?,
        ),
        Raw::Object(pairs) => {
            let mut object = Map::new();
            for (key, item) in pairs {
                let item = value_of(item)?;
                if object.contains_key(&key) {
                    return Err(de::Error::custom(format!(
                        "duplicate field `{key}` in a cache options section"
                    )));
                }
                object.insert(key, item);
            }
            Value::Object(object)
        }
    })
}
