use oxmark::ast::{Attributes, Block, Document, HtmlElement, Inline, Node};

pub(crate) fn collect(document: &Document<'_>, mut require: impl FnMut(&str, Option<&str>)) {
    blocks(&document.children, &mut require);
    for footnote in &document.footnotes {
        inlines(&footnote.children, &mut require);
    }
}

fn blocks(children: &[Block<'_>], require: &mut impl FnMut(&str, Option<&str>)) {
    for child in children {
        block(child, require);
    }
}

fn block(child: &Block<'_>, require: &mut impl FnMut(&str, Option<&str>)) {
    match child {
        Block::Paragraph(paragraph) => inlines(&paragraph.children, require),
        Block::Heading(heading) => inlines(&heading.children, require),
        Block::BlockQuote(quote) => blocks(&quote.children, require),
        Block::List(list) => {
            for item in &list.items {
                blocks(&item.children, require);
            }
        }
        Block::CodeBlock(code) if code.fenced => {
            // Match Oxmark's CodeInfo, including metadata attached to the language.
            let language = code
                .info
                .trim()
                .split(|c: char| c.is_whitespace() || "[{}\"'<>`".contains(c))
                .next()
                .unwrap_or_default();
            if !language.is_empty() {
                let mermaid = code
                    .info
                    .trim_start()
                    .starts_with("mermaid")
                    .then_some(code.literal.as_ref());
                require(language, mermaid);
            }
        }
        Block::Table(table) => {
            for cell in table.header.iter().chain(table.rows.iter().flatten()) {
                inlines(cell, require);
            }
        }
        Block::Component(component) if renders_children(&component.name, &component.attrs) => {
            blocks(&component.children, require);
            for slot in &component.slots {
                blocks(&slot.children, require);
            }
        }
        Block::HtmlElement(element) => html_element(element, require),
        _ => {}
    }
}

fn inlines(children: &[Inline<'_>], require: &mut impl FnMut(&str, Option<&str>)) {
    for child in children {
        inline(child, require);
    }
}

fn inline(child: &Inline<'_>, require: &mut impl FnMut(&str, Option<&str>)) {
    match child {
        Inline::Code(code) => {
            if let Some(language) = code
                .attrs
                .get("lang")
                .or_else(|| code.attrs.get("language"))
                .map(str::trim)
                .filter(|language| !language.is_empty())
            {
                require(language, None);
            }
        }
        Inline::Emphasis(element)
        | Inline::Strong(element)
        | Inline::Strikethrough(element)
        | Inline::Span(element) => inlines(&element.children, require),
        Inline::Component(component) if renders_children(&component.name, &component.attrs) => {
            inlines(&component.children, require);
        }
        Inline::Link(link) => inlines(&link.children, require),
        Inline::HtmlElement(element) => html_element(element, require),
        _ => {}
    }
}

fn html_element(element: &HtmlElement<'_>, require: &mut impl FnMut(&str, Option<&str>)) {
    if renders_children(&element.tag, &element.attrs) {
        for child in &element.children {
            match child {
                Node::Block(child) => block(child, require),
                Node::Inline(child) => inline(child, require),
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
        collect(&oxmark::parse(markdown), |language, _| {
            languages.push(language.to_owned());
        });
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
