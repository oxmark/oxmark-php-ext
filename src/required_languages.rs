use oxmark::ast::{Attributes, Block, Document, HtmlElement, Inline, Node};

// Match Oxmark's CodeInfo, including metadata attached to the language.
pub(crate) fn is_info_separator(ch: char) -> bool {
    ch.is_whitespace() || "[{}\"'<>`".contains(ch)
}

pub(crate) fn collect<'grammar>(
    document: &mut Document<'_>,
    require: impl FnMut(&str, Option<&str>),
    detect: impl FnMut(&str) -> Option<&'grammar str>,
) {
    let mut collector = Collector { require, detect };
    collector.blocks(&mut document.children);
    for footnote in &mut document.footnotes {
        collector.inlines(&mut footnote.children);
    }
}

struct Collector<Require, Detect> {
    require: Require,
    detect: Detect,
}

impl<'grammar, Require, Detect> Collector<Require, Detect>
where
    Require: FnMut(&str, Option<&str>),
    Detect: FnMut(&str) -> Option<&'grammar str>,
{
    fn blocks(&mut self, children: &mut [Block<'_>]) {
        for child in children {
            self.block(child);
        }
    }

    fn block(&mut self, child: &mut Block<'_>) {
        match child {
            Block::Paragraph(paragraph) => self.inlines(&mut paragraph.children),
            Block::Heading(heading) => self.inlines(&mut heading.children),
            Block::BlockQuote(quote) => self.blocks(&mut quote.children),
            Block::List(list) => {
                for item in &mut list.items {
                    self.blocks(&mut item.children);
                }
            }
            Block::CodeBlock(code) if code.fenced => {
                let mut language = code
                    .info
                    .trim()
                    .split(is_info_separator)
                    .next()
                    .unwrap_or_default();
                if language.is_empty() && !code.literal.trim().is_empty() {
                    let source = code.literal.strip_suffix('\n').unwrap_or(&code.literal);
                    if let Some(detected) = (self.detect)(source) {
                        code.info = format!("{detected} {}", code.info).into();
                        language = detected;
                    }
                }
                if !language.is_empty() {
                    let mermaid = code
                        .info
                        .trim_start()
                        .starts_with("mermaid")
                        .then_some(code.literal.as_ref());
                    (self.require)(language, mermaid);
                }
            }
            Block::Table(table) => {
                for cell in table
                    .header
                    .iter_mut()
                    .chain(table.rows.iter_mut().flatten())
                {
                    self.inlines(cell);
                }
            }
            Block::Component(component) if renders_children(&component.name, &component.attrs) => {
                self.blocks(&mut component.children);
                for slot in &mut component.slots {
                    self.blocks(&mut slot.children);
                }
            }
            Block::HtmlElement(element) => self.html_element(element),
            _ => {}
        }
    }

    fn inlines(&mut self, children: &mut [Inline<'_>]) {
        for child in children {
            self.inline(child);
        }
    }

    fn inline(&mut self, child: &mut Inline<'_>) {
        match child {
            Inline::Code(code) => {
                if let Some(language) = code
                    .attrs
                    .get("lang")
                    .or_else(|| code.attrs.get("language"))
                    .map(str::trim)
                    .filter(|language| !language.is_empty())
                {
                    (self.require)(language, None);
                }
            }
            Inline::Emphasis(element)
            | Inline::Strong(element)
            | Inline::Strikethrough(element)
            | Inline::Span(element) => self.inlines(&mut element.children),
            Inline::Component(component) if renders_children(&component.name, &component.attrs) => {
                self.inlines(&mut component.children);
            }
            Inline::Link(link) => self.inlines(&mut link.children),
            Inline::HtmlElement(element) => self.html_element(element),
            _ => {}
        }
    }

    fn html_element(&mut self, element: &mut HtmlElement<'_>) {
        if renders_children(&element.tag, &element.attrs) {
            for child in &mut element.children {
                match child {
                    Node::Block(child) => self.block(child),
                    Node::Inline(child) => self.inline(child),
                }
            }
        }
    }
}

// Match the default renderer's subtree exclusions for grammar preloading only.
// Oxmark still owns HTML rendering and sanitization.
fn renders_children(tag: &str, attrs: &Attributes<'_>) -> bool {
    const VOID: &[&str] = &[
        "area", "br", "col", "hr", "img", "input", "param", "source", "track", "wbr",
    ];
    const BLOCKED: &[&str] = &[
        "applet",
        "base",
        "embed",
        "frame",
        "frameset",
        "iframe",
        "link",
        "meta",
        "noembed",
        "noframes",
        "noscript",
        "object",
        "plaintext",
        "script",
        "style",
        "textarea",
        "title",
        "xmp",
    ];

    let Some((first, rest)) = tag.as_bytes().split_first() else {
        return false;
    };
    let blocked = |tag: &str| BLOCKED.iter().any(|name| name.eq_ignore_ascii_case(tag));
    first.is_ascii_alphabetic()
        && rest
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b':' | b'$'))
        && !blocked(tag)
        && !VOID.iter().any(|name| name.eq_ignore_ascii_case(tag))
        && !["as", "is", ":as", ":is"]
            .iter()
            .filter_map(|name| attrs.get(name))
            .any(|value| blocked(value.trim_matches('"')))
}

#[cfg(test)]
mod tests {
    use super::collect;

    fn languages(markdown: &str) -> Vec<String> {
        let mut languages = Vec::new();
        collect(
            &mut oxmark::parse(markdown),
            |language, _| languages.push(language.to_owned()),
            |_| None,
        );
        languages
    }

    #[test]
    fn collects_fence_metadata_and_nested_inline_languages() {
        let markdown = r#"> - A **[`let n = 1`{language=" ts "}](/example)**.

| `value`{lang="json"} |
| -------------------- |

::card
<span>`body`{lang="html"}</span>

#footer
```rust[main.rs]{1}
fn main() {}
```
::
"#;
        assert_eq!(languages(markdown), ["ts", "json", "html", "rust"]);
    }

    #[test]
    fn detects_unlabeled_fenced_code_and_preserves_its_metadata() {
        let markdown = r#"```[sample.rs]{1}
fn main() {}
```

```unknown
explicit label
```

```
plain text
```

```

```

    indented code

`inline code`

::script
```
suppressed code
```
::
"#;
        let mut document = oxmark::parse(markdown);
        let mut required = Vec::new();
        let mut inspected = Vec::new();
        collect(
            &mut document,
            |language, _| required.push(language.to_owned()),
            |source| {
                inspected.push(source.trim().to_owned());
                (source.trim() == "fn main() {}").then_some("rust")
            },
        );

        assert_eq!(inspected, ["fn main() {}", "plain text"]);
        assert_eq!(required, ["rust", "unknown"]);
        let html = oxmark::render_html(&document, &oxmark::HtmlOptions::default());
        assert!(html
            .contains(r#"data-language="rust" data-filename="sample.rs" data-highlights="[1]""#));
    }

    #[test]
    fn skips_code_that_cannot_use_a_grammar() {
        let markdown = r#"Plain `code` and `x`{lang="" language="rust"}.

![`alt`{lang="js"}](image.png)

<span as="SCRIPT">`x`{lang="sql"}</span>

:br[`x`{lang="xml"}]

::script
```typescript
const x = 1
```
::

::pre{lang="rust"}
```
`x`{lang="json"}
```
::

    ```php
    indented code
    ```
"#;
        assert!(languages(markdown).is_empty());
    }
}
