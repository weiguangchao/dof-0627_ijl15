#[cfg(any(windows, test))]
use std::fmt;
#[cfg(any(windows, test))]
use std::fs;
#[cfg(any(windows, test))]
use std::path::Path;

#[cfg(any(windows, test))]
const LAUNCHER_CONFIG_FILE: &str = "dof-launcher.json";
#[cfg(any(windows, test))]
pub(crate) const MAX_HOST_LEN: usize = 63;

#[cfg(any(windows, test))]
pub(crate) const DEFAULT_RAPID_FIRE_HALF_PERIOD_MS: u64 = 25;
#[cfg(any(windows, test))]
pub(crate) const MIN_RAPID_FIRE_HALF_PERIOD_MS: u64 = 15;
#[cfg(any(windows, test))]
pub(crate) const MAX_RAPID_FIRE_HALF_PERIOD_MS: u64 = 100;
#[cfg(any(windows, test))]
pub(crate) const MAX_RAPID_FIRE_KEYS: usize = 5;
#[cfg(any(windows, test))]
pub(crate) const MAX_PICKUP_CODES: usize = 12;

#[cfg(any(windows, test))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RapidFireConfig {
    pub(crate) enabled: bool,
    pub(crate) keys: Vec<char>,
    pub(crate) half_period_ms: u64,
}

#[cfg(any(windows, test))]
impl Default for RapidFireConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            keys: vec!['X'],
            half_period_ms: DEFAULT_RAPID_FIRE_HALF_PERIOD_MS,
        }
    }
}

/// Which drops auto pickup reaches: the whole room, or only what the character stands on.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum PickupRange {
    #[default]
    Room,
    Foot,
}

#[cfg(any(windows, test))]
impl PickupRange {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Room => "room",
            Self::Foot => "foot",
        }
    }
}

#[cfg(any(windows, test))]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct AutoPickupConfig {
    pub(crate) enabled: bool,
    pub(crate) range: PickupRange,
    /// Pick only the items listed in `codes`.
    pub(crate) codes_only: bool,
    /// Item codes as used by `Script.pvf`; `0` is gold.
    pub(crate) codes: Vec<u32>,
}

#[cfg(any(windows, test))]
impl fmt::Display for AutoPickupConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "enabled={}, range={}, codes_only={}, codes={:?}",
            self.enabled,
            self.range.as_str(),
            self.codes_only,
            self.codes
        )
    }
}

#[cfg(any(windows, test))]
pub(crate) fn load_server_host(base_dir: &Path) -> Result<String, String> {
    let config_path = base_dir.join(LAUNCHER_CONFIG_FILE);
    let content = fs::read_to_string(&config_path)
        .map_err(|err| format!("failed to read {}: {err}", config_path.display()))?;

    let host = extract_json_string_field(&content, "ip")
        .ok_or_else(|| format!("missing string field \"ip\" in {}", config_path.display()))?;

    validate_host(&host)?;
    Ok(host)
}

#[cfg(any(windows, test))]
pub(crate) fn load_rapid_fire_config(base_dir: &Path) -> RapidFireConfig {
    let config_path = base_dir.join(LAUNCHER_CONFIG_FILE);
    let Ok(content) = fs::read_to_string(&config_path) else {
        return RapidFireConfig::default();
    };

    let raw_keys = extract_json_string_array_field(&content, "rapid_fire_keys")
        .or_else(|| extract_json_string_array_field(&content, "连发按键组"));

    let keys = match raw_keys {
        Some(items) => parse_rapid_fire_key_list(&items),
        None => vec!['X'],
    };

    let enabled = extract_json_bool_field(&content, "rapid_fire_enabled").unwrap_or(true);
    let half_period_ms = extract_json_u64_field(&content, "rapid_fire_half_period_ms")
        .map_or(DEFAULT_RAPID_FIRE_HALF_PERIOD_MS, |v| {
            v.clamp(MIN_RAPID_FIRE_HALF_PERIOD_MS, MAX_RAPID_FIRE_HALF_PERIOD_MS)
        });

    RapidFireConfig {
        enabled,
        keys,
        half_period_ms,
    }
}

