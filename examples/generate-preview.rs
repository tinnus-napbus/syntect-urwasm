use std::env;
use std::fs;
use std::path::PathBuf;

use syntect::highlighting::{HighlightState, Highlighter, RangedHighlightIterator, Style};
use syntect::parsing::{ParseState, ScopeStack, SyntaxSet};
use syntect::util::LinesWithEndings;
use two_face::theme::EmbeddedThemeName;

const SAMPLES: &[(&str, &str, &str)] = &[
    (
        "hoon",
        "Hoon",
        r#"/+  default-agent, dbug
|%
++  add-one
  |=  number=@ud
  ^-  @ud
  +(number)
::
++  greet
  |=  name=@t
  "hello, {(trip name)}"
--
"#,
    ),
    (
        "rust",
        "Rust",
        r#"use std::collections::HashMap;

fn frequencies(input: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for character in input.chars().filter(|c| !c.is_whitespace()) {
        *counts.entry(character).or_default() += 1;
    }
    counts
}

fn main() {
    println!("{:#?}", frequencies("syntax highlighting"));
}
"#,
    ),
    (
        "typescript",
        "TypeScript",
        r#"type Result<T> =
  | { ok: true; value: T }
  | { ok: false; error: Error };

export async function fetchUser(id: string): Promise<Result<User>> {
  try {
    const response = await fetch(`/api/users/${encodeURIComponent(id)}`);
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    return { ok: true, value: await response.json() as User };
  } catch (error) {
    return { ok: false, error: error as Error };
  }
}
"#,
    ),
    (
        "python",
        "Python",
        r#"from dataclasses import dataclass
from pathlib import Path

@dataclass(frozen=True)
class Document:
    title: str
    body: str

def load_documents(root: Path) -> list[Document]:
    return [
        Document(path.stem, path.read_text())
        for path in sorted(root.glob("*.md"))
        if not path.name.startswith("_")
    ]
"#,
    ),
    (
        "json",
        "JSON",
        r#"{
  "name": "syntect-urwasm",
  "themes": ["Catppuccin Latte", "Catppuccin Mocha"],
  "limits": {
    "sourceBytes": 262144,
    "lineBytes": 65536
  },
  "enabled": true,
  "notes": null
}
"#,
    ),
    (
        "markdown",
        "Markdown",
        r#"# Syntax highlighting

Static theme classes keep **rendering** cheap while preserving the original
UTF-8 source exactly.

> The highlighter returns byte ranges, not rewritten source.

- Light theme: `Catppuccin Latte`
- Dark theme: `Catppuccin Mocha`

```rust
let result = highlight("rust", source)?;
```
"#,
    ),
    (
        "bash",
        "Shell",
        r#"#!/usr/bin/env bash
set -euo pipefail

for file in "$@"; do
  if [[ -f "$file" ]]; then
    printf 'checking %s\n' "$file"
    sha256sum -- "$file"
  fi
done
"#,
    ),
    (
        "html",
        "HTML",
        r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <title>Highlighted document</title>
  </head>
  <body>
    <article class="document">
      <h1>Hello &amp; welcome</h1>
      <p data-state="ready">Rendered safely.</p>
    </article>
  </body>
</html>
"#,
    ),
];

fn color(color: syntect::highlighting::Color) -> String {
    format!(
        "{:02x}{:02x}{:02x}{:02x}",
        color.r, color.g, color.b, color.a
    )
}

fn classes(light: Style, dark: Style) -> String {
    format!(
        "syntect-l-fg-{} syntect-l-bg-{} syntect-l-fs-{} syntect-d-fg-{} syntect-d-bg-{} syntect-d-fs-{}",
        color(light.foreground),
        color(light.background),
        light.font_style.bits(),
        color(dark.foreground),
        color(dark.background),
        dark.font_style.bits(),
    )
}

fn override_classes(
    light: Style,
    dark: Style,
    default_light: Style,
    default_dark: Style,
) -> String {
    let mut classes = Vec::new();

    if light.foreground != default_light.foreground {
        classes.push(format!("syntect-l-fg-{}", color(light.foreground)));
    }
    if light.background != default_light.background {
        classes.push(format!("syntect-l-bg-{}", color(light.background)));
    }
    if light.font_style != default_light.font_style {
        classes.push(format!("syntect-l-fs-{}", light.font_style.bits()));
    }
    if dark.foreground != default_dark.foreground {
        classes.push(format!("syntect-d-fg-{}", color(dark.foreground)));
    }
    if dark.background != default_dark.background {
        classes.push(format!("syntect-d-bg-{}", color(dark.background)));
    }
    if dark.font_style != default_dark.font_style {
        classes.push(format!("syntect-d-fs-{}", dark.font_style.bits()));
    }

    classes.join(" ")
}

fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn render_code(language: &str, source: &str) -> String {
    let themes = two_face::theme::extra();
    let syntaxes = two_face::syntax::extra_newlines();
    let hoon_syntaxes: SyntaxSet =
        syntect::dumps::from_uncompressed_data(include_bytes!("../assets/hoon.packdump"))
            .expect("valid Hoon syntax dump");
    let (syntaxes, syntax) = hoon_syntaxes
        .find_syntax_by_token(language)
        .map(|syntax| (&hoon_syntaxes, syntax))
        .or_else(|| {
            syntaxes
                .find_syntax_by_token(language)
                .map(|syntax| (&syntaxes, syntax))
        })
        .unwrap_or_else(|| (&syntaxes, syntaxes.find_syntax_plain_text()));
    let light = Highlighter::new(themes.get(EmbeddedThemeName::CatppuccinLatte));
    let dark = Highlighter::new(themes.get(EmbeddedThemeName::CatppuccinMocha));
    let default_light = light.get_default();
    let default_dark = dark.get_default();
    let default_classes = classes(default_light, default_dark);
    let mut parser = ParseState::new(syntax);
    let mut light_state = HighlightState::new(&light, ScopeStack::new());
    let mut dark_state = HighlightState::new(&dark, ScopeStack::new());
    let mut spans = String::new();

    for line in LinesWithEndings::from(source) {
        let changes = parser.parse_line(line, syntaxes).expect("parse sample");
        let light_spans: Vec<_> =
            RangedHighlightIterator::new(&mut light_state, &changes, line, &light).collect();
        let dark_spans: Vec<_> =
            RangedHighlightIterator::new(&mut dark_state, &changes, line, &dark).collect();

        assert_eq!(light_spans.len(), dark_spans.len());
        for ((light_style, text, light_range), (dark_style, _, dark_range)) in
            light_spans.into_iter().zip(dark_spans)
        {
            assert_eq!(light_range, dark_range);
            let escaped = escape_html(text);
            let overrides = override_classes(light_style, dark_style, default_light, default_dark);
            if overrides.is_empty() {
                spans.push_str(&escaped);
            } else {
                spans.push_str(&format!("<span class=\"{overrides}\">{escaped}</span>"));
            }
        }
    }

    format!("<pre class=\"syntect {default_classes}\"><code>{spans}</code></pre>")
}

fn navigation() -> String {
    SAMPLES
        .iter()
        .map(|(slug, title, _)| format!("<a href=\"{slug}.html\">{title}</a>"))
        .collect::<Vec<_>>()
        .join("")
}

fn page(title: &str, body: &str) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{title} — Syntect preview</title>
  <link rel="stylesheet" href="syntect.css">
  <link rel="stylesheet" href="preview.css">
</head>
<body>
  <header><a class="home" href="index.html">Syntect preview</a><nav>{}</nav></header>
  <main><h1>{title}</h1>{body}</main>
</body>
</html>
"#,
        navigation()
    )
}

fn main() {
    let output = env::args().nth(1).expect("output directory argument");
    let output = PathBuf::from(output);
    fs::create_dir_all(&output).expect("create preview directory");
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("desk/lib/syntect/syntect.css"),
        output.join("syntect.css"),
    )
    .expect("copy syntax stylesheet");
    fs::write(output.join("preview.css"), include_str!("preview.css"))
        .expect("write preview stylesheet");

    let mut gallery = String::new();
    for (slug, title, source) in SAMPLES {
        let rendered = render_code(slug, source);
        gallery.push_str(&format!("<section><h2>{title}</h2>{rendered}</section>"));
        fs::write(output.join(format!("{slug}.html")), page(title, &rendered))
            .expect("write sample page");
    }
    fs::write(
        output.join("index.html"),
        page("Language gallery", &gallery),
    )
    .expect("write gallery");
}
