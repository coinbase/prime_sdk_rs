/**
 * Copyright 2026-present Coinbase Global, Inc.
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *  http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use convert_case::Casing;
use regex::Regex;

const MODELS_DIR: &str = "api_spec/types/src/models";
const GENERATED_DIR: &str = "src/generated";

// Filename prefixes stripped when deriving module names from OpenAPI model files
const FILENAME_PREFIXES: &[&str] = &[
    "coinbase_period_custody_period_api_period_",
    "coinbase_period_public_rest_api_period_",
    "coinbase_brokerage_proxy_events_materialized_api_",
    "coinbase_public_rest_api_",
    "coinbase_custody_api_",
    "prime_restapi_",
    "public_rest_api_",
    "prime_beta_",
    "beta_prime_",
    "beta_",
];

// Type-name prefixes stripped when simplifying generated struct/enum names
const TYPE_PREFIXES: &[&str] = &[
    "CoinbasePeriodCustodyPeriodApiPeriod",
    "CoinbasePeriodPublicRestApiPeriod",
    "CoinbaseBrokerageProxyEventsMaterializedApi",
    "CoinbasePublicRestApi",
    "CoinbaseCustodyApi",
    "PrimeRestapi",
    "PublicRestApi",
    "PrimeBeta",
    "BetaPrime",
    "Beta",
];

// Type overrides for simplifying complex type names
const TYPE_OVERRIDES: &[(&str, &str)] = &[
    (
        "CoinbasePeriodCustodyPeriodApiPeriodActivityType",
        "CustodyActivityType",
    ),
    (
        "CoinbasePeriodPublicRestApiPeriodActivityType",
        "PrimeActivityType",
    ),
    ("CoinbaseCustodyApiActivityType", "CustodyActivityType"),
    ("CoinbasePublicRestApiActivityType", "PrimeActivityType"),
    ("ActivityType", "PrimeActivityType"),
];

static TYPE_DEF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"pub (struct|enum|union) ([A-Za-z0-9_]+)").expect("valid regex"));
static IDENTIFIER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([A-Z][A-Za-z0-9_]*)\b").expect("valid regex"));
static ENUM_VARIANT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Self::([A-Z][A-Za-z0-9_]*)").expect("valid regex"));
static DOC_COMMENT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"///.*\n|/\*.*?\*/").expect("valid regex"));
static FIELD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"pub\s+(?:r#)?[a-zA-Z_][a-zA-Z0-9_]*\s*:\s*([A-Z][A-Za-z0-9_]*)")
        .expect("valid regex")
});
static GENERIC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<([A-Z][A-Za-z0-9_]*)>").expect("valid regex"));
static RETURN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"->\s*([A-Z][A-Za-z0-9_]*)").expect("valid regex"));
static VAR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"let\s+[a-zA-Z_][a-zA-Z0-9_]*\s*:\s*([A-Z][A-Za-z0-9_]*)").expect("valid regex")
});
static PARAM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\(\s*[a-zA-Z_][a-zA-Z0-9_]*\s*:\s*([A-Z][A-Za-z0-9_]*)").expect("valid regex")
});
static PARAM_LIST_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r",\s*[a-zA-Z_][a-zA-Z0-9_]*\s*:\s*([A-Z][A-Za-z0-9_]*)").expect("valid regex")
});

fn main() {
    println!("cargo:rerun-if-changed=api_spec/prime-public-api-spec.json");
    println!("cargo:rerun-if-changed=api_spec/types/src/models");
    println!("cargo:rerun-if-changed={GENERATED_DIR}");
    println!("cargo:rerun-if-changed=src/generated_types.rs");

    if Path::new(MODELS_DIR).exists() {
        if let Err(e) = process_generated_types() {
            panic!(
                "Error processing generated types: {e}. Run 'cargo make generate-types' to refresh OpenAPI output."
            );
        }
        return;
    }

    if has_committed_generated_types() {
        println!(
            "cargo:warning=Using committed types in {GENERATED_DIR} (run 'cargo make generate-types' to regenerate from OpenAPI)"
        );
        return;
    }

    panic!(
        "OpenAPI model output not found at {MODELS_DIR} and no committed types in {GENERATED_DIR}. \
         Run 'cargo make generate-types' before building."
    );
}

