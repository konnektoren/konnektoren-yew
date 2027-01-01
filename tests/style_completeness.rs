//! Compares the BEM classes in `styles/` with the ones the components use.
//!
//! Utility classes of Tailwind, daisyUI and Font Awesome are not part of `styles/`, so only
//! class names with a BEM element or modifier (`block__element`, `block--modifier`) are
//! expected to have a style.
//!
//! Known findings are listed in `tests/fixtures/styles/`. The lists may only shrink: a new
//! finding fails the test, and so does an entry that is no longer needed. Rewrite them with
//! `UPDATE_STYLE_BASELINE=1 cargo test --test style_completeness`.

use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::{env, fs};
use walkdir::WalkDir;

/// Style sheets for the components of this repository. The other folders (`atoms`,
/// `molecules`, ...) are shared building blocks that applications use on their own.
const COMPONENT_STYLES: [&str; 2] = ["styles/components", "styles/crates"];

/// Style sheets for markup that is rendered by a library (yew-chat, yew-tou-rs).
const LIBRARY_STYLES: [&str; 5] = [
    "styles/components/chat.css",
    "styles/components/tour/tooltip.css",
    "styles/components/tour/tooltip_buttons.css",
    "styles/components/tour/tooltip_content.css",
    "styles/components/tour/tour.css",
];

/// Modifiers that code appends to any block: `Tone::modifier` and `Icon`.
const GENERATED_MODIFIERS: [&str; 5] = ["--good", "--warn", "--bad", "--info", "--text"];

/// Class names mapped to the file they were found in.
type Classes = BTreeMap<String, String>;

#[derive(Default)]
struct UsedClasses {
    names: Classes,
    /// Literal start of names built at runtime: `row--` of `format!("row--{}", modifier)`.
    prefixes: BTreeSet<String>,
}

impl UsedClasses {
    fn contains(&self, class: &str) -> bool {
        self.names.contains_key(class)
            || self.prefixes.iter().any(|prefix| class.starts_with(prefix))
            || GENERATED_MODIFIERS.iter().any(|modifier| {
                class
                    .strip_suffix(modifier)
                    .is_some_and(|base| self.names.contains_key(base))
            })
    }
}

fn files(root: &str, extension: &str) -> Vec<(String, String)> {
    WalkDir::new(root)
        .sort_by_file_name()
        .into_iter()
        .map(|entry| entry.expect("readable directory").into_path())
        .filter(|path| path.extension().is_some_and(|ext| ext == extension))
        .map(|path| {
            let content = fs::read_to_string(&path).expect("readable file");
            (path.to_string_lossy().replace('\\', "/"), content)
        })
        .collect()
}

/// The classes in the selectors of a style sheet.
fn css_classes(css: &str) -> Vec<String> {
    let ignored = Regex::new(r#"(?s)/\*.*?\*/|"[^"\n]*"|url\([^)]*\)|\\."#).unwrap();
    let selector = Regex::new(r"([^{};]*)\{").unwrap();
    let class = Regex::new(r"\.(-?[A-Za-z_][\w-]*)").unwrap();
    let css = ignored.replace_all(css, "");
    selector
        .captures_iter(&css)
        .map(|found| found.get(1).unwrap().as_str().trim())
        .filter(|selector| !selector.starts_with('@'))
        .flat_map(|selector| class.captures_iter(selector))
        .map(|found| found[1].to_string())
        .collect()
}

/// The words in the string literals of a Rust file, without comments and the expectations
/// of preview tests (`has_class("...")`).
fn rust_words(source: &str) -> Vec<String> {
    let token = Regex::new(
        r###"(?xs)
        //[^\n]* | /\*.*?\*/
        | \b(?:has_class|exists)\(\s*"[^"]*"\s*\)
        | '(?:[^'\\]|\\.)'
        | r\#\#"(.*?)"\#\# | r\#"(.*?)"\# | \br"([^"]*)"
        | "((?:[^"\\]|\\.)*)"
        "###,
    )
    .unwrap();
    token
        .captures_iter(source)
        .filter_map(|found| found.iter().skip(1).flatten().next())
        .flat_map(|literal| literal.as_str().split_whitespace())
        .map(str::to_string)
        .collect()
}