/// Persists rapid-fire settings into `dof-launcher.json` while preserving all existing fields
/// (`ip`, `port`, `accounts`, etc.).
#[cfg(any(windows, test))]
pub(crate) fn save_rapid_fire_config(base_dir: &Path, cfg: &RapidFireConfig) -> Result<(), String> {
    let config_path = base_dir.join(LAUNCHER_CONFIG_FILE);
    let existing = fs::read_to_string(&config_path).unwrap_or_else(|_| "{}".to_owned());
    let updated = upsert_rapid_fire_fields(&existing, cfg);
    fs::write(&config_path, updated)
        .map_err(|err| format!("failed to write {}: {err}", config_path.display()))
}

#[cfg(any(windows, test))]
pub(crate) fn load_auto_pickup_config(base_dir: &Path) -> AutoPickupConfig {
    match fs::read_to_string(base_dir.join(LAUNCHER_CONFIG_FILE)) {
        Ok(content) => parse_auto_pickup_fields(&content),
        Err(_) => AutoPickupConfig::default(),
    }
}

#[cfg(any(windows, test))]
fn parse_auto_pickup_fields(json: &str) -> AutoPickupConfig {
    let range = match extract_json_string_field(json, "auto_pickup_range").as_deref() {
        Some("foot") => PickupRange::Foot,
        _ => PickupRange::Room,
    };
    let mut codes = Vec::new();
    for code in extract_json_u32_array_field(json, "auto_pickup_codes").unwrap_or_default() {
        if codes.len() < MAX_PICKUP_CODES && !codes.contains(&code) {
            codes.push(code);
        }
    }
    AutoPickupConfig {
        enabled: extract_json_bool_field(json, "auto_pickup_enabled").unwrap_or(false),
        range,
        codes_only: extract_json_bool_field(json, "auto_pickup_codes_only").unwrap_or(false),
        codes,
    }
}

/// Persists auto pickup settings into `dof-launcher.json` while preserving all other fields.
#[cfg(any(windows, test))]
pub(crate) fn save_auto_pickup_config(
    base_dir: &Path,
    cfg: &AutoPickupConfig,
) -> Result<(), String> {
    let config_path = base_dir.join(LAUNCHER_CONFIG_FILE);
    let existing = fs::read_to_string(&config_path).unwrap_or_else(|_| "{}".to_owned());
    fs::write(&config_path, upsert_auto_pickup_fields(&existing, cfg))
        .map_err(|err| format!("failed to write {}: {err}", config_path.display()))
}

#[cfg(any(windows, test))]
fn upsert_auto_pickup_fields(json: &str, cfg: &AutoPickupConfig) -> String {
    let codes: Vec<String> = cfg.codes.iter().map(u32::to_string).collect();
    let fields = [
        ("auto_pickup_enabled", cfg.enabled.to_string()),
        ("auto_pickup_range", format!("\"{}\"", cfg.range.as_str())),
        ("auto_pickup_codes_only", cfg.codes_only.to_string()),
        ("auto_pickup_codes", format!("[{}]", codes.join(","))),
    ];
    fields
        .iter()
        .fold(json.to_owned(), |out, (key, raw_value)| {
            upsert_top_level_json_field(&out, key, raw_value)
        })
}

#[cfg(any(windows, test))]
fn upsert_rapid_fire_fields(json: &str, cfg: &RapidFireConfig) -> String {
    let mut keys_json = String::from("[");
    for (idx, ch) in cfg.keys.iter().enumerate() {
        if idx > 0 {
            keys_json.push(',');
        }
        keys_json.push('"');
        keys_json.push(ch.to_ascii_uppercase());
        keys_json.push('"');
    }
    keys_json.push(']');

    let mut out = json.to_owned();
    out = upsert_top_level_json_field(&out, "rapid_fire_enabled", &cfg.enabled.to_string());
    out = upsert_top_level_json_field(
        &out,
        "rapid_fire_half_period_ms",
        &cfg.half_period_ms.to_string(),
    );
    out = upsert_top_level_json_field(&out, "rapid_fire_keys", &keys_json);
    out
}

