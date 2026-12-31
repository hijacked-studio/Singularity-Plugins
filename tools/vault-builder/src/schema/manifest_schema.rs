//! Strict JSON Schema validation and instance checking for `state_schema` and `mcp_tools`.

use serde_json::{Map, Value};

const MAX_STATE_SCHEMA_BYTES: usize = 16 * 1024;
pub(super) const MAX_SCHEMA_DEPTH: usize = 16;

pub(super) fn validate_element_state_schema(schema: &Value) -> Result<(), String> {
    let encoded_len = serde_json::to_vec(schema)
        .map_err(|e| format!("invalid element state_schema: {e}"))?
        .len();
    if encoded_len > MAX_STATE_SCHEMA_BYTES {
        return Err(format!(
            "element.state_schema size {encoded_len} exceeds {MAX_STATE_SCHEMA_BYTES} bytes"
        ));
    }
    validate_root_object_schema(schema, "element state_schema")
}

pub(super) fn validate_root_object_schema(schema: &Value, label: &str) -> Result<(), String> {
    if schema.get("type").and_then(Value::as_str) != Some("object") {
        return Err(format!("{label} root must have type='object'"));
    }
    validate_schema_node(schema, 0)
}

fn validate_schema_node(node: &Value, depth: usize) -> Result<(), String> {
    if depth > MAX_SCHEMA_DEPTH {
        return Err(format!("schema nesting exceeds {MAX_SCHEMA_DEPTH}"));
    }
    let obj = node
        .as_object()
        .ok_or_else(|| "schema node must be a JSON object".to_owned())?;
    if obj.contains_key("$ref") || obj.contains_key("$defs") || obj.contains_key("definitions") {
        return Err("schema must not contain '$ref', '$defs', or 'definitions'".to_owned());
    }
    let has_comb = ["anyOf", "oneOf", "allOf"]
        .iter()
        .any(|k| obj.contains_key(*k));
    if let Some(ty_val) = obj.get("type") {
        let ty = ty_val
            .as_str()
            .ok_or_else(|| "schema 'type' must be a single string".to_owned())?;
        if ty == "object" {
            validate_object_schema(obj, depth)?;
        } else if ty == "array" {
            let items = obj
                .get("items")
                .ok_or_else(|| "schema array must declare explicit 'items'".to_owned())?;
            validate_schema_node(items, depth + 1)?;
        }
    } else if !has_comb && !obj.contains_key("enum") {
        return Err("schema node must declare explicit 'type', 'enum', or combinator".to_owned());
    }
    validate_schema_combinators(obj, depth)
}

fn validate_object_schema(obj: &Map<String, Value>, depth: usize) -> Result<(), String> {
    let props = obj
        .get("properties")
        .and_then(Value::as_object)
        .ok_or_else(|| "schema object must declare explicit 'properties'".to_owned())?;
    if let Some(req) = obj.get("required").and_then(Value::as_array) {
        for item in req {
            let key = item
                .as_str()
                .ok_or_else(|| "schema 'required' entries must be strings".to_owned())?;
            if !props.contains_key(key) {
                return Err(format!(
                    "schema required key '{key}' missing from properties"
                ));
            }
        }
    }
    for child in props.values() {
        validate_schema_node(child, depth + 1)?;
    }
    Ok(())
}

fn validate_schema_combinators(obj: &Map<String, Value>, depth: usize) -> Result<(), String> {
    for comb in ["anyOf", "oneOf", "allOf", "prefixItems"] {
        if let Some(arr) = obj.get(comb) {
            let items = arr
                .as_array()
                .ok_or_else(|| format!("schema '{comb}' must be an array"))?;
            for sub in items {
                validate_schema_node(sub, depth + 1)?;
            }
        }
    }
    if let Some(not_schema) = obj.get("not") {
        validate_schema_node(not_schema, depth + 1)?;
    }
    if let Some(addl) = obj.get("additionalProperties") {
        if addl.is_boolean() {
            if addl == &Value::Bool(true) {
                return Err("schema must not allow untyped additionalProperties: true".to_owned());
            }
        } else {
            validate_schema_node(addl, depth + 1)?;
        }
    }
    if let Some(pat_props) = obj.get("patternProperties") {
        let map = pat_props
            .as_object()
            .ok_or_else(|| "schema 'patternProperties' must be an object".to_owned())?;
        for sub in map.values() {
            validate_schema_node(sub, depth + 1)?;
        }
    }
    Ok(())
}

