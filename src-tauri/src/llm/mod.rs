use crate::agents::Agent;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmProvider {
    pub id: String,
    pub name: String,
    pub provider_type: String,
    pub models: Vec<LlmModel>,
    pub base_url: Option<String>,
    pub requires_api_key: bool,
    pub supports_streaming: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmModel {
    pub id: String,
    pub name: String,
    pub context_length: u32,
    pub supports_function_calling: bool,
    pub supports_vision: bool,
    pub input_price: Option<f64>,
    pub output_price: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct LlmConfig {
    pub provider: String,
    pub model: String,
    pub api_key: String,
    pub base_url: Option<String>,
    pub temperature: f32,
    pub max_tokens: u32,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: "openai".to_string(),
            model: "gpt-4o".to_string(),
            api_key: String::new(),
            base_url: None,
            temperature: 0.7,
            max_tokens: 4096,
        }
    }
}

pub fn get_providers() -> Vec<LlmProvider> {
    vec![
        // OpenAI - 15 models
        LlmProvider {
            id: "openai".to_string(),
            name: "OpenAI".to_string(),
            provider_type: "openai".to_string(),
            base_url: Some("https://api.openai.com/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "o3".to_string(),
                    name: "OpenAI o3".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(10.0),
                    output_price: Some(40.0),
                },
                LlmModel {
                    id: "o3-mini".to_string(),
                    name: "OpenAI o3-mini".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(1.1),
                    output_price: Some(4.4),
                },
                LlmModel {
                    id: "o1".to_string(),
                    name: "OpenAI o1".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(15.0),
                    output_price: Some(60.0),
                },
                LlmModel {
                    id: "o1-mini".to_string(),
                    name: "OpenAI o1-mini".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(1.1),
                    output_price: Some(4.4),
                },
                LlmModel {
                    id: "gpt-4o".to_string(),
                    name: "GPT-4o".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: Some(2.5),
                    output_price: Some(10.0),
                },
                LlmModel {
                    id: "gpt-4o-mini".to_string(),
                    name: "GPT-4o Mini".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: Some(0.15),
                    output_price: Some(0.6),
                },
                LlmModel {
                    id: "gpt-4-turbo".to_string(),
                    name: "GPT-4 Turbo".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: Some(10.0),
                    output_price: Some(30.0),
                },
                LlmModel {
                    id: "gpt-4".to_string(),
                    name: "GPT-4".to_string(),
                    context_length: 8192,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(30.0),
                    output_price: Some(60.0),
                },
                LlmModel {
                    id: "gpt-4-32k".to_string(),
                    name: "GPT-4 32K".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(60.0),
                    output_price: Some(120.0),
                },
                LlmModel {
                    id: "gpt-3.5-turbo".to_string(),
                    name: "GPT-3.5 Turbo".to_string(),
                    context_length: 16385,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.5),
                    output_price: Some(1.5),
                },
            ],
        },
        // Anthropic - 9 models
        LlmProvider {
            id: "anthropic".to_string(),
            name: "Anthropic".to_string(),
            provider_type: "anthropic".to_string(),
            base_url: Some("https://api.anthropic.com/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "claude-opus-4-5-20250514".to_string(),
                    name: "Claude Opus 4.5".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: Some(15.0),
                    output_price: Some(75.0),
                },
                LlmModel {
                    id: "claude-opus-4-20241114".to_string(),
                    name: "Claude Opus 4".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: Some(15.0),
                    output_price: Some(75.0),
                },
                LlmModel {
                    id: "claude-sonnet-4-5-20250514".to_string(),
                    name: "Claude Sonnet 4.5".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: Some(3.0),
                    output_price: Some(15.0),
                },
                LlmModel {
                    id: "claude-3-5-sonnet-20241022".to_string(),
                    name: "Claude 3.5 Sonnet".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: Some(3.0),
                    output_price: Some(15.0),
                },
                LlmModel {
                    id: "claude-3-5-haiku-20241022".to_string(),
                    name: "Claude 3.5 Haiku".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: Some(1.0),
                    output_price: Some(5.0),
                },
                LlmModel {
                    id: "claude-3-opus-20240229".to_string(),
                    name: "Claude 3 Opus".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: Some(15.0),
                    output_price: Some(75.0),
                },
                LlmModel {
                    id: "claude-3-sonnet-20240229".to_string(),
                    name: "Claude 3 Sonnet".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: Some(3.0),
                    output_price: Some(15.0),
                },
                LlmModel {
                    id: "claude-3-haiku-20240307".to_string(),
                    name: "Claude 3 Haiku".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: Some(0.25),
                    output_price: Some(1.25),
                },
            ],
        },
        // Google Gemini - 9 models
        LlmProvider {
            id: "google".to_string(),
            name: "Google Gemini".to_string(),
            provider_type: "google".to_string(),
            base_url: Some("https://generativelanguage.googleapis.com/v1beta".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "gemini-2.0-flash-exp".to_string(),
                    name: "Gemini 2.0 Flash Experimental".to_string(),
                    context_length: 1000000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: Some(0.0),
                    output_price: Some(0.0),
                },
                LlmModel {
                    id: "gemini-2.0-flash".to_string(),
                    name: "Gemini 2.0 Flash".to_string(),
                    context_length: 1000000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: Some(0.0),
                    output_price: Some(0.0),
                },
                LlmModel {
                    id: "gemini-1.5-pro".to_string(),
                    name: "Gemini 1.5 Pro".to_string(),
                    context_length: 2000000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: Some(1.25),
                    output_price: Some(5.0),
                },
                LlmModel {
                    id: "gemini-1.5-flash".to_string(),
                    name: "Gemini 1.5 Flash".to_string(),
                    context_length: 1000000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: Some(0.075),
                    output_price: Some(0.3),
                },
                LlmModel {
                    id: "gemini-1.5-flash-8b".to_string(),
                    name: "Gemini 1.5 Flash 8B".to_string(),
                    context_length: 1000000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: Some(0.0375),
                    output_price: Some(0.15),
                },
                LlmModel {
                    id: "gemini-1.0-pro".to_string(),
                    name: "Gemini 1.0 Pro".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: Some(0.5),
                    output_price: Some(1.5),
                },
            ],
        },
        // Ollama (Local) - 19 models
        LlmProvider {
            id: "ollama".to_string(),
            name: "Ollama (Local)".to_string(),
            provider_type: "ollama".to_string(),
            base_url: Some("http://localhost:11434".to_string()),
            requires_api_key: false,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "llama3.3".to_string(),
                    name: "Llama 3.3".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "llama3.2".to_string(),
                    name: "Llama 3.2".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "llama3.1".to_string(),
                    name: "Llama 3.1".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "llama3".to_string(),
                    name: "Llama 3".to_string(),
                    context_length: 8192,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "llama2".to_string(),
                    name: "Llama 2".to_string(),
                    context_length: 4096,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "mistral".to_string(),
                    name: "Mistral".to_string(),
                    context_length: 8192,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "mixtral".to_string(),
                    name: "Mixtral".to_string(),
                    context_length: 32768,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "codellama".to_string(),
                    name: "Code Llama".to_string(),
                    context_length: 16384,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "qwen2.5".to_string(),
                    name: "Qwen 2.5".to_string(),
                    context_length: 32768,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "qwen2".to_string(),
                    name: "Qwen 2".to_string(),
                    context_length: 32768,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "phi4".to_string(),
                    name: "Phi-4".to_string(),
                    context_length: 4096,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "phi3".to_string(),
                    name: "Phi-3".to_string(),
                    context_length: 4096,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "gemma2".to_string(),
                    name: "Gemma 2".to_string(),
                    context_length: 8192,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "gemma".to_string(),
                    name: "Gemma".to_string(),
                    context_length: 8192,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "aya".to_string(),
                    name: "Aya".to_string(),
                    context_length: 8192,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "command-r".to_string(),
                    name: "Command R".to_string(),
                    context_length: 131072,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "command-r-plus".to_string(),
                    name: "Command R+".to_string(),
                    context_length: 131072,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
            ],
        },
        // DeepSeek - 4 models
        LlmProvider {
            id: "deepseek".to_string(),
            name: "DeepSeek".to_string(),
            provider_type: "openai".to_string(),
            base_url: Some("https://api.deepseek.com/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "deepseek-chat".to_string(),
                    name: "DeepSeek Chat".to_string(),
                    context_length: 64000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.14),
                    output_price: Some(0.28),
                },
                LlmModel {
                    id: "deepseek-coder".to_string(),
                    name: "DeepSeek Coder".to_string(),
                    context_length: 16000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.14),
                    output_price: Some(0.28),
                },
                LlmModel {
                    id: "deepseek-math".to_string(),
                    name: "DeepSeek Math".to_string(),
                    context_length: 8192,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.14),
                    output_price: Some(0.28),
                },
                LlmModel {
                    id: "deepseek-reasoner".to_string(),
                    name: "DeepSeek Reasoner".to_string(),
                    context_length: 64000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.0),
                    output_price: Some(0.0),
                },
            ],
        },
        // Groq - 8 models
        LlmProvider {
            id: "groq".to_string(),
            name: "Groq".to_string(),
            provider_type: "openai".to_string(),
            base_url: Some("https://api.groq.com/openai/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "llama-3.3-70b-versatile".to_string(),
                    name: "Llama 3.3 70B".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.58),
                    output_price: Some(0.73),
                },
                LlmModel {
                    id: "llama-3.1-70b-versatile".to_string(),
                    name: "Llama 3.1 70B".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.58),
                    output_price: Some(0.73),
                },
                LlmModel {
                    id: "llama-3.1-8b-instant".to_string(),
                    name: "Llama 3.1 8B".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.05),
                    output_price: Some(0.08),
                },
                LlmModel {
                    id: "mixtral-8x7b-32768".to_string(),
                    name: "Mixtral 8x7B".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.24),
                    output_price: Some(0.24),
                },
                LlmModel {
                    id: "gemma2-9b-it".to_string(),
                    name: "Gemma 2 9B".to_string(),
                    context_length: 8192,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.1),
                    output_price: Some(0.1),
                },
            ],
        },
        // Mistral AI - 6 models
        LlmProvider {
            id: "mistral".to_string(),
            name: "Mistral AI".to_string(),
            provider_type: "openai".to_string(),
            base_url: Some("https://api.mistral.ai/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "mistral-large-latest".to_string(),
                    name: "Mistral Large".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(2.0),
                    output_price: Some(6.0),
                },
                LlmModel {
                    id: "mistral-small-latest".to_string(),
                    name: "Mistral Small".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.2),
                    output_price: Some(0.6),
                },
                LlmModel {
                    id: "mistral-medium-latest".to_string(),
                    name: "Mistral Medium".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.5),
                    output_price: Some(1.5),
                },
                LlmModel {
                    id: "mistral-tiny".to_string(),
                    name: "Mistral Tiny".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.04),
                    output_price: Some(0.04),
                },
                LlmModel {
                    id: "codestral-latest".to_string(),
                    name: "Codestral".to_string(),
                    context_length: 32768,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.3),
                    output_price: Some(0.9),
                },
            ],
        },
        // Cohere - 5 models
        LlmProvider {
            id: "cohere".to_string(),
            name: "Cohere".to_string(),
            provider_type: "cohere".to_string(),
            base_url: Some("https://api.cohere.ai/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "command-r-plus".to_string(),
                    name: "Command R+".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(3.0),
                    output_price: Some(15.0),
                },
                LlmModel {
                    id: "command-r".to_string(),
                    name: "Command R".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.5),
                    output_price: Some(1.5),
                },
                LlmModel {
                    id: "command".to_string(),
                    name: "Command".to_string(),
                    context_length: 4096,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(1.0),
                    output_price: Some(3.0),
                },
                LlmModel {
                    id: "c4ai-aya-expanse".to_string(),
                    name: "C4AI Aya Expanse".to_string(),
                    context_length: 8192,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.5),
                    output_price: Some(0.5),
                },
            ],
        },
        // Meta Llama - 7 models
        LlmProvider {
            id: "meta".to_string(),
            name: "Meta Llama".to_string(),
            provider_type: "openai".to_string(),
            base_url: Some("https://api.meta.ai/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "llama-3.2-90b-vision".to_string(),
                    name: "Llama 3.2 90B Vision".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "llama-3.2-11b-vision".to_string(),
                    name: "Llama 3.2 11B Vision".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "llama-3.1-405b".to_string(),
                    name: "Llama 3.1 405B".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "llama-3.1-70b".to_string(),
                    name: "Llama 3.1 70B".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "llama-3.1-8b".to_string(),
                    name: "Llama 3.1 8B".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
            ],
        },
        // Fireworks AI - 6 models
        LlmProvider {
            id: "fireworks".to_string(),
            name: "Fireworks AI".to_string(),
            provider_type: "openai".to_string(),
            base_url: Some("https://api.fireworks.ai/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "llama-v3p3-405b".to_string(),
                    name: "Llama 3.3 405B".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(3.0),
                    output_price: Some(3.0),
                },
                LlmModel {
                    id: "llama-v3p1-70b-instruct".to_string(),
                    name: "Llama 3.1 70B".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.9),
                    output_price: Some(0.9),
                },
                LlmModel {
                    id: "llama-v3p1-8b-instruct".to_string(),
                    name: "Llama 3.1 8B".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.2),
                    output_price: Some(0.2),
                },
                LlmModel {
                    id: "qwen2p5-72b-instruct".to_string(),
                    name: "Qwen 2.5 72B".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.9),
                    output_price: Some(0.9),
                },
                LlmModel {
                    id: "mixtral-8x22b-instruct".to_string(),
                    name: "Mixtral 8x22B".to_string(),
                    context_length: 65536,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(1.2),
                    output_price: Some(1.2),
                },
            ],
        },
        // Perplexity - 6 models
        LlmProvider {
            id: "perplexity".to_string(),
            name: "Perplexity".to_string(),
            provider_type: "openai".to_string(),
            base_url: Some("https://api.perplexity.ai".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "llama-3.1-sonar-large-128k-online".to_string(),
                    name: "Sonar Large Online".to_string(),
                    context_length: 127072,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(1.0),
                    output_price: Some(1.0),
                },
                LlmModel {
                    id: "llama-3.1-sonar-small-128k-online".to_string(),
                    name: "Sonar Small Online".to_string(),
                    context_length: 127072,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.2),
                    output_price: Some(0.2),
                },
                LlmModel {
                    id: "llama-3-sonar-large-32k-online".to_string(),
                    name: "Llama 3 Sonar Large".to_string(),
                    context_length: 32000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(1.0),
                    output_price: Some(1.0),
                },
            ],
        },
        // Together AI - 8 models
        LlmProvider {
            id: "together".to_string(),
            name: "Together AI".to_string(),
            provider_type: "openai".to_string(),
            base_url: Some("https://api.together.ai/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "meta-llama/Llama-3.3-70B-Instruct".to_string(),
                    name: "Llama 3.3 70B".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.88),
                    output_price: Some(0.88),
                },
                LlmModel {
                    id: "meta-llama/Llama-3.1-405B-Instruct".to_string(),
                    name: "Llama 3.1 405B".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(3.5),
                    output_price: Some(3.5),
                },
                LlmModel {
                    id: "meta-llama/Llama-3.1-70B-Instruct".to_string(),
                    name: "Llama 3.1 70B".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.88),
                    output_price: Some(0.88),
                },
                LlmModel {
                    id: "mistralai/Mixtral-8x22B-Instruct-v0.1".to_string(),
                    name: "Mixtral 8x22B".to_string(),
                    context_length: 65536,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(1.2),
                    output_price: Some(1.2),
                },
                LlmModel {
                    id: "Qwen/Qwen2.5-72B-Instruct".to_string(),
                    name: "Qwen 2.5 72B".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.9),
                    output_price: Some(0.9),
                },
            ],
        },
        // Azure OpenAI - 6 models
        LlmProvider {
            id: "azure".to_string(),
            name: "Azure OpenAI".to_string(),
            provider_type: "openai".to_string(),
            base_url: None,
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "gpt-4o".to_string(),
                    name: "GPT-4o (Azure)".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "gpt-4o-mini".to_string(),
                    name: "GPT-4o Mini (Azure)".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "gpt-4-turbo".to_string(),
                    name: "GPT-4 Turbo (Azure)".to_string(),
                    context_length: 128000,
                    supports_function_calling: true,
                    supports_vision: true,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "gpt-4".to_string(),
                    name: "GPT-4 (Azure)".to_string(),
                    context_length: 8192,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "gpt-35-turbo".to_string(),
                    name: "GPT-3.5 Turbo (Azure)".to_string(),
                    context_length: 16385,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
            ],
        },
        // AWS Bedrock - 12 models
        LlmProvider {
            id: "aws".to_string(),
            name: "AWS Bedrock".to_string(),
            provider_type: "aws".to_string(),
            base_url: None,
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "anthropic.claude-3-5-sonnet-20241022-v2:0".to_string(),
                    name: "Claude 3.5 Sonnet".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "anthropic.claude-3-opus-20240229-v1:0".to_string(),
                    name: "Claude 3 Opus".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "anthropic.claude-3-sonnet-20240229-v1:0".to_string(),
                    name: "Claude 3 Sonnet".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "anthropic.claude-3-haiku-20240307-v1:0".to_string(),
                    name: "Claude 3 Haiku".to_string(),
                    context_length: 200000,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "meta.llama3.1-405b-instruct-v1:0".to_string(),
                    name: "Llama 3.1 405B".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "meta.llama3.1-70b-instruct-v1:0".to_string(),
                    name: "Llama 3.1 70B".to_string(),
                    context_length: 128000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "mistral.mixtral-8x7b-instruct-v0:1".to_string(),
                    name: "Mixtral 8x7B".to_string(),
                    context_length: 32768,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
                LlmModel {
                    id: "amazon.titan-text-express-v1".to_string(),
                    name: "Titan Text Express".to_string(),
                    context_length: 8192,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: None,
                    output_price: None,
                },
            ],
        },
        // xAI - 4 models
        LlmProvider {
            id: "xai".to_string(),
            name: "xAI".to_string(),
            provider_type: "openai".to_string(),
            base_url: Some("https://api.x.ai/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "grok-2".to_string(),
                    name: "Grok 2".to_string(),
                    context_length: 131072,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(2.0),
                    output_price: Some(10.0),
                },
                LlmModel {
                    id: "grok-2-vision".to_string(),
                    name: "Grok 2 Vision".to_string(),
                    context_length: 32768,
                    supports_function_calling: false,
                    supports_vision: true,
                    input_price: Some(2.0),
                    output_price: Some(10.0),
                },
                LlmModel {
                    id: "grok-beta".to_string(),
                    name: "Grok Beta".to_string(),
                    context_length: 131072,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(5.0),
                    output_price: Some(15.0),
                },
            ],
        },
        // MiniMax - 4 models
        LlmProvider {
            id: "minimax".to_string(),
            name: "MiniMax".to_string(),
            provider_type: "minimax".to_string(),
            base_url: Some("https://api.minimax.chat/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "MiniMax-M2.1".to_string(),
                    name: "MiniMax M2.1".to_string(),
                    context_length: 40000,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.1),
                    output_price: Some(0.1),
                },
                LlmModel {
                    id: "abab6.5s-chat".to_string(),
                    name: "Abab 6.5S".to_string(),
                    context_length: 245760,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.1),
                    output_price: Some(0.1),
                },
                LlmModel {
                    id: "abab5.5s-chat".to_string(),
                    name: "Abab 5.5S".to_string(),
                    context_length: 32768,
                    supports_function_calling: true,
                    supports_vision: false,
                    input_price: Some(0.1),
                    output_price: Some(0.1),
                },
            ],
        },
        // Moonshot - 4 models
        LlmProvider {
            id: "moonshot".to_string(),
            name: "Moonshot AI".to_string(),
            provider_type: "openai".to_string(),
            base_url: Some("https://api.moonshot.cn/v1".to_string()),
            requires_api_key: true,
            supports_streaming: true,
            models: vec![
                LlmModel {
                    id: "moonshot-v1-8k".to_string(),
                    name: "Moonshot V1 8K".to_string(),
                    context_length: 8192,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.12),
                    output_price: Some(0.12),
                },
                LlmModel {
                    id: "moonshot-v1-32k".to_string(),
                    name: "Moonshot V1 32K".to_string(),
                    context_length: 32768,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.12),
                    output_price: Some(0.12),
                },
                LlmModel {
                    id: "moonshot-v1-128k".to_string(),
                    name: "Moonshot V1 128K".to_string(),
                    context_length: 131072,
                    supports_function_calling: false,
                    supports_vision: false,
                    input_price: Some(0.12),
                    output_price: Some(0.12),
                },
            ],
        },
    ]
}