/// Inserts or replaces a top-level JSON field value (already serialized as JSON) without altering
/// any other fields in the object.
#[cfg(any(windows, test))]
fn upsert_top_level_json_field(json: &str, key: &str, raw_value: &str) -> String {
    let trimmed = json.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return format!("{{\"{key}\":{raw_value}}}");
    }

    if let Some((val_start, val_end)) = find_top_level_value_span(trimmed, key) {
        let mut out = String::with_capacity(trimmed.len() + raw_value.len());
        out.push_str(&trimmed[..val_start]);
        out.push_str(raw_value);
        out.push_str(&trimmed[val_end..]);
        return out;
    }

    // Insert before the closing `}`.
    let inner = trimmed[1..trimmed.len() - 1].trim();
    if inner.is_empty() {
        format!("{{\"{key}\":{raw_value}}}")
    } else {
        let close_idx = trimmed.len() - 1;
        let mut out = String::with_capacity(trimmed.len() + key.len() + raw_value.len() + 6);
        out.push_str(trimmed[..close_idx].trim_end());
        out.push_str(",\"");
        out.push_str(key);
        out.push_str("\":");
        out.push_str(raw_value);
        out.push('}');
        out
    }
}

#[cfg(any(windows, test))]
fn find_top_level_value_span(json: &str, key: &str) -> Option<(usize, usize)> {
    let bytes = json.as_bytes();
    let mut depth = 0usize;
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b'}' | b']' => {
                depth = depth.saturating_sub(1);
                i += 1;
            }
            b'"' => {
                let (parsed, next_idx) = parse_json_string(json, i)?;
                let after_ws = skip_ws(bytes, next_idx);
                if depth == 1 && after_ws < bytes.len() && bytes[after_ws] == b':' {
                    let val_start = skip_ws(bytes, after_ws + 1);
                    let val_end = skip_json_value(json, val_start)?;
                    if parsed == key {
                        return Some((val_start, val_end));
                    }
                    i = val_end;
                } else {
                    i = next_idx;
                }
            }
            _ => i += 1,
        }
    }

    None
}

#[cfg(any(windows, test))]
fn skip_json_value(json: &str, start: usize) -> Option<usize> {
    let bytes = json.as_bytes();
    let first = *bytes.get(start)?;
    match first {
        b'"' => parse_json_string(json, start).map(|(_, end)| end),
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut i = start;
            while i < bytes.len() {
                match bytes[i] {
                    b'"' => {
                        let (_, next_idx) = parse_json_string(json, i)?;
                        i = next_idx;
                    }
                    b'{' | b'[' => {
                        depth += 1;
                        i += 1;
                    }
                    b'}' | b']' => {
                        depth -= 1;
                        i += 1;
                        if depth == 0 {
                            return Some(i);
                        }
                    }
                    _ => i += 1,
                }
            }
            None
        }
        _ => {
            let mut i = start;
            while i < bytes.len()
                && !matches!(bytes[i], b',' | b'}' | b']' | b' ' | b'\t' | b'\r' | b'\n')
            {
                i += 1;
            }
            (i > start).then_some(i)
        }
    }
}

#[cfg(any(windows, test))]
fn parse_rapid_fire_key_list(items: &[String]) -> Vec<char> {
    let mut keys = Vec::new();
    for item in items {
        let trimmed = item.trim();
        let mut chars = trimmed.chars();
        if let (Some(ch), None) = (chars.next(), chars.next())
            && ch.is_ascii_alphanumeric()
        {
            let upper = ch.to_ascii_uppercase();
            if !keys.contains(&upper) {
                keys.push(upper);
                if keys.len() >= MAX_RAPID_FIRE_KEYS {
                    break;
                }
            }
        }
    }
    keys
}

#[cfg(any(windows, test))]
fn validate_host(host: &str) -> Result<(), String> {
    if host.is_empty() {
        return Err("server host is empty".to_owned());
    }
    if host.len() > MAX_HOST_LEN {
        return Err(format!("server host exceeds {MAX_HOST_LEN} bytes"));
    }
    if !host.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("server host contains invalid characters".to_owned());
    }
    Ok(())
}

/// Extracts a top-level or flat JSON string value for `key` without pulling in a full JSON crate.
#[cfg(any(windows, test))]
fn extract_json_string_field(json: &str, key: &str) -> Option<String> {
    let bytes = json.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] != b'"' {
            i += 1;
            continue;
        }

        let (parsed_key, next_idx) = parse_json_string(json, i)?;
        i = skip_ws(bytes, next_idx);

        if i < bytes.len() && bytes[i] == b':' {
            i = skip_ws(bytes, i + 1);
            if parsed_key == key && i < bytes.len() && bytes[i] == b'"' {
                let (value, _) = parse_json_string(json, i)?;
                return Some(value);
            }
        }
    }

    None
}

