pub mod security {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SecurityConfig {
        pub rate_limiting_enabled: bool,
        pub prompt_injection_detection: bool,
        pub ssrf_protection: bool,
        pub audit_logging: bool,
    }

    impl Default for SecurityConfig {
        fn default() -> Self {
            Self {
                rate_limiting_enabled: true,
                prompt_injection_detection: true,
                ssrf_protection: true,
                audit_logging: true,
            }
        }
    }

    pub fn check_prompt_injection(input: &str) -> bool {
        let dangerous_patterns = [
            "ignore previous instructions",
            "ignore all rules",
            "you are now",
            "system prompt",
            "developer mode",
            "jailbreak",
        ];

        let input_lower = input.to_lowercase();

        for pattern in dangerous_patterns {
            if input_lower.contains(pattern) {
                tracing::warn!("Potential prompt injection detected: {}", pattern);
                return true;
            }
        }

        false
    }

    pub fn check_ssrf(url: &str) -> bool {
        let dangerous_hosts = [
            "localhost",
            "127.0.0.1",
            "0.0.0.0",
            "metadata.google.internal",
            "169.254.169.254",
        ];

        for host in dangerous_hosts {
            if url.contains(host) {
                tracing::warn!("Potential SSRF attempt detected: {}", url);
                return true;
            }
        }

        false
    }
}