pub fn get_model_count() -> usize {
    get_providers().iter().map(|p| p.models.len()).sum()
}

pub async fn call_llm(
    user_message: &str,
    agent: &Agent,
    config: &LlmConfig,
) -> Result<String, String> {
    let system_message = &agent.system_prompt;

    tracing::info!(
        "Calling LLM: provider={}, model={}, agent={}",
        config.provider,
        config.model,
        agent.name
    );

    match config.provider.as_str() {
        "openai" | "azure" | "together" | "groq" | "deepseek" | "perplexity" | "fireworks" | "xai" | "moonshot" => {
            call_openai_compatible(user_message, system_message, config).await
        }
        "anthropic" => call_anthropic(user_message, system_message, config).await,
        "google" => call_google(user_message, system_message, config).await,
        "ollama" | "local" => call_ollama(user_message, system_message, config).await,
        _ => Ok(format!(
            "LLM provider '{}' is not yet implemented. Please configure a supported provider in Settings.",
            config.provider
        )),
    }
}

async fn call_openai_compatible(
    user_message: &str,
    system_message: &str,
    config: &LlmConfig,
) -> Result<String, String> {
    let base_url = config
        .base_url
        .as_deref()
        .unwrap_or("https://api.openai.com/v1");

    if config.api_key.is_empty() {
        return Ok("API key not configured. Please add your API key in Settings.".to_string());
    }

    let client = reqwest::Client::new();

    #[derive(Serialize)]
    struct Request {
        model: String,
        messages: Vec<Message>,
        temperature: f32,
        max_tokens: u32,
    }

    #[derive(Serialize)]
    struct Message {
        role: String,
        content: String,
    }

    let request = Request {
        model: config.model.clone(),
        messages: vec![
            Message {
                role: "system".to_string(),
                content: system_message.to_string(),
            },
            Message {
                role: "user".to_string(),
                content: user_message.to_string(),
            },
        ],
        temperature: config.temperature,
        max_tokens: config.max_tokens,
    };

    let url = format!("{}/chat/completions", base_url);

    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        tracing::error!("API error: {} - {}", status, text);
        return Err(format!("API error: {}", status));
    }

    #[derive(Deserialize)]
    struct Response {
        choices: Vec<Choice>,
    }

    #[derive(Deserialize)]
    struct Choice {
        message: ResponseMessage,
    }

    #[derive(Deserialize)]
    struct ResponseMessage {
        content: String,
    }

    let response_json: Response = response.json().await.map_err(|e| e.to_string())?;

    Ok(response_json
        .choices
        .first()
        .map(|c| c.message.content.clone())
        .unwrap_or_else(|| "No response".to_string()))
}