pub(super) fn validate_instance(
    label: &str,
    schema: &Value,
    val: &Value,
    path: &str,
    depth: usize,
) -> Result<(), String> {
    if depth > MAX_SCHEMA_DEPTH {
        return Err(format!("{label} nesting exceeds {MAX_SCHEMA_DEPTH}"));
    }
    let Some(sobj) = schema.as_object() else {
        return Ok(());
    };
    if let Some(allowed) = sobj.get("enum").and_then(Value::as_array)
        && !allowed.contains(val)
    {
        return Err(format!("{label} '{path}': value is not in allowed enum"));
    }
    let Some(ty) = sobj.get("type").and_then(Value::as_str) else {
        return Ok(());
    };
    match ty {
        "string" => check_string(label, sobj, val, path),
        "number" => check_number(label, sobj, val, path, false),
        "integer" => check_number(label, sobj, val, path, true),
        "boolean" => val
            .is_boolean()
            .then_some(())
            .ok_or_else(|| format!("{label} '{path}': expected boolean")),
        "array" => check_array(label, sobj, val, path, depth),
        "object" => check_object(label, sobj, val, path, depth),
        _ => Ok(()),
    }
}

fn check_string(
    label: &str,
    sobj: &Map<String, Value>,
    val: &Value,
    path: &str,
) -> Result<(), String> {
    let s = val
        .as_str()
        .ok_or_else(|| format!("{label} '{path}': expected string"))?;
    let chars = s.chars().count() as u64;
    if let Some(min_l) = sobj.get("minLength").and_then(Value::as_u64)
        && chars < min_l
    {
        return Err(format!("{label} '{path}': string shorter than {min_l}"));
    }
    if let Some(max_l) = sobj.get("maxLength").and_then(Value::as_u64)
        && chars > max_l
    {
        return Err(format!("{label} '{path}': string longer than {max_l}"));
    }
    Ok(())
}

fn check_number(
    label: &str,
    sobj: &Map<String, Value>,
    val: &Value,
    path: &str,
    integer_only: bool,
) -> Result<(), String> {
    if integer_only && !val.is_i64() && !val.is_u64() {
        return Err(format!("{label} '{path}': expected integer"));
    }
    let n = val
        .as_f64()
        .ok_or_else(|| format!("{label} '{path}': expected number"))?;
    if !n.is_finite() {
        return Err(format!("{label} '{path}': number must be finite"));
    }
    if let Some(min_v) = sobj.get("minimum").and_then(Value::as_f64)
        && n < min_v
    {
        return Err(format!("{label} '{path}': number {n} < minimum {min_v}"));
    }
    if let Some(max_v) = sobj.get("maximum").and_then(Value::as_f64)
        && n > max_v
    {
        return Err(format!("{label} '{path}': number {n} > maximum {max_v}"));
    }
    Ok(())
}

fn check_array(
    label: &str,
    sobj: &Map<String, Value>,
    val: &Value,
    path: &str,
    depth: usize,
) -> Result<(), String> {
    let arr = val
        .as_array()
        .ok_or_else(|| format!("{label} '{path}': expected array"))?;
    let len = arr.len() as u64;
    if let Some(min_i) = sobj.get("minItems").and_then(Value::as_u64)
        && len < min_i
    {
        return Err(format!(
            "{label} '{path}': array length {len} < minItems {min_i}"
        ));
    }
    if let Some(max_i) = sobj.get("maxItems").and_then(Value::as_u64)
        && len > max_i
    {
        return Err(format!(
            "{label} '{path}': array length {len} > maxItems {max_i}"
        ));
    }
    if let Some(item_schema) = sobj.get("items") {
        for (i, item) in arr.iter().enumerate() {
            validate_instance(label, item_schema, item, &format!("{path}[{i}]"), depth + 1)?;
        }
    }
    Ok(())
}

fn check_object(
    label: &str,
    sobj: &Map<String, Value>,
    val: &Value,
    path: &str,
    depth: usize,
) -> Result<(), String> {
    let obj = val
        .as_object()
        .ok_or_else(|| format!("{label} '{path}': expected object"))?;
    if let Some(req) = sobj.get("required").and_then(Value::as_array) {
        for key_v in req {
            if let Some(key) = key_v.as_str()
                && !obj.contains_key(key)
            {
                return Err(format!("{label} '{path}': missing required key '{key}'"));
            }
        }
    }
    if let Some(props) = sobj.get("properties").and_then(Value::as_object) {
        let forbid_extra = sobj.get("additionalProperties") == Some(&Value::Bool(false));
        for (key, child_val) in obj {
            if let Some(child_schema) = props.get(key) {
                validate_instance(
                    label,
                    child_schema,
                    child_val,
                    &format!("{path}.{key}"),
                    depth + 1,
                )?;
            } else if forbid_extra {
                return Err(format!("{label} '{path}': unexpected property '{key}'"));
            }
        }
    }
    Ok(())
}