/// The classes of style sheets that a component renders itself, in a `<style>` element.
fn embedded_css_classes(source: &str) -> Vec<String> {
    let raw_string = Regex::new(r##"(?s)r#"(.*?)"#"##).unwrap();
    raw_string
        .captures_iter(source)
        .flat_map(|found| css_classes(&found[1]))
        .collect()
}

/// The Rust sources of the library and its crates.
fn rust_files() -> Vec<(String, String)> {
    let crates = files("crates", "rs")
        .into_iter()
        .filter(|(path, _)| path.contains("/src/"));
    files("src", "rs").into_iter().chain(crates).collect()
}

fn component_styles() -> Classes {
    let mut classes = Classes::new();
    for root in COMPONENT_STYLES {
        for (path, content) in files(root, "css") {
            if !LIBRARY_STYLES.contains(&path.as_str()) {
                for class in css_classes(&content) {
                    classes.entry(class).or_insert_with(|| path.clone());
                }
            }
        }
    }
    classes
}

fn all_styles() -> BTreeSet<String> {
    let sheets = files("styles", "css");
    let embedded = rust_files();
    sheets
        .iter()
        .flat_map(|(_, content)| css_classes(content))
        .chain(
            embedded
                .iter()
                .flat_map(|(_, content)| embedded_css_classes(content)),
        )
        .collect()
}

fn used_classes() -> UsedClasses {
    let mut used = UsedClasses::default();
    for (path, content) in rust_files() {
        for word in rust_words(&content) {
            if let Some((prefix, _)) = word.split_once('{') {
                if prefix.contains("__") || prefix.trim_start_matches('-').contains("--") {
                    used.prefixes.insert(prefix.to_string());
                }
            } else {
                used.names.entry(word).or_insert_with(|| path.clone());
            }
        }
    }
    used
}

fn is_bem(class: &str) -> bool {
    let word = "[a-z0-9]+(?:-[a-z0-9]+)*";
    let bem = format!("^[a-z]{word}(?:__{word}(?:--{word})?|--{word})$");
    Regex::new(&bem).unwrap().is_match(class)
}

/// Fails for findings that are not in the list `name`, and for outdated entries of it.
fn check_baseline(name: &str, problem: &str, findings: &Classes) {
    let path = Path::new("tests/fixtures/styles").join(name);
    if env::var_os("UPDATE_STYLE_BASELINE").is_some() {
        let list: String = findings.keys().map(|class| format!("{class}\n")).collect();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, list).unwrap();
        return;
    }
    let list = fs::read_to_string(&path).expect("list of known findings");
    let known: BTreeSet<&str> = list.lines().filter(|line| !line.is_empty()).collect();
    let mut report = String::new();
    for (class, file) in findings {
        if !known.contains(class.as_str()) {
            report += &format!("  {file}: `{class}` {problem}\n");
        }
    }
    for class in known {
        if !findings.contains_key(class) {
            report += &format!("  {}: remove `{class}`, it is fixed\n", path.display());
        }
    }
    assert!(report.is_empty(), "\n{report}");
}

#[test]
fn component_styles_are_used() {
    let used = used_classes();
    let mut unused = component_styles();
    assert!(!unused.is_empty(), "no component styles found");
    unused.retain(|class, _| !used.contains(class));
    check_baseline("unused.txt", "is not used by any component", &unused);
}

#[test]
fn bem_classes_have_styles() {
    let styles = all_styles();
    let mut unstyled = used_classes().names;
    unstyled.retain(|class, _| is_bem(class) && !styles.contains(class));
    check_baseline("unstyled.txt", "has no style", &unstyled);
}

#[test]
fn reads_classes_from_selectors_only() {
    let css = r#"
        /* .comment {} */
        .card, .card__title:hover > .icon { background: url(a.png); margin: .5rem; }
        @media (min-width: 1.5rem) { .card--wide { content: ".text"; } }
    "#;
    assert_eq!(
        css_classes(css),
        ["card", "card__title", "icon", "card--wide"]
    );
}

#[test]
fn reads_classes_from_embedded_styles() {
    let source = r###"
        html! { <style>{ r#".page__title { margin: 0; }"# }</style> }
        let text = ".other__title {";
    "###;
    assert_eq!(embedded_css_classes(source), ["page__title"]);
}

#[test]
fn reads_words_from_string_literals_only() {
    let source = r##"
        // "comment"
        let quote = '"';
        html! { <p class={classes!("card", open.then_some("card--open card--wide"))} /> }
        format!("card--{}", size); r#"raw "text""#;
        tests: [("Shows title", has_class("card__title"))]
    "##;
    let words = rust_words(source);
    for word in ["card", "card--open", "card--wide", "card--{}", "raw"] {
        assert!(words.iter().any(|found| found == word), "{word}: {words:?}");
    }
    for word in ["comment", "card__title"] {
        assert!(words.iter().all(|found| found != word), "{word}: {words:?}");
    }
}

#[test]
fn recognizes_classes_built_at_runtime() {
    let used = UsedClasses {
        names: Classes::from([("pill".to_string(), String::new())]),
        prefixes: BTreeSet::from(["row--".to_string()]),
    };
    assert!(used.contains("pill--good"));
    assert!(used.contains("row--wrong"));
    assert!(!used.contains("pill--huge"));
    assert!(!used.contains("other--good"));
}