async fn call_anthropic(
    user_message: &str,
    system_message: &str,
    config: &LlmConfig,
) -> Result<String, String> {
    if config.api_key.is_empty() {
        return Ok(
            "API key not configured. Please add your Anthropic API key in Settings.".to_string(),
        );
    }

    let client = reqwest::Client::new();

    #[derive(Serialize)]
    struct Request {
        model: String,
        max_tokens: u32,
        system: String,
        messages: Vec<Message>,
    }

    #[derive(Serialize)]
    struct Message {
        role: String,
        content: String,
    }

    let request = Request {
        model: config.model.clone(),
        max_tokens: config.max_tokens,
        system: system_message.to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: user_message.to_string(),
        }],
    };

    let response = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", &config.api_key)
        .header("anthropic-version", "2023-06-01")
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        tracing::error!("Anthropic API error: {} - {}", status, text);
        return Err(format!("API error: {}", status));
    }

    #[derive(Deserialize)]
    struct Response {
        content: Vec<Content>,
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    struct Content {
        text: Option<String>,
    }

    let response_json: Response = response.json().await.map_err(|e| e.to_string())?;

    Ok(response_json
        .content
        .first()
        .and_then(|c| c.text.clone())
        .unwrap_or_else(|| "No response".to_string()))
}

async fn call_google(
    user_message: &str,
    system_message: &str,
    config: &LlmConfig,
) -> Result<String, String> {
    if config.api_key.is_empty() {
        return Ok(
            "API key not configured. Please add your Google AI API key in Settings.".to_string(),
        );
    }

    let combined_message = format!("{}\n\nUser: {}", system_message, user_message);

    let client = reqwest::Client::new();

    #[derive(Serialize)]
    struct Request {
        contents: Vec<Content>,
        generation_config: Config,
    }

    #[derive(Serialize)]
    struct Content {
        parts: Vec<Part>,
    }

    #[derive(Serialize)]
    struct Part {
        text: String,
    }

    #[derive(Serialize)]
    struct Config {
        temperature: f32,
        max_output_tokens: u32,
    }

    let request = Request {
        contents: vec![Content {
            parts: vec![Part {
                text: combined_message,
            }],
        }],
        generation_config: Config {
            temperature: config.temperature,
            max_output_tokens: config.max_tokens,
        },
    };

    let base_url = config
        .base_url
        .as_deref()
        .unwrap_or("https://generativelanguage.googleapis.com/v1beta");
    let url = format!(
        "{}/models/{}:generateContent?key={}",
        base_url, config.model, config.api_key
    );

    let response = client
        .post(&url)
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        tracing::error!("Google API error: {} - {}", status, text);
        return Err(format!("API error: {}", status));
    }

    #[derive(Deserialize)]
    struct Response {
        candidates: Vec<Candidate>,
    }

    #[derive(Deserialize)]
    struct Candidate {
        content: ResponseContent,
    }

    #[derive(Deserialize)]
    struct ResponseContent {
        parts: Vec<ResponsePart>,
    }

    #[derive(Deserialize)]
    struct ResponsePart {
        text: String,
    }

    let response_json: Response = response.json().await.map_err(|e| e.to_string())?;

    Ok(response_json
        .candidates
        .first()
        .map(|c| {
            c.content
                .parts
                .iter()
                .map(|p| p.text.clone())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_else(|| "No response".to_string()))
}

async fn call_ollama(
    user_message: &str,
    system_message: &str,
    config: &LlmConfig,
) -> Result<String, String> {
    let base_url = config
        .base_url
        .as_deref()
        .unwrap_or("http://localhost:11434");

    let client = reqwest::Client::new();

    #[derive(Serialize)]
    struct Request {
        model: String,
        messages: Vec<Message>,
        stream: bool,
    }

    #[derive(Serialize)]
    struct Message {
        role: String,
        content: String,
    }

    let request = Request {
        model: config.model.clone(),
        messages: vec![
            Message {
                role: "system".to_string(),
                content: system_message.to_string(),
            },
            Message {
                role: "user".to_string(),
                content: user_message.to_string(),
            },
        ],
        stream: false,
    };

    let url = format!("{}/api/chat", base_url);

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        tracing::error!("Ollama API error: {} - {}", status, text);
        return Err(format!(
            "API error: {}. Make sure Ollama is running locally.",
            status
        ));
    }

    #[derive(Deserialize)]
    struct Response {
        message: ResponseMessage,
    }

    #[derive(Deserialize)]
    struct ResponseMessage {
        content: String,
    }

    let response_json: Response = response.json().await.map_err(|e| e.to_string())?;

    Ok(response_json.message.content)
}