/// True when `src/generated/mod.rs` lists a full module tree (e.g., crates.io publish without `api_spec/types`).
fn has_committed_generated_types() -> bool {
    let mod_rs_path = Path::new(GENERATED_DIR).join("mod.rs");
    let generated_types_path = Path::new("src/generated_types.rs");

    if !mod_rs_path.exists() || !generated_types_path.exists() {
        return false;
    }

    let Ok(mod_rs) = fs::read_to_string(&mod_rs_path) else {
        return false;
    };
    let Ok(generated_types) = fs::read_to_string(generated_types_path) else {
        return false;
    };

    if mod_rs.contains("Fallback generated module") {
        return false;
    }

    let module_count = mod_rs
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            trimmed.starts_with("pub mod ") && trimmed.ends_with(';')
        })
        .count();

    module_count > 10 && generated_types.contains("pub mod generated")
}

fn process_generated_types() -> Result<(), Box<dyn std::error::Error>> {
    let generated_dir = Path::new(GENERATED_DIR);
    if !generated_dir.exists() {
        fs::create_dir_all(generated_dir)?;
    }

    let type_overrides = build_type_overrides();
    let override_regexes = build_override_regexes(&type_overrides)?;
    let model_paths = collect_model_paths(Path::new(MODELS_DIR))?;
    let type_to_module = build_type_mapping(&model_paths, &type_overrides)?;
    let mut written_modules = HashSet::new();
    let mut mod_rs_content = create_mod_rs_header();

    for path in &model_paths {
        process_single_model_file(
            path,
            &type_overrides,
            &override_regexes,
            &type_to_module,
            &mut written_modules,
            &mut mod_rs_content,
        )?;
    }

    prune_stale_generated_files(generated_dir, &written_modules)?;
    write_output_files(&mod_rs_content)?;
    fix_custody_activity_type_references()?;

    println!("cargo:rerun-if-changed=src/generated_types.rs");
    println!("cargo:rerun-if-changed=src/generated");
    Ok(())
}