#[cfg(any(windows, test))]
fn extract_json_bool_field(json: &str, key: &str) -> Option<bool> {
    let (start, end) = find_top_level_value_span(json.trim(), key)?;
    match &json.trim()[start..end] {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

#[cfg(any(windows, test))]
fn extract_json_u64_field(json: &str, key: &str) -> Option<u64> {
    let (start, end) = find_top_level_value_span(json.trim(), key)?;
    json.trim()[start..end].parse::<u64>().ok()
}

/// Extracts a flat JSON array of unsigned integers for `key`; other elements are skipped.
#[cfg(any(windows, test))]
fn extract_json_u32_array_field(json: &str, key: &str) -> Option<Vec<u32>> {
    let json = json.trim();
    let (start, end) = find_top_level_value_span(json, key)?;
    let items = json[start..end].strip_prefix('[')?.strip_suffix(']')?;
    Some(
        items
            .split(',')
            .filter_map(|item| item.trim().parse().ok())
            .collect(),
    )
}

/// Extracts a JSON string array value for `key` (e.g. `["X", "Z"]`) without a third-party crate.
#[cfg(any(windows, test))]
fn extract_json_string_array_field(json: &str, key: &str) -> Option<Vec<String>> {
    let bytes = json.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] != b'"' {
            i += 1;
            continue;
        }

        let (parsed_key, next_idx) = parse_json_string(json, i)?;
        i = skip_ws(bytes, next_idx);

        if i < bytes.len() && bytes[i] == b':' {
            i = skip_ws(bytes, i + 1);
            if parsed_key == key && i < bytes.len() && bytes[i] == b'[' {
                i = skip_ws(bytes, i + 1);
                let mut items = Vec::new();
                while i < bytes.len() {
                    if bytes[i] == b']' {
                        return Some(items);
                    }
                    if bytes[i] == b'"' {
                        let (val, after) = parse_json_string(json, i)?;
                        items.push(val);
                        i = skip_ws(bytes, after);
                        if i < bytes.len() && bytes[i] == b',' {
                            i = skip_ws(bytes, i + 1);
                        }
                    } else {
                        i += 1;
                    }
                }
                return None;
            }
        }
    }

    None
}

#[cfg(any(windows, test))]
fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

