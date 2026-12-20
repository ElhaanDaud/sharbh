//! Pure-Rust RFC 8785 JSON Canonicalization Scheme (JCS).

use crate::KernelError;
use serde_json::Value;

/// Serializes `value` into deterministic RFC 8785 canonical JSON.
pub fn to_jcs(value: &Value) -> Result<String, KernelError> {
    let mut out = String::new();
    write_value(value, &mut out)?;
    Ok(out)
}

/// Parses and canonicalizes a JSON string according to RFC 8785.
pub fn canonicalize_json_str(raw: &str) -> Result<String, KernelError> {
    let val: Value = serde_json::from_str(raw)
        .map_err(|e| KernelError::Storage(format!("invalid json for jcs: {e}")))?;
    to_jcs(&val)
}

fn write_value(value: &Value, out: &mut String) -> Result<(), KernelError> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(num) => {
            if let Some(i) = num.as_i64() {
                out.push_str(&i.to_string());
            } else if let Some(u) = num.as_u64() {
                out.push_str(&u.to_string());
            } else if let Some(f) = num.as_f64() {
                if !f.is_finite() {
                    return Err(KernelError::Storage("non-finite float in jcs".into()));
                }
                if f == 0.0 {
                    out.push('0');
                } else {
                    out.push_str(
                        &serde_json::to_string(&f).map_err(|e| {
                            KernelError::Storage(format!("float format error: {e}"))
                        })?,
                    );
                }
            } else {
                return Err(KernelError::Storage("unsupported json number".into()));
            }
        }
        Value::String(s) => write_escaped_string(s, out),
        Value::Array(items) => {
            out.push('[');
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                write_value(item, out)?;
            }
            out.push(']');
        }
        Value::Object(map) => {
            let mut entries: Vec<(&String, &Value)> = map.iter().collect();
            // RFC 8785 Section 3.2.3: sort object property names by UTF-16 code units.
            entries.sort_by(|(a, _), (b, _)| a.encode_utf16().cmp(b.encode_utf16()));
            out.push('{');
            for (idx, (key, val)) in entries.into_iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                write_escaped_string(key, out);
                out.push(':');
                write_value(val, out)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

fn write_escaped_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