fn prune_stale_generated_files(
    generated_dir: &Path,
    written_modules: &HashSet<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    for entry in fs::read_dir(generated_dir)? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if stem != "mod" && !written_modules.contains(stem) {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}

fn build_type_overrides() -> HashMap<&'static str, &'static str> {
    TYPE_OVERRIDES.iter().copied().collect()
}

fn build_override_regexes(
    type_overrides: &HashMap<&'static str, &'static str>,
) -> Result<Vec<(&'static str, &'static str, Regex)>, regex::Error> {
    type_overrides
        .iter()
        .map(|(&original, &override_name)| {
            let pattern = format!(r"\b{}\b", regex::escape(original));
            Ok((original, override_name, Regex::new(&pattern)?))
        })
        .collect()
}

fn should_skip_model(filename: &str) -> bool {
    // Error response payloads all share the same shape handled by `crate::error::ApiErrorResponse`.
    filename == "google_protobuf_any"
        || filename == "google_rpc_status"
        || filename.ends_with("_error_response")
        || filename.ends_with("_subcode")
        || filename.ends_with("_error_code")
}

fn collect_model_paths(models_dir: &Path) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(models_dir)? {
        let path = entry?.path();
        let Some(extension) = path.extension() else {
            continue;
        };
        if extension != "rs" {
            continue;
        }
        let Some(filename) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if !should_skip_model(filename) {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

fn build_type_mapping(
    model_paths: &[PathBuf],
    type_overrides: &HashMap<&str, &str>,
) -> Result<HashMap<String, String>, Box<dyn std::error::Error>> {
    let mut type_to_module = HashMap::new();

    for path in model_paths {
        process_type_mapping_file(path, type_overrides, &mut type_to_module)?;
    }

    Ok(type_to_module)
}

fn process_type_mapping_file(
    path: &Path,
    type_overrides: &HashMap<&str, &str>,
    type_to_module: &mut HashMap<String, String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let original_filename = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("model file missing valid UTF-8 stem")?;
    let simplified_name = simplify_filename(original_filename);
    let content = fs::read_to_string(path)?;

    for cap in TYPE_DEF_RE.captures_iter(&content) {
        let original_type_name = &cap[2];
        let simplified_type_name = apply_type_override(original_type_name, type_overrides);
        let module_name = if type_overrides.contains_key(original_type_name) {
            simplified_type_name.to_case(convert_case::Case::Snake)
        } else {
            simplified_name.clone()
        };

        type_to_module.insert(simplified_type_name, module_name);
    }

    Ok(())
}

fn simplify_filename(filename: &str) -> String {
    let mut simplified = filename.to_string();
    for prefix in FILENAME_PREFIXES {
        simplified = simplified.replace(prefix, "");
    }
    simplified
}

fn strip_type_prefixes(type_name: &str) -> String {
    let mut simplified = type_name.to_string();
    loop {
        let matching_prefix = TYPE_PREFIXES
            .iter()
            .filter(|prefix| simplified.starts_with(**prefix) && simplified.len() > prefix.len())
            .max_by_key(|prefix| prefix.len());

        match matching_prefix {
            Some(prefix) => simplified = simplified[prefix.len()..].to_string(),
            None => break,
        }
    }
    simplified
}

fn strip_type_prefixes_from_identifiers(content: &str) -> String {
    IDENTIFIER_RE
        .replace_all(content, |caps: &regex::Captures| {
            let stripped = strip_type_prefixes(&caps[1]);
            if stripped.is_empty() {
                caps[1].to_string()
            } else {
                stripped
            }
        })
        .into_owned()
}

fn apply_type_override(type_name: &str, type_overrides: &HashMap<&str, &str>) -> String {
    type_overrides
        .get(type_name)
        .map(|s| (*s).to_string())
        .unwrap_or_else(|| strip_type_prefixes(type_name))
}

fn create_mod_rs_header() -> String {
    let mut content = String::new();
    content.push_str("/* Auto-generated types from OpenAPI specification\n");
    content.push_str("* DO NOT EDIT - This file is generated automatically\n");
    content.push_str("* Run 'cargo make generate-types' to regenerate this file\n\n");
    content.push_str(" * Copyright 2026-present Coinbase Global, Inc.\n");
    content.push_str(" *\n");
    content.push_str(" * This file is generated by Openapi Generator https://github.com/openapitools/openapi-generator\n");
    content.push_str(" *\n");
    content.push_str(" * Licensed under the Apache License, Version 2.0 (the \"License\");\n");
    content.push_str(" * you may not use this file except in compliance with the License.\n");
    content.push_str(" * You may obtain a copy of the License at\n");
    content.push_str(" *\n");
    content.push_str(" *  http://www.apache.org/licenses/LICENSE-2.0\n");
    content.push_str(" *\n");
    content.push_str(" * Unless required by applicable law or agreed to in writing, software\n");
    content.push_str(" * distributed under the License is distributed on an \"AS IS\" BASIS,\n");
    content
        .push_str(" * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.\n");
    content.push_str(" * See the License for the specific language governing permissions and\n");
    content.push_str(" * limitations under the License.\n");
    content.push_str(" *\n");
    content.push_str(" *  Do not edit the class manually.\n");
    content.push_str(" */\n\n");
    content
}

fn process_single_model_file(
    path: &Path,
    type_overrides: &HashMap<&str, &str>,
    override_regexes: &[(&str, &str, Regex)],
    type_to_module: &HashMap<String, String>,
    written_modules: &mut HashSet<String>,
    mod_rs_content: &mut String,
) -> Result<(), Box<dyn std::error::Error>> {
    let original_filename = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("model file missing valid UTF-8 stem")?;
    let simplified_name = simplify_filename(original_filename);
    let content = fs::read_to_string(path)?;

    let override_defined = find_override_definition(&content, type_overrides);
    let processed_content = process_file_content(&content, override_regexes, original_filename);
    let processed_content_final = replace_qualified_paths(&processed_content, type_to_module);

    let defined_types = find_defined_types(&processed_content_final);
    let referenced_types = find_referenced_types(
        &processed_content_final,
        type_to_module,
        &simplified_name,
        &defined_types,
    );
    let use_statements = build_use_statements(&referenced_types, type_to_module, &defined_types);

    let final_output = build_final_output(&use_statements, &processed_content_final);
    let final_module_name = determine_module_name(
        override_defined.as_deref(),
        &processed_content_final,
        &simplified_name,
        type_overrides,
    );

    if override_defined.is_some() || !written_modules.contains(&final_module_name) {
        let output_file = Path::new(GENERATED_DIR).join(format!("{final_module_name}.rs"));
        fs::write(&output_file, final_output)?;
        if written_modules.insert(final_module_name.clone()) {
            mod_rs_content.push_str(&format!("pub mod {final_module_name};\n"));
        }
    }

    Ok(())
}

fn find_override_definition(content: &str, type_overrides: &HashMap<&str, &str>) -> Option<String> {
    for (original, override_name) in type_overrides {
        if content.contains(&format!("pub struct {original}"))
            || content.contains(&format!("pub enum {original}"))
            || content.contains(&format!("pub union {original}"))
        {
            return Some(override_name.to_case(convert_case::Case::Snake));
        }
    }
    None
}

fn process_file_content(
    content: &str,
    override_regexes: &[(&str, &str, Regex)],
    filename: &str,
) -> String {
    let mut processed_content = String::new();
    let mut skip_openapi_header = false;

    for line in content.lines() {
        if line.trim() == "/*" {
            skip_openapi_header = true;
            continue;
        }

        if skip_openapi_header && line.trim() == "*/" {
            skip_openapi_header = false;
            continue;
        }

        if skip_openapi_header || should_skip_line(line) {
            continue;
        }

        let mut processed_line = apply_line_transformations(line);
        processed_line = apply_type_overrides_to_line(&processed_line, override_regexes);

        if !processed_line.trim().is_empty() {
            processed_content.push_str(&processed_line);
            processed_content.push('\n');
        }
    }

    // Custody activity type uses CustodyActivityType instead of PrimeActivityType
    if (filename == "coinbase_period_custody_period_api_period_activity_type"
        || filename == "coinbase_custody_api_activity_type")
        && processed_content.contains("pub enum PrimeActivityType")
    {
        processed_content =
            processed_content.replace("pub enum PrimeActivityType", "pub enum CustodyActivityType");
        processed_content = processed_content.replace(
            "impl std::fmt::Display for PrimeActivityType",
            "impl std::fmt::Display for CustodyActivityType",
        );
        processed_content = processed_content.replace(
            "impl Default for PrimeActivityType",
            "impl Default for CustodyActivityType",
        );
        processed_content =
            processed_content.replace("-> PrimeActivityType", "-> CustodyActivityType");
    }

    if is_custody_model(filename) {
        processed_content = processed_content.replace("PrimeActivityType", "CustodyActivityType");
    }

    processed_content
}

fn should_skip_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with("pub mod")
        || trimmed.starts_with("use ")
        || trimmed.starts_with("extern crate")
        || trimmed.is_empty()
        || trimmed == "///"
}

fn apply_line_transformations(line: &str) -> String {
    let transformed = line.replace("models::", "crate::types::generated::generated::");
    strip_type_prefixes_from_identifiers(&transformed)
}

fn is_custody_model(filename: &str) -> bool {
    filename.starts_with("coinbase_period_custody_period_api_period_")
        || filename.starts_with("coinbase_custody_api_")
}

fn apply_type_overrides_to_line(line: &str, override_regexes: &[(&str, &str, Regex)]) -> String {
    let mut processed_line = line.to_string();

    for (original, override_name, re) in override_regexes {
        if processed_line.contains(original) {
            processed_line = re.replace_all(&processed_line, *override_name).into_owned();
        }
    }

    processed_line
}

fn replace_qualified_paths(content: &str, type_to_module: &HashMap<String, String>) -> String {
    if !content.contains("crate::types::generated::generated::") {
        return content.to_string();
    }

    let mut processed_content = content.to_string();

    for (type_name, module) in type_to_module {
        let fq_path_module = format!("crate::types::generated::generated::{module}::{type_name}");
        let fq_path_direct = format!("crate::types::generated::generated::{type_name}");

        if processed_content.contains(&fq_path_module) {
            processed_content = processed_content.replace(&fq_path_module, type_name);
        }
        if processed_content.contains(&fq_path_direct) {
            processed_content = processed_content.replace(&fq_path_direct, type_name);
        }
    }

    processed_content
}

fn find_defined_types(content: &str) -> HashSet<String> {
    TYPE_DEF_RE
        .captures_iter(content)
        .map(|cap| cap[2].to_string())
        .collect()
}

struct TypeRefContext<'a> {
    known_types: HashSet<&'a str>,
    type_to_module: &'a HashMap<String, String>,
    simplified_name: &'a str,
    defined_types: &'a HashSet<String>,
    enum_variants: HashSet<String>,
}

impl TypeRefContext<'_> {
    fn should_add(&self, type_name: &str) -> bool {
        self.known_types.contains(type_name)
            && self.type_to_module[type_name] != self.simplified_name
            && !self.defined_types.contains(type_name)
            && !self.enum_variants.contains(type_name)
    }
}