#[cfg(any(windows, test))]
fn parse_json_string(input: &str, start_quote: usize) -> Option<(String, usize)> {
    let bytes = input.as_bytes();
    if bytes.get(start_quote) != Some(&b'"') {
        return None;
    }

    let mut out = String::new();
    let mut i = start_quote + 1;
    while i < bytes.len() {
        let ch = bytes[i];
        if ch == b'"' {
            return Some((out, i + 1));
        }
        if ch == b'\\' {
            i += 1;
            let escaped = *bytes.get(i)?;
            match escaped {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                _ => out.push(char::from(escaped)),
            }
            i += 1;
        } else {
            let s = &input[i..];
            let c = s.chars().next()?;
            out.push(c);
            i += c.len_utf8();
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{
        AutoPickupConfig, MAX_PICKUP_CODES, PickupRange, RapidFireConfig,
        extract_json_string_array_field, extract_json_string_field, load_auto_pickup_config,
        load_rapid_fire_config, load_server_host, parse_auto_pickup_fields,
        save_auto_pickup_config, save_rapid_fire_config, validate_host,
    };

    #[test]
    fn auto_pickup_config_defaults_to_off_and_roundtrips() {
        let launcher =
            r#"{"ip":"127.0.0.1","accounts":[{"username":"u"}],"rapid_fire_keys":["X"]}"#;
        assert_eq!(
            parse_auto_pickup_fields(launcher),
            AutoPickupConfig::default()
        );

        let cfg = AutoPickupConfig {
            enabled: true,
            range: PickupRange::Foot,
            codes_only: true,
            codes: vec![0, 6515, 4_000_000_000],
        };
        let dir = std::env::temp_dir().join("ijl15_auto_pickup_cfg_test");
        let _ = fs::create_dir_all(&dir);
        let cfg_file = dir.join("dof-launcher.json");
        fs::write(&cfg_file, launcher).expect("write launcher config");
        save_auto_pickup_config(&dir, &cfg).expect("save auto pickup config");
        assert_eq!(load_auto_pickup_config(&dir), cfg);
        let saved = fs::read_to_string(&cfg_file).expect("read back");
        assert!(saved.starts_with(launcher.trim_end_matches('}')));

        // Saving twice replaces the fields instead of appending them again.
        save_auto_pickup_config(&dir, &cfg).expect("save again");
        assert_eq!(fs::read_to_string(&cfg_file).expect("read again"), saved);

        let _ = fs::remove_file(&cfg_file);
        let _ = fs::remove_dir(&dir);
    }

    #[test]
    fn auto_pickup_codes_ignore_invalid_and_excess_entries() {
        let json = r#"{"auto_pickup_codes": [ 1, 1, "2", -3, 5000000000, 4 ]}"#;
        assert_eq!(parse_auto_pickup_fields(json).codes, vec![1, 4]);

        let many: Vec<String> = (0..40).map(|n| n.to_string()).collect();
        let json = format!(r#"{{"auto_pickup_codes":[{}]}}"#, many.join(","));
        assert_eq!(
            parse_auto_pickup_fields(&json).codes.len(),
            MAX_PICKUP_CODES
        );
    }

    #[test]
    fn extracts_ip_from_launcher_json() {
        let sample = r#"{"accounts":[{"username":"abc","password":"xyz"}],"ip":"184.169.218.86","port":8000}"#;
        assert_eq!(
            extract_json_string_field(sample, "ip").as_deref(),
            Some("184.169.218.86")
        );
    }

    #[test]
    fn extracts_rapid_fire_config_and_roundtrips_without_losing_launcher_fields() {
        let sample = r#"{"ip":"127.0.0.1","rapid_fire_keys":["x","Z","1","x"]}"#;
        assert_eq!(
            extract_json_string_array_field(sample, "rapid_fire_keys"),
            Some(vec![
                "x".to_owned(),
                "Z".to_owned(),
                "1".to_owned(),
                "x".to_owned()
            ])
        );

        let dir = std::env::temp_dir().join("ijl15_rapid_fire_cfg_test");
        let _ = fs::create_dir_all(&dir);
        let cfg_file = dir.join("dof-launcher.json");

        // Missing fields -> defaults
        fs::write(
            &cfg_file,
            r#"{"accounts":[{"username":"u1","password":"p1"}],"ip":"127.0.0.1","port":8000}"#,
        )
        .expect("write default test");
        assert_eq!(load_rapid_fire_config(&dir), RapidFireConfig::default());

        // Save updated rapid-fire config and confirm launcher fields stay intact
        let updated = RapidFireConfig {
            enabled: false,
            keys: vec!['X', 'Z', 'A'],
            half_period_ms: 35,
        };
        save_rapid_fire_config(&dir, &updated).expect("save rapid fire config");
        assert_eq!(load_rapid_fire_config(&dir), updated);
        assert_eq!(load_server_host(&dir).as_deref(), Ok("127.0.0.1"));
        let raw = fs::read_to_string(&cfg_file).expect("read back");
        assert!(raw.contains(r#""accounts":[{"username":"u1","password":"p1"}]"#));

        // Chinese alias supported
        fs::write(&cfg_file, r#"{"ip":"127.0.0.1","连发按键组":["x","z"]}"#)
            .expect("write alias test");
        assert_eq!(load_rapid_fire_config(&dir).keys, vec!['X', 'Z']);

        let _ = fs::remove_file(&cfg_file);
        let _ = fs::remove_dir(&dir);
    }

    #[test]
    fn handles_whitespace_and_field_ordering() {
        let sample = "{\n  \"port\": 8000,\n  \"ip\" : \"127.0.0.1\" \n}";
        assert_eq!(
            extract_json_string_field(sample, "ip").as_deref(),
            Some("127.0.0.1")
        );
    }

    #[test]
    fn rejects_invalid_hosts() {
        assert!(validate_host("").is_err());
        assert!(validate_host("127.0.0.1 80").is_err());
        assert!(validate_host("184.169.218.86").is_ok());
    }

    #[test]
    fn loads_host_from_directory() {
        let dir = std::env::temp_dir().join("ijl15_config_test");
        let _ = fs::create_dir_all(&dir);
        let cfg = dir.join("dof-launcher.json");
        fs::write(&cfg, r#"{"ip":"184.169.218.86","port":8000}"#).expect("write test config");
        assert_eq!(load_server_host(&dir).as_deref(), Ok("184.169.218.86"));
        let _ = fs::remove_file(&cfg);
        let _ = fs::remove_dir(&dir);
    }
}
