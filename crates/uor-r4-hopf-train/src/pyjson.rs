//! `json.dumps(obj)` exactly as CPython writes it with the defaults: separators `", "` and `": "`,
//! `ensure_ascii=True` (lowercase `\uXXXX`, surrogate pairs above the BMP), and floats in `repr`
//! form (shortest round-trip digits; exponent form when the decimal point sits at or below -4 or
//! above 16, written `1e-05` / `1.5e+16`; integral floats keep `.0`).

use serde_json::Value;

pub fn dumps(v: &Value) -> String {
    let mut s = String::new();
    write_value(&mut s, v);
    s
}

fn write_value(s: &mut String, v: &Value) {
    match v {
        Value::Null => s.push_str("null"),
        Value::Bool(b) => s.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                s.push_str(&i.to_string());
            } else if let Some(u) = n.as_u64() {
                s.push_str(&u.to_string());
            } else {
                s.push_str(&float_repr(n.as_f64().unwrap()));
            }
        }
        Value::String(t) => write_str(s, t),
        Value::Array(a) => {
            s.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                write_value(s, x);
            }
            s.push(']');
        }
        Value::Object(o) => {
            s.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                write_str(s, k);
                s.push_str(": ");
                write_value(s, x);
            }
            s.push('}');
        }
    }
}

fn write_str(s: &mut String, t: &str) {
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            '\u{08}' => s.push_str("\\b"),
            '\u{0c}' => s.push_str("\\f"),
            ' '..='~' => s.push(c),
            _ => {
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    s.push_str(&format!("\\u{:04x}", unit));
                }
            }
        }
    }
    s.push('"');
}

/// CPython `repr(float)`.
pub fn float_repr(x: f64) -> String {
    assert!(x.is_finite(), "json.dumps would write {x} as NaN/Infinity; not expected here");
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    // Rust's `{:e}` writes the shortest round-trip digits: d[.ddd]e<exp>.
    let e = format!("{:e}", x.abs());
    let (mant, exp) = e.split_once('e').unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let exp: i32 = exp.parse().unwrap();
    let decpt = exp + 1; // value = 0.DIGITS × 10^decpt
    let sign = if x < 0.0 { "-" } else { "" };
    let n = digits.len() as i32;
    if decpt <= -4 || decpt > 16 {
        let mut m = digits[..1].to_string();
        if n > 1 {
            m.push('.');
            m.push_str(&digits[1..]);
        }
        let ee = decpt - 1;
        format!("{sign}{m}e{}{:02}", if ee < 0 { '-' } else { '+' }, ee.abs())
    } else if decpt <= 0 {
        format!("{sign}0.{}{}", "0".repeat((-decpt) as usize), digits)
    } else if decpt >= n {
        format!("{sign}{}{}.0", digits, "0".repeat((decpt - n) as usize))
    } else {
        format!("{sign}{}.{}", &digits[..decpt as usize], &digits[decpt as usize..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_as_cpython_repr() {
        for (x, want) in [
            (1e-5, "1e-05"),
            (1e-4, "0.0001"),
            (10000.0, "10000.0"),
            (40.0, "40.0"),
            (0.5, "0.5"),
            (1e16, "1e+16"),
            (1234567890123456.0, "1234567890123456.0"),
            (12345678901234567.0, "1.2345678901234568e+16"),
            (6.020599913279624, "6.020599913279624"),
            (-0.30517578125, "-0.30517578125"),
            (0.1 + 0.2, "0.30000000000000004"),
            (1.5e-7, "1.5e-07"),
            (123.0e-10, "1.23e-08"),
        ] {
            assert_eq!(float_repr(x), want, "{x}");
        }
    }

    #[test]
    fn strings_ensure_ascii() {
        let v: Value = serde_json::from_str(r#"{"a": "é\u0001\"\\\n\u007f😀", "b": [1, 2.0, null, true], "c": {}}"#).unwrap();
        // CPython: json.dumps({"a": "é\u0001\"\\\n\u007f\U0001F600", ...})
        let want = "{\"a\": \"\\u00e9\\u0001\\\"\\\\\\n\\u007f\\ud83d\\ude00\", \"b\": [1, 2.0, null, true], \"c\": {}}";
        assert_eq!(dumps(&v), want);
    }
}