fn find_referenced_types(
    content: &str,
    type_to_module: &HashMap<String, String>,
    simplified_name: &str,
    defined_types: &HashSet<String>,
) -> HashSet<String> {
    let mut referenced_types = HashSet::new();
    let ctx = TypeRefContext {
        known_types: type_to_module.keys().map(String::as_str).collect(),
        type_to_module,
        simplified_name,
        defined_types,
        enum_variants: collect_enum_variants(content),
    };

    let content_without_docs = DOC_COMMENT_RE.replace_all(content, "");

    for re in [
        &*FIELD_RE,
        &*GENERIC_RE,
        &*RETURN_RE,
        &*VAR_RE,
        &*PARAM_RE,
        &*PARAM_LIST_RE,
    ] {
        for cap in re.captures_iter(&content_without_docs) {
            let type_name = &cap[1];
            if ctx.should_add(type_name) {
                referenced_types.insert(type_name.to_string());
            }
        }
    }

    for cap in IDENTIFIER_RE.captures_iter(&content_without_docs) {
        let type_name = &cap[1];
        if ctx.should_add(type_name) && !referenced_types.contains(type_name) {
            let escaped = regex::escape(type_name);
            if let Ok(context_re) = Regex::new(&format!(
                r":\s*{escaped}\b|<\s*{escaped}\s*>|->\s*{escaped}\b"
            )) && context_re.is_match(&content_without_docs)
            {
                referenced_types.insert(type_name.to_string());
            }
        }
    }

    referenced_types
}

