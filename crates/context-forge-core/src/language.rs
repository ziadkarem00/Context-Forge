use crate::model::{FileRole, LanguageCategory};
use std::path::Path;

pub fn detect_language(rel_path: &str) -> LanguageCategory {
    let path = Path::new(rel_path);
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    // Exact filename matches
    match file_name.as_str() {
        "cargo.toml" | "cargo.lock" | "pyproject.toml" => return LanguageCategory::Toml,
        "dockerfile" | "makefile" | "justfile" | "procfile" | ".editorconfig" | ".gitignore"
        | ".gitattributes" => return LanguageCategory::Shell,
        "cmakelists.txt" => return LanguageCategory::OtherText,
        "readme" | "license" | "changelog" => return LanguageCategory::Markdown,
        _ => {}
    }

    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "rs" => LanguageCategory::Rust,
        "ts" | "tsx" | "mts" | "cts" => LanguageCategory::TypeScript,
        "js" | "jsx" | "mjs" | "cjs" => LanguageCategory::JavaScript,
        "py" | "pyi" | "pyw" => LanguageCategory::Python,
        "dart" => LanguageCategory::Dart,
        "go" => LanguageCategory::Go,
        "c" | "h" => LanguageCategory::C,
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => LanguageCategory::Cpp,
        "cs" | "csx" => LanguageCategory::CSharp,
        "java" => LanguageCategory::Java,
        "kt" | "kts" => LanguageCategory::Kotlin,
        "swift" => LanguageCategory::Swift,
        "rb" | "rake" => LanguageCategory::Ruby,
        "php" => LanguageCategory::Php,
        "sql" | "psql" => LanguageCategory::Sql,
        "sh" | "bash" | "zsh" | "fish" | "ps1" | "psm1" | "bat" | "cmd" => LanguageCategory::Shell,
        "html" | "htm" | "svelte" | "vue" | "astro" => LanguageCategory::Html,
        "css" | "scss" | "sass" | "less" => LanguageCategory::Css,
        "json" | "jsonc" | "json5" | "arb" => LanguageCategory::Json,
        "yaml" | "yml" => LanguageCategory::Yaml,
        "toml" => LanguageCategory::Toml,
        "xml" | "svg" | "csproj" | "plist" | "xaml" => LanguageCategory::Xml,
        "md" | "mdx" | "markdown" | "rst" => LanguageCategory::Markdown,
        _ => LanguageCategory::OtherText,
    }
}

pub fn detect_role(rel_path: &str, language: LanguageCategory) -> FileRole {
    let lower = rel_path.to_lowercase();
    let file_name = Path::new(&lower)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    // Test heuristics
    if lower.contains("/tests/")
        || lower.starts_with("tests/")
        || lower.contains("/__tests__/")
        || lower.starts_with("__tests__/")
        || lower.contains("/test/")
        || lower.starts_with("test/")
        || lower.contains("/spec/")
        || lower.contains("/benches/")
        || file_name.contains(".test.")
        || file_name.contains(".spec.")
        || file_name.ends_with("_test.rs")
        || file_name.ends_with("_test.go")
        || file_name.ends_with("_test.py")
        || file_name.ends_with("_test.dart")
        || (file_name.starts_with("test_") && file_name.ends_with(".py"))
    {
        return FileRole::Test;
    }

    // Docs heuristics
    if language == LanguageCategory::Markdown
        || lower.starts_with("docs/")
        || lower.contains("/docs/")
        || matches!(
            file_name.as_str(),
            "readme"
                | "license"
                | "license.txt"
                | "contributing"
                | "security"
                | "changelog"
                | "notice"
        )
    {
        return FileRole::Doc;
    }

    // Config heuristics
    if language.is_config()
        || matches!(
            file_name.as_str(),
            "dockerfile"
                | "makefile"
                | "justfile"
                | ".gitignore"
                | ".gitattributes"
                | ".editorconfig"
                | ".prettierrc"
                | ".eslintrc"
                | "cargo.lock"
                | "package-lock.json"
        )
        || file_name.ends_with(".ini")
        || file_name.ends_with(".conf")
        || file_name.ends_with(".cfg")
    {
        return FileRole::Config;
    }

    if language.is_source_code() {
        return FileRole::Source;
    }

    FileRole::Other
}
