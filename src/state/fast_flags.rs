use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FastFlagValue {
    Toggle(bool),
    Number(i64),
    Text(String),
}

impl FastFlagValue {
    pub fn parse(text: &str) -> Self {
        let text = text.trim();
        if text.eq_ignore_ascii_case("true") {
            Self::Toggle(true)
        } else if text.eq_ignore_ascii_case("false") {
            Self::Toggle(false)
        } else if let Ok(number) = text.parse() {
            Self::Number(number)
        } else {
            Self::Text(text.to_owned())
        }
    }

    pub fn as_text(&self) -> String {
        match self {
            Self::Toggle(true) => "true".to_owned(),
            Self::Toggle(false) => "false".to_owned(),
            Self::Number(number) => number.to_string(),
            Self::Text(text) => text.clone(),
        }
    }

    pub fn from_json(value: &Value) -> Option<Self> {
        match value {
            Value::Bool(toggle) => Some(Self::Toggle(*toggle)),
            Value::Number(number) => number.as_i64().map(Self::Number),
            Value::String(text) => Some(Self::parse(text)),
            _ => None,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FastFlags(pub BTreeMap<String, FastFlagValue>);

impl FastFlags {
    pub fn get(&self, name: &str) -> Option<FastFlagValue> {
        self.0.get(name).cloned()
    }

    pub fn with(mut self, name: &str, value: Option<FastFlagValue>) -> Self {
        match value {
            Some(value) => self.0.insert(name.to_owned(), value),
            None => self.0.remove(name),
        };
        self
    }

    pub fn as_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_what_the_user_types() {
        assert_eq!(FastFlagValue::parse(" True "), FastFlagValue::Toggle(true));
        assert_eq!(FastFlagValue::parse("-1"), FastFlagValue::Number(-1));
        assert_eq!(
            FastFlagValue::parse("none"),
            FastFlagValue::Text("none".to_owned())
        );
    }

    #[test]
    fn reads_native_and_stringly_typed_values() {
        assert_eq!(
            FastFlagValue::from_json(&Value::Bool(false)),
            Some(FastFlagValue::Toggle(false))
        );
        assert_eq!(
            FastFlagValue::from_json(&Value::from(7)),
            Some(FastFlagValue::Number(7))
        );
        assert_eq!(
            FastFlagValue::from_json(&Value::from("False")),
            Some(FastFlagValue::Toggle(false))
        );
        assert_eq!(
            FastFlagValue::from_json(&Value::from("x")),
            Some(FastFlagValue::Text("x".to_owned()))
        );
        assert_eq!(FastFlagValue::from_json(&Value::Null), None);
        assert_eq!(FastFlagValue::from_json(&Value::from(1.5)), None);
    }
}
