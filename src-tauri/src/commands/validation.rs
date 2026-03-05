use crate::commands::models::{ValidationError, ValidationResult, ValidationSeverity};

pub fn validate_json(content: &str) -> ValidationResult {
    match serde_json::from_str::<serde_json::Value>(content) {
        Ok(value) => {
            let errors = validate_i18n_structure(&value, "");

            ValidationResult {
                valid: errors
                    .iter()
                    .all(|e| e.severity != ValidationSeverity::Error),
                errors,
            }
        }
        Err(e) => {
            let (line, column) = (Some(e.line()), e.column());

            ValidationResult {
                valid: false,
                errors: vec![ValidationError {
                    line,
                    column: Some(column),
                    message: format!("JSON parse error: {}", e),
                    severity: ValidationSeverity::Error,
                }],
            }
        }
    }
}

fn validate_i18n_structure(value: &serde_json::Value, key_path: &str) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    match value {
        serde_json::Value::Object(map) => {
            for (key, val) in map {
                let new_path = if key_path.is_empty() {
                    key.clone()
                } else {
                    format!("{}.{}", key_path, key)
                };

                errors.extend(validate_i18n_structure(val, &new_path));
            }
        }
        serde_json::Value::String(s) => {
            if s.is_empty() {
                errors.push(ValidationError {
                    line: None,
                    column: None,
                    message: format!("Empty translation value at '{}'", key_path),
                    severity: ValidationSeverity::Warning,
                });
            }

            if s.contains("{{") && !s.contains("}}") || !s.contains("{{") && s.contains("}}") {
                errors.push(ValidationError {
                    line: None,
                    column: None,
                    message: format!("Unmatched interpolation braces at '{}'", key_path),
                    severity: ValidationSeverity::Warning,
                });
            }

            if s.contains("<") && s.contains(">") {
                if !s.contains("</") && !s.contains("/>") {
                    errors.push(ValidationError {
                        line: None,
                        column: None,
                        message: format!("Possible unclosed HTML tag at '{}'", key_path),
                        severity: ValidationSeverity::Info,
                    });
                }
            }
        }
        serde_json::Value::Array(arr) => {
            for (i, item) in arr.iter().enumerate() {
                let new_path = format!("{}[{}]", key_path, i);
                errors.extend(validate_i18n_structure(item, &new_path));
            }
        }
        serde_json::Value::Number(_) | serde_json::Value::Bool(_) | serde_json::Value::Null => {
            errors.push(ValidationError {
                line: None,
                column: None,
                message: format!("Non-string value at '{}'", key_path),
                severity: ValidationSeverity::Info,
            });
        }
    }

    errors
}
