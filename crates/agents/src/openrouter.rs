//! Fork: OpenRouter extras. A short list of pinned models and the reasoning efforts each
//! model supports, read from OpenRouter's public model list.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::profile::{AgentBackend, AgentProfile};

/// Models offered in the picker, in this order. Any other id can still be typed.
pub const PINNED_MODELS: [&str; 5] = [
    "openai/gpt-6-luna",
    "anthropic/claude-haiku-5.5",
    "google/gemini-4-hydrogen",
    "mistralai/mistral-5-nano",
    "deepseek/deepseek-v4.1-flash-1214",
];

const HOST: &str = "openrouter.ai";

/// What a model accepts for `reasoning.effort`, as OpenRouter reports it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelReasoning {
    /// Reasoning cannot be turned off.
    pub mandatory: bool,
    /// Efforts in OpenRouter's order, e.g. `max`, `high`, `low`, `none`.
    pub efforts: Vec<String>,
    pub default_effort: Option<String>,
}

pub fn is_openrouter(profile: &AgentProfile) -> bool {
    matches!(&profile.backend, AgentBackend::OpenAi { base_url, .. } if is_openrouter_url(base_url))
}

fn is_openrouter_url(base_url: &str) -> bool {
    base_url.contains(HOST)
}

/// Reasoning support of every model OpenRouter lists, keyed by model id.
pub async fn reasoning_support(
    profile: &AgentProfile,
) -> Result<HashMap<String, ModelReasoning>, String> {
    let AgentBackend::OpenAi {
        base_url, api_key, ..
    } = &profile.backend
    else {
        return Err("not an OpenRouter agent".to_owned());
    };
    let value = crate::chat::get(api_key, &crate::chat::models_url(base_url), false).await?;
    Ok(parse_reasoning(&value))
}

/// The pinned models OpenRouter still lists, in pinned order. All of them when the list
/// could not be read.
pub fn pinned_available(
    support: &HashMap<String, ModelReasoning>,
    listed: &[String],
) -> Vec<String> {
    PINNED_MODELS
        .iter()
        .filter(|id| {
            (support.is_empty() && listed.is_empty())
                || support.contains_key(**id)
                || listed.iter().any(|name| name == *id)
        })
        .map(|id| (*id).to_owned())
        .collect()
}

/// Adds the chosen effort to an OpenAI-style request body.
pub(crate) fn apply_reasoning(profile: &AgentProfile, payload: &mut Value) {
    let AgentBackend::OpenAi {
        base_url,
        reasoning_effort,
        ..
    } = &profile.backend
    else {
        return;
    };
    let effort = reasoning_effort.trim();
    if effort.is_empty() {
        return;
    }
    if is_openrouter_url(base_url) {
        payload["reasoning"] = json!({ "effort": effort });
    } else {
        payload["reasoning_effort"] = Value::String(effort.to_owned());
    }
}

fn parse_reasoning(value: &Value) -> HashMap<String, ModelReasoning> {
    let Some(models) = value["data"].as_array() else {
        return HashMap::new();
    };
    models
        .iter()
        .filter_map(|model| {
            let id = model["id"].as_str()?;
            let reasoning = &model["reasoning"];
            let efforts: Vec<String> = reasoning["supported_efforts"]
                .as_array()
                .map(|efforts| {
                    efforts
                        .iter()
                        .filter_map(|effort| effort.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let supports = model["supported_parameters"]
                .as_array()
                .is_some_and(|params| params.iter().any(|param| param == "reasoning"));
            if efforts.is_empty() && !supports {
                return None;
            }
            Some((
                id.to_owned(),
                ModelReasoning {
                    mandatory: reasoning["mandatory"].as_bool().unwrap_or(false),
                    efforts,
                    default_effort: reasoning["default_effort"].as_str().map(str::to_owned),
                },
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Value {
        json!({"data": [
            {
                "id": "mistralai/mistral-5-nano",
                "supported_parameters": ["reasoning", "tools"],
                "reasoning": {
                    "mandatory": true,
                    "supported_efforts": ["max", "high", "low"],
                    "default_effort": "high"
                }
            },
            {"id": "openai/gpt-4.1-nano", "supported_parameters": ["tools"]},
            {"id": "nvidia/plain-reasoner", "supported_parameters": ["reasoning"], "reasoning": {"mandatory": false}}
        ]})
    }

    #[test]
    fn reasoning_is_read_per_model() {
        let support = parse_reasoning(&sample());
        assert_eq!(
            support["mistralai/mistral-5-nano"],
            ModelReasoning {
                mandatory: true,
                efforts: vec!["max".into(), "high".into(), "low".into()],
                default_effort: Some("high".into()),
            }
        );
        assert!(!support.contains_key("openai/gpt-4.1-nano"));
        assert!(support["nvidia/plain-reasoner"].efforts.is_empty());
    }

    #[test]
    fn only_listed_pinned_models_are_offered() {
        let support = parse_reasoning(&sample());
        assert_eq!(
            pinned_available(&support, &[]),
            vec!["mistralai/mistral-5-nano".to_owned()]
        );
        assert_eq!(
            pinned_available(&HashMap::new(), &[]).len(),
            PINNED_MODELS.len()
        );
    }

    #[test]
    fn the_effort_goes_where_each_endpoint_expects_it() {
        let mut profile = AgentProfile::openrouter();
        let mut payload = json!({});
        apply_reasoning(&profile, &mut payload);
        assert_eq!(payload, json!({}));
        if let AgentBackend::OpenAi {
            reasoning_effort, ..
        } = &mut profile.backend
        {
            *reasoning_effort = "low".into();
        }
        apply_reasoning(&profile, &mut payload);
        assert_eq!(payload, json!({"reasoning": {"effort": "low"}}));
        let mut openai = AgentProfile::openai();
        if let AgentBackend::OpenAi {
            reasoning_effort, ..
        } = &mut openai.backend
        {
            *reasoning_effort = "high".into();
        }
        let mut payload = json!({});
        apply_reasoning(&openai, &mut payload);
        assert_eq!(payload, json!({"reasoning_effort": "high"}));
    }
}