fn collect_enum_variants(content: &str) -> HashSet<String> {
    ENUM_VARIANT_RE
        .captures_iter(content)
        .map(|cap| cap[1].to_string())
        .collect()
}

fn build_use_statements(
    referenced_types: &HashSet<String>,
    type_to_module: &HashMap<String, String>,
    defined_types: &HashSet<String>,
) -> String {
    let mut use_lines: Vec<String> = referenced_types
        .iter()
        .filter(|type_name| !defined_types.contains(*type_name))
        .filter_map(|type_name| {
            type_to_module.get(type_name).map(|module| {
                format!("use crate::types::generated::generated::{module}::{type_name};\n")
            })
        })
        .collect();

    use_lines.sort();
    use_lines.concat()
}

fn build_final_output(use_statements: &str, processed_content: &str) -> String {
    let mut final_output = String::new();
    final_output.push_str("/**\n");
    final_output.push_str(" * Copyright 2026-present Coinbase Global, Inc.\n");
    final_output.push_str(" *\n");
    final_output.push_str(
        " * Generated by Openapi Generator https://github.com/openapitools/openapi-generator\n",
    );
    final_output.push_str(" *\n");
    final_output.push_str(" * Licensed under the Apache License, Version 2.0 (the \"License\");\n");
    final_output.push_str(" * you may not use this file except in compliance with the License.\n");
    final_output.push_str(" * You may obtain a copy of the License at\n");
    final_output.push_str(" *\n");
    final_output.push_str(" *  http://www.apache.org/licenses/LICENSE-2.0\n");
    final_output.push_str(" *\n");
    final_output
        .push_str(" * Unless required by applicable law or agreed to in writing, software\n");
    final_output
        .push_str(" * distributed under the License is distributed on an \"AS IS\" BASIS,\n");
    final_output
        .push_str(" * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.\n");
    final_output
        .push_str(" * See the License for the specific language governing permissions and\n");
    final_output.push_str(" * limitations under the License.\n");
    final_output.push_str(" */\n\n");
    final_output.push_str("use serde::{Deserialize, Serialize};\n");
    if processed_content.contains("#[serde_as") {
        final_output.push_str("use serde_with::serde_as;\n");
    }

    if !use_statements.is_empty() {
        final_output.push_str(use_statements);
        final_output.push('\n');
    }

    final_output.push_str(processed_content);
    final_output
}

