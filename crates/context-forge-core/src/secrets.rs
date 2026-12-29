use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use crate::model::{ExclusionCategory, ExclusionInfo, RedactionFinding};

pub const REDACTION_DISCLAIMER: &str = "Automated secret detection is best-effort and cannot guarantee every sensitive value is caught. Review exported context carefully before sharing with any AI provider or third party.";

struct SecretRule {
    category: &'static str,
    placeholder: &'static str,
    regex: Regex,
    /// If true, replace only capture group 2 while preserving group 1 (prefix) and group 3 (suffix).
    keep_assignment_prefix: bool,
}

static SECRET_RULES: LazyLock<Vec<SecretRule>> = LazyLock::new(|| {
    vec![
        // Private key PEM blocks (multiline)
        SecretRule {
            category: "PRIVATE_KEY",
            placeholder: "[REDACTED:PRIVATE_KEY]",
            regex: Regex::new(
                r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
            )
            .expect("valid regex"),
            keep_assignment_prefix: false,
        },
        // AWS access key IDs
        SecretRule {
            category: "AWS_ACCESS_KEY",
            placeholder: "[REDACTED:AWS_ACCESS_KEY]",
            regex: Regex::new(r"\b(?:AKIA|ASIA|ABIA|ACCA)[0-9A-Z]{16}\b").expect("valid regex"),
            keep_assignment_prefix: false,
        },
        // GitHub tokens (classic & fine-grained)
        SecretRule {
            category: "GITHUB_TOKEN",
            placeholder: "[REDACTED:GITHUB_TOKEN]",
            regex: Regex::new(r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{30,255}\b|\bgithub_pat_[A-Za-z0-9_]{30,255}\b")
                .expect("valid regex"),
            keep_assignment_prefix: false,
        },
        // OpenAI / Anthropic / Stripe-style API keys
        SecretRule {
            category: "API_KEY",
            placeholder: "[REDACTED:API_KEY]",
            regex: Regex::new(r"\b(?:sk-ant-[A-Za-z0-9\-_]{20,}|sk-(?:proj-)?[A-Za-z0-9\-_]{20,}|AIza[0-9A-Za-z\-_]{35}|rk_live_[0-9A-Za-z]{20,}|sk_live_[0-9A-Za-z]{20,})\b")
                .expect("valid regex"),
            keep_assignment_prefix: false,
        },
        // Slack tokens
        SecretRule {
            category: "SLACK_TOKEN",
            placeholder: "[REDACTED:SLACK_TOKEN]",
            regex: Regex::new(r"\bxox[baprs]-[0-9A-Za-z\-]{10,}\b").expect("valid regex"),
            keep_assignment_prefix: false,
        },
        // JWT tokens (3 base64url segments starting with eyJ)
        SecretRule {
            category: "JWT",
            placeholder: "[REDACTED:JWT]",
            regex: Regex::new(r"\beyJ[A-Za-z0-9_\-]{10,}\.eyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}\b")
                .expect("valid regex"),
            keep_assignment_prefix: false,
        },
        // Bearer tokens in headers/configs (skip placeholders like YOUR_TOKEN)
        SecretRule {
            category: "BEARER_TOKEN",
            placeholder: "[REDACTED:BEARER_TOKEN]",
            regex: Regex::new(r"(?i)(Bearer\s+)([A-Za-z0-9\._\-]{20,})()")
                .expect("valid regex"),
            keep_assignment_prefix: true,
        },
        // Database / service URLs with embedded passwords
        SecretRule {
            category: "CONNECTION_SECRET",
            placeholder: "[REDACTED:CONNECTION_SECRET]",
            regex: Regex::new(r#"((?:postgres|postgresql|mysql|mongodb|redis|amqp)://[^:\s/]+:)([^@\s'"`]{4,})(@)"#)
                .expect("valid regex"),
            keep_assignment_prefix: true,
        },
        // Generic sensitive assignments: api_key = "value", PASSWORD: 'value', token="value"
        SecretRule {
            category: "CREDENTIAL_ASSIGNMENT",
            placeholder: "[REDACTED:CREDENTIAL]",
            regex: Regex::new(
                r#"(?i)((?:api[_\-]?key|secret[_\-]?key|client[_\-]?secret|access[_\-]?token|auth[_\-]?token|private[_\-]?key|password|passwd|db[_\-]?password)\s*[:=]\s*["'])([^"'\r\n]{8,})(["'])"#,
            )
            .expect("valid regex"),
            keep_assignment_prefix: true,
        },
    ]
});

/// Check if a file path is an obvious sensitive/secret file that must be excluded by default.
pub fn check_secret_path(rel_path: &str) -> Option<ExclusionInfo> {
    let lower = rel_path.to_lowercase();
    let file_name = Path::new(&lower)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    // Allow explicit safe example templates
    let is_safe_example = file_name.ends_with(".example")
        || file_name.ends_with(".sample")
        || file_name.ends_with(".template")
        || file_name.ends_with(".dist");

    if !is_safe_example
        && (file_name == ".env" || file_name.starts_with(".env.") || file_name.ends_with(".env"))
    {
        return Some(ExclusionInfo {
            category: ExclusionCategory::SecretPath,
            reason: "Environment file may contain secrets; excluded by default".to_string(),
            rule_source: Some("built-in:secret_paths".to_string()),
            overridable: true,
        });
    }

    let sensitive_exact = [
        "id_rsa",
        "id_dsa",
        "id_ecdsa",
        "id_ed25519",
        ".npmrc",
        ".pypirc",
        ".netrc",
        ".htpasswd",
        ".dockercfg",
        "credentials.json",
        "service-account.json",
        "service_account.json",
        "google-services.json",
        "secrets.yaml",
        "secrets.yml",
        "secrets.json",
        "secrets.toml",
        "master.key",
        "terraform.tfstate",
        "terraform.tfstate.backup",
        "kubeconfig",
    ];
    if sensitive_exact.contains(&file_name.as_str()) {
        return Some(ExclusionInfo {
            category: ExclusionCategory::SecretPath,
            reason: format!("Sensitive credential/key file ({file_name}) excluded by default"),
            rule_source: Some("built-in:secret_paths".to_string()),
            overridable: true,
        });
    }

    let sensitive_exts = ["pem", "key", "p12", "pfx", "jks", "keystore", "kdbx", "ppk"];
    if let Some(ext) = Path::new(&file_name).extension().and_then(|e| e.to_str())
        && sensitive_exts.contains(&ext)
        && !is_safe_example
    {
        return Some(ExclusionInfo {
            category: ExclusionCategory::SecretPath,
            reason: format!("Private key/certificate store (.{ext}) excluded by default"),
            rule_source: Some("built-in:secret_paths".to_string()),
            overridable: true,
        });
    }

    if lower.contains("/.ssh/")
        || lower.starts_with(".ssh/")
        || lower.contains("/.aws/")
        || lower.starts_with(".aws/")
        || lower.contains("/.gnupg/")
        || lower.starts_with(".gnupg/")
    {
        return Some(ExclusionInfo {
            category: ExclusionCategory::SecretPath,
            reason: "Credential directory excluded by default".to_string(),
            rule_source: Some("built-in:secret_paths".to_string()),
            overridable: true,
        });
    }

    None
}

fn is_likely_placeholder(value: &str) -> bool {
    let lower = value.to_lowercase();
    if lower.starts_with("[redacted:") {
        return true;
    }
    let markers = [
        "example",
        "placeholder",
        "your_",
        "your-",
        "replace_me",
        "changeme",
        "change_me",
        "dummy",
        "todo",
        "<your",
        "${",
        "{{",
        "process.env",
        "env::var",
        "xxxx",
        "****",
        "00000000",
        "sample_",
        "fake_",
        "test_only",
    ];
    markers.iter().any(|m| lower.contains(m))
}

/// Redact sensitive patterns from text without ever returning or logging the original matched secret.
pub fn redact_text(rel_path: &str, input: &str) -> (String, Vec<RedactionFinding>) {
    let mut output = input.to_string();
    let mut findings: Vec<RedactionFinding> = Vec::new();

    for rule in SECRET_RULES.iter() {
        let mut rule_hits: Vec<usize> = Vec::new();
        let replaced = rule
            .regex
            .replace_all(&output, |caps: &regex::Captures<'_>| {
                let whole = caps.get(0).unwrap();
                let target_val = if rule.keep_assignment_prefix {
                    caps.get(2).map(|m| m.as_str()).unwrap_or("")
                } else {
                    whole.as_str()
                };

                // Skip obvious harmless placeholders for generic/bearer rules
                if matches!(
                    rule.category,
                    "CREDENTIAL_ASSIGNMENT" | "BEARER_TOKEN" | "CONNECTION_SECRET"
                ) && is_likely_placeholder(target_val)
                {
                    return whole.as_str().to_string();
                }

                // Compute 1-based line number from match start
                let line_no = output[..whole.start()]
                    .bytes()
                    .filter(|&b| b == b'\n')
                    .count()
                    + 1;
                rule_hits.push(line_no);

                if rule.keep_assignment_prefix {
                    let prefix = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                    let suffix = caps.get(3).map(|m| m.as_str()).unwrap_or("");
                    format!("{prefix}{}{suffix}", rule.placeholder)
                } else {
                    rule.placeholder.to_string()
                }
            })
            .into_owned();

        if !rule_hits.is_empty() {
            // Group by line for compact, reviewable findings (never store original secret!)
            let mut by_line: std::collections::BTreeMap<usize, usize> =
                std::collections::BTreeMap::new();
            for l in rule_hits {
                *by_line.entry(l).or_insert(0) += 1;
            }
            for (line, count) in by_line {
                findings.push(RedactionFinding {
                    category: rule.category.to_string(),
                    placeholder: rule.placeholder.to_string(),
                    rel_path: rel_path.to_string(),
                    line,
                    count,
                });
            }
            output = replaced;
        }
    }

    findings.sort_by_key(|f| (f.line, f.category.clone()));
    (output, findings)
}

/// Fast secret count check (does not allocate replacement string if clean).
pub fn count_secret_findings(rel_path: &str, input: &str) -> usize {
    let (_, findings) = redact_text(rel_path, input);
    findings.iter().map(|f| f.count).sum()
}