fn determine_module_name(
    override_defined: Option<&str>,
    processed_content: &str,
    simplified_name: &str,
    type_overrides: &HashMap<&str, &str>,
) -> String {
    if let Some(name) = override_defined {
        return name.to_string();
    }

    if let Some(override_name) = type_overrides.values().find(|override_name| {
        processed_content.contains(&format!("pub struct {override_name}"))
            || processed_content.contains(&format!("pub enum {override_name}"))
    }) {
        override_name.to_case(convert_case::Case::Snake)
    } else {
        simplified_name.to_string()
    }
}

fn write_output_files(mod_rs_content: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mod_rs_file = Path::new(GENERATED_DIR).join("mod.rs");
    fs::write(&mod_rs_file, mod_rs_content)?;

    let generated_types_content = "/* Auto-generated types from OpenAPI specification\n\
                                  * DO NOT EDIT - This file is generated automatically\n\
                                  * Run 'cargo make generate-types' to regenerate this file\n\
                                  */\n\n\
                                  pub mod generated;\n";

    let generated_types_file = Path::new("src").join("generated_types.rs");
    fs::write(&generated_types_file, generated_types_content)?;

    Ok(())
}

fn fix_custody_activity_type_references() -> Result<(), Box<dyn std::error::Error>> {
    let generated_dir = Path::new(GENERATED_DIR);
    if !generated_dir.exists() {
        eprintln!("Warning: Generated directory not found");
        return Ok(());
    }

    for entry in fs::read_dir(generated_dir)? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let Some(filename) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if filename.contains("address_book") {
            let content = fs::read_to_string(&path)?;
            let fixed_content = content
                .replace(
                    "prime_activity_type::PrimeActivityType",
                    "custody_activity_type::CustodyActivityType",
                )
                .replace(
                    "activity_type: PrimeActivityType",
                    "activity_type: CustodyActivityType",
                );
            if content != fixed_content {
                fs::write(&path, fixed_content)?;
            }
        }
    }

    Ok(())
}
